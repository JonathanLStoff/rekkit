# Thermal Rustpansion: how we build it (decisions)

Facts are in the other files here; this file says what our mod does with them. Layout, crates and generators as `mods/rustyrails`: `src` pure rules (no engine types), `hooks` glue on `crates/rekkit_hooks`, `content` written by `gen_*.py`. No legacy `native/mixins`.

## Scope

- The port is Thermal Rustpansion 4.1.5 with Thermal Foundation's materials, plus the energy and liquid conduits of the 1.4.7 version. One mod id for all: `thermal_rustpansion:`.
- Newer wins: Ice, Rock and Water Gen are the precipitator, extruder and accumulator; Auto Crafting is the assembler; the steam and magmatic engines are the dynamos; the old teleporters are the tesseract. None of the old ones is a second block.
- Variants stored as item or block meta become one id each: `furnace`, `pulverizer`, ...; `dynamo_steam`, ...; `cell_basic`, ...; `tank_basic`, ...; `rockwool_<colour>`.

## Materials

- Copper ingot, block, ore and nugget, iron and gold nuggets, and gold and iron gear inputs are Minecraft's own where 26.4.1 has them. Every other metal is ours, so the mod works alone, with `not_shared` in its contract where IC2 or RedPower has the same metal.
- The copper helmet, chestplate, leggings, boots, sword, shovel, pickaxe, axe and hoe are Minecraft's own too: 26.4.1 crafts them from the same copper ingots on the same grids, and its recipe wins. The original's own numbers for them (175 uses, armour 1/3/3/1, durability multiplier 6, enchantability 6) go with them. The copper shears, fishing rod, sickle and bow, which Minecraft does not have, are ours.
- Recipes ask for `c:` tags, never our own ingot id; every metal item joins its tags. Mithril has no ore generation, as in the original's JSON.

## Power

- RF only: `rekkit_core::energy::RfBuffer` and `rekkit_hooks::rf::RF`. No EU or MJ on any block. The old conduit's MJ numbers become RF through `rekkit_core::energy::convert_energy`.
- User decision (planning/classic-bug-policy.md): conduits and tesseracts lose nothing.

## Machines

- One rule engine in `src/machine.rs`: power (minPower, maxPower, ramp), process, tiers and augments, as `machines.md` gives them. Each machine is a row of data (base power, slots, side states) plus its own `can_start` and `finish`.
- Recipes are data: `src/recipes/<machine>.json`, read by the pure crate, so scenarios and screens use one source.
- Six side states per machine in its block entity; `hooks/src/glue/sides.rs` alone answers item, fluid and power capabilities from them and does the auto output.
- `hooks/src/glue/screens.rs` holds one table with a row per screen; tabs (redstone, sides, augments) are drawn once.
- Conduits use `rekkit_hooks::conduit` (`neighbor_mask`, `FluidConduit`); the grid is found with `rekkit_core::grid`.

## Build order (each step ends playable, with scenarios)

1. Materials, ores and generation, simple blocks (frames, glass, rockwool), crafting recipes.
2. Machine base with furnace, pulverizer, sawmill and smelter; cells.
3. Dynamos; conduits; tanks.
4. Fluids; crucible, transposer, precipitator, extruder, accumulator, charger, insolator, assembler.
5. Tools, satchels, florbs, diagrams, augments; tesseract.
