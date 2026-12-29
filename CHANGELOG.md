# Changelog

## v0.1.1-beta.1

- Fixed spawning in mid-air and dropping to the ground: replaced unverified preset coordinates with verified GTA VI Leonida POI locations (Ocean Beach Plaza, Stockyard Industrial, Port Gellhorn Yard, VCIA Airport Apron) and added RAGE collision-streamed, freeze-protected grounded landing (`request_collision_at` + multi-height `ground_z` stabilization) while keeping Current Location anchored right at the player's grounded feet.
- Fixed Perk-a-Cola machines, Mystery Box, and Barricades not showing up on native PC GTA VI: now spawns real, frozen native GTA VI `1.0.2.1` world props (5 vending machines, military/vintage weapon crate, barricade props) via `spawn_object_on_ground` + `FREEZE_ENTITY_POSITION` (with full cleanup on stop/unload), alongside grounded `scene3d` PBR overlays on VIctory.
- Fixed 3D markers floating in the air: added per-point `ArenaLayout::snap_all_z` probing real `ground_z` for the arena center, all 5 Perk stations, Mystery Box, all 6 Barricades (and spawn/breach points), all 16 perimeter pylons, and dropped Power-Up orbs (plus periodic re-snapping as perimeter collision settles).

## v0.1.0

- Initial release of **CoD Black Ops Zombies** for GTA VI (VIper):
  - Round-based survival arena with soft-leashed playable boundary, 3D perimeter pylons, and 5 arena presets (Current Location, Vice City Docks, Leonida Scrapyard, Warehouse Yard, Ocean Courtyard).
  - All 5 classic Perk-a-Cola machines: Juggernog (2500 pts), Speed Cola (3000 pts), Double Tap (2000 pts), Quick Revive (1500 pts, up to 3x solo auto-revive), and Stamin-Up (2000 pts).
  - 950-pt Mystery Gun Box with vertical glowing sky beam and curated GTA VI weapon pool.
  - Every-5-round Special Waves featuring fiery Hellhounds (verified GTA VI attack dogs) and an Armored Mini-Boss with boss HP indicator and guaranteed Max Ammo reward.
  - Classic Power-Up drops: Max Ammo, Insta-Kill (30s), Double Points (30s), Nuke (+400 pts), and Carpenter (+200 pts).
  - 6 repairable perimeter barricades (0–6 wooden planks torn down by zombies and rebuilt by holding Interact for +10 pts/board).
  - Live HUD, standardized `m.mod_menu(...)` in-game menu, unbound hotkeys, and custom VIper Launcher UI (`viper_black_ops_zombies.ui.html`).
