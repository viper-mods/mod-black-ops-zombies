//! Core Call of Duty Black Ops Zombies gameplay rules:
//! round scaling, point economy, Perk-a-Cola machines, Mystery Box rolls,
//! every-5-round Hellhound + Armored Mini-Boss waves, Power-Up drops, and barricades.

use alloc::string::String;
use alloc::vec::Vec;
use viper::Vec3;

use crate::arena::dist_2d;
use crate::config::Difficulty;

// Classic Black Ops Zombies economy constants.
pub const POINTS_HIT: u32 = 10;
pub const POINTS_KILL: u32 = 100;
pub const POINTS_HEADSHOT_KILL: u32 = 130;
pub const POINTS_BOSS_KILL: u32 = 1000;
pub const POINTS_REPAIR_BOARD: u32 = 10;
pub const POINTS_NUKE: u32 = 400;
pub const POINTS_CARPENTER: u32 = 200;
pub const MYSTERY_BOX_COST: u32 = 950;

pub const POWERUP_DURATION_MS: u64 = 30_000;
pub const POWERUP_DESPAWN_MS: u64 = 25_000;
pub const POWERUP_PICKUP_RADIUS_M: f32 = 2.6;
pub const MAX_QUICK_REVIVE_USES: u8 = 3;
pub const BARRICADE_MAX_BOARDS: u8 = 6;
pub const BARRICADE_REPAIR_MS: u64 = 650;

/// All 5 classic Call of Duty Black Ops Perk-a-Cola machines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Perk {
    Juggernog = 0,
    SpeedCola = 1,
    DoubleTap = 2,
    QuickRevive = 3,
    StaminUp = 4,
}

impl Perk {
    pub const ALL: [Perk; 5] = [
        Perk::Juggernog,
        Perk::SpeedCola,
        Perk::DoubleTap,
        Perk::QuickRevive,
        Perk::StaminUp,
    ];

    pub const fn bit(self) -> u8 {
        1u8 << (self as u8)
    }

    pub const fn cost(self) -> u32 {
        match self {
            Self::Juggernog => 2500,
            Self::SpeedCola => 3000,
            Self::DoubleTap => 2000,
            Self::QuickRevive => 1500,
            Self::StaminUp => 2000,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Juggernog => "Juggernog",
            Self::SpeedCola => "Speed Cola",
            Self::DoubleTap => "Double Tap",
            Self::QuickRevive => "Quick Revive",
            Self::StaminUp => "Stamin-Up",
        }
    }

    pub const fn short_tag(self) -> &'static str {
        match self {
            Self::Juggernog => "JUG",
            Self::SpeedCola => "SPD",
            Self::DoubleTap => "DT",
            Self::QuickRevive => "QR",
            Self::StaminUp => "STM",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Juggernog => "2.5x Max Health & Damage Resistance",
            Self::SpeedCola => "Instant Reload & Fast Weapon Swap",
            Self::DoubleTap => "2x Bonus Weapon Damage",
            Self::QuickRevive => "Solo Auto-Revive on Down (up to 3x)",
            Self::StaminUp => "Faster Sprint & Infinite Stamina",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PerkSet {
    pub mask: u8,
    pub quick_revive_uses: u8,
}

impl PerkSet {
    pub fn has(self, perk: Perk) -> bool {
        (self.mask & perk.bit()) != 0
    }

    pub fn can_buy(self, perk: Perk, points: u32) -> Result<(), &'static str> {
        if self.has(perk) {
            return Err("Already owned");
        }
        if perk == Perk::QuickRevive && self.quick_revive_uses >= MAX_QUICK_REVIVE_USES {
            return Err("Quick Revive limit reached (3/3)");
        }
        if points < perk.cost() {
            return Err("Not enough points");
        }
        Ok(())
    }

    pub fn buy(&mut self, perk: Perk, economy: &mut MatchEconomy) -> Result<(), &'static str> {
        self.can_buy(perk, economy.points)?;
        economy.spend(perk.cost())?;
        self.mask |= perk.bit();
        Ok(())
    }

    /// Consumes Quick Revive when player is downed/critically injured.
    /// Returns `Some(uses_remaining)` if auto-revive triggered.
    pub fn trigger_quick_revive(&mut self) -> Option<u8> {
        if !self.has(Perk::QuickRevive) || self.quick_revive_uses >= MAX_QUICK_REVIVE_USES {
            return None;
        }
        self.mask &= !Perk::QuickRevive.bit();
        self.quick_revive_uses += 1;
        Some(MAX_QUICK_REVIVE_USES.saturating_sub(self.quick_revive_uses))
    }

    /// Effective player target max health (200 base, 500 with Juggernog).
    pub fn target_max_health(self) -> i32 {
        if self.has(Perk::Juggernog) { 500 } else { 200 }
    }

    /// Incoming damage multiplier (0.40 with Juggernog = 2.5x effective health even if engine caps max HP).
    pub fn incoming_damage_mult(self) -> f32 {
        if self.has(Perk::Juggernog) { 0.40 } else { 1.0 }
    }

    /// Sprint speed multiplier (1.35 with Stamin-Up).
    pub fn sprint_multiplier(self) -> f32 {
        if self.has(Perk::StaminUp) { 1.35 } else { 1.0 }
    }

    pub fn hud_summary(self) -> String {
        let mut out = String::new();
        for &p in &Perk::ALL {
            if self.has(p) {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(p.short_tag());
            }
        }
        if out.is_empty() {
            out.push_str("NONE");
        }
        out
    }
}

/// Classic Call of Duty Zombies Power-Up drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PowerUpKind {
    MaxAmmo = 0,
    InstaKill = 1,
    DoublePoints = 2,
    Nuke = 3,
    Carpenter = 4,
}

impl PowerUpKind {
    pub const ALL: [PowerUpKind; 5] = [
        PowerUpKind::MaxAmmo,
        PowerUpKind::InstaKill,
        PowerUpKind::DoublePoints,
        PowerUpKind::Nuke,
        PowerUpKind::Carpenter,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::MaxAmmo => "MAX AMMO",
            Self::InstaKill => "INSTA-KILL",
            Self::DoublePoints => "DOUBLE POINTS",
            Self::Nuke => "KABOOM! NUKE",
            Self::Carpenter => "CARPENTER",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActivePowerUps {
    pub insta_kill_until_ms: u64,
    pub double_points_until_ms: u64,
}

impl ActivePowerUps {
    pub fn activate(&mut self, kind: PowerUpKind, now_ms: u64) {
        match kind {
            PowerUpKind::InstaKill => {
                self.insta_kill_until_ms = now_ms.saturating_add(POWERUP_DURATION_MS);
            }
            PowerUpKind::DoublePoints => {
                self.double_points_until_ms = now_ms.saturating_add(POWERUP_DURATION_MS);
            }
            _ => {}
        }
    }

    pub fn is_insta_kill(&self, now_ms: u64) -> bool {
        now_ms < self.insta_kill_until_ms
    }

    pub fn is_double_points(&self, now_ms: u64) -> bool {
        now_ms < self.double_points_until_ms
    }

    pub fn insta_kill_secs_left(&self, now_ms: u64) -> u32 {
        (self.insta_kill_until_ms.saturating_sub(now_ms) / 1000) as u32
    }

    pub fn double_points_secs_left(&self, now_ms: u64) -> u32 {
        (self.double_points_until_ms.saturating_sub(now_ms) / 1000) as u32
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PowerUpDrop {
    pub kind: PowerUpKind,
    pub pos: Vec3,
    pub expires_at_ms: u64,
}

impl PowerUpDrop {
    pub fn new(kind: PowerUpKind, pos: Vec3, now_ms: u64) -> Self {
        Self {
            kind,
            pos,
            expires_at_ms: now_ms.saturating_add(POWERUP_DESPAWN_MS),
        }
    }

    pub fn is_expired(&self, now_ms: u64) -> bool {
        now_ms >= self.expires_at_ms
    }

    pub fn can_pickup(&self, player_pos: Vec3) -> bool {
        dist_2d(self.pos, player_pos) <= POWERUP_PICKUP_RADIUS_M
    }
}

/// Repairable perimeter barricade window/fence (0..=6 wooden planks).
#[derive(Clone, Copy, Debug)]
pub struct Barricade {
    pub _id: u8,
    pub pos: Vec3,
    pub spawn_pos: Vec3,
    pub breach_pos: Vec3,
    pub heading: f32,
    pub boards: u8,
    pub last_tear_ms: u64,
    pub last_repair_ms: u64,
}

impl Barricade {
    pub const fn new(
        _id: u8,
        pos: Vec3,
        spawn_pos: Vec3,
        breach_pos: Vec3,
        heading: f32,
    ) -> Self {
        Self {
            _id,
            pos,
            spawn_pos,
            breach_pos,
            heading,
            boards: BARRICADE_MAX_BOARDS,
            last_tear_ms: 0,
            last_repair_ms: 0,
        }
    }

    pub fn is_breached(&self) -> bool {
        self.boards == 0
    }

    pub fn is_full(&self) -> bool {
        self.boards >= BARRICADE_MAX_BOARDS
    }

    /// Zombie attempts to tear down 1 plank. Returns `true` if a plank was torn.
    pub fn try_tear(&mut self, now_ms: u64, tear_interval_ms: u64) -> bool {
        if self.boards == 0 {
            return false;
        }
        if now_ms.saturating_sub(self.last_tear_ms) < tear_interval_ms {
            return false;
        }
        self.boards -= 1;
        self.last_tear_ms = now_ms;
        true
    }

    /// Player attempts to rebuild 1 plank. Returns `true` if a plank was rebuilt.
    pub fn try_repair(&mut self, now_ms: u64) -> bool {
        if self.boards >= BARRICADE_MAX_BOARDS {
            return false;
        }
        if now_ms.saturating_sub(self.last_repair_ms) < BARRICADE_REPAIR_MS {
            return false;
        }
        self.boards += 1;
        self.last_repair_ms = now_ms;
        true
    }

    /// Carpenter power-up repairs all planks instantly.
    pub fn repair_full(&mut self) {
        self.boards = BARRICADE_MAX_BOARDS;
    }
}

/// Enemy class in a Zombies wave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Zombie,
    Hellhound,
    MiniBoss,
}

/// Progressive wave parameters for a given round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundSpec {
    pub round: u32,
    pub zombie_count: u32,
    pub hellhound_count: u32,
    pub mini_boss_count: u32,
    pub zombie_hp: i32,
    pub hellhound_hp: i32,
    pub mini_boss_hp: i32,
    pub zombie_gait_blend: f32,
    pub barricade_tear_ms: u64,
    pub is_special_round: bool,
}

impl RoundSpec {
    pub fn for_round(round: u32, difficulty: Difficulty) -> Self {
        let r = round.max(1);
        let is_special = r % 5 == 0;
        let hp_mult = difficulty.hp_multiplier();

        // Classic Black Ops Zombies HP curve: 150 at R1, +100/round through R9, *1.10 compounding R10+.
        let mut base_hp: f32 = if r <= 9 {
            150.0 + ((r - 1) as f32) * 100.0
        } else {
            let mut h = 950.0_f32;
            for _ in 10..=r {
                h *= 1.10;
            }
            h.min(25_000.0)
        };
        base_hp *= hp_mult;
        let zombie_hp = (base_hp as i32).clamp(100, 30_000);

        let base_zombies = (6 + r * 3 + (r / 3) * 2 + difficulty.count_bonus()).min(64);
        let (zombie_count, hellhound_count, mini_boss_count) = if is_special {
            // Every 5th round: Hellhound pack + Armored Mini-Boss + reduced zombie escort.
            let hounds = (4 + (r / 5) * 2).min(14);
            let bosses = (1 + (r / 15)).min(3);
            let escort = (base_zombies / 3).max(4);
            (escort, hounds, bosses)
        } else {
            (base_zombies, 0, 0)
        };

        let hellhound_hp = ((140.0 + (r as f32) * 35.0) * hp_mult) as i32;
        let mini_boss_hp = ((base_hp * 4.5 + (r as f32) * 180.0) as i32).clamp(1200, 50_000);

        // Gait: R1-2 shambling walk (1.2), R3-5 brisk run (2.0..2.4), R6+ full sprint (2.8..3.0).
        let zombie_gait_blend = match r {
            1 => 1.15,
            2 => 1.45,
            3 => 1.95,
            4 => 2.25,
            5 => 2.55,
            _ => 3.0,
        };

        // Zombies tear barricades faster on higher rounds.
        let barricade_tear_ms = 1900u64.saturating_sub((r as u64).saturating_mul(60)).max(900);

        Self {
            round: r,
            zombie_count,
            hellhound_count,
            mini_boss_count,
            zombie_hp,
            hellhound_hp: hellhound_hp.clamp(100, 6_000),
            mini_boss_hp,
            zombie_gait_blend,
            barricade_tear_ms,
            is_special_round: is_special,
        }
    }

    pub fn total_enemies(&self) -> u32 {
        self.zombie_count + self.hellhound_count + self.mini_boss_count
    }
}

/// Player match economy and score ledger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MatchEconomy {
    pub points: u32,
    pub total_earned: u32,
    pub kills: u32,
    pub headshots: u32,
    pub repair_points_this_round: u32,
}

impl MatchEconomy {
    pub fn new(starting_points: u32) -> Self {
        Self {
            points: starting_points,
            total_earned: starting_points,
            kills: 0,
            headshots: 0,
            repair_points_this_round: 0,
        }
    }

    pub fn reset_round_caps(&mut self) {
        self.repair_points_this_round = 0;
    }

    pub fn award(&mut self, base: u32, double_points: bool) -> u32 {
        let amt = if double_points { base.saturating_mul(2) } else { base };
        self.points = self.points.saturating_add(amt);
        self.total_earned = self.total_earned.saturating_add(amt);
        amt
    }

    pub fn award_hit(&mut self, double_points: bool) -> u32 {
        self.award(POINTS_HIT, double_points)
    }

    pub fn award_kill(&mut self, kind: EnemyKind, headshot: bool, double_points: bool) -> u32 {
        self.kills = self.kills.saturating_add(1);
        if headshot {
            self.headshots = self.headshots.saturating_add(1);
        }
        let base = match kind {
            EnemyKind::MiniBoss => POINTS_BOSS_KILL,
            EnemyKind::Zombie | EnemyKind::Hellhound => {
                if headshot { POINTS_HEADSHOT_KILL } else { POINTS_KILL }
            }
        };
        self.award(base, double_points)
    }

    pub fn award_repair(&mut self, round: u32, double_points: bool) -> u32 {
        let cap = 60 + round.saturating_mul(15);
        if self.repair_points_this_round >= cap {
            return 0;
        }
        self.repair_points_this_round = self.repair_points_this_round.saturating_add(POINTS_REPAIR_BOARD);
        self.award(POINTS_REPAIR_BOARD, double_points)
    }

    pub fn spend(&mut self, cost: u32) -> Result<(), &'static str> {
        if self.points < cost {
            return Err("Not enough points");
        }
        self.points -= cost;
        Ok(())
    }
}

/// Deterministic fast xorshift64 PRNG (`no_std`).
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn next_usize(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % bound
    }
}

/// Rolls a random weapon index from the Mystery Gun Box, avoiding `current_idx` when possible.
pub fn roll_mystery_box(rng: &mut Rng, pool_len: usize, current_idx: Option<usize>) -> Option<usize> {
    if pool_len == 0 {
        return None;
    }
    if pool_len == 1 {
        return Some(0);
    }
    let mut pick = rng.next_usize(pool_len);
    if current_idx == Some(pick) {
        pick = (pick + 1 + rng.next_usize(pool_len - 1)) % pool_len;
    }
    Some(pick)
}

/// Rolls a random power-up drop on zombie kill (~14% base chance).
pub fn maybe_roll_powerup(rng: &mut Rng, kind: EnemyKind) -> Option<PowerUpKind> {
    if kind == EnemyKind::MiniBoss {
        // Defeating the Armored Mini-Boss always rewards Max Ammo!
        return Some(PowerUpKind::MaxAmmo);
    }
    // ~14% drop chance on regular zombies / hellhounds.
    if (rng.next_u64() % 100) < 14 {
        let idx = rng.next_usize(PowerUpKind::ALL.len());
        Some(PowerUpKind::ALL[idx])
    } else {
        None
    }
}

/// Builds a spawn queue for a round (interleaving zombies, hellhounds, and mini-bosses).
pub fn build_spawn_queue(spec: &RoundSpec) -> Vec<EnemyKind> {
    let mut q = Vec::with_capacity(spec.total_enemies() as usize);
    let mut z = spec.zombie_count;
    let mut h = spec.hellhound_count;
    let mut b = spec.mini_boss_count;
    while z > 0 || h > 0 || b > 0 {
        if z > 0 {
            q.push(EnemyKind::Zombie);
            z -= 1;
        }
        if h > 0 {
            q.push(EnemyKind::Hellhound);
            h -= 1;
        }
        if b > 0 && q.len() >= 2 {
            q.push(EnemyKind::MiniBoss);
            b -= 1;
        } else if b > 0 && z == 0 && h == 0 {
            q.push(EnemyKind::MiniBoss);
            b -= 1;
        }
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_scaling_and_every_5_rounds_special_wave() {
        let r1 = RoundSpec::for_round(1, Difficulty::Classic);
        assert_eq!(r1.zombie_hp, 150);
        assert!(!r1.is_special_round);
        assert_eq!(r1.hellhound_count, 0);
        assert_eq!(r1.mini_boss_count, 0);
        assert!(r1.zombie_gait_blend < 1.5);

        let r5 = RoundSpec::for_round(5, Difficulty::Classic);
        assert!(r5.is_special_round);
        assert!(r5.hellhound_count >= 6);
        assert_eq!(r5.mini_boss_count, 1);
        assert!(r5.mini_boss_hp >= 2000);

        let r10 = RoundSpec::for_round(10, Difficulty::Classic);
        assert!(r10.is_special_round);
        assert!(r10.zombie_hp > r5.zombie_hp);
        assert!(r10.zombie_gait_blend >= 2.9);

        let r10_hc = RoundSpec::for_round(10, Difficulty::Hardcore);
        assert!(r10_hc.zombie_hp > r10.zombie_hp);

        let q = build_spawn_queue(&r5);
        assert_eq!(q.len(), r5.total_enemies() as usize);
        assert!(q.contains(&EnemyKind::Hellhound));
        assert!(q.contains(&EnemyKind::MiniBoss));
    }

    #[test]
    fn economy_and_double_points() {
        let mut econ = MatchEconomy::new(500);
        assert_eq!(econ.award_hit(false), 10);
        assert_eq!(econ.award_kill(EnemyKind::Zombie, false, false), 100);
        assert_eq!(econ.award_kill(EnemyKind::Zombie, true, false), 130);
        assert_eq!(econ.award_kill(EnemyKind::MiniBoss, false, true), 2000);
        assert_eq!(econ.points, 500 + 10 + 100 + 130 + 2000);
        assert_eq!(econ.kills, 3);
        assert_eq!(econ.headshots, 1);
        assert!(econ.spend(950).is_ok());
        assert!(econ.spend(999_999).is_err());
    }

    #[test]
    fn perks_purchase_effects_and_quick_revive_limit() {
        let mut econ = MatchEconomy::new(20_000);
        let mut perks = PerkSet::default();
        assert_eq!(perks.target_max_health(), 200);
        assert_eq!(perks.incoming_damage_mult(), 1.0);

        perks.buy(Perk::Juggernog, &mut econ).unwrap();
        assert!(perks.has(Perk::Juggernog));
        assert_eq!(perks.target_max_health(), 500);
        assert!((perks.incoming_damage_mult() - 0.40).abs() < 1e-4);
        assert!(perks.buy(Perk::Juggernog, &mut econ).is_err());

        perks.buy(Perk::StaminUp, &mut econ).unwrap();
        assert!(perks.sprint_multiplier() > 1.3);

        // Quick Revive up to 3 solo uses
        for expected_left in [2u8, 1, 0] {
            perks.buy(Perk::QuickRevive, &mut econ).unwrap();
            assert_eq!(perks.trigger_quick_revive(), Some(expected_left));
            assert!(!perks.has(Perk::QuickRevive));
        }
        // 4th purchase refused
        assert!(perks.buy(Perk::QuickRevive, &mut econ).is_err());
    }

    #[test]
    fn mystery_box_roll_avoids_duplicate_when_possible() {
        let mut rng = Rng::new(42);
        for _ in 0..50 {
            let pick = roll_mystery_box(&mut rng, 12, Some(5)).unwrap();
            assert_ne!(pick, 5);
            assert!(pick < 12);
        }
        assert_eq!(roll_mystery_box(&mut rng, 1, Some(0)), Some(0));
        assert_eq!(roll_mystery_box(&mut rng, 0, None), None);
    }

    #[test]
    fn powerup_timers_and_boss_guaranteed_max_ammo() {
        let mut active = ActivePowerUps::default();
        active.activate(PowerUpKind::InstaKill, 10_000);
        active.activate(PowerUpKind::DoublePoints, 10_000);
        assert!(active.is_insta_kill(25_000));
        assert!(active.is_double_points(39_999));
        assert!(!active.is_insta_kill(40_000));
        assert_eq!(active.insta_kill_secs_left(25_000), 15);

        let mut rng = Rng::new(1337);
        assert_eq!(maybe_roll_powerup(&mut rng, EnemyKind::MiniBoss), Some(PowerUpKind::MaxAmmo));
    }

    #[test]
    fn barricade_tear_and_repair() {
        let p = Vec3::ZERO;
        let mut b = Barricade::new(0, p, p, p, 0.0);
        assert_eq!(b.boards, 6);
        assert!(b.try_tear(2000, 1500));
        assert_eq!(b.boards, 5);
        // Too soon
        assert!(!b.try_tear(2500, 1500));
        // Repair
        assert!(b.try_repair(3000));
        assert_eq!(b.boards, 6);
        assert!(!b.try_repair(4000)); // Already full

        // Tear all 6 down -> breached
        for i in 0..6 {
            assert!(b.try_tear(10_000 + i * 2000, 1500));
        }
        assert!(b.is_breached());
        b.repair_full();
        assert_eq!(b.boards, 6);
    }

    #[test]
    fn powerup_drop_proximity_and_despawn() {
        let drop = PowerUpDrop::new(PowerUpKind::Nuke, Vec3::new(10.0, 10.0, 0.0), 5_000);
        assert!(!drop.is_expired(20_000));
        assert!(drop.is_expired(30_000));
        assert!(drop.can_pickup(Vec3::new(11.5, 10.0, 0.0)));
        assert!(!drop.can_pickup(Vec3::new(20.0, 10.0, 0.0)));
    }

    #[test]
    fn perk_hud_summary_and_repair_cap() {
        let mut econ = MatchEconomy::new(10_000);
        let mut perks = PerkSet::default();
        assert_eq!(perks.hud_summary(), "NONE");
        perks.buy(Perk::Juggernog, &mut econ).unwrap();
        perks.buy(Perk::SpeedCola, &mut econ).unwrap();
        assert_eq!(perks.hud_summary(), "JUG SPD");

        // Repair cap prevents infinite point farming in a single round
        let mut total = 0;
        for _ in 0..20 {
            total += econ.award_repair(1, false);
        }
        assert_eq!(total, 80); // cap = 60 + 1*15 = 75 -> 8 boards * 10 = 80
        econ.reset_round_caps();
        assert_eq!(econ.award_repair(2, true), 20);
    }
}
