### Registrations in 2.3.2B1
`NetherOresCore#preInit`, `#load`, `#postInit`, `#loadComplete`, `Ores#load`. Registered against outlined:

| Kind | In the Java | In the outline |
|---|---|---|
| Blocks | 2 ore blocks of 16 ores, 1 hellfish block | 33 blocks |
| Overridden blocks | nether quartz ore, any in `Overrides` or sent by `registerOverrideOre` | `nether_quartz_override`, `override_ores` |
| Items | block items only | none of its own |
| Entities, renderers | 2, 2 | 2 entities |
| Generators | 1, placing ores and hellfish | `nether_ore_worldgen`, `hellfish_worldgen` |
| Recipes | 5 kinds, for each ore; no crafting | `ore_processing` |
| Settings | 29, 15 more per ore, the `Overrides` list | `config` |
| Creative tabs | 1 | `creative_tab` |
| Block entities, GUIs, packets, keys, commands, sounds, achievements | none | none |

Not ported: the update checker (`UpdateManager`), the alias names of `registerCustomItemStack`, retrogen (Q8), and the chunk populating events (`ServerProxy`), since world generation's writes fire no hook. `OreRegisterEvent` only adds recipes for materials registered late: load conditions do that.

### Settings in the port
Constants in `hooks/src/settings.rs`, no config file (Q8): explosion power 2.0, explosion chance 75 in 1000, piglin range 32, hellfish health 12.5, 9 hellfish veins of 12, y 1 to 126 for every vein (the original's MaxY 127 is exclusive). A switch that is on by default is simply what the code does; one that is off (Silk Touch anger, hellfish from ores, all dimensions, forced ores) is not written. Per-ore numbers stay in the table that uses them (`worldgen.rs`, `drops.rs`).

`settings::register(r, ctx)` also keeps the ids of the installed mods, from `RegistrationContext::mods()`, and `settings::installed(id)` answers from them.

### Hook wiring
`hooks/src/lib.rs` is written once, by the ticket `entities-armed-ore`; every other hook ticket comes after it and fills only its own module. Beside `register`, `lib.rs` hands these hooks on, each to a function of the same name and arguments, empty until its ticket:

| Hook | Module |
|---|---|
| `block_drops` | `drops` |
| `player_destroyed_block`, `block_changed`, `level_tick_post` (works its level's queue), `level_unload` (drops it), `server_tick` (clears the notes) | `hazards` |
| `entity_join_level`, `living_damage_post`, `entity_invulnerability_check` | `hellfish` |
| `register_entity_renderers` | `armed_ore`, then `hellfish` |

Block and entity part hooks (`exp_drop`, `on_destroyed_by_player`, `on_block_exploded`, `general_entity_tick`) and the feature types are attached in each module's own `register`, so they need nothing in `lib.rs`.

### Furnace recipe files
`Ores#registerSmelting`. Data only (Q2): `data/rusty_nether_ores/recipe/<ore>_from_smelting_<mod>.json`, `minecraft:smelting`, ingredient `rusty_nether_ores:nether_<ore>_ore`, result count 2, experience 1.0, cookingtime 200. No blasting recipe: the original has none.
- **Always** (8 files, no condition): coal, diamond, gold, iron, lapis, redstone, copper, emerald to `minecraft:<name>_ore`.
- **One mod** (condition `neoforge:mod_loaded` of the result's mod): lead, platinum, nickel, mithril to `thermal_rustpansion:<name>_ore`; uranium, iridium to `inrustrialcraft_2:<name>_ore`; nikolite, ruby, sapphire, tungsten to `rustpower_2:ore_<name>`; peridot to `rustpower_2:ore_green_sapphire`; steel to `railcraft:steel_ingot`.
- **First installed in this order**: tin: `thermal_rustpansion:tin_ore`, `inrustrialcraft_2:tin_ore`, `rustpower_2:ore_tin`; silver: `thermal_rustpansion:silver_ore`, `rustpower_2:ore_silver`; sulfur: `railcraft:sulfur_ore`, `thermal_rustpansion:sulfur_dust`; saltpeter: `railcraft:saltpeter_ore`, `thermal_rustpansion:niter_dust` (its `dustSaltpeter`). One file each; a later one also has `{"type": "neoforge:not", "value": {"type": "neoforge:mod_loaded", "modid": "<earlier>"}}` for every earlier mod, so exactly one loads. The two dusts are the original's fallback when no mod has the ore (`<prefix><Name>`).
- **No file**: osmium, titanium, adamantium, rutile, amber, tennantite, salt, magnesium.

29 files. Conditions: `horizon/docs/modding/src/how-to/items/conditional-data.md`.
