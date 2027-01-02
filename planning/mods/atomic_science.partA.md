# Atomic Science, part A: fission, uranium, radiation, materials

Source: `assets/decompiled/AtomicScience_v0.4.1.162a` (Minecraft 1.4.7, Forge, Universal Electricity, IC2 optional). Written in our own words from the decompiled behaviour. Values marked **unverified** were not confirmed in the code read for this slice. Obfuscated vanilla references are described by role only.

Scope: uranium ore and its generation, centrifuge, chemical extractor, nuclear boiler, thermometer (block and item), siren, control rod, fission reactor, radioactive block, radiation poison and potion, hazmat suit, fuel and cells, uranium and yellowcake items, fluids (uranium hexafluoride, steam), the funnel (steam conduit), the turbine and its electric output, their GUIs, recipes and config keys.
Out of scope (part B): fusion, particle accelerator, antimatter, quantum assembler, warheads, and the explosion class `BaoZha` (only referenced here for meltdown).

---

## 0. Global

- Mod id `AtomicScience`, name "Atomic Science", version 0.4.1. Assets live under `/atomicscience/` (`textures/blocks.png`, `textures/items.png`, `textures/hazmat.png`, `textures/gui/gui_base.png`, `textures/gui/gui_components.png`, language `yuyan/en_US.properties`).
- Creative tab: one shared tab `TabAS`. Its icon is the nuclear-boiler-adjacent block (synthesis block, part B). Every block and item below uses it unless stated.
- Config file: `UniversalElectricity/AtomicScience.cfg`. Block ids default to 3768 + n; item ids are read per item name (see section 13).
- Electric unit in code: Universal Electricity "watts" per tick scaled by 20 for display. Machines run at **120 V** unless noted. IC2 energy is bridged (IC2 sink/source interfaces on electric machines).
- Machines are `BlockMachine` subclasses; facing uses the 6-side wrench model. Wrench rotates the 4 horizontal facings (see per-block notes). Wrench breaking is disabled on electric tiles (`wrenchCanRemove` returns false, drop rate 0).

---

## 1. Uranium ore (`bHeOre`, "oreUranium")

- Block class: radioactive base (section 6), tile none.
- Config key: `BlockID1`, default 3768.
- Hardness 2.0. Resistance **unverified** (only hardness set). Harvest tool pickaxe, harvest level 2 (the ore-gen entry sets this; the block's own tool setting **unverified**).
- Light 0. Material: rock-like (**unverified** exact material, step sound **unverified**).
- Texture: one texture index on `blocks.png` used on all six faces (index 0, the block's base index).
- Creative tab: TabAS.
- Tooltip: none.
- Radiation settings: `canSpread` off, `canWalkPoison` off, radius 3.0 blocks, amplifier 0. Radiates through the base behaviour (section 6). Random ticks on (base class enables them).
- Drop: quantity 1 per drop (the quantity hook returns 1). The drop **item** is not overridden, so the block would drop itself (see Oddities O1).
- Ore dictionary: the ore is registered as `oreUranium` through the ore generator and the item uses ore key `dropUranium`/`oreUranium` checks in recipes (O2).

### Generation
- One replace-stone ore generator named "Uranium Ore", ore dictionary `oreUranium`, block = this ore (meta 0), Y range 0 to 25, vein size 9, count per chunk 3, harvest pickaxe level 2. Exact mapping of the four numbers to the generator's parameters **unverified** (the ore generator class is outside this slice), but the read order is min Y 0, max Y 25, cluster 9, tries 3.
- Config: enable key is written by the generator's `enable` call (key name **unverified**; default on).
- Auto-disable: config `general / Auto Disable Uranium If Exist`, default **false**. If another mod already registers `oreUranium` with more than one entry, this generator is skipped (log only). Default is to generate anyway.
- IC2 interaction (only when IC2 is loaded): config `general / Disable IC2 Uranium Generation`, default **true**. Forces IC2's own world-gen flag `enableWorldGenOreUranium` off through reflection. Failure is logged, not fatal.
- IC2 compressor: in post-init, config `general / Disable IC2 Uranium Compression (Recommended)`, default **true**. Removes every IC2 compressor recipe whose input is a dropUranium or oreUranium entry, so the centrifuge is the only route.

---

## 2. Radioactive block (`blockRadioactive`, "radioactive")

- Config key: `Radioactive Block` (general key name, default = the recommended id 3768; see O3 for collision).
- Created with the texture-string constructor: texture index 16 on `blocks.png`, material rock-like (**unverified**).
- Hardness 0.2, resistance 0.1. No tool requirement set (**unverified**: treated as pickaxe-or-any).
- Light 0. Tab TabAS. Registered with the game as block `blockRadioactive`.
- Ore dictionary `blockRadioactive`.
- Drop: quantity 0. Breaking it gives nothing.
- Random tick enabled. Radiates (section 6) with radius 5.0 and amplifier 2. Can spread into neighbour dirt-like and stone-like blocks (see section 6).
- Walking on it poisons living entities (`canWalkPoison` true), amplifier 2.
- Left-click: with 20% chance it runs the radiation pulse once.

---

## 3. Centrifuge (`bLiXiFenLi`, name "centrifuge", tile `TLiXiFenLi`)

- Config key `BlockID2`, default 3769. Recipe item name in config: block name "centrifuge".
- Block shape: machine block, opaque off (not a full opaque cube: `b()` and `c()` false, render id = the shared machine renderer). Model boxes **unverified** (model class outside slice).
- Facing: 4 horizontal facings. Placement by player yaw sets the facing to the side opposite the player (the code maps the yaw quarter to facings 2/3/4/5). Wrench cycles 2->5->3->4->2 (rotation order as in base code). Connector registered on the face opposite the facing.
- Right-click (server side) opens GUI `LI_XIN_GEN_LI` (section 3a).
- Power: 120 V. Request: 500 units per tick scaled, i.e. the display reads 500*20 W. Recipe-cycle energy: it accumulates received watts; when the accumulator reaches 500, one step of progress is counted.
- Input ports: accepts electricity from a cable/IC2 sink on any side (`acceptsEnergyFrom` true when no side list). Max safe input 2048.
- Gas input: fills the internal tank from any neighbouring tank container every 20 ticks (sides 0..5, excluding other centrifuge tiles). Only accepts uranium hexafluoride. Tank capacity 5000 mB. Fill from pipes is accepted only for UF6 (`fill` returns 0 for others). Drain is disabled (returns null).

### Process (per tick)
- Runs only if not disabled and the gas tank holds at least 200 mB UF6 and both output slots accept one more enriched item (the outputs are checked for space: slot 2 and slot 3 free or stackable with the item, max 64).
- Cycle length: 2400 ticks (2 minutes at 20 tps), but the counter only advances while accumulated watts >= 500 per cycle window; when it runs out it resets. A progress bar at 2400 ticks shows the state.
- Each finished cycle: drain 200 mB UF6, then roll:
  - 70% chance: add 1 "Enriched Uranium" (uranium item, meta 0) to output slot 2.
  - 30% chance: add 1 "Breeding Uranium" (uranium item, meta 1) to output slot 3.
- Electric item in slot 0 (any `ItemElectric`/IC2 electric item that can produce power) may be discharged to supply the machine: it gives 0.5% of its maximum joules per tick up to the request.
- Disabled (`isDisabled`): counter resets to 0.

### Sides and automation (ISidedInventory)
- Start inventory side 2 for every side, size 2 for every side: automation sees slots 2 and 3 only (outputs). Insert rules: none defined (**unverified** for automation insert; the container side only lets inputs in slot 0 and slot 1 by hand).

### 3a. Centrifuge GUI (`GLiXiFenZhan` on container `CLiXiFenLi`)
- Title "tile.centrifuge.name" at (60, 6).
- Slots (x, y):
  - 0: electric item input, (131, 26), accepts IC2 or universal electric items only; drawn with the power icon at (130, 25).
  - 1: plain slot, (25, 50), drawn with the gas icon at (24, 49). Shift-click target for uranium ore/drops (see O4: nothing consumes it).
  - 2: output, (81, 26), output-only (cannot insert by hand). Drawn at (80, 25).
  - 3: output, (101, 26), output-only. Drawn at (100, 25).
- Progress bar: (40, 26), 22x15, fill = progress / 2400.
- Gas meter: (8, 18), 14x49, colour tint (0.84, 0.90, 0.69), fill = UF6 amount / 5000. Hover tooltip shows the liquid item name and amount in dm3 (amount/1000).
- Status text at (70, 50): "Disabled!" when disabled, "Processing" while the cycle counter is >0, "Ready" when enough UF6 and electricity are present, else "Idle".
- Power text at (70, 60): 500*20 W in the unit display. Voltage text at (70, 70): 120 V.
- Player inventory: 3 rows of 9 starting at (8, 84) step 18; hotbar at (8, 142).
- Background texture: `gui/gui_base.png` (full GUI size from its sheet; **unverified** pixel size). Components sheet: see section 14.
- Synced: UF6 amount, progress counter, disabled ticks (packet every 10 ticks while a player has it open).

### Saved data
- NBT keys: progress counter (int, name "smeltingTicks"), Items list (slot + item), gas liquid under "gas".

---

## 4. Chemical extractor (`bDaoChouQi`, tile `TChouQi`, block class `BChouQi`)

- Config key `BlockID12`, default 3779. Block name **unverified** (block class not read; the registration key is the field name).
- Base class: the machine base (same as centrifuge), 4 horizontal facings, wrench rotation as in section 3, 120 V (**unverified** voltage; the tile's voltage method not read).
- Right-click: GUI `GChouQi` (section 4a) via a GUI type (**unverified** name in the GUI enum).
- Water tank: 5000 mB, accepts water only (see fill rules below).

### Process
- Consumes power: request 500 units per tick scaled (display 500*20 W).
- Runs when not disabled, water tank holds at least 1000 mB, and slot 3 holds either a uranium ore/drop or an empty cell.
  - If slot 3 holds uranium ore (or drop): output 3x yellowcake into slot 2 (requires slot 2 to accept), consumes 1 ore from slot 3.
  - If slot 3 holds an empty cell: output 1 deuterium cell into slot 2 (cell item `deuteriumCell`), consumes the empty cell.
- Cycle length: 280 ticks. Uses 1000 mB water per cycle. Accumulated watts must reach 250 per cycle window (half of 500), like the centrifuge.
- Water container in slot 1 (any filled water container): drained into the water tank (empty container goes back or is consumed). Stack handling: one container at a time.

### Sides
- Not read in this slice: side mapping for the extractor is **unverified**.

### 4a. Extractor GUI
- Title at (45, 6).
- Slots:
  - 0: electric input, (65, 49), electric items only (drawn power icon at (64, 48)).
  - 1: water container input, (25, 50), drawn with water icon at (24, 49).
  - 2: output, (118, 25), output-only (drawn at (117, 24)).
  - 3: input, (65, 25), uranium ore/drops or empty cells (drawn plain at (64, 24)).
- Progress bar (87, 24), 22x15, fill = progress / 280.
- Water meter (8, 18), 14x49, tint (0.16, 0.52, 0.99), fill = water / 5000.
- Power text (90, 48) 500*20 W, voltage text (90, 60).
- Shift-click routing: electric items to slot 0; water containers to slot 1; ore or empty cells to slot 3.
- Player inventory as section 3a.

---

## 5. Nuclear boiler (`bHeQi`, name "nuclearBoiler", tile `THeQi`, block class `BHeQi`)

- Config key `BlockID5`, default 3772.
- Machine block, 4 horizontal facings, wrench rotation as in section 3, 120 V.
- Right-click opens GUI `HE_QI` (section 5a).
- Tanks: water 5000 mB (accepts water only), UF6 5000 mB (accepts UF6 only; output tank, drainable from any side).
- Fluid access: `fill` routes water to the water tank and UF6 to the UF6 tank; drain takes from the UF6 tank only; `getTank` returns the matching tank per liquid type.

### Process
- Request 800 units per tick scaled (display 800*20 W).
- Runs when not disabled, water tank >= 1000 mB, UF6 tank not full, and slot 3 holds yellowcake (`itHuangSu`) or uranium ore/drop.
- Cycle length 300 ticks; needs accumulated watts >= 400 per cycle window.
- Each finished cycle: drain 1000 mB water, fill 400 mB UF6 into the UF6 tank, consume 1 item from slot 3.
- Water container in slot 1: drained into the water tank (one at a time).

### Sides (ISidedInventory)
- Bottom face: slot 1 (water containers). Top face: slot 3 (yellowcake or ore). Other faces: slot 2 (UF6 container, output side). Size 1 per side (automation inserts one item at a time).

### 5a. Nuclear boiler GUI (`GHeQi` on `CHeQi`)
- Title "tile.nuclearBoiler.name" at (52, 6).
- Slots:
  - 0: electric input, (56, 26), electric items only (power icon at (55, 25)).
  - 1: water container input, (25, 50), water icon at (24, 49).
  - 2: UF6 container slot, (136, 50), gas icon at (135, 49). Plain slot (both in and out by hand).
  - 3: yellowcake/ore input, (81, 26), only yellowcake or an uranium ore block item (drawn plain at (80, 25)).
- Progress bar (110, 26), 22x15, fill = progress / 300.
- Water meter (8, 18), tint (0.16, 0.52, 0.99), fill = water / 5000.
- UF6 meter (155, 18), tint (0.84, 0.90, 0.69), fill = UF6 / 5000. Tooltip shows dm3 amount.
- Power text (55, 48) 800*20 W, voltage (55, 60).
- Player inventory as section 3a.

---

## 6. Radiation mechanic (shared by ore, radioactive block and reactor)

- Each radioactive source (ore: radius 3, amplifier 0; radioactive block: radius 5, amplifier 2) poisons every living entity within a cube of its radius around the source.
- Poison "Radiation" (`PoisonRadiation`):
  - If an entity has no emit position (only a source-less exposure), it gets the radiation potion for 300 x (amplifier+1) ticks at the given amplifier.
  - With a position: if the entity is within 3.0 blocks of the source, it gets the potion for 400 x (amplifier+1) ticks.
  - Disabled entirely when config `general / Disable Radiation` is true (default **false**).
- Armour protection: a player is protected only when all four hazmat pieces (helmet, body, legs, boots) are worn and each one reports protection. Each protected hit costs 1 durability on the piece that protected.
- Radiation potion (name "Radiation", bad effect, colour 0x4E8F31-ish (5149489 decimal)): potion id 20 (hard-coded; collision check **unverified**). Icon index 6.
  - Every 10 ticks (when duration % 10 == 0), with chance 0.9 - amplifier x 0.1, it deals 1 damage with death message "%1$s died from radiation." and a small knockback of 0.015 x (amplifier+1) on living entities.
- Radioactive base behaviour (`BlockRadioactive`):
  - Random tick: radiates to entities in its cube (as above).
  - If spreading is on (radioactive block only): tries 4 times per tick at random positions in a 3x5x3 box below and around; each try with 60% chance converts a neighbouring dirt-like or stone-like block into the radioactive block. With 15% chance per tick, the source block is replaced by a different block (id **unverified**, the code's constant is a second vanilla block).
  - Walking on a radioactive block (no spread variant) poisons the walker.
  - Left-click: radiation pulse with 20% chance.
- Water near hot reactor boils (section 7); no separate radiation for water.

---

## 7. Fission reactor (`bHeXin`, name "fissionReactor", tile `TFenLie`, block class `BFenLie`)

- Config key `BlockID3`, default 3770.
- Machine block (BlockMachine base), 4 horizontal facings. Renderer is the shared machine renderer.
- No GUI. Right-click behaviour (server side):
  - Holding a thermometer item: nothing (returns false, so no GUI or action).
  - Reactor already holds fuel: the fuel is dropped as an item entity (with upward toss), slot emptied.
  - Holding a uranium cell (fissile fuel): one cell is moved into the reactor's single slot (stack forced to 1), one cell removed from hand.
- Single slot 0, max stack 1 (tile max 1).
- Tile name "Reactor".
- Temperature (`wenDu`): float, 0 to 2000 normal scale; limits from the tile: min 0.

### Heat model (per tick, server)
- If disabled: disabled counter counts down; nothing else happens.
- Else:
  - If temperature > 2000 and no expansion: **meltdown** (section 7a).
  - Else if temperature > 100: look at the 5x5 floor area around the reactor's base (x and z from -2 to +2, same y):
    - Each water block (still or flowing) boils: every max(40 - 40 x temperature/2000, 2) ticks, the temperature drops by 0.2 and the boil runs `ZhuYao.zhuShui(... height 4, rpm 5)` (section 7b).
    - Each stone-like block (non-water) becomes a radioactive block with chance > 0.999 per tick.
  - Fuel handling:
    - No fuel or wrong item (not the fissile fuel item): temperature drops 5.0 per tick.
    - Fissile fuel present: temperature rises by a random 0.6 to 1.0 per tick. Each adjacent control rod on the four horizontal sides (section 9) subtracts 0.4 per tick (so up to -1.6 for four rods).
    - Every 20 ticks with 35% chance: poison every living entity within 4 blocks (cube) with radiation (section 6) at amplifier 0.
    - If temperature > 0 with fuel: fuel damage +1 per tick. When fuel damage reaches 50000 the fuel item is removed (spent).
  - Temperature clamped to >= 0.
- Every 60 ticks, server sends temperature to clients (range 50).

### Expansion check (O5)
- The meltdown guard looks at the four horizontal neighbours for another reactor-tile of the nuclear-boiler kind whose input slot 0 holds anything. The guard is "present and has an item in slot 0" (the code reads the boiler's electric slot, see O5).

### 7a. Meltdown
- Trigger: temperature above 2000 without expansion.
- Clears the fuel slot, creates an explosion of radius 9.0 at the reactor (explosion class is part B; behaviour of blocks/entities in the explosion **unverified** here), then replaces the reactor block with the game's fire-or-air block (id **unverified**).
- No drop.

### 7b. Steam output
- Steam is given to `ISteamReceptor` tiles stacked above each boiling water block: up to 4 tiles above, each one receives rpm 5 then rpm halved for the next tile. Tiles that are not receptors stop the chain only in the sense that they are skipped (the chain continues only at receptors; each receptor halves the rpm).

### Saved data
- NBT: temperature under "temperature", Items list with slot 0.

### Sounds / particles
- None in this block (the boiling plays the lava-bubble/pop sounds and "bubble"/"smoke" particles at the water surface from the shared boil code: `liquid.lava` at 0.5 volume and pitches 2.1 +/- and `liquid.lavapop`, plus "bubble" and "smoke" particles; these are vanilla sound/particle ids).

### Config
- None specific to the reactor beyond `BlockID3`.

---

## 8. Thermometer

### 8a. Thermometer block (`bWenDuQi`, name "thermometer", tile `TWenDuQi`)
- Config key `BlockID8`, default 3775.
- Machine-like block (base: BlockMachine), texture index 8 on `blocks.png` for the sides, index 9 for top and bottom (side 0 and 1 use cl+1). Opaque cube off (`b()` false).
- Reads temperature every 10 ticks: sums the temperature of each of its 6 neighbour blocks (ITemperature blocks or ITemperature tiles). Sets its own metadata update, sends packet to players within 25 blocks when the value changes.
- Alarm threshold `zhuYiWenDu` default **2000**, stored in NBT key "zhuYiWenDu". Changes by right-click: -100; sneak right-click: -10; wrench: +100; sneak wrench: +10. If the new value is <= 0, it is set to 5000.
- Redstone output: "guo wen du" (over temperature) when not disabled and temperature >= threshold: emits redstone power (both direct and indirect power report true for every side).
- Right-click handlers are the only interaction (no GUI).

### 8b. Thermometer item (`itWenDuBiao`, name "thermometer")
- Item id 13768 hard-coded (collides with the water cell id, see O3). Config key name "thermometer" (ItIC2ElectricItem path **unverified** for config read).
- Electric item: max 50000 joules, voltage 20. Uses 1000 joules per reading.
- Texture: items.png, sprite index 1 (`new ItWenDuBiao(13768, 1)`).
- Stack size: 1 (creation argument, ItIC2ElectricItem base stacks **unverified**; the constructor argument is the texture index, so stack size is the default for IC2 electric items (1)).
- Use on a block with a temperature (ITemperature tile): if the player is sneaking, saves the tile coordinates on the item and says "Tracking Thermal Device." Otherwise says "Heat: N C". Costs 1000 joules on a successful read. No power: "No Electricity!".
- Tooltip: when coordinates are saved and the tile still exists: "Tracking Thermal Device:", "X: x, Y: y, Z: z", "N Celsius". When the tile is missing: "Invalid Thermal Device." (in red).
- Uncharged recipe item: `itWenDuBiao.getUncharged()` (electric item with no charge).

---

## 9. Control rod (`bKongZhiGan`, name "controlRod")

- Config key `BlockID7`, default 3774 (no `BlockID6` key exists; see O6).
- Plain block (not machine): texture index 22 on `blocks.png`. Hitbox: inset box x 0.35 to 0.65, y 0 to 1, z 0.35 to 0.65 (a thin post, full height). Not opaque (`b()` and `c()` false). No tile, no GUI, no facing.
- Creative tab TabAS. Not a light source.
- Heat effect: see section 7 (-0.4 temperature per tick for each reactor on each of the four horizontal sides that is adjacent to the reactor).

---

## 10. Siren (`bSheng`, name "siren")

- Config key `BlockID13`, default 3780.
- Machine base (BlockMachine), texture index 5 on `blocks.png` (sides/top/bottom), opaque **unverified**. Not a tile entity.
- Redstone: when the block is indirectly powered, every 20 ticks (scheduled tick, 30-tick reschedule) it plays `atomicscience.alarm`:
  - Volume: 1.0 multiplied by 1.5 for each adjacent siren block (six neighbours). Volume grows with the number of sirens touching.
  - Pitch: 1.0 - 0.18 x (metadata / 15).
  - Then schedules itself again after 30 ticks.
- Metadata = pitch step, 0..15. Wrench (`onUseWrench`) adds 1 to metadata; sneak wrench subtracts 1 (see O7). No GUI.
- Placement: horizontal facing not used; metadata is set by the wrench only.
- Recipe: `NNN / NPN / NNN` with N = uranium-like ore-dict item (**unverified**: the code uses an unnamed vanilla block here) and P = `plateBronze`.

---

## 11. Fuel, cells, buckets, fluids

### 11a. Fuel and cells (all `ItAS` base: items.png, default stack 64 unless stated)

| Item (config key) | id | icon | stack | durability | notes |
|---|---|---|---|---|---|
| Empty cell `emptyCell` (ore dict `cellEmpty`) | 13769 | 16 | 64 | - | `ItCell`. Recipe: 8 from `T` ring of tin ingots (`" T ","T T"," T "`). |
| Water cell `waterCell` | 13768 (collides with thermometer, O3) | 22 | 64 | - | `ItCell`. Shapeless: empty cell + one unnamed vanilla water-bucket item (**unverified**). Filled from liquid container data: 1000 mB water. Empties back to empty cell. |
| Uranium cell `fissileFuel` (fuel, ore dict `cellUranium`) | 13771 | 17 | 1 | 50000 | `ItFenLie`. Recipe: `CUC / CUC / CUC` with U = ingot uranium, C = empty cell (3 uranium ingots + 6 empty cells, one result; count **to verify**). |
| Deuterium cell `deuteriumCell` (ore dict `cellDeuterium`, also `cellWater` mapped to it, O8) | 13772 | 18 | 64 | - | `ItCell`. Output of the chemical extractor (section 4). Fusion use is part B. |
| Strange matter cell `strangeMatter` | 13773 | 19 | 1 | max damage 10 | `ItGuaiWuSu`. Tab TabAS. Recipe and use: part B. |
| Antimatter cell `antimatter*` | 13774 | 20 | - | - | part B (listed for id only). |

- Fissile fuel (`fissileFuel`): inside the reactor only (section 7). Max damage 50000 means one fuel cell lasts 50000 reactor ticks while hot.
- Fissile fuel poisons nothing when held (it inherits the yellowcake behaviour from `ItFuShe`, section 11c).

### 11b. Uranium (ingot) `uranium` (id 13777, icon 0, stack 64)
- Class `ItYou`. Ore dictionary `ingotUranium`.
- Two sub-items by damage: 0 = "Enriched Uranium", 1 = "Breeding Uranium" (tooltip "Enriched Uranium" when damage 0, "Breeding Uranium" otherwise).
- Has sub-types (creative list shows both, damage 0 and 1).
- Holding it poisons (see 11c, amplifier 1).
- Recipe (IC2 only): shapeless from the IC2 simple reactor uranium item (IC2 item name **unverified**).

### 11c. Yellowcake `yellowCake` (id 13776, icon 6, stack 64)
- Class `ItFuShe`. Tab TabAS.
- Any living entity that holds it in inventory (per tick) gets radiation poison at amplifier 1 (section 6). Same for the fissile fuel item and uranium ingot (their inherited behaviour).
- Produced by the chemical extractor from uranium ore (3 per cycle, section 4). Consumed by the nuclear boiler (section 5).

### 11d. Hazmat suit (`heYiMao`, `heYiShen`, `heYiTui`, `heYiXie`)
- Armour material `HAZMAT`: durability multiplier 0, damage reduction 0,0,0,0, enchantability 0, render index "hazmat". Pieces are `ItHeYi`.
- Each piece: max damage 1000 (`e(1000)`), texture items.png (icon 2, 3, 4, 5 for mask, body, legs, boots), armour texture `textures/hazmat.png`.
- Config keys: `HazmatTop` (helmet, default 13767), `HazmatBody` (default 13766), `HazmatBottom` (legs, default 13765), `HazmatBoots` (default 13764).
- Unique names: "hazmatMask", "hazmatBody", "hazmatLeggings", "hazmatBoots".
- Protects only against the radiation poison (section 6). Each protected poison call costs 1 durability. Full set required for the poison to be fully blocked (partial protection leaves the poison active).
- Recipes (ore dictionary, always, lines in the post-init and load step):
  - Helmet (mask): `SSS / BAB / SCS` with A = an unnamed vanilla armour-helper item (**unverified**, same item as the existing armour list), C = `basicCircuit`, S = unnamed vanilla block (**unverified**; likely a glass-like block). B undefined in pattern (O9).
  - Body: same pattern with the second armour-helper item.
  - Legs: same pattern with the third armour-helper item.
  - Boots: same pattern with the fourth armour-helper item.
  - An older IC2-only variant (when IC2 loaded and not BasicComponents) uses `S` = `advancedAlloy` and `C` = `electronicCircuit`.
- Tab TabAS.

### 11e. Fluids
- Uranium hexafluoride (`uraniumHexafluoride`, id 13778 config key, icon 19 on `blocks.png`): fluid name "UraniumHexafluoride" in the liquid dictionary. Not listed in creative tab. Stack 64 (liquid container item). Produced by nuclear boiler (section 5). Stored in centrifuge (section 3) and boiler.
- Steam (`steam`, id 13779 config key, icon 20 on `blocks.png`): fluid name "Steam". Not listed in creative. Made by boiling water next to the hot reactor (section 7b). Carried by funnel (section 12) and consumed by turbine (section 13).
- Liquid container recipe: none for UF6 in this slice (**unverified**).

---

## 12. Funnel (`bLouDou`, name "funnel", tile `TLouDou`)

- Config key `BlockID15`, default 3782.
- Block: BlockMachine with texture 13. Texture indices: bottom is `cl + 1`, top is `cl + 2`, sides `cl`. Opaque off.
- Recipe: `" B ","B B","B B"` (B = ingot bronze, or ingot iron as second recipe). Yields 1 funnel.
- Tile: holds steam in a 20000 mB tank (steam only). Accepts steam from `ISteamReceptor` calls (adds steam amount x1). Fill from pipes returns 0 (steam is only inserted by the steam calls). Drain from any side.
- Each 20 ticks: looks at the tile directly above; if it is a steam receptor, drains 1 mB of steam and sends (amount - amount/4) = 1 unit to the receptor (O10).
- Right-click: nothing (no GUI).

---

## 13. Turbine (`bWoLun`, name "turbine", tile `TWoLun`, block class `BWoLun`)

- Config key `BlockID4`, default 3771.
- Machine base (`BIC2Machine`, name "turbine", texture index 3 on `blocks.png`). Renderer: shared machine renderer.
- Recipe: `" B ","BMB"," B "` with B = `plateBronze` and M = `motor` (ore dictionary version, always). IC2 fallback: B = advancedAlloy, M = electronicCircuit (only when IC2 loaded and not BasicComponents).
- Steam tank: 20000 mB, steam only. Steam input from funnels or other receptors (`onReceiveSteam` with amount).
- Power state: rotation `xuanZhuan` (spin value), max 25 in small form, max 225 in big form ("shiDa" flag).
- Each tick (not disabled, has spin):
  - Burns 5 mB steam from the tank per tick and adds 2 to spin when tank holds more than 1 mB. (Steam inflow converts 1 mB to 2 spin in small mode.)
  - Visual rotation: small form adds spin degrees per tick; big form adds spin / 18 per tick. Wraps to 0 above 360.
  - Sound "atomicscience.turbine": every 18 ticks. Small: volume 0.15, pitch 0.7 + 0.2 x (spin/25). Big: volume 0.6, pitch 0.7 + 0.2 x (spin/225).
  - Spin decay per tick: small -0.4 (floor 0, cap 25); big -3.6 (floor 0, cap 225).
- Electric output: when on a UE electricity network, it produces spin/3 watts (scaled) at its voltage (`startProducing`). When the network is missing and IC2 is loaded, it posts an IC2 energy-source event with (spin/3 x voltage x IC2 ratio). Output voltage **unverified** (the producer base voltage is outside this slice).
- Connector on the UP face only (the electricity connector is registered on the top side).
- Multi-block: turbines stack upward. Right-click wrench (`onUseWrench`) on a turbine calls `bianDa` (upgrade/expand to big form); big form is a stacked set. Expansion rule and the "setFu" helper **unverified** (in part of TWoLun not read).
- Packet to clients every 60 ticks (range 30) with spin, big flag, and linked-turbine coordinates.
- Right-click: no GUI.
- Saved data: not read in this slice (**unverified**).

---

## 14. Textures used on this part

Files are in the mod jar, paths as in the code. Sizes **unverified** (not opened). Sprite meaning as used in code.

| File in jar | Size | Used for |
|---|---|---|
| `atomicscience/textures/blocks.png` | **unverified** (sheet) | block sprites: uranium ore (index 0), radioactive block (16), control rod (22), centrifuge/extractor/boiler/reactor/turbine/funnel/siren/thermometer sides (index per block: turbine 3, siren 5, thermometer 8/9, funnel 13/14/15 side/bottom/top), UF6 icon (19), steam icon (20) |
| `atomicscience/textures/items.png` | **unverified** (sheet) | item sprites: thermometer (1), hazmat mask/body/legs/boots (2..5), yellowcake (6), uranium (0), empty cell (16), uranium cell (17), deuterium cell (18), strange matter (19), antimatter (20), water cell (22) |
| `atomicscience/textures/hazmat.png` | **unverified** | armour worn texture for all four hazmat pieces |
| `atomicscience/textures/gui/gui_base.png` | **unverified** | GUI background for all machine screens (background drawn at 0,0 of the GUI) |
| `atomicscience/textures/gui/gui_components.png` | **unverified** (sheet) | GUI widgets: slot frame 18x18 at (0,0); power icon (0,18); water icon (0,36); gas icon (0,54); progress bar background (18,0) 22x15 with fill (18,15); meter frame 14x49 at (40,0); meter fill starts at (40,49); meter overlay frame at (40,98) |

Sounds (in `atomicscience/`): `atomicscience.alarm` (siren), `atomicscience.turbine` (turbine). Sound files **unverified**.
Particles used here: vanilla "bubble" and "smoke" (boil); no custom particle in this part.
Language file: `yuyan/en_US.properties` (keys used: `tile.centrifuge.name`, `tile.nuclearBoiler.name`, `container.inventory`).

---

## 15. Recipes (this part, ore dictionary forms)

Machine recipes (always registered; IC2-only fallbacks noted):

| Output | Pattern | Ingredients |
|---|---|---|
| Nuclear boiler | `S S / FBF / SMS` | S = `plateSteel`; F = unnamed vanilla block (**unverified**); M = `motor`; B = unnamed vanilla item (**unverified**) |
| Centrifuge | `BSB / MCM / BSB` | B = `ingotBronze`; S = `plateSteel`; C = `advancedCircuit`; M = `motor` |
| Chemical extractor | `BSB / MCM / BSB` | B = `ingotBronze`; S = `plateSteel`; C = `eliteCircuit`; M = the centrifuge block |
| Fission reactor | `SCS / MEM / SCS` | S = `plateSteel`; C = `advancedCircuit`; M = `motor`; E = `cellEmpty` |
| Control rod | `II` (one row, two cells) | I = unnamed vanilla item (**unverified**); result 1 |
| Siren | `NNN / NPN / NNN` | N = unnamed vanilla block (**unverified**); P = `plateBronze` |
| Turbine | ` B / BMB / B ` | B = `plateBronze`; M = `motor` |
| Funnel | ` B / B B / B B` | B = `ingotBronze` (or `ingotIron`) |
| Thermometer item (uncharged) | `SSS / GCG / GSG` | S = `ingotSteel`; G = unnamed vanilla block (**unverified**, glass-like); C = `basicCircuit` |
| Thermometer block | `SSS / SWS / SSS` | S = `ingotSteel`; W = uncharged thermometer item |
| Empty cell x8 | ` T / T T / T ` (corners and centre empty) | T = `ingotTin` |
| Water cell | shapeless | empty cell + unnamed vanilla water item (**unverified**) |
| Uranium cell | `CUC / CUC / CUC` | U = `ingotUranium`; C = `cellEmpty` |
| Hazmat pieces | `SSS / BAB / SCS` | see 11d (B undefined, O9) |

Recipes (this part) also include: IC2 shapeless yellowcake/uranium conversions and IC2 compressor removal (section 1). Breeding/enriched uranium recipes: none in this part.

---

## 16. Config keys (this part)

| Key | Default | Meaning |
|---|---|---|
| `BlockID1` | 3768 | uranium ore |
| `BlockID2` | 3769 | centrifuge |
| `BlockID3` | 3770 | fission reactor |
| `BlockID4` | 3771 | turbine |
| `BlockID5` | 3772 | nuclear boiler |
| `BlockID7` | 3774 | control rod (no BlockID6 key) |
| `BlockID8` | 3775 | thermometer block |
| `BlockID12` | 3779 | chemical extractor |
| `BlockID13` | 3780 | siren |
| `BlockID15` | 3782 | funnel |
| `Radioactive Block` | 3768 | radioactive block |
| `HazmatTop` | 13767 | hazmat helmet |
| `HazmatBody` | 13766 | hazmat body |
| `HazmatBottom` | 13765 | hazmat legs |
| `HazmatBoots` | 13764 | hazmat boots |
| `emptyCell` | 13769 | empty cell item |
| `fissileFuel` | 13771 | uranium cell |
| `deuteriumCell` | 13772 | deuterium cell |
| `strangeMatter` | 13773 | strange matter cell |
| `waterCell` | 13768 | water cell (collides, O3) |
| `yellowCake` | 13776 | yellowcake |
| `uranium` | 13777 | uranium ingot |
| `uraniumHexafluoride` | 13778 | UF6 fluid item |
| `steam` | 13779 | steam fluid item |
| `general / Disable Radiation` | false | turns off radiation poison |
| `general / Disable IC2 Uranium Generation` | true | stops IC2 ore gen |
| `general / Auto Disable Uranium If Exist` | false | skips ore gen when another mod has uranium ore |
| `general / Disable IC2 Uranium Compression (Recommended)` | true | removes IC2 compressor uranium recipes |
| ore generator enable key | on | written by the generator (name **unverified**) |

Thermometer alarm threshold 2000 is saved per block in NBT, not a config key.

---

## 17. Saved data (this part)

- Reactor: "temperature" (float), Items (slot 0).
- Centrifuge: "smeltingTicks" (int), Items (slots 0..3), "gas" (liquid).
- Extractor: not read in this slice (**unverified**).
- Nuclear boiler: "shiJian" (int), Items (slots 0..3), "water" (liquid), "gas" (liquid).
- Funnel: "gas" (liquid).
- Thermometer block: "zhuYiWenDu" (int).
- Thermometer item: stacked NBT tag with x, y, z of the tracked tile.
- Turbine: not read (**unverified**).

## 18. Sounds, particles, commands, computer methods

- Sounds: `atomicscience.alarm` (siren, see 10); `atomicscience.turbine` (turbine, see 13). Boil sounds are vanilla lava sounds.
- Particles: vanilla "bubble" and "smoke" at boiling water (7b).
- Commands: the flag command is registered at server start by the mod root (not part of this slice; flag name "ban_antimatter_power", part B).
- Computer methods: none in this part (no computer-peripheral methods read).

---

## 19. Oddities and bugs

Each item gives the observed behaviour, then the port recommendation.

- **O1 Uranium ore drops itself.** The ore sets a drop quantity of 1 but does not override the drop item, so breaking the ore gives the ore block. Recommendation: drop the yellowcake item (or the ore's own intended drop) with quantity 1, and make it an explicit rule in the port (decision: drop yellowcake, one per block, Fortune not applied).
- **O2 Mixed ore dictionary keys.** The code tests `dropUranium` and `oreUranium` in several places but only registers `oreUranium` (and `ingotUranium` for the ingot). Recommendation: register `dropUranium` for the yellowcake/ore drop and make the recipes use the one key.
- **O3 Item and block id collisions.** The waterCell item and the thermometer item both use id 13768, and the radioactive block's recommended id 3768 equals the uranium ore's default `BlockID1`. Recommendation: give each item and block a unique id in the port (stale ids are a hard error in the port's registry); do not copy the collision.
- **O4 Centrifuge slot 1 is a dead slot.** It accepts uranium ore by shift-click but nothing in the centrifuge reads it. Recommendation: remove the slot (or make it a dedicated input that the process uses). Decision for the port: remove it and keep the GUI layout clean.
- **O5 Reactor expansion check reads the wrong slot.** The meltdown guard counts a neighbouring boiler as "expansion" when that boiler's electric slot holds anything, not when it is actually cooling. Recommendation: the guard should check that a neighbouring boiler is running (water present and cycle active). Decision for the port: count only a running boiler.
- **O6 Missing BlockID6 key.** Control rod uses `BlockID7` with no `BlockID6`. Recommendation: no action beyond keeping the key set consistent in the port's config table (fill with the next free key).
- **O7 Siren wrench metadata wrap.** Wrench adds 1 with no upper wrap (values above 15 are possible), and the sneak branch checks > 15 instead of < 0 when subtracting. Recommendation: clamp to 0..15 in both directions; pitch is only defined for 0..15.
- **O8 Water cell fallback ore dictionary.** The `cellWater` ore key is registered to the deuterium cell. Recommendation: map `cellWater` to the water cell (empty-and-water items must not be mixed).
- **O9 Hazmat recipe has an undefined pattern symbol.** The helmet/body/legs/boots pattern uses B but never maps it, so B is an empty slot. Recommendation: either map B to the intended item (leather or plate, decided in the port) or change the pattern; decision for the port: map B to `plateSteel`-like cloth-free material, documented in the ticket.
- **O10 Funnel throughput is 1 mB per 20 ticks.** It drains 1 mB every 20 ticks, which makes steam transport very slow and likely unintended. Recommendation: move the rate to the intended value (decision: 20 mB per tick, documented in the ticket) so a turbine can run at its spin cap.
- **O11 Reactor fuel can be taken at any time.** Right-click removes the fuel item even while the reactor is hot. Recommendation: keep the behaviour (it prevents loss only when the reactor is cool) — decision for the port: block removal while temperature > 100.
- **O12 Radiation potion id 20.** Hard-coded potion id that may collide with another potion in the target version. Recommendation: use a free id from the potion registry in the port.
- **O13 Thermometer alarm overflow.** Setting the threshold to 0 or less resets to 5000 silently. Recommendation: keep, and show the new value in the GUI tooltip.
- **O14 Electric slot checks.** Several GUIs accept any electric item in slot 0 but the process discharges only items that can produce electricity. Recommendation: accept only producing items in the port (unverified against an existing spec).

Unverified, not confirmed in this read: block hardness/resistance for the radioactive block, model boxes and pixel sizes of every machine (model classes are outside this slice), the extractor's voltage and sides, the turbine's big-form stacking rule and saved data, ore generator parameter mapping, the exact sounds and the strange matter recipe (part B).

---

## Output summary
- File: `planning/mods/atomic_science.partA.md`
- Not read in this slice: the model classes (`muoxing/*`), the `render/*` classes, `BaoZha`, `TIC2Producer`, `ShengYin`, the extractor's sides and saved data, and the turbine's expansion code.
