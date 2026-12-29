# CoD Black Ops Zombies (VIper Mod for GTA VI)

Classic **Call of Duty: Black Ops Zombies** survival minigame built natively for GTA VI (`1.0.2.1`) using the freestanding `#![no_std]` VIper Rust SDK and `viper::scene3d` PBR overlays.

## Features

- **Round-Based Survival Arena & Soft-Leashed Boundary**: Start a match anywhere or warp to a preset Vice City arena (Docks, Scrapyard, Warehouse Yard, Ocean Courtyard). Visible 3D perimeter pylons, minimap radius outline, out-of-bounds warning, and smooth inward pushback keep the fight inside the minigame area.
- **All 5 Classic Perk-a-Cola Machines**:
  - **Juggernog** (`2500 PTS`) — 2.5x effective health & damage resistance
  - **Speed Cola** (`3000 PTS`) — Instant reload & fast clip refill
  - **Double Tap** (`2000 PTS`) — 2x bonus weapon damage
  - **Quick Revive** (`1500 PTS`) — Solo auto-revive shockwave on down (up to 3x per match)
  - **Stamin-Up** (`2000 PTS`) — Faster sprint & infinite stamina
- **Mystery Gun Box (`950 PTS`)**: Illuminated 3D crate with a vertical sky beam that rolls a random firearm from GTA VI's weapon catalog with full ammo.
- **Every-5-Rounds Special Waves**: Round 5, 10, 15... unleash **Hellhounds** (fast, fire-proof canine predators with fiery red glow) and an **Armored Mini-Boss** (high-HP heavy juggernaut with HUD health tracker and guaranteed **Max Ammo** + `1000 PTS` bonus on defeat).
- **Classic Power-Up Drops**: **Max Ammo**, **Insta-Kill** (30s), **Double Points** (30s), **Nuke** (+400 pts), and **Carpenter** (repairs all barricades + 200 pts).
- **6 Repairable Barricades**: Zombies stop to tear down 0–6 wooden planks before breaching; hold Interact (`E`) near damaged barricades to rebuild boards (`+10 PTS/board`).
- **In-Game Mod Menu & Custom Launcher UI**: Standardized `m.mod_menu(...)` (auto-assigned in VIper Key Bindings), unbound hotkeys (`start_match`, `stop_match`, `interact`, `buy_mystery_box`), and `viper_black_ops_zombies.ui.html`.

## Build & Test

```sh
# Host unit tests
cargo test --lib --target aarch64-apple-darwin

# Windows x64 VIper DLL
cargo build --release --locked
```
