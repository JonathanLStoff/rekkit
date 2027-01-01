# Mod Porting Priority (World-Start First)

Goal: finish every mod that affects **chunk/world generation, structures, and dungeon/village chest loot** first so a survival world can be generated and played immediately while mob-only and pure-crafting mods continue porting in the background.

## Tier 1 — World Generation, Biomes, Ores & Structures (Must Finish Before World Start)

| Priority | Mod | Why it matters |
|---|---|---|
| 1 | rustybiomes_xl | Overworld biomes, custom trees, and terrain generation |
| 2 | thaumrust_4 | Magical Forest/Eerie/Tainted biomes, 6 crystal shard ores, amber/cinnabar ores, Greatwood/Silverwood trees, aura nodes, obsidian totems, eldritch obelisks, dungeon loot (also required by 6 TC4 add-ons) |
| 3 | twilight_forust | Full dimension, biomes, structures, towers, and bosses |
| 3 | mystcraft | Age dimensions, villagers, library structures, and dungeon pages |
| 4 | tconstruct | Overworld/Nether/gravel ores, slime islands, village smelteries, oreberry bushes, dungeon loot |
| 5 | thermal_foundation | Core worldgen ores (copper, tin, silver, lead, nickel, platinum) and elemental mobs |
| 6 | factorization | Dark Iron ore, Silver ore, Colossus structures, and dungeon loot |
| 7 | minefactory_reloaded | Rubber trees, sewage/sludge/oil lakes, sacred rubber trees, village loot |
| 8 | extra_bees | Worldgen bee hives (Water, Rock, Nether, Marble) |
| 9 | magic_bees | Worldgen arcane bee hives across Overworld/Nether/End |
| 10 | thaumic_bees | Worldgen Thaumcraft-aligned bee hives |
| 11 | atomic_science | Uranium ore and radioactive worldgen |
| 12 | basic_components | Shared Universal Electricity Copper & Tin worldgen ores |
| 13 | electric_expansion | Silver/Lead/Copper UE ore generation |
| 14 | mrfs | Monazit / Forcicium ore generation |
| 15 | forbidden_magic | Nether shard worldgen and dungeon loot |
| 16 | thaumic_horizons | Worldgen pocket/eldritch structures and infused nodes/mobs |

## Tier 2 — Dungeon, Village & Stronghold Chest Loot (Finish Before Exploring Chunks)

| Priority | Mod | Why it matters |
|---|---|---|
| 17 | portal_gun | Dungeon & stronghold chest loot (Portal Gun, records, turret parts) |
| 18 | witching_gadgets | Village/dungeon chest loot and Thaumcraft curios |
| 19 | thaumic_tinkerer | Dungeon/stronghold loot and Bedrock Dimension endgame |
| 20 | automagy | Dungeon loot and Thaumcraft automation |
| 21 | travellers_gear | Village/dungeon wearable gear loot |

> **WORLD-START MILESTONE:** Once Tiers 1 and 2 are complete, generate and start playing the world — every tier below can be added safely to an existing save.

## Tier 3 — Natural Mob Spawns & AI Modifiers

| Priority | Mod | Why it matters |
|---|---|---|
| 22 | special_ai | Modifies natural wild mob AI and elite behaviors (no terrain changes) |

## Tier 4 — Pure Crafting, Machines, Storage & Add-ons (Vanilla / Existing-Mod Recipes Only)

| Priority | Mod | Why it matters |
|---|---|---|
| 23 | oxidized_chests | Pure crafting upgraded chests (GPL-3.0) |
| 24 | jabba | Pure crafting barrels and dollies |
| 25 | refined_relocation | Pure crafting sorting storage & filters |
| 26 | compact_storage | Pure crafting modular chests and backpacks |
| 27 | bagginses | Pure crafting color-coded bags |
| 28 | thermal_dynamics | Pure crafting item/fluid/flux ducts |
| 29 | redstone_arsenal | Pure crafting flux-infused tools & armor |
| 30 | endertech | Pure crafting RF tanks and exchangers |
| 31 | chickenchunks | Pure crafting chunk loaders |
| 32 | dimensional_anchors | Pure crafting chunk loaders |
| 33 | wireless_redstone_cbe | Pure crafting wireless redstone transmitters/receivers |
| 34 | power_converters | Pure crafting EU/MJ/RF power bridges |
| 35 | solar_flux | Pure crafting tiered RF solar panels |
| 36 | rf_windmill | Pure crafting RF windmills |
| 37 | simply_jetpacks | Pure crafting RF jetpacks |
| 38 | modular_powersuits | Pure crafting modular armor & tinker table |
| 39 | gravitation_suite | Pure crafting IC2 endgame jetpacks/armor |
| 40 | charge_pads | Pure crafting IC2 charging pressure pads |
| 41 | ic2_nuclear_control | Pure crafting reactor monitors and alarms |
| 42 | omnitools | Pure crafting universal wrenches and lexicons |
| 43 | recall_stones | Pure crafting warp/recall stones |
| 44 | carpenters_blocks | Pure crafting custom slopes and doors |
| 45 | tubestuff | Pure crafting buffers, automatic crafting tables, duplicators |
| 46 | autopackager | Pure crafting auto-compacting machines |
| 47 | ae2_stuff | Pure crafting AE2 crystal growth & wireless connectors |
| 48 | misc_peripherals | Pure crafting ComputerCraft peripherals |
| 49 | assembly_line | Pure crafting conveyor belts and robotic arms |
| 50 | fluid_mechanics | Pure crafting Voltz pipes and tanks |
| 51 | gendustry | Pure crafting Forestry bee/tree genetics machines |
| 52 | extra_tic | Pure crafting Tinkers' Construct material compat |
| 53 | iguana_tinker_tweaks | Tinkers' Construct tool leveling and progression tweaks |
| 54 | thermal_casting | Pure crafting Tinkers' + Thermal casting recipes |
| 55 | thaumic_energistics | Pure crafting Thaumcraft + AE2 essentia bridge |

## Tier 5 — Last (After Everything Else)

| Priority | Mod | Why it is last |
|---|---|---|
| 56 | steves_carts_2 | Modular automated minecarts, village & mineshaft chest loot. Horizon's `stevescarts` is an early alpha, so ours stays planned |
| 57 | botania | Mystical flowers, mana machines and dungeon loot. Horizon's `botania` has only the basic mana loop, so ours stays planned |
| 58 | flans_mod | All parts: guns, attachments and grenades; planes, vehicles and mechas; teams and game modes; paintjobs; Apocalypse; every content pack. The hardest mod on the list. Before starting, settle the licence: CC BY-NC-SA 3.0, and its README asks for jamioflan's permission |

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
| XyCraft | `xycraft_core`, `xycraft_world`, `xycraft_machines`, `xycraft_override` | Direwolf20, Combined | Put off: alpha on Horizon (26.4.1) |
| Xeno's Reliquary | `reliquary` (Reliquary Reincarnations) | Direwolf20, Agrarian, Combined | Put off: alpha on Horizon (26.4.1) |
| Storage Drawers | `storagedrawers` | Agrarian, Combined | Put off: only for 26.3 so far; the packs take it once Horizon lists a 26.4.1 build |

## Planned for Later

- **Equivalent Rust 3 (EE3):** Deferred out of the active progress table (Equivalent Rust 2 already covers classic alchemy). Before starting EE3, move EMC into a shared **dynamic ProjectE-style recipe-graph solver** in `crates/rekkit_core` (propagating EMC dynamically across recipes rather than hardcoded per-item tables) shared by both Equivalent Rust 2 and Equivalent Rust 3.
- **`horizon_ultimine` (Horizon Ultimine — Combined pack only):** Currently pinned to Horizon `26.3` (`v1.0.0`) on `playhorizon.dev/mods`. Pull into the **Combined (`rekkit`) `.hpack` only** once updated to `26.4.1+`.

*(Optional future pack addition to consider later: `ironjetpacks`.)*
