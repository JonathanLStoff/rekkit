# Charging RustBench: outline of the original

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 1.95b r1 (client build) | Tekkit Classic | 1.2.5 | `assets/tekkit/client/mods/mod_chargingbench-client-1.95b-1.2.5-r1.zip` | `assets/decompiled/mod_chargingbench-client-1.95b-1.2.5-r1` (10 classes) |
| 1.95b r2 (server port) | Tekkit Classic server | 1.2.5 | `assets/tekkit/mods/mod_chargingbench-server-1.95b-mcpc1.2.5-r2.zip` | `assets/decompiled/mod_chargingbench-server-1.95b-mcpc1.2.5-r2` (8 classes) |

One version: the two builds have the same rules, slots, drops and recipes, so nothing is merged. An add-on of IndustrialCraft 2; it does nothing without it, so the port depends on `inrustrialcraft_2`. The archives name no author and no licence: treat as All Rights Reserved, port from behaviour, draw all art new. Port name from `planning/mod-names.json`: Charging RustBench (`charging_rustbench`); until the rename step the namespace is `charging_rustbench`.

Three blocks (one block id, damage 0 to 2), no loose items, no entities, no worldgen. This is not RedPower's Blutricity charging bench (`rustpower_2`).

## 2. Systems

### 2.1 Tick

`TileEntityChargingBench`, server only, once a tick. First it counts the upgrades (2.3), then reads whether it gets a redstone signal.

**No signal: charge.**
1. While its buffer is not full, the source slot is used once (2.2).
2. The work slots, 0 to 11 in order, as long as energy is left. A stack of more than one electric item first moves one item to the first empty work slot. A single item is then charged up to *operations* times, ending at the first time that gives nothing.
3. One charge gives the least of: the energy left, the item's transfer limit, the item's free room. Nothing if the item's tier is above the bench's, or the stack is still more than one.

**Signal: drain.**
1. While its buffer is not full: the source slot, then each work slot, up to *operations* times, gives EU into the buffer. Only an item that may give EU (batteries, crystals, packs; no tools, no armour but the packs), of the bench's tier or below. One time gives the least of: the input limit, the buffer's free room, the item's transfer limit, the item's charge.
2. Then, with energy in the buffer, one packet goes out (2.4).

All twelve slots are served in the same tick. Nothing moves to an output, a full item stays where it is, and what is not electric is left alone. The block never shows itself as active.

Worked numbers from a full buffer, no upgrades: Mk1 with two empty RE batteries (limit 100) gives 100 and 28 in the first tick; Mk2 with two energy crystals (250) gives 250 and 250, and keeps 12; Mk3 with two lapotron crystals (600) gives 600 and 600, and keeps 848.

### 2.2 Source slot

Used at most once a tick, and only while the buffer is not full.

| In the slot | Gives |
|---|---|
| a battery, crystal or pack of the bench's tier or below | its transfer limit at most, never more than fits |
| redstone dust | one dust: one base buffer (128 / 512 / 2048 EU) |
| single-use battery | one battery: 1000 EU |

Dust and single-use batteries are not cut to the buffer's room: the buffer goes over its capacity, so nothing is lost, and it takes nothing more until it is below it.

### 2.3 Upgrades

IC2's three upgrades, counted over the four upgrade slots together.

| Upgrade | Counted | Effect with n of them |
|---|---|---|
| Overclocker | 16 at most | operations = round(1 / 0.7^n): 1, 1, 2, 3, 4, 6, 8, 12, 17, 25, 35, 51, 72, 103, 147, 211, 301 for n = 0 to 16 |
| Transformer | 10 at most | tier + n; input limit 2^(2 x tier + 3) |
| Energy Storage | no limit (256 fit) | capacity + 10000 x n |

An overclocker costs no extra energy here. No upgrade raises the output packet.

### 2.4 On the EU network

- Takes EU on all six sides. A packet over the input limit blows it up as any IC2 machine.
- Asks for energy only with no signal and while energy <= capacity - base input limit (the tier's own, without transformers). What does not fit goes back to the sender.
- With a signal it sends one packet a tick, of min(energy, base output), by any of its six sides, and loses only what was taken. Without one it sends nothing.
- Cables join it on every side, signal or not.
- EU only, never RF.

### 2.5 Screen

One screen for the three (`GuiChargingBench`, `ContainerChargingBench`), 176 x 166, text in `#404040`: "Charging RustBench" at (54, 6), "Inventory" at (8, 72). Opens by a right-click, also when sneaking.

| Slots | Place | Take |
|---|---|---|
| 0-11 work | x 61, 79, 97, 115; y 19, 37, 55; row by row | anything, up to 64 |
| 12 source | (24, 40) | a battery, crystal or pack that gives EU; redstone dust; single-use battery |
| 13-16 upgrades | x 152; y 8, 26, 44, 62 | the three upgrades |

Player inventory at (8, 84), hotbar at (8, 142). One gauge: a bolt at (24, 23), 14 x 14, drawn from (176, 0) of the sheet, from the bottom up, full at capacity - base input limit (96 / 384 / 1536 without upgrades). It needs energy and capacity as whole numbers on the client.

Shift-click: from the bench to the player; upgrades to the upgrade slots; anything else to the first free work slots.

### 2.6 Automation

A plain 17-slot inventory, the same from every side. Hoppers and pipes put items in by any side, each slot by its rule in 2.5, and take from the work slots and the source slot by any side. They do not take upgrades out.

### 2.7 Saved

Facing, the 17 slots, the energy. Tier, limits and capacity come from the block and the upgrades. No config but the old block and GUI ids: the port has no config file.

### 2.8 Where the port differs from the original

| Original | Port | Why |
|---|---|---|
| dust gives one buffer with storage upgrades counted, up to 2.5 million EU for one dust, which the bench can then send out | dust always gives one base buffer | free energy (`planning/classic-bug-policy.md` 14) |
| splitting a stack loses the items' data | each item keeps its data | charge loss |
| energy reaches the client in short halves, capacity not at all: wrong gauge in multiplayer | both sent whole | desync, policy 14 |
| shift-click fills only the first work slot | all work slots, upgrades to theirs | plain play |
| source and upgrade slots take anything and ignore it | only what they use | hoppers would bury items there |
| pipes can take upgrades out | they cannot | item safety |
| a sneaking click always opens the screen | with a block in either hand it places the block, with an electric wrench it is left to the wrench | plain play |

Kept as it was: the stored EU is lost when the block is taken; a stack with no free work slot beside it is not charged; the wrench never turns it.

## 3. Machines / devices

| | Mk1 | Mk2 | Mk3 |
|---|---|---|---|
| Class | `TileEntityChargingBench1` | `TileEntityChargingBench2` | `TileEntityChargingBench3` |
| Tier | 1 (LV) | 2 (MV) | 3 (HV) |
| Input limit and output packet, EU | 32 | 128 | 512 |
| Capacity, EU | 128 | 512 | 2048 |
| Asks for energy up to | 96 | 384 | 1536 |
| Input limit with one transformer | 128 | 512 | 2048 |

All three (`BlockChargingBench`): a full cube of wood, hardness 1, blast resistance 1, stone sound, no tool needed (an axe is faster), no light. The front turns to the player when placed, four ways, north by default. Broken by hand or tool, or taken by a wrench, it drops itself always and scatters its 17 slots. The wrench takes it from any side and costs 10 wrench points.

Faces, on `ic2/sprites/ChargingBench.png` (16 wide), column = tier - 1: row 0 bottom, 1 top, 2 back, 3 front, 4 and 5 the two sides. Rows 6 to 11 are active faces the original never shows: not ported.

## 4. Tools, armor, items

None of its own. The block item stacks to 64; its name is "Charging RustBench Mk1", "Mk2", "Mk3".

## 5. World generation & resources

None.

## 6. Complete registry

| Rekkit id | Name | Original |
|---|---|---|
| `charging_rustbench:charging_bench_mk1` | Charging RustBench Mk1 | block 187 in Tekkit's config (189 by default), damage 0 |
| `charging_rustbench:charging_bench_mk2` | Charging RustBench Mk2 | same, damage 1 |
| `charging_rustbench:charging_bench_mk3` | Charging RustBench Mk3 | same, damage 2 |

All three are in the creative tab. Block entity data as IC2's port: `energy`, `eu_capacity`, `eu_max_in`, `Items` (`Slot` 0 to 16).

## 7. Recipes

`mod_IC2_ChargingBench#modsLoaded`. Shaped, one bench each, P any planks:

| Result | Pattern | U | C |
|---|---|---|---|
| Mk1 | `UUU` / `P P` / `PPP` | `inrustrialcraft_2:uninsulated_copper_cable` | |
| Mk2 | `UUU` / `PCP` / `PPP` | `inrustrialcraft_2:gold_cable` | `inrustrialcraft_2:electronic_circuit` |
| Mk3 | `UUU` / `PCP` / `PPP` | `inrustrialcraft_2:hv_cable` | `inrustrialcraft_2:advanced_circuit` |

The cables are the bare ones. A bench is no part of the next one's recipe. No machine recipe type.

## 8. Hazards

- A packet over the input limit: IC2's machine explosion.
- 16 overclockers on 12 items: 3612 charges a tick. Move the sum in one go (operations x transfer limit), or stop at the first charge that gives nothing.

## 9. Hooks needed

| API | Entry point | For |
|---|---|---|
| `Registrar::block_entity_type`, `block_entity_part`, `block_container` | `block_entity_tick` | the tick, 17 slots, access by all sides |
| `BlockEntityPart` | `can_place_item` | what the source and upgrade slots take; taking upgrades refused |
| `BlockEntityPart` | `screen`, `screen_draw_v2` | the screen and its bolt (energy and capacity as menu data) |
| `BlockPart` | `use_item_on` | the IC2 wrench takes it away |
| `rekkit_hooks::eu::EU` | capability on six sides | takes EU, joins cables |
| `rekkit_hooks::eu::tile` | from the tick | sends EU to its neighbours |
| `rekkit_hooks::eu::EU_ITEM` | item capability | charges and drains the items |

## 10. Uses from rekkit_core

- `rekkit_core::eu`: `Buffer` (over capacity is fine: it then asks for and takes nothing), `electric_item::{spec, charge, discharge}`.
- `rekkit_hooks::eu_machine`: `load`, `store`, `register`, `explode_machine`, `charge_of`, `set_charge`, `wrench::{is_wrench, wear, REMOVE}`.
- `rekkit_hooks::eu`, `rekkit_hooks::machine`, `rekkit_hooks::page`.

Two things the shared code does not do as this block needs:

<<<<<<< HEAD
- `eu_machine::joins_asking`: its demand rule sees only the buffer, not the redstone signal. The mod writes its own small `EuTile` (takes: always; demand: 0 with a signal; inject: the buffer's), as `forustry`'s engines and `rustbm`'s intake do.
=======
- `eu_machine::joins_asking`: its demand rule sees only the buffer, not the redstone signal. The mod writes its own small `EuTile` (takes: always; demand: 0 with a signal; inject: the buffer's), as `forestry`'s engines and `rustbm`'s intake do.
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
- No shared way to send a packet: IC2's own is in its hooks crate. Ask `eu::tile` for each neighbour, skip those that do not take, offer the rest of the packet, and count what comes back. A cable passes it on through the network and does not lead it back to the sender. `rustyrails`' turbine sends this way.

`EU_ITEM` gives at most one transfer limit a call, so *operations* is that many calls. It does not say whether an item gives EU (the source slot's rule): a simulated discharge tells it for a charged item, `electric_item::spec` for IC2's own.

Mods beside it in a play: `inrustrialcraft_2`.

## 11. Open questions

- The archives name no author or licence.
- `EU_ITEM` of a stack of several items: not looked at. The bench only calls it for single items.
