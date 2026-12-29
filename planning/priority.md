| Priority | Mod | Why it matters |
|---|---|---|
| 1 | RustPower 2 | Complex wiring, logic, microblocks, and automation |
| 2 | BuildRust | Pipes, quarries, engines, and automated resource extraction |
| 3 | InrustrialCraft 2 | Electrical power, industrial machines, and processing |
| 4 | Equivalent Rust 2 | Transmutation and resource conversion |
| 5 | RustyRails | Rail transport and industrial logistics |
| 6 | Thermal Expansion | Processing machines and energy systems |
| 7 | Forestry | Automated farming and production chains |
| 8 | RustBM (ICBM) & Voltz/Mekanism Companions | ICBM, Atomic Science, Assembly Line, Electric Expansion, Basic Components, Fluid Mechanics, MRFS (interop with `mekanism_horizon`) |
| 9 | Blood Rust (Blood Magic) & Agrarian Skies 2 Suite | Blood Magic, Tinkers' Construct (+ addons), MineFactory Reloaded, Thermal Foundation/Dynamics/Arsenal, Botania, Thaumcraft/AE2/Bees connectors, Storage Drawers/JABBA/Refined Relocation, and utility/decor mods |

## Provided by Horizon Registry (Do Not Port)

These mods are already ported on [playhorizon.dev/mods](https://playhorizon.dev/mods) for `26.4.1`, excluded from the Rekkit porting queue, and pulled directly into the `.hpack` modpacks:

| Rekkit Slot | Horizon Registry Replacement | Packs | Notes |
|---|---|---|---|
| EnderStorage | `enderstorage` | Tekkit, Direwolf20, Combined | Direct native Horizon port |
| ComputerCraft | `computercraft` (CC: Tweaked) | Tekkit, Direwolf20, Combined | Direct native Horizon port |
| Not Enough Items | `jei_horizon` | Tekkit, Direwolf20, Agrarian, Combined | Recipe & usage viewer + crafting fill |
| Applied Energistics | `ae2_horizon` | Direwolf20, Agrarian, Combined | ME networked storage & autocrafting |
| Mekanism | `mekanism_horizon`, `mekanismgenerators`, `mekanismtools` | Combined (Voltz/Mekanism) | Core Mekanism + Generators + Tools (26.4.1) |
| Big Reactors | `bigreactors` (Extreme Reactors) | Agrarian, Combined | Direct native Horizon port (26.4.1) |
| Chisel | `chisel` (Chisel Reborn) | Agrarian, Combined | Direct native Horizon port (26.4.1) |
| Minimap & Chunk Claiming | `chunkmap` (Chunk Map) | All 4 packs | Replaces Rei's/JourneyMap + adds FTB-style chunk claiming & force-loading (26.4.1) |
| BiblioCraft | `bibliocraft` (Bibliocraft Legacy) | Agrarian, Combined | Direct native Horizon port (26.4.1) |
| WAILA | `waila` (Waila) | Agrarian, Combined | Direct native Horizon port (26.4.1) |
| FastLeafDecay | `accelerateddecay` (Accelerated Decay) | Agrarian, Combined | Native Horizon fast leaf decay port (26.4.1) |

## Planned for Later

- **Equivalent Rust 3 (EE3):** Deferred out of the active progress table (Equivalent Rust 2 already covers classic alchemy). Before starting EE3, move EMC into a shared **dynamic ProjectE-style recipe-graph solver** in `crates/rekkit_core` (propagating EMC dynamically across recipes rather than hardcoded per-item tables) shared by both Equivalent Rust 2 and Equivalent Rust 3.
- **`horizon_ultimine` (Horizon Ultimine — Combined pack only):** Currently pinned to Horizon `26.3` (`v1.0.0`) on `playhorizon.dev/mods`. Pull into the **Combined (`rekkit`) `.hpack` only** once updated to `26.4.1+`.

*(Optional future pack addition to consider later: `ironjetpacks`.)*
