//! Persistent launcher & in-game configuration for CoD Black Ops Zombies.

use viper::Game;

const KEY_ARENA_PRESET: &str = "zombies.arena_preset";
const KEY_ARENA_RADIUS: &str = "zombies.arena_radius";
const KEY_STARTING_POINTS: &str = "zombies.starting_points";
const KEY_STARTING_ROUND: &str = "zombies.starting_round";
const KEY_MAX_ACTIVE: &str = "zombies.max_active_zombies";
const KEY_DIFFICULTY: &str = "zombies.difficulty";
const KEY_SHOW_3D: &str = "zombies.show_3d_markers";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ArenaPreset {
    CurrentPosition = 0,
    ViceDocks = 1,
    Scrapyard = 2,
    WarehouseYard = 3,
    OceanCourtyard = 4,
}

impl ArenaPreset {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::ViceDocks,
            2 => Self::Scrapyard,
            3 => Self::WarehouseYard,
            4 => Self::OceanCourtyard,
            _ => Self::CurrentPosition,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::CurrentPosition => Self::ViceDocks,
            Self::ViceDocks => Self::Scrapyard,
            Self::Scrapyard => Self::WarehouseYard,
            Self::WarehouseYard => Self::OceanCourtyard,
            Self::OceanCourtyard => Self::CurrentPosition,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CurrentPosition => "Current Location",
            Self::ViceDocks => "Ocean Beach Plaza",
            Self::Scrapyard => "Stockyard Industrial",
            Self::WarehouseYard => "Port Gellhorn Yard",
            Self::OceanCourtyard => "VCIA Airport Apron",
        }
    }

    /// Verified GTA VI Leonida / Vice City coordinates (`None` = anchor at player's grounded position).
    pub fn coords(self) -> Option<(f32, f32, f32)> {
        match self {
            Self::CurrentPosition => None,
            // Verified GTA VI 1.0.2.1 Leonida POI coordinates (collision streamed + ground_z probed on arrival).
            Self::ViceDocks => Some((1800.4, 43.3, 4.2)),
            Self::Scrapyard => Some((-443.7, 1766.1, 3.1)),
            Self::WarehouseYard => Some((-6346.8, 3364.9, 6.7)),
            Self::OceanCourtyard => Some((-1726.4, -487.0, 4.7)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Difficulty {
    Classic = 0,
    Hardcore = 1,
    Casual = 2,
}

impl Difficulty {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Hardcore,
            2 => Self::Casual,
            _ => Self::Classic,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Classic => Self::Hardcore,
            Self::Hardcore => Self::Casual,
            Self::Casual => Self::Classic,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Hardcore => "Hardcore",
            Self::Casual => "Casual",
        }
    }

    pub fn hp_multiplier(self) -> f32 {
        match self {
            Self::Classic => 1.0,
            Self::Hardcore => 1.35,
            Self::Casual => 0.75,
        }
    }

    pub fn count_bonus(self) -> u32 {
        match self {
            Self::Classic => 0,
            Self::Hardcore => 4,
            Self::Casual => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZombiesConfig {
    pub arena_preset: ArenaPreset,
    pub arena_radius_m: u32,
    pub starting_points: u32,
    pub starting_round: u32,
    pub max_active_zombies: u32,
    pub difficulty: Difficulty,
    pub show_3d_markers: bool,
}

impl Default for ZombiesConfig {
    fn default() -> Self {
        Self {
            arena_preset: ArenaPreset::CurrentPosition,
            arena_radius_m: 38,
            starting_points: 500,
            starting_round: 1,
            max_active_zombies: 16,
            difficulty: Difficulty::Classic,
            show_3d_markers: true,
        }
    }
}

impl ZombiesConfig {
    pub fn load(g: &Game<'_>) -> Self {
        let s = g.settings();
        let d = Self::default();
        let arena_preset = s
            .get_i64(KEY_ARENA_PRESET)
            .map(|v| ArenaPreset::from_u8(v.clamp(0, 4) as u8))
            .unwrap_or(d.arena_preset);
        let arena_radius_m = s
            .get_i64(KEY_ARENA_RADIUS)
            .map(|v| v.clamp(22, 75) as u32)
            .unwrap_or(d.arena_radius_m);
        let starting_points = s
            .get_i64(KEY_STARTING_POINTS)
            .map(|v| v.clamp(500, 5000) as u32)
            .unwrap_or(d.starting_points);
        let starting_round = s
            .get_i64(KEY_STARTING_ROUND)
            .map(|v| v.clamp(1, 20) as u32)
            .unwrap_or(d.starting_round);
        let max_active_zombies = s
            .get_i64(KEY_MAX_ACTIVE)
            .map(|v| v.clamp(8, 24) as u32)
            .unwrap_or(d.max_active_zombies);
        let difficulty = s
            .get_i64(KEY_DIFFICULTY)
            .map(|v| Difficulty::from_u8(v.clamp(0, 2) as u8))
            .unwrap_or(d.difficulty);
        let show_3d_markers = s.get_bool(KEY_SHOW_3D).unwrap_or(d.show_3d_markers);
        Self {
            arena_preset,
            arena_radius_m,
            starting_points,
            starting_round,
            max_active_zombies,
            difficulty,
            show_3d_markers,
        }
    }

    pub fn save(&self, g: &Game<'_>) {
        let s = g.settings();
        let _ = s.set(KEY_ARENA_PRESET, self.arena_preset as i64);
        let _ = s.set(KEY_ARENA_RADIUS, self.arena_radius_m as i64);
        let _ = s.set(KEY_STARTING_POINTS, self.starting_points as i64);
        let _ = s.set(KEY_STARTING_ROUND, self.starting_round as i64);
        let _ = s.set(KEY_MAX_ACTIVE, self.max_active_zombies as i64);
        let _ = s.set(KEY_DIFFICULTY, self.difficulty as i64);
        let _ = s.set(KEY_SHOW_3D, self.show_3d_markers);
        let _ = s.save();
    }
}
