# Power Converters: outline of the original

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 1.3.4 (version string `1.2.5R1.3.4`) | Tekkit Classic | 1.2.5 (Forge/ModLoader, mcpc78) | not located by name | `assets/decompiled/PowerConverters-1.3.4-mcpc78-r1/` |

- Original name: Power Converters (`PowerConverters` config file, `mod_PowerConverters` entry class). Display name for the port: Power Converters (`power_converters`).
- Authors and licence: NOT STATED in the decompiled sources. Treat as All-Rights-Reserved: write strictly from gameplay behaviour and this outline.
- Dependencies (load order only): after BuildCraft Core, BuildCraft Energy and IC2. Several recipes and every converter need items from those mods (section 4).
- Config file: `config/PowerConverters.cfg` (section 6).
- Network: one channel `PowConv`, used only to push a converter's stored liquid amount to clients when its active state flips (section 5.5).
- Clean-room note: the decompiled code uses obfuscated method names for several vanilla hooks. This outline names the behaviour only.

## 2. Systems

### 2.1 Three energy networks

- BuildCraft MJ (BC): the mod receives and sends BuildCraft power through the power receptor interface (engine generator, energy link, and the receptor check on neighbours).
- IC2 EU: the mod sends and receives EU through the IC2 energy net (source, sink and tile interfaces).
- BuildCraft liquids: the liquid generators and fabricators accept or push liquid through the BuildCraft container interface.

### 2.2 Conversion ratio (default)

- MJ to EU: 1 MJ = 2.5 EU. Config numerator/denominator pair `Scale.BCtoIC` (5 over 2).
- EU to MJ: 1 EU = 0.4 MJ. Config pair `Scale.ICtoBC` (2 over 5).
- Lava unit (BC liquid, 20 MJ worth per unit) = 50 EU. Key `Scale.LavaCostInEU` = 50, `Scale.EUGeneratedPerLavaUnit` = 50.
- Oil unit = 50 EU. Key `Scale.OilCostInEU` = 50.
- Water: 2 water units = 1 EU (key `Scale.WaterConsumedPerTick` = 2 is the water per conversion, `Scale.EUGeneratedPerWaterOutput` = 1 is EU per conversion).
- BC fuel to jetpack fuel: 1 BC fuel unit = 468 jetpack fuel units (key `Scale.JetpackFuelFilledPerFuelUnit` = 468).
- Crafted fuel can damage value: 16000 (key `Scale.CraftedFuelCanValue`).

### 2.3 Redstone rule shared by the fabricators and the energy link

The helper `isRedstonePowered` is true when the block is indirectly powered by redstone, or when any of its six neighbours is a redstone wire that reports power toward this block. When it is true:
- Oil fabricator, lava fabricator: no liquid is made. EU is still accepted up to the buffer cap.
- Energy link: no MJ is sent to neighbours. EU is still accepted up to the buffer cap.
- Water strainer: accepts water without any cap (quirk, section 7).
- Engine generator and geothermal Mk. 2: redstone is ignored.

### 2.4 Block updates

- Only the engine generator reacts to a neighbour change: it leaves and rejoins the EU net, so its source links are re-scanned. Other converters do not react.

### 2.5 Client sync

- Liquid generators (geothermal Mk. 2 and water strainer) send one packet `PowConv` (x, y, z, stored liquid amount) to all players when their active state flips (stored liquid > 0 becomes true or false). Their texture and particle use this state. No other packet exists.

## 3. Blocks

Block id: 190 (key `ID.PowerConverter`). One block with eight metadata values; every metadata uses the same block class. Material: clay. Hardness 1.0 (set in the constructor). Resistance, harvest tool, light, and opacity are not set in the constructor, so they keep the base-block defaults (unverified, section 8). Metadata is kept on drop and on placement (the item's placed metadata equals its damage).

Facing: none. The block has no facing and cannot be rotated. Each face has a fixed sprite from its side index, so the same meta looks identical from every direction apart from the connected and active states below.

Side index used in the tables: 0 bottom (-Y), 1 top (+Y), 2 north (-Z), 3 south (+Z), 4 west (-X), 5 east (+X). Sprites are on the terrain sheet `terrain_0.png`. "Sprite" = base index + side index unless stated.

| Meta | English name (derived from the lang keys) | Tile entity | Sprite base (active / idle) | Connected sprite base | Side differs by state? | Light | Notes |
|---|---|---|---|---|---|---|---|
| 0 | Engine Generator LV | TileEntityEngineGenerator(30, 100) | 6 (no change) | none | no | 0 | BC MJ to EU |
| 1 | Engine Generator MV | TileEntityEngineGenerator(120, 1000) | 12 (no change) | none | no | 0 | BC MJ to EU |
| 2 | Engine Generator HV | TileEntityEngineGenerator(510, 10000) | 18 (no change) | none | no | 0 | BC MJ to EU |
| 3 | Oil Fabricator | TileEntityOilFabricator | 24 (no change) | none | no | 0 | EU to BC oil |
| 4 | Energy Link | TileEntityEnergyLink | disconnected 30; connected 36 | 36 | yes, per face | 0 | EU to BC MJ |
| 5 | Lava Fabricator | TileEntityLavaFabricator | 42 (no change) | none | no | 0 | EU to lava |
| 6 | Geothermal Mk. 2 (GeoMk2) | TileEntityGeoMk2 | off+disc 48; off+conn 54; on+disc 60; on+conn 66 | 54 / 66 | yes, per face | 0 | lava to EU; config `Enable.GeothermalMk2` default false |
| 7 | Water Strainer | TileEntityWaterStrainer | off+disc 72; off+conn 78; on+disc 84; on+conn 90 | 78 / 90 | yes, per face | 0 | water to EU |
| 8 to 15 | none (no item name, falls back to Water Strainer name) | none (null) | 0 (the block's own texture index) | none | no | 0 | unused metas: no tile entity, no particles |

Sprite rule for the connected/active states (meta 4, 6, 7): the face on side s uses the connected sprite when the neighbour across side s is "connected" (table 3.1); the active state comes from stored liquid (6, 7) and is per tile, so all six faces switch together. Sprite = base + s.

Per-side sprite table (base + side index) for the non-state variants:

| Meta | side 0 | side 1 | side 2 | side 3 | side 4 | side 5 |
|---|---|---|---|---|---|---|
| 0 | 6 | 7 | 8 | 9 | 10 | 11 |
| 1 | 12 | 13 | 14 | 15 | 16 | 17 |
| 2 | 18 | 19 | 20 | 21 | 22 | 23 |
| 3 | 24 | 25 | 26 | 27 | 28 | 29 |
| 5 | 42 | 43 | 44 | 45 | 46 | 47 |
| 4 disconnected | 30 | 31 | 32 | 33 | 34 | 35 |
| 4 connected | 36 | 37 | 38 | 39 | 40 | 41 |
| 6 off, disconnected | 48 | 49 | 50 | 51 | 52 | 53 |
| 6 off, connected | 54 | 55 | 56 | 57 | 58 | 59 |
| 6 on, disconnected | 60 | 61 | 62 | 63 | 64 | 65 |
| 6 on, connected | 66 | 67 | 68 | 69 | 70 | 71 |
| 7 off, disconnected | 72 | 73 | 74 | 75 | 76 | 77 |
| 7 off, connected | 78 | 79 | 80 | 81 | 82 | 83 |
| 7 on, disconnected | 84 | 85 | 86 | 87 | 88 | 89 |
| 7 on, connected | 90 | 91 | 92 | 93 | 94 | 95 |

Connected test (table 3.1): the neighbour across side s is connected when it is a power receptor with a power provider, or an IC2 energy tile (energy link); for the geothermal and strainer it is a liquid container or an IC2 energy tile. Connected is a visual flag only; it does not gate energy flow.

Active state (meta 6 and 7): stored liquid > 0.

Hit box and shape: a full cube (the block class does not override bounds). Not certain whether the port should use a full cube or the tile-entity shape; outline is a full cube in the original.

Particles (client only, random display tick, 1 per call):
- Meta 6 active: smoke at (x + r1, y + 1.1, z + r2) and flame at (x + r1, y + 1, z + r2), r1 and r2 random in [0.1875, 0.8125).
- Meta 7 active: splash at (x + r1, y + 1.1, z + r2), same random range.

Right-click: no GUI and no chat message. The block does not override the activate handler, so right-click does nothing.

Drops: the block drops itself with its metadata (no tile entity data is dropped).

## 4. Items

| Item | Id | Max stack | Durability | Sprite | Name key | Notes |
|---|---|---|---|---|---|---|
| Block item (all 8 metas) | 190 (block id, item form) | 64 (default, not set) | none (max durability 0) | inventory icon always terrain sprite 0 (quirk, section 7) | by meta: 0 engineGeneratorLV, 1 engineGeneratorMV, 2 engineGeneratorHV, 3 oilFabricator, 4 energyLink, 5 lavaFabricator, 6 geoMk2, 7 waterStrainer; 8+ waterStrainer | has subtypes |
| Jetpack Fueller | 17900 (key `ID.JetpackFueller`) | 1 | none (not set) | items sheet `items_0.png`, index not set in code (unverified) | jetpackFueller | item-on-tank use (section 5.6) |

## 5. Recipes

All recipes use shaped or shapeless forms in the core. Output count is 1 unless noted. "BC" = BuildCraft, "IC2" = IC2 (item keys in the Java; the port needs equivalent items from the dependency mods).

Engine generators (key `Enable.EngineGenerator`, default true). Shape (same for all three): row1 `GEG`, row2 `RSR`, row3 `GDG`.
| Output | G | E | S | R | D |
|---|---|---|---|---|---|
| Engine Generator LV (meta 0) | gold ingot | BC engine block meta 0 | IC2 LV transformer | redstone | BC iron gear |
| Engine Generator MV (meta 1) | gold ingot | BC engine block meta 1 | IC2 MV transformer | redstone | BC gold gear |
| Engine Generator HV (meta 2) | gold ingot | BC engine block meta 2 | IC2 HV transformer | redstone | BC diamond gear |

Oil Fabricator (key `Enable.OilFabricator`, default true). Shape `LDL` / `ATA` / `LML`:
- L = IC2 advanced alloy; D = BC diamond gear; T = TNT; A = BC tank block; M = IC2 mass fabricator.

Energy Link (key `Enable.EnergyLink`, default true). Shape `ARA` / `CRP` / `GRG`:
- A = IC2 advanced alloy; R = redstone; G = BC gold gear; C = IC2 insulated copper cable; P = BC wooden power pipe.

Lava Fabricator (key `Enable.LavaFabricator`, default true). Shape `LDL` / `ATA` / `LML`:
- L = IC2 advanced alloy; D = BC gold gear; T = furnace; A = BC tank block; M = IC2 mass fabricator.
- Note: the lava fabricator's gear is gold (D), the oil fabricator's is diamond.

Water Strainer (key `Enable.WaterStrainer`, default true). Shape row `TWP` (one row, three columns):
- T = BC tank block; W = IC2 water mill; P = BC iron liquid pipe. Output meta 7.

Geothermal Mk. 2 (key `Enable.GeothermalMk2`, default FALSE). Shapeless: IC2 geothermal generator + BC tank block, output meta 6.

Jetpack Fueller (key `Enable.JetpackFueller`, default true). Shape row `WRS`... (rows as written: `WRS`, one row):
- W = BC wooden liquid pipe; R = IC2 rubber; S = stick. Output: 1 Jetpack Fueller.

Fuel conversion (key `Enable.FuelConversionCrafting`, default true). Shapeless: IC2 empty fuel can + BC fuel bucket, output IC2 filled fuel can with damage value 16000 (key `Scale.CraftedFuelCanValue`). No reverse recipe is provided (the original comment says a reverse would be a large energy gain).

Upgrade and downgrade recipes between tiers: none. Each engine tier has its own recipe with a different BC engine and IC2 transformer; there is no tier-to-tier upgrade.

## 6. Tile entities

Common: every converter uses the same base class (TileEntityPowerConverter) with a per-tick server-side update (client never runs it). EU net join: the first server tick after the tile loads, the tile is added to the EU net and flagged. Leaving the world removes it from the net. The engine generator reset on neighbour change removes and re-adds it.

### 6.1 Engine Generator (metas 0, 1, 2)

| Meta | Pulse (EU per tick, `pulseSize`) | Buffer (MJ, `maxStoredPower`) | MJ spent per pulse | Max EU out per tick | Max MJ in |
|---|---|---|---|---|---|
| 0 LV | 30 | 100 | 12 | 30 | per tick from BC power provider |
| 1 MV | 120 | 1000 | 48 | 120 | same |
| 2 HV | 510 | 10000 | 204 | 510 | same |

Formula: MJ per pulse = pulse * 2 / 5 (integer division). At default config all three are exact.

- Each server tick: if buffer >= MJ per pulse, subtract that MJ, then offer `pulse` EU to the EU net. The EU not accepted (returned by the net) is turned back into MJ at pulse-rejected * 2 / 5 (integer division) and added to the buffer, capped at max.
- Packet size: one pulse per tick, sized by the tier (30, 120, 510 EU). No tier limit or over-voltage check in the code: the net decides acceptance. Rejected energy is refunded, not destroyed.
- Input: BC power provider; each tick it takes up to (max - stored) from the provider, at least 1 (provider call with min 1). Accepts from any side.
- Output side: any side (emits to every side).
- Redstone: ignored.
- Right click: nothing.
- NBT saved: `storedPower`, `maxStoredPower`, `pulseSize`, plus the BC power provider data. Read back on load.
- Neighbour scan: none by the tile itself; the EU net scans neighbours on its own. Re-scanned on any neighbour change (block update).

### 6.2 Energy Link (meta 4)

- Buffer: 2500 EU (not configurable; tile default). Starts at 0.
- Input: EU from any side (any IC2 source); accepts up to the free space, returns the rest (not destroyed). No packet size and no tier limit; overvoltage is only the rejected remainder.
- Output: MJ to neighbours that are BC power receptors. Each tick, if not redstone-powered, MJ offered = stored * 2 / 5 (integer). For each of the six neighbours in order: if the receptor's provider exists, its pre-condition holds, and its minimum intake <= offered, send k = min(receptor max intake, offered, receptor free space). Then the buffer drops by k * 5 / 2 (integer).
- No cap on how many neighbours take power in one tick: `offered` is not reduced after each send (see section 7).
- Redstone: stops MJ output, EU input continues.
- Right click: nothing.
- NBT saved: `storedEnergy` only.
- Neighbour scan: six neighbours, every tick, when not redstone-powered. Also the texture scan (connected test) on each render.

### 6.3 Oil Fabricator (meta 3) and Lava Fabricator (meta 5)

Shared base (liquid fabricator). Buffer 250 EU (5 units x 50). Cost 50 EU per liquid unit.
- Input: EU from any side; accepts up to the free space, returns the rest. Buffer per fabricator: 250 EU.
- Output: each tick if not redstone-powered and buffer >= 50: for each of six neighbours in order, if the neighbour is a BC liquid container, offer j = buffer / 50 units (integer). It returns how many it accepted; the buffer drops by accepted * 50. Stop when all offered units are taken. Liquid id: oil still (oil fabricator) or stationary lava (lava fabricator).
- The fabricator itself holds no liquid: its fill, empty, quantity and capacity all return 0.
- Redstone: stops output, EU input continues.
- Right click: nothing.
- NBT saved: `storedEnergy` only (buffer cap is set by the constructor).
- Neighbour scan: six neighbours, every tick, when buffer >= 50 and not redstone-powered.

### 6.4 Geothermal Mk. 2 (meta 6)

Liquid generator base with: liquid = stationary lava; liquid buffer 5000 mB units (`liquidStoredMax`); per action: 1 lava unit consumed for 50 EU (key `Scale.EUGeneratedPerLavaUnit`); EU pulse 20 per tick (key `Rate.GeoMk2EUPerTick`); EU buffer cap 40 (2 x pulse).
- Each server tick: sync packet if active flipped; then while lava >= 1 and EU buffer < 20: lava -= 1, EU buffer += 50. Then if EU buffer >= 20: offer 20 EU; buffer -= (20 - accepted). Cap EU buffer to 40.
- Full-output rate: 20 EU per tick, 0.4 lava units per tick (8 lava units per second at 20 TPS).
- Accepts lava: only the stationary lava id; up to free space (5000 cap); accepts from any side.
- Output side: any side.
- Redstone: ignored.
- Right click: nothing.
- NBT saved: `liquidStored` only; the EU buffer is read on load but never written (section 7).
- Neighbour scan: the texture connected test only (per face, on render). No per-tick neighbour scan.
- Config key `Rate.GeoMk2EUPerTick` (default 20) is the EU pulse per tick, not EU per second as its key suggests.

### 6.5 Water Strainer (meta 7)

Liquid generator base with: liquid = stationary water; liquid buffer 5000; per action: 2 water consumed (key `Scale.WaterConsumedPerTick`) for 1 EU (key `Scale.EUGeneratedPerWaterOutput`); EU pulse 2 per tick (key `Rate.WaterStrainerEUPerTick`); EU buffer cap 4.
- Each server tick: sync packet if active flipped; while water >= 2 and EU buffer < 2: water -= 2, EU buffer += 1. Then if EU buffer >= 2 offer 2 EU; buffer -= (2 - accepted); cap at 4.
- Full output: 2 EU per tick, 4 water per tick (2 conversions per pulse). 2 water = 1 EU.
- Accepts water: stationary water id, up to free space (5000), or without cap when redstone-powered (quirk). Accepts from any side.
- Other liquids (any id other than stationary water): passed to the BC container on the side opposite the incoming face, if one exists; otherwise 0 (not accepted here). Not certain of the exact direction semantics (section 8).
- Right click: nothing.
- NBT saved: `liquidStored` only (same EU-buffer issue as 6.4).
- Liquid id reported to other mods: 0 (quirk).

### 6.6 Jetpack Fueller (item, not a tile)

- Use on a BuildCraft tank (tile of the BC factory tank class) whose liquid is BC fuel: the first inventory stack that is an IC2 jetpack is refilled. Fuel taken from the tank: k = min(damage / 468, tank's available), tank drains k units; jetpack damage becomes damage - k * 468. The jetpack stack is replaced by a fresh jetpack item at that damage (any extra stack data is not copied).
- Returns false from the use handler: the fueller is not consumed (no durability).
- Only the first jetpack found is refilled. Nothing happens if the tank does not hold BC fuel.
- Right click on any other block: nothing.

## 7. Quirks (original, kept on purpose unless noted)

1. Engine generator refund rounding: refused EU turns back into MJ with integer division (k * 2 / 5), losing up to 1 MJ per tick of fraction.
2. Energy link: the EU drain is k * 5 / 2 with integer division, so an odd k is charged a little under 2.5 EU per MJ. The offered amount is stored * 2 / 5 (floor), so the buffer can hold EU that is never offered. The config comment about "~10% loss" was not confirmed by the code path (section 8).
3. Energy link overdraw: `offered` is not reduced after each neighbour takes power. Two or more receptors can each take up to `offered`, so the EU buffer can go negative (a debt that blocks output until it is paid back). MJ delivered is still bounded by the same ratio.
4. Liquid generators (6.4, 6.5) never write the EU buffer to NBT: after a reload the EU buffer is 0 (up to 40 EU at Mk. 2, up to 4 EU at strainer). Liquid stored is saved.
5. Water strainer, redstone-powered: fills without any cap, so the 5000 buffer can be overfilled.
6. Water strainer reports liquid id 0 from its liquid-id method, unlike its own fill check (stationary water).
7. Config comment for `Scale.EUGeneratedPerWaterOutput` says 1 EU per water unit; the code uses 1 EU per 2 water units (key `Scale.WaterConsumedPerTick` = 2 per conversion). The default is the code's behaviour.
8. Inventory icon for all block metas uses sprite 0 (the block item icon function returns 0 for every damage value). Placed blocks show the right sprites; the item icon does not.
9. Name key fallback: metas 8 to 15 show the Water Strainer name and the terrain sprite 0; no tile entity.
10. Crafted fuel can: the config comment says damage above 16000 breaks in IC2. Default 16000 is kept.
11. Jetpack fueller: replacing the jetpack by a fresh stack drops any extra stack data (enchantments, custom names).
12. Engine generator and fabricators join the EU net only on the first server tick, so a brand-new chunk load keeps a one-tick gap.
13. Redstone check: the wire test asks the wire block for power on a fixed direction value; the code does not use the result for side selection (section 8).
14. Geothermal Mk. 2 EU buffer cap (40) is applied after the pulse. When the buffer is 19 or less at the start of a tick, a lava conversion can push it above 40 and the excess is lost (rare at defaults, since buffer steps are multiples of 10).

## 8. Not certain

- Block resistance, blast, opacity, harvest tool, and whether the block should render as a full cube: not set in the constructor, so base-block defaults apply. Exact default values unverified.
- English names: derived from the lang keys (Engine Generator LV, Energy Link, and so on); the original display strings are in the resource files, not in the decompiled Java. Use the keys as the source of truth.
- Item sprite index of the Jetpack Fueller: not set in code.
- BuildCraft power provider `configure` arguments (min intake, max intake, buffer, activation) and `useEnergy(1, room, true)` semantics: the code passes 0, pulse, pulse*5, 25 and the buffer size; which argument is which is not certain. Affects the MJ intake and the receptor's request value.
- Redstone wire test: the second argument (1) of the wire block's power check is not identified (side index or ignore flag). Treated as "any wire powering this block".
- Water strainer, other liquids: direction of the pass-through (the reverse orientation) is taken literally; not verified in game.
- Energy link `offered` floor and the claimed ~10% loss: the code path shows floor rounding but not the 10% figure; left as the code behaves.
- Energy link negative buffer: derived from the code (no clamp after the subtraction). Not seen in game.
- Crafted fuel can: the config comment gives 5 EU per damage unit, but IC2's fuel can damage meaning is not in this mod's code. Unverified.
- Shape of the jetpack fueller recipe row: the code has one row `WRS` (three columns). Read as written.
- Whether the decompiled file set is complete: the decompiled folder was read only for the 14 classes named in the task; other classes (if any) were not checked.

## 9. Port design and decisions (binding for every worker)

Decisions: only the Tekkit 1.3.4 feature set (EU, MJ, liquids); no RF block, no version in our packs has one. Conversion tax 5% on every conversion (`tax_percent`), so no loop gives free energy. EU packets of any size are taken up to the free space and the rest is handed back: nothing explodes, nothing is lost. The energy link shares what it offers between its receivers (no debt). The strainer never takes more than its 5000 mB. EU buffers of the geothermal and strainer are saved. The jetpack fueller keeps the jetpack's other data. Item icons are the block's own model. Geothermal Mk. 2 ships without a recipe (off by default in the original); it is in the creative tab. Metas 8-15 are not ported. All liquid units are mB.

Ids (`power_converters:`): engine_generator_lv, engine_generator_mv, engine_generator_hv, oil_fabricator, energy_link, lava_fabricator, geothermal_mk2, water_strainer; item jetpack_fueller. English names: LV/MV/HV Engine Generator, Oil Fabricator, Energy Link, Lava Fabricator, Geothermal Generator Mk. 2, Water Strainer, Jetpack Fueller.
Block properties: energy_link, geothermal_mk2, water_strainer have north, south, east, west, up, down (`true`/`false`, connected face); the last two also `active`. The others have none.
Textures (`textures/block/`): `<id>_bottom|_top|_side` for the engines and fabricators; `energy_link`, `energy_link_connected`; for geothermal_mk2 and water_strainer `<id>_<bottom|top|side>` plus suffix `` / `_connected` / `_active` / `_connected_active`. `textures/item/jetpack_fueller`.

Rules crate `mods/power_converters/src` (no engine types, edition 2021):
- `kind.rs`: `pub enum Kind { EngineLv, EngineMv, EngineHv, OilFabricator, EnergyLink, LavaFabricator, GeothermalMk2, WaterStrainer }` (Copy, Eq, Debug) with `ALL: [Kind; 8]`, `ENGINES: [Kind; 3]`, `name(self) -> &'static str`, `from_name(&str) -> Option<Kind>`; `pulse_eu(self) -> i32` (30/120/510, 0 otherwise), `capacity_mj(self) -> f64` (100/1000/10000, 0 otherwise).
- `settings.rs`: `pub struct Settings { tax_percent: f64, eu_per_mj: f64, eu_per_oil: i32, eu_per_lava: i32, lava_yield_eu: i32, geothermal_eu_per_tick: i32, water_per_step: u32, water_yield_eu: i32, strainer_eu_per_tick: i32, jetpack_fuel_per_mb: i32 }` (all pub, Copy, Default = 5, 2.5, 50, 50, 50, 20, 2, 1, 2, 468), `sane(self) -> Self` (tax in 0..=50, the rest at least 1 or their default when not finite), `kept(&self) -> f64` = 1 - tax/100.
- `convert.rs`: `mj_for(eu: i32, &Settings) -> f64` = eu / eu_per_mj / kept; `offered_mj(eu: i32, &Settings) -> f64` = eu * kept / eu_per_mj; `eu_for(mj: f64, &Settings) -> i32` = ceil(mj * eu_per_mj / kept - 1e-6); `cost_eu(Kind, &Settings) -> i32` = ceil(eu_per_oil or eu_per_lava / kept), 0 for other kinds; `FABRICATOR_UNITS: i32 = 5`; `LINK_EU: i32 = 2500`; `TANK_MB: u32 = 5000`; `pub struct Burner { per_step: u32, gain: i64, pulse_eu: i32 }` with `Burner::of(Kind, &Settings) -> Option<Burner>` (geothermal: 1 mB, lava_yield_eu; strainer: water_per_step, water_yield_eu; gain in hundredths of an EU after the tax) and `burn(&self, liquid: u32, energy: i64) -> (u32, i64)` (energy in hundredths; burns steps while energy < pulse and liquid lasts) and `ready(&self, energy: i64) -> i32` (pulse_eu when energy >= pulse*100, else 0).

Hooks crate `mods/power_converters/hooks/src` (package `rekkit-power_converters-hooks`, lib `power_converters_hooks`, as `mods/compact_solrust/hooks`):
- `lib.rs`: the `Hooks` impl (register, configs, server tick/stop logging as compact_solrust); `mod engine; mod link; mod fabricator; mod burner; mod look; mod fueller; mod options;` each with `pub fn register(r: &mut dyn Registrar)` except look and options.
- `options.rs`: config file + `pub fn get() -> Settings`.
- `look.rs`: `pub fn send(game: &mut Game, pos: [i32; 3], packet: i32) -> i32` (offers a packet to the six sides through `rekkit_hooks::eu::give`, returns what was accepted); `pub fn connect(game: &mut Game, pos: [i32; 3], joined: impl Fn(&mut Game, [i32; 3], Side) -> bool)` (sets the six face properties, writing only what changed); `pub fn active(game: &mut Game, pos: [i32; 3], on: bool)`. `Side` = `rekkit_core::side::Direction`. The face argument is the side of our block; the closure gets our pos and that side.
- `engine.rs`: MJ in (own `MjReceiver`, MJ kept in the block entity as a double `mj`), EU out. Each server tick: if mj >= mj_for(pulse), send(pulse), mj -= mj_for(accepted). Redstone ignored.
- `link.rs`: EU in through `rekkit_hooks::eu_machine::joins` with a `Buffer` (capacity 2500, max_in i32::MAX), MJ out to the six neighbours (`power::receiver`, and power pipes through `power::conduit`), stopped by redstone; faces connect to MJ receivers, power pipes and EU tiles; refresh the faces every 10 ticks and on neighbour change.
- `fabricator.rs`: EU in the same way (capacity FABRICATOR_UNITS * cost), pushes `buildrust:oil` / `minecraft:lava` into neighbours with `Game::fill_fluid`, stopped by redstone.
- `burner.rs`: tank of 5000 mB (lava or water only, in by every side, nothing out), energy as a long `energy_cents`, EU out; `active` = tank not empty; faces connect to fluid holders and EU tiles; the strainer hands any other liquid on to the block at the opposite side; client particles.
- `fueller.rs`: the jetpack fueller item.
Block entities that only give EU also call `eu_machine::joins(r, &entity, eu_machine::nowhere, |_, _| {})` so cables join them.

Later decisions: the engine generators ask for at least 1 MJ (the original's least intake, 30/120/510 MJ, left a generator dead beside most engines); the most is 5 pulses, as in the original. A fuel can crafted by hand holds 16000 as the IC2 port's can value (custom data `value`).
