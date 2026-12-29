//! Survival arena geometry, station placement, barricade windows, and soft-leashed boundary.

use core::f32::consts::{PI, TAU};
use viper::Vec3;

use crate::game_logic::{Barricade, Perk};

/// Number of perimeter repairable barricades around the arena.
pub const BARRICADE_COUNT: usize = 6;
/// Number of 3D perimeter boundary pylons drawn around the arena ring.
pub const PYLON_COUNT: usize = 16;
/// Warning band inside the boundary edge (metres).
pub const BOUNDARY_WARN_BAND_M: f32 = 4.5;
/// Hard clamp overshoot past the radius before snapping the player back inside (metres).
pub const BOUNDARY_HARD_OVERSHOOT_M: f32 = 2.2;

#[derive(Clone, Copy, Debug)]
pub struct PerkStation {
    pub perk: Perk,
    pub pos: Vec3,
    pub heading: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct MysteryBoxStation {
    pub pos: Vec3,
    pub heading: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ArenaLayout {
    pub center: Vec3,
    pub radius: f32,
    pub perks: [PerkStation; 5],
    pub mystery_box: MysteryBoxStation,
    pub barricades: [Barricade; BARRICADE_COUNT],
    pub pylons: [Vec3; PYLON_COUNT],
}

/// Fast `no_std` sin/cos approximation accurate to <1e-4 for arena layout & rendering.
/// Avoids `%` on `f32` (which lowers to `fmodf` under `/NODEFAULTLIB`).
pub fn sincos_f32(angle: f32) -> (f32, f32) {
    let k = ((angle / TAU) as i64) as f32;
    let mut x = angle - k * TAU;
    if x > PI {
        x -= TAU;
    } else if x < -PI {
        x += TAU;
    }
    let sin_x = sin_approx(x);
    let mut xc = x + PI * 0.5;
    if xc > PI {
        xc -= TAU;
    }
    let cos_x = sin_approx(xc);
    (sin_x, cos_x)
}

fn sin_approx(x: f32) -> f32 {
    // Reduce to [-PI/2, PI/2]
    let y = if x > PI * 0.5 {
        PI - x
    } else if x < -PI * 0.5 {
        -PI - x
    } else {
        x
    };
    let y2 = y * y;
    y * (1.0 - y2 * (1.0 / 6.0 - y2 * (1.0 / 120.0 - y2 * (1.0 / 5040.0 - y2 / 362_880.0))))
}

pub fn sqrt_f32(x: f32) -> f32 {
    if x <= 0.0 || !x.is_finite() {
        return 0.0;
    }
    // Newton-Raphson with IEEE-754 bit seed.
    let mut g = f32::from_bits((x.to_bits() >> 1) + 0x1fc0_0000);
    for _ in 0..4 {
        g = 0.5 * (g + x / g);
    }
    g
}

pub fn dist_2d(a: Vec3, b: Vec3) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    sqrt_f32(dx * dx + dy * dy)
}

impl ArenaLayout {
    /// Constructs a balanced Zombies arena centered at `center` with playable `radius`.
    pub fn build(center: Vec3, radius: f32) -> Self {
        let r = radius.clamp(22.0, 75.0);

        // 5 Perk-a-Cola machines spaced evenly around inner ring (r * 0.68), facing center.
        let perk_order = Perk::ALL;
        let perk_r = r * 0.68;
        let mut perks = [PerkStation {
            perk: Perk::Juggernog,
            pos: center,
            heading: 0.0,
        }; 5];
        for (i, &perk) in perk_order.iter().enumerate() {
            let angle = (i as f32) * (TAU / 5.0) + 0.35;
            let (s, c) = sincos_f32(angle);
            let pos = Vec3::new(center.x + c * perk_r, center.y + s * perk_r, center.z);
            // Face inward toward arena center
            let heading = angle + PI;
            perks[i] = PerkStation { perk, pos, heading };
        }

        // Mystery Gun Box in a prominent spot near the inner court (r * 0.38).
        let box_r = r * 0.38;
        let mystery_box = MysteryBoxStation {
            pos: Vec3::new(center.x + box_r, center.y, center.z),
            heading: PI * 0.5,
        };

        // 6 repairable perimeter barricades every 60 degrees.
        let bar_r = r * 0.90;
        let spawn_r = r + 5.5;
        let breach_r = r * 0.78;
        let mut barricades = [Barricade::new(0, center, center, center, 0.0); BARRICADE_COUNT];
        for i in 0..BARRICADE_COUNT {
            let angle = (i as f32) * (TAU / BARRICADE_COUNT as f32);
            let (s, c) = sincos_f32(angle);
            let pos = Vec3::new(center.x + c * bar_r, center.y + s * bar_r, center.z);
            let spawn_pos = Vec3::new(center.x + c * spawn_r, center.y + s * spawn_r, center.z);
            let breach_pos = Vec3::new(center.x + c * breach_r, center.y + s * breach_r, center.z);
            // Barricade planks run tangent to the perimeter circle.
            let heading = angle;
            barricades[i] = Barricade::new(i as u8, pos, spawn_pos, breach_pos, heading);
        }

        // 16 perimeter boundary pylons marking the exact playable edge.
        let mut pylons = [center; PYLON_COUNT];
        for i in 0..PYLON_COUNT {
            let angle = (i as f32) * (TAU / PYLON_COUNT as f32);
            let (s, c) = sincos_f32(angle);
            pylons[i] = Vec3::new(center.x + c * r, center.y + s * r, center.z);
        }

        Self {
            center,
            radius: r,
            perks,
            mystery_box,
            barricades,
            pylons,
        }
    }

    /// Re-snaps the Z coordinate of the arena center, all 5 Perk-a-Cola stations,
    /// Mystery Gun Box, all 6 Barricades (including spawn & breach points), and all 16
    /// perimeter pylons to the real probed ground height at each `(x, y)` coordinate.
    ///
    /// Returns the number of points successfully grounded.
    pub fn snap_all_z(&mut self, mut probe: impl FnMut(f32, f32, f32) -> Option<f32>) -> usize {
        let mut snapped = 0usize;
        if let Some(gz) = probe(self.center.x, self.center.y, self.center.z) {
            self.center.z = gz;
            snapped += 1;
        }
        let ref_z = self.center.z;
        for ps in &mut self.perks {
            if let Some(gz) = probe(ps.pos.x, ps.pos.y, ref_z) {
                ps.pos.z = gz;
                snapped += 1;
            }
        }
        if let Some(gz) = probe(self.mystery_box.pos.x, self.mystery_box.pos.y, ref_z) {
            self.mystery_box.pos.z = gz;
            snapped += 1;
        }
        for b in &mut self.barricades {
            if let Some(gz) = probe(b.pos.x, b.pos.y, ref_z) {
                b.pos.z = gz;
                snapped += 1;
            }
            if let Some(gz) = probe(b.spawn_pos.x, b.spawn_pos.y, ref_z) {
                b.spawn_pos.z = gz;
                snapped += 1;
            }
            if let Some(gz) = probe(b.breach_pos.x, b.breach_pos.y, ref_z) {
                b.breach_pos.z = gz;
                snapped += 1;
            }
        }
        for p in &mut self.pylons {
            if let Some(gz) = probe(p.x, p.y, ref_z) {
                p.z = gz;
                snapped += 1;
            }
        }
        snapped
    }
}

/// Picks the best finite ground Z from a collision probe, terrain heightmap fallback, or hint Z.
pub fn select_grounded_z(probed: Option<f32>, terrain: Option<f32>, hint_z: f32) -> f32 {
    if let Some(z) = probed {
        if z.is_finite() && z > -200.0 && z < 2000.0 {
            return z;
        }
    }
    if let Some(z) = terrain {
        if z.is_finite() && z > -200.0 && z < 2000.0 {
            return z;
        }
    }
    hint_z
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundaryCheck {
    pub dist: f32,
    pub warning: bool,
    pub out_of_bounds: bool,
    pub needs_teleport_clamp: bool,
    pub clamped_pos: Vec3,
    pub push_velocity: Vec3,
}

/// Evaluates the player's position against the soft-leashed Zombies arena boundary.
///
/// - Within `radius - BOUNDARY_WARN_BAND_M`: safe, no pushback.
/// - Within `[radius - BOUNDARY_WARN_BAND_M, radius]`: warning active.
/// - Beyond `radius`: returns smooth inward pushback velocity; if past `radius + BOUNDARY_HARD_OVERSHOOT_M`
///   (e.g. ragdoll/vehicle/sprint overshoot), flags `needs_teleport_clamp` to pull cleanly inside.
pub fn evaluate_boundary(center: Vec3, radius: f32, pos: Vec3) -> BoundaryCheck {
    let dx = pos.x - center.x;
    let dy = pos.y - center.y;
    let dist = sqrt_f32(dx * dx + dy * dy);
    let warning = dist >= (radius - BOUNDARY_WARN_BAND_M).max(0.0);
    let out_of_bounds = dist > radius;
    let needs_teleport_clamp = dist > radius + BOUNDARY_HARD_OVERSHOOT_M;

    if !out_of_bounds || dist < 1e-4 {
        return BoundaryCheck {
            dist,
            warning,
            out_of_bounds: false,
            needs_teleport_clamp: false,
            clamped_pos: pos,
            push_velocity: Vec3::ZERO,
        };
    }

    let inv = 1.0 / dist;
    let nx = dx * inv;
    let ny = dy * inv;
    let safe_r = (radius - 1.2).max(4.0);
    let clamped_pos = Vec3::new(center.x + nx * safe_r, center.y + ny * safe_r, pos.z);
    let overshoot = (dist - radius).min(8.0);
    let push_speed = 6.5 + overshoot * 3.5;
    let push_velocity = Vec3::new(-nx * push_speed, -ny * push_speed, 0.25);

    BoundaryCheck {
        dist,
        warning: true,
        out_of_bounds: true,
        needs_teleport_clamp,
        clamped_pos,
        push_velocity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_layout_places_all_stations_inside_radius() {
        let center = Vec3::new(100.0, 200.0, 10.0);
        let layout = ArenaLayout::build(center, 40.0);
        assert_eq!(layout.perks.len(), 5);
        assert_eq!(layout.barricades.len(), BARRICADE_COUNT);
        for p in &layout.perks {
            let d = dist_2d(center, p.pos);
            assert!(d > 20.0 && d < 35.0, "perk distance {d}");
        }
        assert!(dist_2d(center, layout.mystery_box.pos) < 20.0);
        for b in &layout.barricades {
            assert_eq!(b.boards, 6);
            assert!(dist_2d(center, b.pos) < 40.0);
            assert!(dist_2d(center, b.spawn_pos) > 40.0);
            assert!(dist_2d(center, b.breach_pos) < dist_2d(center, b.pos));
        }
    }

    #[test]
    fn boundary_check_warns_pushes_and_clamps() {
        let center = Vec3::new(0.0, 0.0, 5.0);
        let safe = evaluate_boundary(center, 35.0, Vec3::new(10.0, 0.0, 5.0));
        assert!(!safe.warning && !safe.out_of_bounds && !safe.needs_teleport_clamp);

        let warn = evaluate_boundary(center, 35.0, Vec3::new(32.0, 0.0, 5.0));
        assert!(warn.warning && !warn.out_of_bounds);

        let oob = evaluate_boundary(center, 35.0, Vec3::new(36.0, 0.0, 5.0));
        assert!(oob.out_of_bounds && !oob.needs_teleport_clamp);
        assert!(oob.push_velocity.x < -5.0, "push must point inward");

        let far = evaluate_boundary(center, 35.0, Vec3::new(42.0, 0.0, 5.0));
        assert!(far.out_of_bounds && far.needs_teleport_clamp);
        assert!(dist_2d(center, far.clamped_pos) < 35.0);
    }

    #[test]
    fn sincos_handles_large_angles_without_fmodf() {
        let (s0, c0) = sincos_f32(0.0);
        assert!(s0.abs() < 1e-4 && (c0 - 1.0).abs() < 1e-4);
        let (s1, c1) = sincos_f32(10.0 * TAU + PI * 0.5);
        assert!((s1 - 1.0).abs() < 1e-3 && c1.abs() < 1e-3);
        let (s2, c2) = sincos_f32(-7.0 * TAU);
        assert!(s2.abs() < 1e-3 && (c2 - 1.0).abs() < 1e-3);
    }

    #[test]
    fn snap_all_z_grounds_every_station_on_sloped_terrain() {
        let center = Vec3::new(0.0, 0.0, 50.0); // intentionally floating initial Z
        let mut layout = ArenaLayout::build(center, 36.0);
        // Sloped ground plane: z = 10.0 + 0.1 * x - 0.05 * y
        let n = layout.snap_all_z(|x, y, _| Some(10.0 + 0.1 * x - 0.05 * y));
        // 1 center + 5 perks + 1 box + 6*3 barricades + 16 pylons = 41 points
        assert_eq!(n, 41);
        assert!((layout.center.z - 10.0).abs() < 1e-3);
        for ps in &layout.perks {
            let expected = 10.0 + 0.1 * ps.pos.x - 0.05 * ps.pos.y;
            assert!((ps.pos.z - expected).abs() < 1e-3);
        }
        let box_exp = 10.0 + 0.1 * layout.mystery_box.pos.x - 0.05 * layout.mystery_box.pos.y;
        assert!((layout.mystery_box.pos.z - box_exp).abs() < 1e-3);
        for b in &layout.barricades {
            let exp = 10.0 + 0.1 * b.pos.x - 0.05 * b.pos.y;
            assert!((b.pos.z - exp).abs() < 1e-3);
        }
        for p in &layout.pylons {
            let exp = 10.0 + 0.1 * p.x - 0.05 * p.y;
            assert!((p.z - exp).abs() < 1e-3);
        }
    }

    #[test]
    fn select_grounded_z_prefers_collision_then_terrain_then_hint() {
        assert_eq!(select_grounded_z(Some(12.5), Some(11.0), 50.0), 12.5);
        assert_eq!(select_grounded_z(None, Some(11.0), 50.0), 11.0);
        assert_eq!(select_grounded_z(Some(f32::NAN), None, 50.0), 50.0);
    }
}
