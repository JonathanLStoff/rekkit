# Advanced Rustchines: outline of the original

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 4.0 (client build, `getVersion` "v4.0") | Tekkit Classic | 1.2.5 | `assets/tekkit/client/mods/AdvancedMachines_4.0_client.zip` | `assets/decompiled/AdvancedMachines_4.0_client` (17 classes) |
| 4.0 (server port) | Tekkit Classic server | 1.2.5 | `assets/tekkit/mods/advancedMachines_4.0_bukkit.zip` | not decompiled: same version, no art or GUI |

One version, so nothing to merge. An add-on of IndustrialCraft 2 (`getPriorities` = `after:mod_IC2`); it does nothing without it, so the port depends on `inrustrialcraft_2`. The archive names no author or licence (Open questions). Port name from `planning/mod-names.json`: Advanced Rustchines (`advanced_rustchines`); until the rename step the namespace is `advanced_rustchines`.

Three machines (one block id, three damage values) and one item. Each does the work of an IC2 machine with IC2's own recipe list, but has a **speed** that builds up while it works. One operation takes 4000 progress and each tick adds speed / 30.

## 2. Systems

### 2.1 Speed, progress and energy

`TileEntityAdvancedMachine` (`#n_` is the tick, `#operate`, `#canOperate`, `#setOverclockRates`), `TileEntityBaseMachine` (`#provideEnergy`, `#injectEnergy`, `#demandsEnergy`). All integers, all divisions round down. Each tick, on the server, in this order:

1. If energy <= maxEnergy, take energy from the charge slot (2.2).
2. If progress >= 4000: do the operation, set progress to 0, tell the client "stop" (event 2). This tick goes on with the steps below, so the next operation starts at once.
3. `can` = the input has a recipe and the result fits (2.4).
4. If energy > 0 and (`can` or the block has a redstone signal): work out the rates (2.5). When speed < top speed: speed += acceleration, energy -= ramp cost. Otherwise speed = top speed, energy -= 3. The machine is active (event 0).
5. Otherwise speed -= min(speed, 4), no energy used. When speed reaches 0 here: event 1 (interrupt sound, inactive).
6. If `can` is false, progress = 0. If `can` and speed > 0, progress += speed / 30, also while it coasts with no energy left. If `can` and speed = 0, progress stays.

| Number | No upgrades |
|---|---|
| progress per operation (`MAX_PROGRESS`) | 4000 |
| top speed (`MAX_SPEED`) | 7500 |
| acceleration | 1 a tick |
| ramp cost | 3 EU a tick |
| cost at top speed | 3 EU a tick, whatever the upgrades |
| spin-down | 4 a tick |
| first operation from cold | 504 ticks of progress, output on tick 505, 1512 EU |
| operation at top speed | 250 progress a tick: 16 ticks, 48 EU |
| cold to top speed | 7500 ticks, 22 500 EU |

One redstone signal keeps a machine at speed with no input, for 3 EU a tick; there is no redstone "off".

Saved: `energy` (int), `speed` (short), `progress` (short), the items, facing and active state. The port also saves the supplement count (8.1). The contracts read the block entity's `energy`, `speed`, `progress`, `eu_capacity` and `Items` (`{Slot, id, count}`), the names IC2's port uses.

### 2.2 Energy input

An EU sink on all six sides (`acceptsEnergyFrom` is always true). Base input limit 32 EU a packet; a bigger packet blows the machine up with IC2's machine blast (`mod_IC2.explodeMachineAt`: power 2.5) and the packet is gone. Base buffer 5000 + 32 - 1 = 5031 EU. It asks for energy while energy <= maxEnergy - maxInput (4999); what goes over maxEnergy is handed back.

Charge slot (`provideEnergy`), tried only while energy <= maxEnergy:

- an electric item that can give energy: IC2's `ElectricItem.discharge`, up to maxEnergy - energy, limited by the item's transfer limit and by the machine's tier (Open questions 2);
- a redstone dust: one is used, energy += maxEnergy, so a machine at exactly its limit ends with two buffers;
- an SU battery (`single_use_battery`): one is used, energy += 1000.

In the Rotary Macerator the charge slot is dead (Open questions 1).

### 2.3 Supplements (Rotary Macerator)

`TileEntityRotaryMacerator#getResultFor`, `#getSpecialResultFor`, `#onFinishedProcessingItem`. Slot 8 beside the input holds a supplement. It changes the macerator's result:

| Macerator result | Supplement | New result | Operations per supplement |
|---|---|---|---|
| iron dust | coal or charcoal (the id alone is compared) | refined iron dust, same count | 128 |
| copper dust | anything that macerates to tin dust (tin ingot, tin ore) | bronze dust, same count | 4 |
| coal dust | water cell | 1 hydrated coal dust | 8 |

The count is set when a fitting pair is first seen with no operations left. Each finished output counts one down (an operation split over both outputs counts two), and the supplement item is used when the count goes from 1 to 0; the water cell leaves no empty cell. A supplement that fits nothing is ignored while the count is 0. While operations are left over from another pair, an input without a special result has **no** result at all, and the machine waits until the supplement is taken out or the input fits (kept: Open questions 3).

Any click on slot 8 while operations are left (`ContainerRotaryMacerator#a(int,int,boolean,yw)`) first uses up one supplement and sets the count to 0, then does what the click does: a half used supplement cannot be taken back, and the rest of the stack comes out. With the count at 0 the click costs nothing. A double click elsewhere that gathers the supplement onto the cursor (not in 1.2.5) costs the same one supplement in the port. An empty slot keeps its count, also for the next supplement put in.

### 2.4 Operation and outputs

The result fits when the room in all outputs together takes it (an empty output counts as a full stack, a matching one its room). The outputs are filled in slot order. Input used: one item in the original; the port uses the recipe's whole input count (8.2). An input with a container item is replaced by its container.

### 2.5 Upgrades

IC2's upgrade items in the four upgrade slots, stack sizes added up (`#setOverclockRates`). O = overclockers, at most 32; T = transformer upgrades, at most 10; S = energy storage upgrades.

| Rate | Formula | O=1 | O=2 | O=3 | O=4 | O=8 |
|---|---|---|---|---|---|---|
| top speed | 7500 + 500 x O | 8000 | 8500 | 9000 | 9500 | 11500 |
| acceleration | floor(1.6 ^ O) | 1 | 2 | 4 | 6 | 42 |
| ramp cost, EU a tick | 3 x 2 ^ O | 6 | 12 | 24 | 48 | 768 |

- input limit = 32 x 4 ^ T; buffer = 5000 + 5000 x S + input limit - 1 (T=1: 5127, S=1: 10031); tier: Open questions 2.
- The energy is only checked to be above 0, so with many overclockers the ramp cost puts it below 0; the machine then coasts until it is paid back. Kept; the bolt is hidden while energy <= 0. From 30 overclockers on the ramp cost is the largest int (2,147,483,647), so one tick below top speed is a debt nothing pays back; the room in the buffer (maxEnergy - energy) then runs over an int, so the port works it out in 64 bits.
- With many overclockers the original's short speed runs over and turns negative; the port stops at the top speed (8.3).
- IC2's own machines use other formulas (1.6 ^ O energy, 0.7 ^ O time, 10 000 EU a storage upgrade): `inrustrialcraft_2::machine::upgrades::rates` does not fit here, its `Counts` does.

### 2.6 Sound, faces and smoke

- While working it loops IC2's `Machines/MaceratorOp.ogg`, `Machines/CompressorOp.ogg` or `Machines/ExtractorOp.ogg`; when the speed reaches 0 it plays `Machines/InterruptOne.ogg` once. After an operation with nothing to follow it only stops. In IC2's port: `machines.macerator_op`, `machines.compressor_op`, `machines.extractor_op`, `machines.interrupt_one`. The mod ships no sound of its own.
- The active faces show from event 0 until event 1 or 2: a machine turning on a redstone signal stays active until it has spun down, one that finishes its last item goes idle at once.
- An active Rotary Macerator or Singularity Compressor (not the Centrifuge) gives 4 smoke particles a random display tick: at 1.0 - 0.2 - r x 0.6 on x and z, 1.0 - 0.1 + r x 0.2 on y, no motion (`BlockAdvancedMachines#b(xd,int,int,int,Random)`).

### 2.7 Config

`config/IC2AdvancedMachine.cfg` (`mod_IC2AdvancedMachines#load`):

| Key | Default | Port |
|---|---|---|
| `blockAdvancedMachine` | 188 | no: numeric ids |
| `guiIdRotary`, `guiIdSingularity`, `guiIdCentrifuge` | 40, 41, 42 | no: numeric ids |
| `advCompressorSound`, `advExtractorSound`, `advMaceratorSound` | the three loops of 2.6 | yes; `null` = no sound |
| `nameAdvCompressor`, `nameAdvExtractor`, `nameAdvMacerator` | the names | no: a resource pack does that |
| `interuptSound` | `Machines/InterruptOne.ogg` | the original reads it and never uses the value; the port may honour it |

## 3. Machines / devices

`BlockAdvancedMachines`: metal, hardness 2.0, needs a pickaxe, full cube, front to the player as placed (four ways, `#a(xd,int,int,int,acq)`). An IC2 wrench turns it to another horizontal side (`wrenchCanSetFacing`: side >= 2 and not the present one) or takes it away; the wrench rate is 1.0, so it is always the machine itself. Mined with a pickaxe it gives IC2's Advanced Machine Block (`#a(int,Random,int)` and damage 12), as `planning/classic-bug-policy.md` 3 keeps. Its items drop either way.

Faces: `ic2/sprites/block_advmachine.png`, column = damage value, row = IC2's `sideAndFacingToSpriteOffset`: 0 bottom, 1 top, 2 back, 3 front, 4 its left (west when it faces north) and 5 its right (east), + 6 rows when active. In the sheet each machine's rows 4 and 5 are the same picture.

GUI (all three): 176 x 166, the player's inventory at (8, 84) and (8, 142), text colour 0x404040, "Inventory" at (8, 72). Bolt (energy) 14 x 14 at (56, 36) from (176, 0), growing up, height 14 x energy / maxEnergy; arrow (progress) 24 x 16 from (176, 14), growing right, width 24 x progress / 4000 + 1 (one column always shows). The speed reads out as `%5d` or `%6d` at (10, 44).

Automation (`#getStartInventorySide`, `#getSizeInventorySide`):

| Side | Rotary Macerator | Singularity Compressor | Centrifuge Extractor |
|---|---|---|---|
| top | slots 0 and 1 | 0 | 0 |
| bottom | 2 (its first output) | 1 (charge) | 1 (charge) |
| the four sides | 2, 3 | 2 | 2, 3, 4 |

The original's ranges say nothing of direction, so a pipe could also push into them; in the port outputs never take items in. The upgrade and supplement slots are out of reach. Shift-click puts an upgrade into the first three upgrade slots (`Container*#a(int)`: the end of the range is not included, the fourth is filled by hand) and anything else into the input; the supplement and charge slots are filled by hand.

### 3.1 Rotary Macerator

`TileEntityRotaryMacerator`, `ContainerRotaryMacerator`, `GuiRotaryMacerator` (`ic2/sprites/GUIRotary.png`). IC2's macerator recipes, with supplements (2.3). Slots: 0 input (56, 17), 1 charge (56, 53), 2 and 3 outputs (115, 25) and (115, 46), 4 to 7 upgrades (152, 6), (152, 24), (152, 42), (152, 60), 8 supplement (75, 17). Arrow at (75, 34). Title at (49, 6), "Speed:" at (10, 36), "%5d RPM" of the speed.

### 3.2 Singularity Compressor

`TileEntitySingularityCompressor`, `ContainerSingularityCompressor`, `GuiSingularityCompressor` (`ic2/sprites/GUISingularity.png`). IC2's compressor recipes. Slots: 0 input (56, 17), 1 charge (56, 53), 2 output (115, 35), 3 to 6 upgrades (152, 6), (152, 24), (152, 42), (152, 60). Arrow at (79, 34). Title at (32, 6), "Pressure:" at (6, 36), "%6d PSI" of the speed x 10.

### 3.3 Centrifuge Extractor

`TileEntityCentrifugeExtractor`, `ContainerCentrifugeExtractor`, `GuiCentrifugeExtractor` (`ic2/sprites/GUICenterfuge.png`). IC2's extractor recipes. Slots: 0 input (56, 17), 1 charge (56, 53), 2 to 4 outputs (115, 17), (115, 35), (115, 53), 5 to 8 upgrades (152, 6), (152, 24), (152, 42), (152, 60). Arrow at (79, 34). Title at (49, 6), "Speed:" at (10, 36), "%5d M/S" of the speed.

## 4. Tools, armor, items

Refined Iron Dust (`mod_IC2AdvancedMachines#refinedIronDust`, `ic2/sprites/refinedIronDust.png`): stacks to 64, does nothing by itself, smelts into refined iron.

## 5. World generation & resources

None.

## 6. Complete registry

| Rekkit id | Name | Original id:meta |
|---|---|---|
| `advanced_rustchines:rotary_macerator` | Rotary Macerator | 188:0 |
| `advanced_rustchines:singularity_compressor` | Singularity Compressor | 188:1 |
| `advanced_rustchines:centrifuge_extractor` | Centrifuge Extractor | 188:2 |
| `advanced_rustchines:refined_iron_dust` | Refined Iron Dust | 30031 (29775 + 256) |

## 7. Recipes

`mod_IC2AdvancedMachines#modsLoaded`. Shaped, `RRR` / `RMR` / `RAR`, one machine each; A is IC2's `advanced_machine_block`:

| Result | R | M |
|---|---|---|
| Rotary Macerator | `inrustrialcraft_2:refined_iron` | `inrustrialcraft_2:macerator` |
| Singularity Compressor | `minecraft:obsidian` | `inrustrialcraft_2:compressor` |
| Centrifuge Extractor | `inrustrialcraft_2:electrolyzed_water_cell` | `inrustrialcraft_2:extractor` |

Smelting: refined iron dust to one `inrustrialcraft_2:refined_iron`, no experience. No machine recipe type of its own: IC2's macerator, compressor and extractor lists, plus the three supplement rows of 2.3.

## 8. Hazards

- Explosion on a packet over the input limit (2.2), kept.
- EMC (policy rule 3): iron ore gives 2 refined iron dust, so refined iron dust <= floor(iron ore / 2) and refined iron must not be worth more by this way; the supplement's share (1/128, 1/4, 1/8) may be added.

The original's bugs the port fixes, by `planning/classic-bug-policy.md` (universal 1 and 2, section 14):

### 8.1 Supplement count lost on unload

`supplementedItemsLeft` is not saved. After every chunk unload the count starts full again, so reloading in time makes supplements free. The port saves it, with speed and progress.

### 8.2 One input for a recipe of eight

`#operate` asks for the result without adjusting the input and then takes one item. IC2's list has recipes with bigger inputs (8 copper to a dense copper plate, 3 netherrack to nether bricks), so the compressor makes a plate of one copper while eight lie in the slot. Duplication: the port takes the recipe's whole count.

### 8.3 Speed over a short

From 22 overclockers on, acceleration plus speed does not fit a short; speed and progress turn negative. The port caps speed at the top speed.

### 8.4 Crash when the supplement is taken out

`#onFinishedProcessingItem` takes from slot 8 without looking whether anything is there, when the count runs out. The port lets the count run out and takes nothing.

### 8.5 Items lost on removal

`BlockAdvancedMachines#b_` drops only the first stack of the inventory and clears the rest. The port drops everything.

### 8.6 A result that is not there

Without IC2 most results do not exist. The port's machine then has no work and keeps its input, instead of using it up for nothing.

## 9. Hooks needed

| API | Entry point | For |
|---|---|---|
| `Registrar::block_entity_type`, `block_entity_part`, `block_container` | `block_entity_tick` | the machine's tick, items, sided access |
| `BlockEntityPart` | `can_place_item` | outputs refuse items; what the charge and upgrade slots take |
| `BlockEntityPart` | `screen`, `screen_draw_v2` | the three GUIs, gauges and the speed text (needs energy, progress and speed as menu data) |
| `BlockEntityPart` | `block_entity_client_tick` | loop sound, interrupt sound |
| `BlockPart` | `use_item_on` | the IC2 wrench: turn, take away |
| `BlockPart` | animate tick (random display tick) | smoke |
| `rekkit_hooks::eu::EU` | capability on all six sides | takes EU |
| `rekkit_hooks::eu::EU_ITEM` | item capability | batteries in the charge slot |
| `register_configs` | | the three sound keys |

## 10. Uses from rekkit_core

`rekkit_core::inventory::ItemStack`, `side::Direction`, `grid::BlockPos`, `materials::is_wrench`; `rekkit_hooks::eu` (`EuTile`, `EU`, `EuItem`, `EU_ITEM`), `rekkit_hooks::machine` (`load`, `store`, `get`, `put`), `rekkit_hooks::page::Page`. EU only: no RF, MJ or conversion.

From IndustrialCraft 2's port (`mods/inrustrialcraft_2`):

| Piece | Where it is | How this mod reaches it |
|---|---|---|
| Recipe lists | shared: `rekkit_core::eu::recipes`: `Recipe { input, input_count, output, output_count }`, `List::{Macerator, Compressor, Extractor}`, `find(list, item, count, tagged) -> Option<&'static Recipe>` | call it |
| EU buffer | shared: `rekkit_core::eu`: `Buffer::new(energy, capacity, max_in)`, `demand`, `inject(packet) -> Injected` | call it |
| Buffer in NBT, EU joining | shared: `rekkit_hooks::eu_machine`: `load`, `store`, `everywhere`, `joins(r, kind, takes, explodes)` | call it |
| Upgrade counts and caps | `src/machine/upgrades.rs`: `Counts`, `MAX_OVERCLOCKERS` 32, `MAX_TRANSFORMERS` 10; not `rates` (2.5) | three constants: write them here |
| Machine blast | shared: `rekkit_hooks::eu_machine`: `register(r)` once, `explode_machine(game, pos)` (fits `joins`' `explodes`), `Charge`, `MACHINE`, `explode(game, center, charge)` | call it |
| Wrench | shared: `rekkit_hooks::eu_machine::wrench`: `is_wrench(id)`, `EU_PER_POINT`, `REMOVE`, `LOSSLESS`, `MODE`. Not shared: `wear(game, id, points)` in IC2's `hooks/src/glue/wrench.rs` | the rest: follow IC2's `Wrenched`; turning costs 1, taking away 10 |
| Machine glue | `hooks/src/glue/kit.rs`: `container`, `screen`, `bolt`, `labels`, `ticked`, `hum`, `is_battery`, `single_use`, `tagged`; `hooks/src/glue/machines.rs` (`MachineBlock`) is the shape to follow | names are tied to `inrustrialcraft_2:`; follow, or share |
| Items | `overclocker_upgrade`, `transformer_upgrade`, `energy_storage_upgrade`, `advanced_machine_block`, `refined_iron`, `electrolyzed_water_cell`, `water_cell`, `single_use_battery`, the dusts | by id |

## 11. Open questions

1. **Rotary Macerator's charge slot does nothing in the original.** The constructor passes the number of inputs as the charge slot's index; the Rotary Macerator names two inputs, so it looks for a battery in slot 2, its first output. Slot 1 is drawn and takes a battery, and never uses it. Decided (am9): the slot stays inert, as in the original; it loses no item and gives it back by hand. A person may still overrule this.
2. **Tier of the charge slot.** The constructor gives tier 1, the first `setOverclockRates` sets it to the number of transformer upgrades: an RE battery charges a fresh or just loaded machine and stops once the machine has run or taken a packet. A state that changes on a chunk reload cannot be kept as it is. Until a person decides, the port uses 1 + T, as IC2's machines do. No contract scenario tests this.
3. **Leftover supplement count blocks other inputs** (2.3). Kept as in the original; a click on the supplement slot clears the count and costs one supplement.
4. **The policy's "output slot dupe"** does not show in the 4.0 client's Java. 8.2 is the duplication there is; the outputs themselves are filled correctly.
5. **Author and licence**: the archive names none.
6. IC2 1.97's own Java (Minecraft 1.2.5) is not decompiled here; the recipe lists, the blast's power and the sprite rows were compared with IC2's port and its 1.4.7 build.
