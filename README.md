# rekkit
Classic tech and magic mods, built in Rust for the **[Horizon](https://github.com/horizon-rust/horizon)** engine.

## Quick start & Contributing

**Prerequisites (Windows, macOS, Linux):**
1. **Python 3.11+** ([python.org](https://www.python.org/downloads/))
2. **Minecraft: Java Edition 26.4.1** launched once in the official launcher

```sh
git clone https://github.com/JonathanLStoff/rekkit.git && cd rekkit
./workit.sh          # macOS / Linux
.\workit.cmd         # Windows (PowerShell / CMD)
make workit          # any OS if GNU make is installed
```

Preflight (`scripts/preflight.py`) runs **first** before anything can crash — it checks Python 3.11+ and Minecraft 26.4.1 upfront, auto-installs Git/Bash, C compiler/linker, Linux audio/udev/Xvfb libs, Rust 1.90+, JDK 25, Pillow, Claude Code CLI (`claude`), `make`, `rsvg-convert`, and `issuectl`, verifies Claude sign-in, and finishes `setup.py` (Horizon submodule, modpacks, Horizon build, and 26.4.1 game resources). Then it loops through porting mods (`make swam-inf`), renaming completed mods (`make rename-mod`), replacing copied textures/sounds (`make assets-inf`; pass `ASSET_TOOL=agy` to use `agy`), and capturing Horizon screenshots into `mods/<id>/screenshots/`. All that remains for a human before Horizon registry publishing is playtesting and running `python scripts/rename_mod.py <id> --approve`. When Claude hits a usage limit, it automatically waits until the reset time and resumes.

For manual setup or picking a specific mod, run `./setup.sh` (`setup.cmd` on Windows) and see [CONTRIBUTING.md](CONTRIBUTING.md), [the fleet board](planning/fleet-board.md), and the [Live Mod Coordination Sheet](https://docs.google.com/spreadsheets/d/1fOWwsnaKxENr-pGv0zeisgvSMuE8RLE-OyWRuVkun_g/edit) (one contributor per mod via atomic `claims/<mod>` leases: `make claims`, `make claim MOD=<id>`, `make unclaim MOD=<id>`).

## Mod Progress

<!-- MOD-PROGRESS:START -->
| Mod | Planning | Code Finished | Parity Tested | Assets Created | Done |
|---|:---:|:---:|:---:|:---:|:---:|
| RustPower 2 | ✅ | ✅ | ✅ | ❌ | ❌ |
| BuildRust | ✅ | ✅ | ✅ | ✅ | ✅ |
| InrustrialCraft 2 | ✅ | ✅ | ❌ | ✅ | ❌ |
| Equivalent Rust 2 | ✅ | ✅ | ❌ | ✅ | ❌ |
| RustyRails | ✅ | ✅ | ✅ | ✅ | ✅ |
| Thermal Rustpansion | ✅ | ✅ | ✅ | ✅ | ✅ |
| Forustry | ✅ | ✅ | ✅ | ✅ | ✅ |
| Oxidized Chests | ✅ | ✅ | ✅ | ✅ | ✅ |
| Compact SolRust | ✅ | ✅ | ✅ | ✅ | ✅ |
| Extra RustPipes | ✅ | ✅ | ✅ | ✅ | ✅ |
| Advanced Rustchines | ✅ | ✅ | ✅ | ✅ | ✅ |
| Power Conrustors | ✅ | ✅ | ❌ | ✅ | ❌ |
| Rusty Nether Ores | ✅ | ✅ | ❌ | ✅ | ❌ |
| Wireless Ruststone | ✅ | ✅ | ❌ | ✅ | ❌ |
| ThaumRust 3 | ✅ | ✅ | ❌ | ❌ | ❌ |
| ThaumRust 4 | ❌ | ✅ | ✅ | ❌ | ❌ |
| Twilight Forust | ✅ | ✅ | ✅ | ✅ | ✅ |
| Mystic Rust | ✅ | ✅ | ❌ | ✅ | ❌ |
| Portal Rust | ❌ | ❌ | ❌ | ❌ | ❌ |
| GravRust Gun | ✅ | ❌ | ❌ | ❌ | ❌ |
| Ferris Carts 2 | ❌ | ❌ | ❌ | ❌ | ❌ |
| Modular RustSuits | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rustorization | ❌ | ❌ | ❌ | ❌ | ❌ |
| XyRust | ❌ | ❌ | ❌ | ❌ | ❌ |
| Oxidized Shards | ✅ | ❌ | ❌ | ❌ | ❌ |
| Ferris Bees | ❌ | ❌ | ❌ | ❌ | ❌ |
| RustyBiomes XL | ✅ | ✅ | ✅ | ✅ | ✅ |
| Rustitation Suite | ❌ | ❌ | ❌ | ❌ | ❌ |
| Ferris Weaponry | ✅ | ✅ | ✅ | ✅ | ✅ |
| ccRustSensors | ✅ | ✅ | ✅ | ✅ | ✅ |
| ChargeRust Pads | ❌ | ❌ | ❌ | ❌ | ❌ |
| Charging RustBench | ✅ | ✅ | ✅ | ✅ | ✅ |
| Chickenchunksofrust | ❌ | ❌ | ❌ | ❌ | ❌ |
| Dimensional RustAnchors | ✅ | ✅ | ❌ | ✅ | ❌ |
| Inrustrial Nuclear Control | ✅ | ✅ | ❌ | ❌ | ❌ |
| MRFS (Modular Rust Forcefield) | ✅ | ✅ | ✅ | ✅ | ✅ |
| FerrisPeripherals | ❌ | ❌ | ❌ | ❌ | ❌ |
| Oxidized Pressure Plates | ✅ | ❌ | ❌ | ❌ | ❌ |
| OmniRust | ❌ | ❌ | ❌ | ❌ | ❌ |
| ThaumRust Bees | ❌ | ❌ | ❌ | ❌ | ❌ |
| RustTubes | ✅ | ✅ | ❌ | ✅ | ❌ |
| Oxidized Reliquary | ❌ | ❌ | ❌ | ❌ | ❌ |
| RustBM | ✅ | ✅ | ✅ | ✅ | ✅ |
| Atomic Rust | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rusty Assembly Line | ❌ | ❌ | ❌ | ❌ | ❌ |
| Electric Rustpansion | ❌ | ❌ | ❌ | ❌ | ❌ |
| Basic Rustponents | ❌ | ❌ | ❌ | ❌ | ❌ |
| Fluid Rustchanics | ❌ | ❌ | ❌ | ❌ | ❌ |
| Blood Rust | ✅ | ✅ | ✅ | ✅ | ✅ |
| Tinkers' Ruststruct | ✅ | ✅ | ❌ | ❌ | ❌ |
| ExtraRustTiC | ❌ | ❌ | ❌ | ❌ | ❌ |
| Iguana Rust Tweaks | ❌ | ❌ | ❌ | ❌ | ❌ |
| Thermal Rusting | ❌ | ❌ | ❌ | ❌ | ❌ |
| MineRustory Reloaded | ❌ | ❌ | ❌ | ❌ | ❌ |
| Thermal Rustdation | ❌ | ❌ | ❌ | ❌ | ❌ |
| Thermal Rustnamics | ❌ | ❌ | ❌ | ❌ | ❌ |
| Ruststone Arsenal | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rustania | ❌ | ❌ | ❌ | ❌ | ❌ |
| ThaumRust Tinkerer | ❌ | ❌ | ❌ | ❌ | ❌ |
| Forbidden Rust | ❌ | ❌ | ❌ | ❌ | ❌ |
| AutoRusty | ❌ | ❌ | ❌ | ❌ | ❌ |
| ThaumRust Horizons | ❌ | ❌ | ❌ | ❌ | ❌ |
| ThaumRust Energistics | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rusting Gadgets | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rustic Bees | ❌ | ❌ | ❌ | ❌ | ❌ |
| GenRustry | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rust Drawers | ❌ | ❌ | ❌ | ❌ | ❌ |
| JARRA | ❌ | ❌ | ❌ | ❌ | ❌ |
| Refined Rustlocation | ❌ | ❌ | ❌ | ❌ | ❌ |
| Compact Rustorage | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rustinses | ❌ | ❌ | ❌ | ❌ | ❌ |
| AE2 Rustuff | ❌ | ❌ | ❌ | ❌ | ❌ |
| AutoRustager | ❌ | ❌ | ❌ | ❌ | ❌ |
| Simply Rustpacks | ❌ | ❌ | ❌ | ❌ | ❌ |
| Solar Rustflux | ❌ | ❌ | ❌ | ❌ | ❌ |
| RF Rustmill | ❌ | ❌ | ❌ | ❌ | ❌ |
| EnderRustech | ❌ | ❌ | ❌ | ❌ | ❌ |
| Recall Rustones | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rusteller's Gear | ❌ | ❌ | ❌ | ❌ | ❌ |
| Rustenter's Blocks | ❌ | ❌ | ❌ | ❌ | ❌ |
| Special RustAI | ❌ | ❌ | ❌ | ❌ | ❌ |
| OpenRustyBlocks | ✅ | ✅ | ❌ | ❌ | ❌ |

### Planned for Later

- **Equivalent Rust 3** — Move EMC into a shared dynamic ProjectE-style recipe-graph engine in `crates/rekkit_core` (shared with Equivalent Rust 2) rather than hardcoded per-item tables.
<!-- MOD-PROGRESS:END -->

## Architecture: Horizon Dual-Artifact Mod System

Horizon has removed its legacy WebAssembly runtime (`docs/no-wasm-docs`) and splits mods into two artifacts:
1. **Content Mod (`.hmod`, API `0.2`, `capabilities = ["registries"]`)**: Pure data and assets (`content/horizon-mod.toml`, `content/data/`, `content/assets/`) declaring blocks (with optional item `components`), items (with optional `crafting_remainder`), custom `mob_effect` types, recipes (including custom machine recipe types), loot tables, tags, models, and textures.
2. **Native Mod (`.hnmod`, `NATIVE_HOOKS_API = 40`)**: Source-level [horizon-mixins](https://github.com/horizon-rust/horizon-mixins) bundle (`native/horizon-native.json` + `native/mixins/<id>/`) hooking into `crates/horizon-client/src/game/native_hooks.rs` (block entities, containers, server ticks, custom machine recipes, redstone signals, neighbor shape updates, player/inventory ticks, custom `horizon:mod_net` packets, custom screens).
3. **Pure Rust Domain Crate (`mods/<id>/Cargo.toml` + `src/lib.rs`)**: Standalone, 100% unit-testable Rust crate containing machine state machines, energy/EMC math, and `HorizonNativeMod` trait implementations.

See [`planning/workflow.md`](file:///Users/jonathanstoff/Desktop/scripts/rekkit/planning/workflow.md) and the reference template in [`mods/example_mod/`](file:///Users/jonathanstoff/Desktop/scripts/rekkit/mods/example_mod) for full details.

## Testing & Packaging Mods

```sh
# Run unit & native hook lifecycle tests across all mods in ./mods/
make test-mods

# Validate content (.hmod) and native (.hnmod) manifests and schemas
make check-mods

# Package deterministic .hmod and .hnmod release archives into target/horizon-mod/
make pack-mods

# Run Phase 1 (isolated per-mod) + Phase 2 (all-mods compatibility) E2E harness
make integration-test DRY_RUN=1
make integration-test
```

---

## Legacy Minecraft Modpack Asset Collector

Downloads the mod JARs for three pinned legacy packs and extracts `assets/` and legacy sprites/audio/scripts embedded in each mod JAR/ZIP.

### Packs

- Tekkit Classic 1.2.5 — Technic 3.1.2: the server package (`assets/tekkit/mods/`) and the client build from Technic's Solder API, with the textures and sounds (`assets/tekkit/client/`)
- Direwolf20 1.4.7 — FTB pack 5.3.2 (pack ID 70, version ID 185)
- Agrarian Skies 2 1.7.10 — CurseForge 2.0.6a (project ID 225550, file ID 3045516)

### Run

Python 3.11+ and `make` are required. No third-party Python packages are required.

```sh
make list
make tekkit
make direwolf20
CURSEFORGE_API_KEY=YOUR_KEY make agrarian
# Or all three:
CURSEFORGE_API_KEY=YOUR_KEY make all
```

With a working CurseForge API key, `make agrarian` fetches the pinned 2.0.6a pack through the official API. Create a key at <https://forms.monday.com/forms/dce5ccb7afda9a1c21dab1a1aa1d84eb?r=use1> and pass it as an environment variable. Do not put the key in this repository or commit it.

If the key is missing or rejected, the script falls back to the public download of Agrarian Skies 2 **2.0.6** (<https://www.curseforge.com/minecraft/modpacks/agrarian-skies-2/download/3016703>) and fetches each mod through CurseForge's keyless website endpoint. `pack-info.json` records which pack version was actually fetched.

### Output

```text
assets/
  tekkit/
    mods/
    coremods/
    mod-assets/<jar-name>/assets/<namespace>/...
    pack-assets/assets/...
    pack-info.json
  direwolf20/
    mods/
    coremods/
    mod-assets/...
    pack-info.json
  agrarian/
    mods/
    mod-assets/...
    pack-assets/assets/...
    pack-info.json
```

The `mod-assets` layout intentionally keeps each JAR's assets separate so two mods shipping the same resource path cannot overwrite one another. `pack-assets` contains loose `assets/` files supplied by the pack itself. Vanilla Minecraft assets are not downloaded. The source archives/API manifests are cached under `.cache/modpacks/`.

Use `make clean` to remove the output and cache. Use `make all FORCE=1` to redownload cached files.

### Notes

- Only JARs under `mods/` or `coremods/` are copied from ZIP-based packs. Configs, worlds, scripts, and launcher files are intentionally excluded.
- Direwolf20's FTB manifest is read from the FTB API and files tagged as mods are downloaded directly; SHA-1 values supplied by FTB are verified when present.
- Agrarian Skies 2's CurseForge manifest is used to download required mod files. Optional manifest entries are skipped.
