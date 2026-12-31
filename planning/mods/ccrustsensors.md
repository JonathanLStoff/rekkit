# ccRustSensors (ccSensors): technical specification

Outline from the map pass: class outline, the registry classes, and the methods that settle a hazard or the ComputerCraft contract. Ids below are in the `ccrustsensors:` namespace; the shown mod name is ccRustSensors (`planning/mod-names.json`).

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| Build 017pr1 (client) | Tekkit Classic | 1.2.5 | `assets/tekkit/client/mods/ccSensors-client-MC125-B017pr1.zip` | `assets/decompiled/ccSensors-client-MC125-B017pr1` (52 classes) |

- **No server archive** in `assets/tekkit/mods`: in the pack this mod is client only. The client build still has all the block, network and reading code.
- **Loose files** the archive does not hold: `assets/tekkit/client/mods/ccSensors/` (`api/` 3 Lua APIs, `lua/` 10 programs, `help/` and `help.txt`). The controller mounts them in the computer (2.10).
- **Pack settings**: `assets/tekkit/client/config/ccSensors.config`.
- **Author**: yoskaz01 (`help.txt`). **Licence**: none in the archive or beside the Lua files (Q1).
- **What it is**: a Sensor on a stick reads the blocks or creatures around it, by the module card in it. A Sensor Controller beside a computer lists every sensor on its colour channel and gives their readings to Lua programs. 2 blocks, 30 items, no entities, no world generation, no energy.
- **Depends on** ComputerCraft (`mods/computercraft`), see 9.1. Reads BuildCraft, IndustrialCraft 2, RedPower 2 and Equivalent Exchange 2 when loaded.

## 2. Systems

- 2.1 Sensor network and channels (`WiFiSensorNet`, `ChannelFreq`, `GlobalNetworkGrid`, `CFreq_Names`)
- 2.2 Remote sensor (`TileEntityComputerSensor`, `BlockSensor` meta 0)
- 2.3 Controller and its computer peripheral (`TileEntitySensorController`, `BlockSensor` meta 1)
- 2.4 Reading engine: targets, probes, range (`BaseSensor`, `SensorTarget`, `Util`)
- 2.5 World, Inventory and Proximity modules (`WorldSensor`, `SensorModule_INV`, `SensorModule_Proximity`)
- 2.6 Modules for ported mods (`SensorModule_BC`, `SensorModule_IC2`, `SensorModule_RP2`, `SensorModule_EE`)
- 2.7 Modules for mods the pack lacks (`SensorModule_Forustry`, `SensorModule_APS`, `SensorModule_Thaumcraft`)
- 2.8 Card registry and the add-on API (`SensorCardMgr`, `sensorCardData`, `ISensorCardModule`, `CardAPI`)
- 2.9 Block screens (`GuiSensorsBase`, `GUISensorCtrl`)
- 2.10 Lua programs, APIs and help (loose files, `TileEntitySensorController#attach`)
- 2.11 SensorNet screen and key (`GUISensorNet`, `mod_ccSensors#keyboardEvent`)
- 2.12 Settings file (`Config`)
- 2.13 Block entity messages (`TileEntitySensorController#onDataPacket`)
- 2.14 Magic module (`SensorModule_Reflect`)

**Dead code, not ported**: `GUISensorController` and `GUIRemoteSensor` (older screens, never opened), `GUIINVSensor`, `SensorModule_cc` (a ComputerCraft module never registered), `INetworkedTileEnt` and `PacketHelper` (nothing implements the interface), `ISensorable`, `ModelRenderSensor`, `TileRenderSensor`. `GUISensorController` was the only caller of the private-card mode, so the "Mode:" tooltip always says Public in play.

### 2.1 Sensor network and channels
A channel is a small whole number. Controllers are its providers, sensors its clients. The maps are static: channels cross dimensions, and the coverage range of 1024 is stored but never enforced. A controller asks for a new channel and gets the lowest one, from 1, that nobody uses. A card carries the channel as its damage value; the ten colours 1 to 10 are the transmitter cards of 6.1.

How many channels there are is accidental (Q3): the limit starts at 15 (so 1 to 14), and drops to 2 (only channel 1) once the SensorNet screen builds the network from the settings. Cards above 10 have no name in the original and crash its name lookup.

- **Used**: a channel with at least one member of either kind. **Full**: as many used channels as the limit. A free one is searched from 1 to the limit less one, so with the limit at 15 a full search can also fail with 14 in use. Either way the answer is "none" and only the log says so.
- **Join**: a member leaves its old channel first; joining twice counts once. Clients and providers are counted apart. A number below 0 is no channel (the original makes a channel -1 when asked for its members; the port must not).
- **Names**: a controller builds its list from the channel's sensors at every call, keyed by name. Of two sensors with one name only one is seen, which one is chance (hash order). The port keeps that one hides the other, and takes the first joined, so the answer is stable.
- **Refresh** (SensorNet screen) forgets the unused channels and crashes on the first one it drops (8).
- **Saved**: nothing but each block's own channel, joined again on load.

Port: one server-wide list in `hooks/src/network.rs` of (channel, kind, dimension, place), kept by joins on load and leaves on removal, cleared when the world closes. A member whose chunk unloads is no longer listed or read, but its channel stays taken until it is removed. The rules above are pure Rust in `src/network.rs`. A sensor in another dimension is listed and read as long as its chunk is loaded.

### 2.2 Remote sensor
Two one-item slots: module card (0) and transmitter card (1). What a right-click does: 3.2. Of the module cards only the Proximity card goes in by a click; the others go in through the screen. Keeps channel, name (default "Sensor"), owner, cards, chosen probe and module type when saved. It has an operation mode field that changes nothing (`BlockSensor#updateReading` returns the last reading either way) and puffs redstone dust above it. Its post is tinted by channel and its tip by module.

#### 2.2.1 Sensor state and slots

`TileEntityComputerSensor`. It has no tick: everything happens on a slot change, a load or a call.

| Saved (original key) | Starts as | Changes when |
|---|---|---|
| cards (`Items`, slots 0 and 1) | empty | a slot changes |
| channel (`ChannelFreq`) | -1, none | transmitter put in: the card's channel, joined at once; taken out: left, then -1 |
| module type (`sensorType`) | 0 on a new sensor | module put in: its number; taken out: -1 |
| chosen probe (`activeSensor`) | 0 | module put in: 0; taken out: -1; the screen or a program |
| name (`sensorDesc`) | `Sensor` | the screen's name box |
| owner (`owner`) | none | set by the block, not here |
| `operationMode` | 0 | the block; no effect (2.2) |

- **Slots.** Limit 1 each, the inventory's limit is 1 too. Module slot: a module card that is not blank and not disabled. Transmitter slot: an encoded card, never a blank one. Swapping a transmitter card directly leaves the old channel and joins the new one.
- **On load** it joins its saved channel again. Range and target are not saved: they live on the module (Q4).
- **Automation.** A plain inventory with no side rules, so any side may put in and take out. The original checks cards only in the screen's slots: a pipe pushing anything else in fails on a cast (crash, fix: the same rules on every side).
- **Redstone**: neither reads nor gives any.
- **Answers without a module**: a reading gives `no card in slot`; an unknown card number `Error invoking card action.`; a disabled one `Card is disabled.`. The probe name is `No Sensor` when the type is 0 or less. The card and module names are `No Sensor Card` below 0; for 0 (a new sensor) they ask the registry for type 0, else `Unknown` (type 0 is `Blank Sensor Card`: 2.8.1).
- **Choosing a probe by name** ignores case and answers false for a name the module lacks. `getSensorReading2` with such a name gives `Probe '<name>' not found in Module.`
- Targets are looked up with the module's range when a probe is named. Without one the list is empty.
- `scanNeighbors`, `modActiveSensor` and the fixed range 2 serve only the dead screens.

### 2.3 Controller and its computer peripheral
One slot, for a transmitter card. Its channel is new, or read from an encoded card. Right-click with a blank card in hand writes the controller's channel to the **whole held stack**; with an encoded card, puts one in the slot and joins that channel. Its owner is whoever placed it.

As a peripheral it is type `SensorController`, attaches on every side, and rebuilds its sensor list on every call. A program names a sensor by the sensor's own name, so of two sensors with one name only one is reachable by name. Methods, in the original's order:

| Method | Arguments | Gives |
|---|---|---|
| `getConnectedComputers` | | how many computers are attached |
| `getAllReadings` | | every sensor's current reading, one flat list |
| `getSensorReading` | sensor, [fields...] | the active probe's reading |
| `getSensorNames` | | the names on this channel |
| `getSensorInfo` | sensor, [keys...] | 10 key and value pairs, or only the keys asked for: `cardType`, `name`, `shortName`, `activereading`, `activereadingid`, `distance`, `loc`, `probes`, `SensorRange`, `targetsByProbe` n, `fieldsByProbe` n |
| `getAvailableTargets` | sensor, probe | `name,x,y,z` strings |
| `setTarget` | sensor, target | true or false |
| `setSensorRange` | sensor, blocks | the range set |
| `getAvailableReadings` | sensor | the module's probes |
| `setReading` | sensor, probe | true or false |
| `getSensorReading2` | sensor, probe, target, [fields...] | sets probe and target, then reads |

Both reading calls hand the whole argument list to the module, which takes the first entry (the sensor's name) as a probe name and the rest as fields. What that finds is for the part pass (`BaseSensor#getReading`, `#getAvailableTargets`).

Readings are flat lists of name, value, name, value. Failures are strings, not Lua errors ("Sensor Not Found.", "Missing arguments", "no card in slot", "Card is disabled.", "No Available Targets.", "no results"); the Lua files test for them, so keep the words. `Distance` is the **squared** distance.

#### 2.3.1 Controller state, slot and channel

`TileEntitySensorController`. No tick.

| Saved (original key) | Starts as | Note |
|---|---|---|
| card (`Items`, slot 0) | empty | |
| channel (`ChannelFreq`) | -1, none | 0 or more is joined again on load |
| owner's name (`ownerName`) | none | the owner as a player object is **not** saved |

Not saved: the attached computers, and the sensor list, rebuilt from the channel at every call and when the screen opens.

- **Slot.** One transmitter card, blank or encoded. Putting one in or taking it out by hand in the screen does **not** change the channel: the buttons do. (Right-clicking the block with a card does: the block's part.)
- **New**: refused with a log line only when the network is full; else leaves its channel and takes the lowest free one.
- **Encode**: with a channel and a card in the slot, the card gets the channel and the controller's owner as its own. The controller keeps its channel.
- **Decode**: a card with a channel above 0 in the slot: leaves the old channel, joins the card's. A blank card: nothing.
- **SetOwner**: the player who pressed becomes owner, and the card in the slot gets that owner.
- **Look**: the channel is the block's channel state; `attached` is on while at least one computer is attached, on every side alike (the per-side test asks by the wrong key and always says no).
- **Automation and redstone** as 2.2.1: any side, one card, no redstone.
- **Screen left open** (dupe, fix): both containers say yes to every player for ever, so a screen stays usable far away and after its block is broken, with the cards still in it. Close it when the block is gone or 8 blocks away.
- **Null owner** (crash, fix; inferred from 1.2.5's save code, not tested): saving either block entity with no owner name set writes a null text.

#### 2.3.2 Controller method answers

What each method of 2.3 does with its arguments, beyond the table there. "Unknown" is a name no sensor on the channel has.

| Method | Too few arguments | Unknown sensor | Otherwise |
|---|---|---|---|
| `getConnectedComputers` | | | a number |
| `getAllReadings` | | | all readings in one flat list; a sensor that cannot read adds its one failure text, so the list may be odd |
| `getSensorReading` | `Missing arguments:Sensor` | `Sensor Not Found.` | the sensor's reading, given all the arguments |
| `getSensorNames` | | | nothing when there is none |
| `getSensorInfo` | `Missing argument:Sensor` | `Sensor Not Found.` | below |
| `getAvailableTargets` | `Missing arguments:Sensor` | `No Sensor Selected or no targets found` | nothing when there is no card, no probe named or no target |
| `setTarget` | `Missing arguments` | false | what the module answers |
| `setSensorRange` | `Missing arguments` | 0 | the range the module set |
| `getAvailableReadings` | `Missing arguments` | `No Readings found` (also without a card) | the probe names |
| `setReading` | `Missing arguments` | false | true or false |
| `getSensorReading2` | under 3: `Missing arguments:Sensor` | `Sensor Not Found.` | sets the probe, the target unless nil, then reads with all the arguments |

`getSensorInfo` with only a name gives ten pairs in this order: `cardType`, `Name`, `ShortName`, `ActiveReading`, `ActiveReadingID`, `Distance`, `SensorRange`, `xCoord`, `yCoord`, `zCoord`. With keys it gives, for each key, the key as typed and its value; keys ignore case; an unknown key's value is `no such reading.`. `loc` is `x,y,z`. `probes` is one text joined by commas. `targetsByProbe` and `fieldsByProbe` take the next argument as the probe's number, which is not echoed. Each is one text joined by commas (2.4.2).

`Distance` is squared, from the middle of the sensor to the **corner** (whole coordinates) of the controller: a sensor 3 blocks east at the same height gives 3.5 x 3.5 + 0.25 + 0.25 = 12.75.

Bugs to fix here:
- `setSensorRange` and the two `ByProbe` keys turn the argument into text and read it as a whole number. A Lua number most likely arrives as `5.0` (inferred), so only a quoted `"5"` works; the original's own `console_OLD` writes `"10"`. Accept both.
- `setReading` and `getAvailableReadings` look the name up before turning it into text, `getSensorReading` and `getSensorReading2` insist on a text: a sensor named `7` cannot be asked for as a number. Turn names into text in all of them.
- `detach` fails on a null when two computers were attached and both leave: the second stays counted for ever and the sides stay lit.
- The missing null checks for a sensor without a module card: section 8.

#### 2.3.3 Controller on the shared peripheral capability

The controller answers `rekkit_hooks::peripheral::PERIPHERAL` (the trait `Peripheral`), the same on all six faces:

| Trait call | Controller |
|---|---|
| `kind` | `SensorController` |
| `methods` | the 11 names of 2.3, in that order |
| `call` | 2.3.2. Rebuild the sensor list first. Failures go in `Reply::values` as text, never in `Reply::error` |
| `mounts` | one read-only `Mount` for each file: `rom/help/ccSensors`, `rom/apis/sensors`, `rom/apis/sensorsUI`, `rom/apis/sensorsData`, and `ccSensors/<program>` for each of 2.10's ten programs (a `Mount` is a file, so a folder is its files). Port: our ComputerCraft lends files under `rom/` only, so the programs are at `rom/programs/ccSensors/<program>`, where the shell finds them as `ccSensors/<program>`; the help and the APIs keep the paths above |
| `attached` | remember the caller's id and the tick. A computer unheard of for a few ticks is detached. The count is `getConnectedComputers`; from 0 to 1 and back sets the block's `attached` state |

Values used: text, number, boolean, nil. No tables in either direction: a module's `ByProbe` answers are texts too (2.4.2). Nothing is asked of the computer besides these: no events, no writable folder, no side name.

### 2.4 Reading engine
Each module has a list of probes; probe 0 is mostly `TargetInfo` (name, type, coordinates). Each probe has a filter of block entity classes (optionally with a condition on a field, such as the engine kind) and a default field list. Targets are the matching block entities in a cube around the sensor, sensor excluded, half-width clamped to 1..10. A reading walks the field list on each target, by reflection; a name starting with `:` is computed by the module. The port needs a table per target mod instead: probe, block ids, field name, where our port keeps the value (9.2).

Range and chosen target live on the **module**, one object per card type, so every sensor with that card shares them (Q4).

#### 2.4.1 Targets

- **Way of looking**, per module: block entities (most), entities (Proximity), or one made-up target at the sensor's own place (World).
- **Block entities**: a cube of half-width range, clamped to 1..10, walked by y, then x, then z, each from low to high; the sensor's own place is skipped, heights outside the world too. That order is the order of every list and reading. Without a probe named, the range is 2.
- **Entities**: all in the box from (x - range) to (x + range) on each axis, from the sensor's **corner**, not its middle. No clamp, and no filter by probe: items and arrows are listed too.
- **By probe name**, ignoring case. An unknown name means probe 0, no error.
- **Text form**: `name,x,y,z`, name first, or the type when there is no name. That is what `getAvailableTargets` gives and `setTarget` takes. The name of a block target is its block's name (inferred), of an entity its class, of a living one its translated name, of a player the username. The port gives the id's path (`chest`, `nuclear_reactor`, `pig`), a player's name as it is, and as `type` the full id. It reads the text from the right, so a comma in a name does no harm.
- **`TargetInfo` answers** five pairs for the **first** target only: `name`, `type`, `xCoord`, `yCoord`, `zCoord`. Entity places are cut to whole numbers towards zero.
- **Chosen target**: `setTarget` always answers true. The original finds what stands at that place then and keeps the object, also when it is gone later. The port keeps the text and looks again at each reading.
- **Text that is no target** (not four parts): the original keeps an empty target and every later reading fails on a null (crash). Port: it clears the choice and still answers true. Nothing at the place: the reading is `No Available Targets.`.
- A port must never load a chunk to look: unloaded places have no targets.

#### 2.4.2 Reading

The answer is one flat list, key, value, key, value. Several targets follow each other with no name or mark between them.

1. Targets: the chosen one, else those of the probe named by the first argument.
2. Probe 0: the five pairs of the first target.
3. Another probe: for each target, the fields asked for, else the probe's own list.
4. An empty search: `no results` (nothing at all for the Inventory card). A chosen place with nothing there: `No Available Targets.` (2.4.1). A probe number out of range: `Invalid Reading Id`.

**Values**: whole numbers, decimals, true/false and text as they are, anything else as text. A field the target lacks is left out, key and all, in the plain case; a missing value inside a dotted path (`engine.heat`) leaves the key without its value, which shifts everything after it. The port leaves out both. A null plain field crashes; the port leaves it out.

**An item** is `<count>*<name>@<damage>`. The port's name is the full id (`5*minecraft:stone@0`), where the original has its `item.` key; our own Lua files expect ours.

**The whole argument list.** The controller hands all of a call's arguments to the module, the sensor's name first:

| Call | What the original makes of it | Port |
|---|---|---|
| `getSensorReading(sensor, ...)` | the sensor's name is taken as a probe name, which is unknown, so targets come from probe 0 while the fields come from the chosen probe. Arguments after the name are field names (a text filter in 2.5.2) | targets of the chosen probe; the rest the same |
| `getSensorReading2(sensor, probe, target, ...)` | sets the probe, looks for an **entity** in a box of no size at the target (crash when there is none, so for every block), then takes probe and target as field names: only the World card ever answers | sets probe and target (nil leaves the target), field names start at the fourth argument |
| `getAvailableTargets(sensor, probe)` | the targets of that probe, at the module's range | the same |
| `targetsByProbe n`, `fieldsByProbe n` in `getSensorInfo` | one text: the probe's class list or field list, joined by commas; empty when n is out of range | block ids, and the fields as below; one text, never a list |

- A number as probe is meant to be its index, but Lua's numbers are not whole in the original and fall back to probe 0. The port takes them as the index.
- `setSensorRange` counts for every card with a range, Inventory too (the original's Inventory card always looks 2 far). It stores any whole number and answers it back, 50 as 50; only the look is clamped to 1..10. Zero and less look 1 far.
- Names as `getSensorInfo` gives them: 2.8.1.

### 2.5 World, Inventory and Proximity modules

| Module | Range | Probes |
|---|---|---|
| World | none | `WorldProbe` (sea level, animals, mobs, players), `AreaProbe` (light, rain strength, raining, daytime, thunder, column height), `BiomeProbe` (name, temperature, rainfall, snow, spawn chance, high humidity) |
| Inventory | 2 | `TargetInfo`, `InventoryInfo`, `InventoryContent`, on any container |
| Proximity | 10 | `TargetInfo`, `LivingEntities`, `Players`, `Animals` |

`WorldProbe` always says sea level 63 (0 in one world type, probably superflat: `vx.c`). `BiomeProbe` looks the biome up with x and **y** where x and z belong (Q5). The Proximity card also reads when it is right-clicked in the hand, but throws the result away: no visible effect.

#### 2.5.1 World probes

Arguments change nothing. The keys given differ a little from the module's own field list; these are the ones a program gets, in order.

| Probe | Keys | Value |
|---|---|---|
| `WorldProbe` | `SeaLevel` | 63, or 0 in a superflat world (inferred). The port reads the level's own |
| | `AnimalCount`, `MobCount`, `PlayerCount` | loaded animals, hostile mobs (inferred), players in the dimension; the port leaves out the dead ones that a chunk too far to tick still holds |
| `AreaProbe` | `LightLevel` | 0 to 15 at the sensor's own block |
| | `RainStrength` | 0 to 1 |
| | `isRaining`, `isDaytime`, `isThunderStorm` | true or false |
| | `SensorHeight` | the height of the column's top (inferred), **not** the sensor's |
| `BiomeProbe` | `BiomeName`, `BiomeTemperature`, `BiomeRainfall`, `hasSnow`, `CreatureSpawnChance`, `isHighHumidity` | of the biome (column: Q5). High humidity is rainfall above 0.85 in 1.2.5 (inferred) |

The targets are `World`, `Area` and `Biome` at the sensor's place. `BiomeName` is the id's path in the port.

#### 2.5.2 Inventory probes

On every container block but remote sensors.

- `InventoryInfo`: `EmptySlots`, `UsedSlots`, `Size`, `TotalItems` (the sum of all counts), per container in the order of 2.4.1. Any field name asked for crashes the original; the port gives just those.
- `InventoryContent`: for each full slot its number from 0, then the item text of 2.4.2. Slot numbers start again with each container. Names asked for keep only items of exactly that name.
- **Double chest**: read as one of 54 slots, named `LargeChest` with the place of the half found first. Meant to be listed once; with the partner to the east it is listed twice (Q10). The chest found first always comes first, so its slots can be in the wrong half's order.

#### 2.5.3 Proximity probes

| Probe | For each entity in the box | Keys in order |
|---|---|---|
| `LivingEntities` | living ones | `name`, for players `level`, `type`, `health`, `maxhealth`, `distance`, `id` |
| `Players` | players | `name`, `level`, `type` (`Player`), `health`, `maxhealth`, `distance`, `id`, `ArmorValue`, `heldItem` |
| `Animals` | everything | `type` = `bla`: never finished (Q10) |

- `distance` is rounded to a whole number, from the entity to the sensor's corner. `id` is the entity's number, `level` the player's experience level, health in half hearts.
- `heldItem` is the item's name alone, without count or damage (the full id in the port). With an empty hand it fails and leaves the key without a value. Port: an empty text.
- `Animals` was to give `type` and `name`, by its own field list.
- The range 10 cannot be made larger for blocks, but for entities nothing clamps it: `setSensorRange` with a huge number scans the world (load guard: the port clamps to 10, and the setting of 2.12).

### 2.6 Modules for ported mods

| Module | Range | Probes after `TargetInfo` | Our port |
|---|---|---|---|
| Buildcraft | 2 | `CombustionEngine`, `SteamEngine`, `RedstoneEngine`, `Quarry`, `MiningWell`, `Refinery`, `LiquidTank`, `Filler`, `Builder`, `Pump` | `mods/buildrust` |
| IndustrialCraft2 | 10 | `Reactor`, `EUStorage`, `WirelessEUStorage`, `ReactorContent` | `mods/inrustrialcraft_2` |
| RedPower2 | 2 | `BatteryBox`, `Furnace`, `DiskDrive`, `Monitor`, `CPU`, `IOX`, `FrameMotor` | `mods/rustpower_2` |
| EquivalentExchange | 2 | `Collector`, `Furnace`, `AntiMatterRelay`, `Condenser` | `mods/equivalent_rust_2` |

`TargetInfo` lists **every** block entity in range, except with EquivalentExchange, where it lists that mod's collectors, furnaces and condenser, not the relays. `WirelessEUStorage` is for the Wireless Storage add-on, which is not in the pack: it finds nothing. The keys below are what a program gets, spelling mistakes and all. "Kept as" is what our port has today (9.2); "none" is left out until 9.2's capability exists.

#### 2.6.1 Buildcraft fields

| Probe | Block of ours | Keys |
|---|---|---|
| `CombustionEngine` | `buildrust:engine_iron` | `isRedstonePowered`, `lastPower`, `engine.energy`, `engine.maxEnergy`, `engine.maxEnergyExtracted`, `engine.heat`, `engine.MAX_HEAT`, `engine.energyStage`, `engine.penatlyCooling`, `engine.liquidQty`, `engine.MAX_LIQUID`, `engine.liquidId`, `engine.coolantQty`, `engine.COOLANT_THRESHOLD`, `engine.coolantId`, `engine.burnTime`, `totalBurnTime` |
| `SteamEngine` | `engine_stone` | `isRedstonePowered`, `lastPower`, `engine.energy`, `engine.maxEnergy`, `engine.maxEnergyExtracted`, `engine.energyStage`, `engine.progress`, `engine.burnTime`, `engine.totalBurnTime` |
| `RedstoneEngine` | `engine_wood` | as `SteamEngine` without the two burn times |
| `Quarry`, `MiningWell` | `quarry`, `mining_well` | `speed`, `headPosX`, `headPosY`, `headPosZ`, `MAX_ENERGY`, `inProcess` (the well lacks the head) |
| `Refinery` | `refinery` | `LIQUID_PER_SLOT`, `liquidId`, `quantity`, `isActive` |
| `LiquidTank` | `tank` | `stored`, `liquidId`, `tankcapacity` |
| `Filler` | `filler` | `currentPatternId`, `done` |
| `Builder` | `builder` | `done`, `builderRobot.wait`, `builderRobot.destX`, `.destY`, `.destZ`, `bluePrintBuilder.bluePrint.name`, `.author`, `.version` |
| `Pump` | `pump` | `tubeY`, `aimY`, `liquidId` |

- `totalBurnTime` of a combustion engine is the burn time of a bucket of its fuel divided by 1000, whole; 0 without fuel. The original remembers the last fuel on the module, so with several engines one can get another's (fix: each its own).
- **Kept as**: the engines' `state` has `energy`, `heat`, `progress`, `burn_time`, `total_burn_time`, `penalty`, `output`, `active`, `shown`; `MAX_HEAT` 100000. The pump's has `tube`, `aim_y`, `tank`. The quarry's has `head` and `in_process`, the filler's `pattern` and `done`, the builder's `done`. Tanks: the block's fluids, by the game's own fluid capability. A liquid id is the fluid's id as text. The refinery's `liquidId` and `quantity` sit on its tanks, not on the machine that is asked, so they are left out as in the original. None: the robot, the blueprint's author and version, the well's `inProcess`.

#### 2.6.2 IndustrialCraft2 fields

| Probe | Block of ours | Keys | Kept as |
|---|---|---|---|
| `Reactor` | `inrustrialcraft_2:nuclear_reactor` | `heat`, `maxheat`, `output`, `lastOutput`, `addedToEnergyNet`, `size` | `state`: `heat`, `max_heat`, `output`. `size`: count the `reactor_chamber` blocks. None: `lastOutput`; the net flag is true while loaded |
| `EUStorage` | `batbox`, `mfe`, `mfsu` | `tier`, `maxStorage`, `energy`, `output`, `redstoneMode`, `addedToEnergyNet` | `state`: `energy`, `mode`. Tier, capacity and output by block: 1, 40000, 32; 2, 600000, 128; 3, 10000000, 512 |
| `ReactorContent` | `nuclear_reactor` | for each full slot `x,y`, then the item text | the block's items, slot = y x 9 + x |

- `size` is the number of **chambers** in the 26 blocks around the reactor, 0 to 6, not its columns, which are that plus 3. `ReactorContent` walks columns 0 to size + 2, in each rows 0 to 5.
- `maxheat`: whether the original's reactor has a field of that spelling was not checked; the module holds an unused sum, chambers x 1000 + 10000, which its reactor dashboard also uses (Q10). The port gives the reactor's true limit.

#### 2.6.3 RedPower2 fields

| Probe | Block of ours | Keys | Kept as |
|---|---|---|---|
| `BatteryBox` | `rustpower_2:battery_box` | `Charge`, `Storage`, `ConMask`, `Powered` | `charge`, `stored`; none: the last two |
| `Furnace` | `alloy_furnace`, `blulectric_furnace`, `blulectric_alloy_furnace` | `cooktime`, `Active`, `burntime`, `totalburn` | `cook`; the block's lit state; the solid-fuel furnace's burn times |
| `DiskDrive` | `disk_drive` | `hasDisk`, `Active`, `accessTime`, `sector` | slot 0 full; `act`, `actime`, `sect` |
| `Monitor` | `display` | `cursX`, `cursY`, `cursMode`, `kbpos` | `cx`, `cy`, `cm`, `kbp` |
| `CPU` | `cpu` | `isRunning`, `sliceCycles`, `totalMemory` | `cyc`; `isRunning` as `Cpu::running`; memory below |
| `IOX` | `io_expander` | `WBuf`, `RBuf` | `wb`, `rb` |
| `FrameMotor` | `frame_motor` | `MoveDir`, `MovePos`, `Powered`, `Active`, `Charged`, `LinkSize` | its powered byte; none: the rest |

`totalMemory` is 8192 and 8192 more for each backplane in the unbroken row behind the processor: a memory module always, a bare one only while the processor runs. This port keeps its values as texts right in the block entity's data, not in a `state`.

#### 2.6.4 EquivalentExchange fields

| Probe | Block of ours | Keys | Kept as (`state`) |
|---|---|---|---|
| `Collector` | `equivalent_rust_2:energy_collector_mk1` to `mk3` | `woftFactor`, `accumulate`, `currentSunStatus`, `collectorSunTime`, `currentFuelProgress`, `isUsingPower`, `player`, `pullingPower`, `kleinProgressScaled`, `kleinPoints` | `time_factor`, `accumulate`, `sun_status`, `sun_time`, `using_power` |
| `Furnace` | `dark_matter_furnace`, `red_matter_furnace` | `woftFactor`, `player`, `pullingPower`, `furnaceBurnTime`, `currentItemBurnTime`, `furnaceCookTime` | `burn_time`, `current_burn`, `cook_time` |
| `AntiMatterRelay` | `antimatter_relay_mk1` to `mk3` | `pullingPower`, `player`, `relayEnergyScaled`, `klein`, `accumulate`, `woftFactor`, `in`, `isSending`, `burnTimeRemainingScaled`, `cookProgressScaled` | `scaled_energy`, `time_factor` |
| `Condenser` | `energy_condenser` | `scaledEnergy`, `eternalDensity`, `condenseOn`, `initialized`, `displayEnergy`, `currentItemProgress`, `attractionOn`, `scaledEnergy` again, `pullingPower`, `player` | `scaled_energy` |

`player` is the watching player as an object text: leave it out. `scaledEnergy` is given once in the port. The other keys have no value in our port today.

### 2.7 Modules for mods the pack lacks
Forustry (7 machine probes), APS (Advanced Power Systems, 9) and TC2 (Thaumcraft 2, 16). In Tekkit their mods are missing, so the cards exist, have names and recipes, but are **disabled**: the slot refuses them and a right-click on the sensor does not put them in either (3.2). One that got in another way reads "Card is disabled.". That is what the port does (Q6 for Forustry).

Not ported, listed for the record: **APS** (`aps.*`: fusion generator, powered furnace, solar collector and reflector, energy store and director, extractor, magmafier, grinder) and **TC2** (`thaumcraft.*`: filter, conduit valve, crucible, purifier, generator, arcane furnace, crystalizer, bore, two infusers, researcher, enchanter, darkness generator, condenser, duplicator, repairer). Their blocks exist in no port of ours, so there is nothing to read. The never registered ComputerCraft module (monitor, modem, disk drive, turtle) stays dead.

**Forustry**, should Q6 enable it (range 2, `mods/forestry`):

| Probe | Machine | Keys |
|---|---|---|
| `EngineCopper`, `EngineTin`, `EngineBronze` | `engine_peat`, `engine_electric`, `engine_biogas` | `stagePiston`, `pistonSpeedServer`, `engine.maxEnergy`, `.maxEnergyExtracted`, `.storedEnergy`, `.heat`, `.maxHeat`, `.progress`; copper `.fuelItemId`, `.burnTime`, `.ashProduction`, `.ashForItem`; tin `.isAddedToEnergyNet`, `.energyStored`; bronze `.burnTime`, `.totalTime`, `.shutdown`, `.fuelTank.*`, `.heatingTank.*` |
| `Planter`, `Harvester` | the farm blocks / `harvester_*` | `machine.isCleared`, `isUnbroken`; `isFinished`, `productSlot1`, `windfallSlot1` |
| `Carpenter`, `Fermenter` | `carpenter`, `fermenter` | `machine.consumeRecipe`, `.packageTime`, `.totalTime`, `.currentRecipe.packagingTime`; `machine.canInputSlot`, `.canOutputSlot` |

The two tank rows were three levels deep and the original reads only two, so it gives the tank object's text; the last bronze key repeats the fuel tank where the heating tank was meant.

### 2.8 Card registry and the add-on API
At most 15 module types, numbered from the settings file. `CardAPI#addSensorCard` lets another mod add one with a recipe; no mod in any pack does.

#### 2.8.1 Registry details

- Types 1 to 10 are registered always, 11 (Magic) only with `reflect`. When a module's mod is absent the card keeps its name and recipe but is disabled.
- **Type 0**, a new sensor, is the blank card: card name `Blank Sensor Card`, no module, never disabled. So a new sensor's `getSensorInfo` says `cardType` `Blank Sensor Card`; its module name is the same, its short name crashes on the missing module (port: `No Sensor Card`).
- A type below 0 or exactly 16 crashes, above 16 gives the blank card, an unused one from 1 to 15 gives nothing and reads `Unknown`. The port's list is fixed, so only 0 and 1 to 11 exist.
- `cardType` is the module's full name, `ShortName` its short one:

| No. | Full name | Short | Needs |
|---|---|---|---|
| 1 | `World SensorModule` | `World` | |
| 2 | `Inventory SensorModule` | `INV` | |
| 3 | `BuildCraft SensorModule` | `BC` | BuildCraft |
| 4 | `IndustrialCraft2 SensorModule` | `IC2` | IndustrialCraft 2 |
| 5 | `Forustry SensorModule` | `Forustry` | Forustry |
| 6 | `RedPower2 SensorModule` | `RP2` | RedPower 2 machines |
| 7 | `EquivalentExchange SensorModule` | `EE` | Equivalent Exchange 2 |
| 8 | `Advanced Power Systems SensorModule` | `APS` | APS |
| 9 | `Thaumcraft2 SensorModule` | `TC2` | Thaumcraft 2 |
| 10 | `Proximity SensorModule` | `Prox` | |
| 11 | `Reflect SensorModule` | `Reflect` | `reflect` |

- **Add-on API**: both public ways (`API`, `CardAPI`) look the method up wrongly and always fail, so no add-on card ever worked through them; only code calling the mod's inner classes could. Not ported. A new module in the port is one more row and one file.

### 2.9 Block screens
Both 256 x 256 with the player's hotbar only, at (48, 220), and no shift-click. Text colour 2985778, selected 1854749. Layouts, keys and buttons: 2.9.1 and 2.9.2.
- **Remote sensor** (1254): slots module (36, 186), transmitter (10, 186); name box (70, 186, 100 x 16, 16 characters) saved on close. Left the probes, right the results. Up/Down choose the probe, Left/Right the target, Page Up/Down scroll; a help list shows first.
- **Controller** (1255): slot transmitter (10, 186); pages Help, Info, Sensors; one button that is New (no channel, no encoded card), Decode (no channel, encoded card in slot) or Encode (channel, blank card in slot), and SetOwner, enabled for the owner.

#### 2.9.1 Remote sensor screen

`GuiSensorsBase`, picture `ccSensors/gui/gui_term256b2.png`, all 256 x 256: a black screen in a grey frame, two card slots under it, the hotbar below. All positions from the top left. Green is `#8AE699` for lines and the selected row's bar, `#2D8F32` for text, `#1C4D1D` for selected text.

- **Lines**: level from (10, 20) to (246, 20); upright from (100, 42) to (100, 176).
- **Title**, centred on x 128 at y 12: `Remote Sensor`, with a module `Remote Sensor: <module's short name>`. With a target chosen, `Target:<name>` centred at y 24.
- **Left list**: probe names from (10, 40), 12 apart, at most 11 rows. The chosen one has a bar from (8, 38 + 12 row) to (100, 50 + 12 row). Before a module was seen: one row `No card in slot`. A list once read stays after the card is taken out, until the screen is opened again (harmless; the port may clear it).
- **Right side**, x 110, from y 40, 12 apart:
  - first the help: `Console Help`, `------------`, `UP/DOWN`, `Select probe`, `RIGHT/LEFT`, `Switch target`, `PGUP/PGDOWN`, `Scroll results`; any arrow key removes it;
  - after choosing a probe: `Targets:<count>` at y 52 (`Targets:None` before any look);
  - after choosing a target: the reading, one `name:value` a row, at most 11 rows.
- **Name box** at (70, 186), 100 x 16, at most 16 characters, holding the name. A click in it gives it the keys (arrows too); Enter gives them back; Escape while it has them does not close the screen. Closing the screen saves the trimmed name unless empty.

| Key | Does |
|---|---|
| Up, Down | previous or next probe, round the ends; the list scrolls past 11. Sets the sensor's probe, looks for its targets, forgets the target and the reading |
| Right, Left | next or previous target, stopping at the ends (the first Right picks the first). Sets the target and reads the probe on it |
| Page Down, Page Up | the reading one row down or up. Down moves while (rows passed + 10) is less than the rows, counting two for each row passed: a reading of 11 rows, which fits, still moves one, and from 14 rows the last ones are never reached |

The mouse does nothing but the name box and the slots. No buttons, no gauges, no shift-click, the game does not pause. The original does all this on the client; the port asks the server and shows its answer (2.13.1).

#### 2.9.2 Controller screen

`GUISensorCtrl`, picture `ccSensors/gui/gui_term256b1.png` (the same with one slot). Lines, list, colours and rows as 2.9.1.

- **Title** at y 12: `Sensor Controller`; with a card in the slot `Sensor Controller (Channel:<channel>)`.
- **Left list**: `Help`, `Info`, `Sensors`; Up and Down choose, round the ends. Page Up, Page Down, Left and Right do nothing.
- **Help**: the same eight lines as the sensor's.
- **Info**: `Connected Sensors:<count>`, `Owner:<name>`, `Channel:<channel>` or `Channel:Not Set`.
- **Sensors**: the names on the channel, one a row, or `No connected Sensors`.
- Channels are shown with a decimal (`1.0`), and `-1.0` in the title when there is a card but no channel.

| Button | Place, all 80 x 20 | Seen when |
|---|---|---|
| `New` | (76, 186) | no channel, and the slot is empty or holds a blank card |
| `Decode` | (76, 186) | no channel, encoded card in the slot |
| `Encode` | (76, 186) | a channel, blank card in the slot |
| `SetOwner` | (166, 186) | always; live only for the owner, until pressed once |

With a channel and an encoded or no card, no channel button shows: a controller cannot change its channel here once it has one. `SetOwner` compares with the owner as a player object, which is not saved: after a reload it is dead for everybody. As only the owner may press it, all it does is put the owner on the card in the slot.

### 2.10 Lua programs, APIs and help
On attach the controller mounts, read only: `rom/help/ccSensors`, `/ccSensors` (programs `console`, `console_OLD`, `dash_bcengine`, `dash_multiEngine`, `dash_reactor`, `getProbes`, `getReading`, `getSensors`, `getTargets`, `test4`), and the APIs `rom/apis/sensors`, `rom/apis/sensorsUI`, `rom/apis/sensorsData`. `console` is the program the player is told to run; it draws dashboards on an attached monitor and saves them. The files have no licence: write our own with the same names, functions and screens.

The port's files lie in `mods/ccrustsensors/hooks/lua/`, one per mount, compiled in with `include_str!`: 14 files (3 APIs, 10 programs, 1 help). Of the loose `help.txt`, `help/help.txt` and `help/sensorCards.txt` one help text is made. Lua 5.1 with only what ComputerCraft 1.3 has; plain text drawing, no colours, no rednet, no redstone.

Shared by all: a controller is a peripheral of type `SensorController`; keys 200 up, 208 down, 28 Enter, 57 Space; kept files in `/localdata/ccSensors` (`dash.state`, `dash.lock`), on the computer's own disk. A program without a controller, target or sensor says so in one line and ends, where the originals crash or loop.

#### 2.10.1 The sensors API

`side` is the controller's side, `sensor` its name; each calls the controller method of 2.3 in brackets. "Map" turns the flat list into key = value, "list" keeps it.

| Function | Gives |
|---|---|
| `getVersion()` | the text `0.2` |
| `getPeripherals()` | type = side for all six sides, `SensorController` under `sensor`, a modem under `modem`, a monitor under `mon` (the original looks for `mon` as the type and misses it; give both `mon` and `monitor`) |
| `getController()` | the controller's side, or `none`; of several, the last of left, right, back, front, bottom, top |
| `tabtodict(t)`, `rIterator(t)` | flat list to map; walk a flat list by pairs |
| `getSensors(side)` | list of names (`getSensorNames`) |
| `getSensorInfo(side, sensor, ...)`, `getSensorInfoAsTable` | map, list (`getSensorInfo`, the rest are keys) |
| `getProbes(side, sensor)` | list of names, from the `probes` key |
| `getAvailableReadings(side, sensor)` | list (`getAvailableReadings`) |
| `getAvailableTargets(side, sensor)`, `getAvailableTargetsforProbe(side, sensor, probe)` | list (`getAvailableTargets`); `...forProbe2` cuts each to its first run of letters |
| `getReading(side, sensor, ...)`, `getReadingAsTable` | map, list (`getSensorReading`) |
| `getReading2(side, sensor, probe, target, ...)`, also as `getSensorReadingAsDict2` | map (`getSensorReading2`) |
| `getSensorReadingAsDict(side, sensor, target, reading, ...)`, `getSensorReadingAsTable` | `setTarget`, `setReading`, then a reading: map, list. Mind the order: target before probe |
| `setTarget(side, sensor, target)`, `setSensorRange(side, sensor, range)` | the method's answer |
| `setActiveReading(side, sensor, reading)` | list of `setReading`'s answer |
| `getItemInfo(name, content)` | count and damage, summed over the item texts of that name |
| `getItemsInfo(names, content)` | `total` = number of texts, and for each name asked `qty` and `dmg` (damage once a text), zeros when absent |

`getItemsInfo` knows display names for the reactor's things: `Coolant Cell`, `Integrated Heat Disperser`, `Integrated Reactor Plating`, `Uranium Cell`, `Ice`, `Water Bucket`, `Bucket`. In the port they stand for our item ids. An empty content gives zeros (the original fails).

#### 2.10.2 The sensorsUI API

Screen size from `term.getSize()`.

| Function | Does |
|---|---|
| `pause(text)`, `pausePaged(text)`, `printPaged(text)` | write, wait for an event and give it back; at the last row but one ask for Space (new page) or Enter (one line); print and do so |
| `selectOpt(options, title)` | a menu: `MENU:title` in row 5, options from row 8, the current one in `<- ->`, up and down go round, Enter or Space gives option and number |
| `printm(monitor, text)` | on the monitor, or here for `none` |
| `writeAt(x, y, text)`, `writeTop(text, pos)`, `writeBottom(text, pos)`, `writeMid(text, y)` | at a place; first or last row, pos 1 left, 2 middle, 3 right; centred in a row (broken in the original) |
| `clearArea(x1, y1, x2, y2)`, `vr(x, y, size)`, `hr(y)` | blanks; a line of `\|`; a full row of `-` |
| `checkbox(x, y, label, value)` | `[x] label` or `[ ] label` |
| `hRadio(x, y, label, value, choices)`, `vRadio` | the choices in a row (`label : a [b] c `) or a column, the current one in brackets |
| `hBar(x, y, size, label, value, max)` | label, from column 17 `[`, `#` for each full part, `.` for a rest, `]` and the percent to one decimal. Below 0 is 0; max 0 is 0% (the original divides by zero) |
| `vBar(x, y, size, label, value, max)` | upright: the label in row y (right-aligned to 6), a base line over it, then one row for each part, starting one column further right, size at most y - 3; the top full part says `== n%`, with none full no row does |
| `round(value, decimals)`, `split(text, separators)` | half up; drops empty parts, default `:` |
| `getMonitor()` | side and handle, or `none`, `none`; of several the first of top, bottom, front, back, right, left |
| `mkDataDir()`, `isLock(name)`, `setLock(name)`, `unsetLock(name)` | the folder; `<name>.lock` in it |
| `saveDashboard(a, b, c)`, `loadDashboard()` | three lines in `dash.state`; without a file `Sensor`, `none`, `none` |
| `dualRun(f1, f2, side1, side2)` | two programs at once, each on its own screen, until both end |
| `dashboard()` | while the lock `dash` is there: every second the saved sensor's reading as a table |

#### 2.10.3 The sensorsData API

Static tables that say, for a probe's field, its label, its key and the key of its maximum: `getProbe(module, probe)` for `bc`, `ic2`, `rp2`, `forustry`, `ee` (missing in the original though its table is there), `bc(probe, reading)`, and `get(module)` (only `bc` there; give all).
- **bc**: `CombustionEngine` active, startdelay, stage (`Blue`, `Green`, `Yellow`, `Red`), energy, heat, fuel, coolant, burn; `SteamEngine` active, stage, energy, burn; `RedstoneEngine` active, stage, energy.
- **ic2**: `reactor` heat, energy (`output`), connected, size (of 6); `eustorage` storage, energy (`redstoneMode`), connected.
<<<<<<< HEAD
- **rp2**: `batterybox` energy, isPowered; `furnace` burn, active. **forustry**: `engine` energy, heat, progress; `engineCopper` fuel, ash; `engineTin` isConnected, EUenergy; `engineBronze` burn, isShutdown, fuel, heating. **ee**: all four have owner; `collector` woft, sun, accumulate, power, progress, klein; `furnace` woft, power, burn; `relay` woft, power, klein, energy, accumulate, burn; `condenser` energy, power, progress, eternalDensity, condenseOn, initialized, attractionOn.
=======
- **rp2**: `batterybox` energy, isPowered; `furnace` burn, active. **forestry**: `engine` energy, heat, progress; `engineCopper` fuel, ash; `engineTin` isConnected, EUenergy; `engineBronze` burn, isShutdown, fuel, heating. **ee**: all four have owner; `collector` woft, sun, accumulate, power, progress, klein; `furnace` woft, power, burn; `relay` woft, power, klein, energy, accumulate, burn; `condenser` energy, power, progress, eternalDensity, condenseOn, initialized, attractionOn.
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

Keys and maxima are those of 2.6 and 2.7; labels are free, except where 2.10.5 names them. An entry's own names are part of the API: `label`, `val`, `maxval`, `info` (the stage's four names, or the key of a related field) and `val2` (the battery box's energy: `Charge` and `Storage`; the relay's burn). In **ee**, power has `using`, `pulling` or `sending` instead of `val`, klein also `progress`, the condenser's energy also `display`. A key our readings lack (`player`, a tank's parts) stays in the table and is simply not in the answer.

#### 2.10.4 console

For the 51 x 19 screen; no arguments. Title in the middle of row 1: `ccSensors Console Program v3`.
- **Menu** box, columns 1 to 21, rows 2 to 11: `Select Sensor`, `Select Probe`, `Select Target`, `getReading`, `quit` in rows 4 to 8, a `*` before the current one. Up, down, Enter or Space. The last row explains the current line. Probe needs a sensor, target and reading need a probe; what is not ready is skipped.
- **State** box, rows 13 to 18: `Sensor:`, `Probe :`, `Target:`, cut to 12 characters. Every change is saved with `saveDashboard`, and shown again at the next start when all three were chosen.
- **Right side**, from column 24: the list to choose from (`Available Sensors`, `Available Probes`, `Available Targets`, each with `:count`), or `Readings:` with a line `key:value` each. No target found: `No Relevant targets found!`.
- After a choice the menu moves on one line. A new sensor clears probe and target, a new probe the target. It waits for keys only: no refresh by itself. `quit` ends it with the cursor in the last row.

`console_OLD`: the same work by `selectOpt` menus, one question at a time, with corner texts (`Attached:`, `Sensor:`, `target:`, `Active Reading:`). It alone has **Big Screen**: with a monitor it saves the choice, sets the lock and runs `dashboard()` on the monitor beside the menu (`dualRun`); switched off or on quitting the lock goes. The two consoles write the three lines in another order; the port uses sensor, probe, target in both. Without a controller the original asks for ever; the port says `Can't find attached SensorController.` and ends.

#### 2.10.5 Dashboards

All three redraw every 2 seconds by a timer, end with Enter or Space (`Press Spacebar to exit` in the last row), and turn a small spinner after the title. Terminal only: their monitor code is switched off.

- **`dash_bcengine [sensor]`** (default `Sensor`): the first `CombustionEngine` target. Title `Combustion Engine Console`, checkbox `Active` at the right, bars `Energy` (row 4, 10 long), `Heat` (row 5), `Burn Progress` (row 6), `Status` in row 10 with the four stages, upright bars `Fuel` and `Coolant` at the right.
- **`dash_multiEngine`**: sensor `Sensor`, an upright `Energy` bar for each `CombustionEngine` target, 7 columns apart. The original fails at its first refresh (leftover code); the port refreshes.
- **`dash_reactor [sensor]`**: the first `Reactor` and all `EUStorage` targets. Title `Reactor Dashboard`, `Chambers` 1 to 6 at the right, row 3 `EU output : n`, row 4 bar `Hull Temperature` = heat of (chambers x 1000 + 10000), rows 7 to 9 bars `Coolant Cells`, `Heat Dispersers`, `Reactor Plating`, each (count x 10000 - damage) of count x 10000, rows 10 and 11 the count of water buckets and ice with their change since the last redraw, from row 14 `EU Storage` with a bar `MFSU-n` each, and an upright `Fuel` bar of the uranium cells by the same sum. The port clears each row before it draws.

#### 2.10.6 Small programs and help

- `getSensors`: `number:name` a line. `getProbes [sensor]`: `Sensor:<name>` and its probes, for one or all sensors, or `Can't get probe data`. These and the next two stop at each full screen (`printPaged`).
- `getTargets [sensor] [probe]`: for each probe but `TargetInfo` with targets, `[Probe:p] [Available Targets:n]` and the targets, 2 in (port: a `Sensor:<name>` line before, because it lists every sensor when none is named). `getReading sensor [probe]`: `[Sensor:s] [probe:p]`, `  [Target:t]` and `key:value` lines 4 in; without arguments `Syntax: getReading sensor [probe]`.
- `test4`: the author's scratch program (one steam engine's energy and burn time at a fixed place). Kept by name: the port's reads the first `SteamEngine` target of `Sensor`.
- **Help** (`help ccSensors`): what is needed (controller, sensor, blank transmitter card, one module card), the five steps (controller beside a computer; open it and take a channel; encode the blank card; put card and module in the sensor; run `ccSensors/console` — the original names a program that is not there), the default ranges, and what each card reads. Say what is true in the port, not the original's "not out yet".

### 2.11 SensorNet screen and key
Key `;` ("Open SensorNet") opens a list of the channels: each `Vacant`, `Not Used` or its number of controllers and sensors, whether the network is full, and buttons OK and Refresh. It reads the static maps directly, so on a server the port must ask for them.

#### 2.11.1 SensorNet screen layout

`GUISensorNet`: no container, no picture, only the darkened background; the game pauses in single player. Positions from the middle of the window.

- `SensorNet` centred at (-100, -100) in `#20FFFF`; `Network Full?:true` or `false` centred at (100, -100) in white. Everything below is white too.
- Columns of 6 channels, the first at x -200, each as wide as the header text plus 20. Header `Channel - Ctrl - Snsr  ` at y -80, rows from y -60, 16 apart.
- A row is `<channel> - <status>`, starting at channel `0.0` though none is ever given out, up to the limit less one (Q3). Status: `Vacant` (never made), `Not Used` (made, empty), or `<controllers> - <sensors>`.
- Buttons 80 x 20: `Refresh` at (-100, 74), `OK` at (0, 74). OK, Escape and the inventory key close it. Refresh calls the network's own refresh (`WiFiSensorNet#refresh`, `other` part).
- Opening it first builds the network from the settings when there is none, which is how the limit drops (Q3).

### 2.12 Settings file
`maxSensorRange` 10 and `advancedUI` true are read and never used. `maxPublicChannels` 2 overwrites the private limit and never sets the public one. `autoAssign` and the block, item and card numbers are 1.2.5 id settings with no meaning now. `reflect` false adds the Magic card (2.14). Only the channel limit and `maxSensorRange` are worth a setting.

| Port setting (`[general]`) | Default | Effect |
|---|---|---|
| `max_channels` | Q3's answer | how many channels New may give out |
| `max_sensor_range` | 10 | the clamp of 2.4.1, itself 1 to 10; here it works |

Changed values count from the next call on; the channels already in use stay.

### 2.13 Block entity messages
Client to server: 0 new channel, 1 encode, 2 decode, 3 set owner, 4 send me the state. Server to client: 4, sensor count and channel. The sensor's name, probe, target and readings are set and read on the client and never sent.

#### 2.13.1 What the port must send

All of the original's messages carry only a number, the place and up to three whole numbers. The sensor count in message 4 is always 0: nothing sets it. The client counts for itself, which only works in single player.

| Way | Message | Check on the server |
|---|---|---|
| to server | controller: new channel, encode, decode | the sender has this controller's screen open; the state the button needs (2.9.2) |
| to server | controller: set owner | as above, and the sender is the owner |
| to server | sensor: name (trimmed, 1 to 16 characters), probe number, target | the sender has this sensor's screen open; the probe exists; a target that is no longer there reads `No Available Targets.` |
| to client | controller: channel, owner, sensor names | |
| to client | sensor: probes, targets, reading, name | |
| both | SensorNet: ask, and the list of channels with their counts | |

### 2.14 Magic module
A debug card, only with `reflect=true`, off in the pack. Right-clicking a block with it prints the block entity's fields to the log. No recipe.

One probe, `magic`, whose reading is always `magic` = `0`. The click walks every field of the block entity, prints name, type and value to the server's log, and tells the player and the computer nothing. Read only. Q8 decides whether any of it is ported.

## 3. Machines / devices

- **Remote sensor**: 2.2.1 (state, slots), 2.9.1 (screen). **Sensor controller**: 2.3.1 (state, slot), 2.3.2 (methods), 2.3.3 (peripheral), 2.9.2 (screen). Neither uses power, reacts to redstone or has automation sides beyond the plain inventory. Both: material rock, hardness 2, resistance argument 1 (`BlockSensor` constructor).

### 3.1 Block properties and looks

`BlockSensor`, `mod_ccSensors#cRenderBlock`, `SensorRenderer`. Sprites are cells of `ccSensors/textures/terrain.png` (256 x 256, 16-pixel cells). Neither block turns to the player.

- **Both**: hardness 2, blast resistance 0.6 (today's figure for argument 1), needs a pickaxe of any kind, stone sound, no light, no signal. Not an opaque cube, so light passes the controller too and nothing hangs on it (`noOcclusion`, no sturdy faces).
- **Remote sensor**: outline [4.8, 0, 4.8] to [11.2, 12.8, 11.2]. Three boxes, each face cut from its sprite at the box's own pixels:

| Box | From, to | Sprite, all faces |
|---|---|---|
| post | 6.4, 0, 6.4 to 9.6, 8, 9.6 | 80 + channel (80 with none) |
| head | 5.6, 8, 5.6 to 10.4, 12, 10.4 | 0 |
| tip | 6.4, 12, 6.4 to 9.6, 12.8, 9.6 | 128 + module (128 with none) |

- **Remote sensor as an item**: post 80, head drawn with 0 and then again with 128, so 128 is what shows; no tip. Enlarged by 4/3.
- **Controller**: full cube. Top 16 + channel (16 with none), bottom 7, sides 51, or 50 on all four while any computer is attached. **As an item** the sides and the bottom are 50 and the top 16: `BlockSensor#a(int, int)` names other sprites (0, 17, 1 to 4), but the renderer's override wins.
- **Break particles**: sprite 32 for the sensor, 0 for the controller (the side 0 sprite of `BlockSensor#a(int, int)`; that particles use side 0 is 1.2.5's rule, not in this archive).
- **Two accidents not kept**: after its module is taken out the sensor's type is -1, so its tip draws the empty sprite 127 and vanishes until another goes in (the port shows 128); the sensor's collision box reuses whatever bounds the renderer set last, often reaching to the block's edge (the port collides as outlined).
- **Port states**: sensor `channel` 0..10 and `module` 0..11, controller `channel` 0..10 and `attached`; 0 is none.

### 3.2 Clicks on the blocks

`BlockSensor#b(xd, int, int, int, yw)` and the cards' own `onItemUseFirst`. The click never falls through to placing a block.

| In hand | Remote sensor | Controller |
|---|---|---|
| encoded transmitter card | transmitter slot empty: one goes in, channel joined, chat `Channel Frequency set to:3.0` (always with a decimal) | slot empty: one goes in, that channel joined, no chat |
| blank transmitter card | refused: it stays in the hand, no chat, no screen, the channel as it was | with a channel: the whole held stack becomes cards of that channel; without one: nothing |
| Proximity card | module slot empty: one goes in, chat `Sensor set to:item.ComputerSensorCard` (the raw item name) | opens the screen |
| any other sensor card | nothing, no screen | nothing, no screen |
| anything else, or nothing | opens the screen | opens the screen |

- A transmitter or Proximity card on a **full** slot does nothing and opens no screen.
- **Why the other sensor cards do nothing**: `ItemComputerSensorCard#onItemUseFirst` answers true for the blank card and for every module that is not "usable", and only Proximity and Magic are. True tells Forge to stop before the block is asked (Forge's contract, not in this archive). So such a card in hand also opens no chest and no door. The block's code for taking them is there but never reached; the readme only speaks of clicking for the transmitter card. Q9.
- Encoding by a click writes no owner on the cards; the screen's Encode button does (2.3.1).
- A sensor takes a card only when its channel is above 0, by a click (`BlockSensor#b`) and in its screen's slot (`SlotComputerSensor#a`), so no card ever joins it to channel 0.
- One card leaves the hand in creative too.
- The block's placer becomes the owner of either block.

### 3.3 Drops, dust and wire

- **Drops**: itself and the cards in it. Without a pickaxe the block is lost, the cards still fall. A new block has no channel, name or owner: nothing is kept on the item.
- **Once only**: for a player's mining the original gives each card once, as the block entity is gone when the drop list is made. For an explosion the list comes first: the listed stack is the slot's own, which the removal hook then empties, so what falls twice is a stack of zero beside the real one (read from the code, not played). `BlockSensor#b` with metadata finds no block entity any more and does nothing. The port drops from one place.
- **Dust**: the sensor alone. One `reddust` particle at the block's north-west corner, one block up, not over its middle. Its colour numbers 0, 1, 0 come out yellow, as 1.2.5 reads red 0 as 1 (the game's rule, not in this archive). It comes on every 16th animate tick (one counter for all sensors), when a neighbour changes, and 10 ticks after a powered neighbour changed. The port: the same spot and colour, on one animate tick in 16 and on a neighbour change.
- **Wire**: redstone wire connects to every side of both blocks. They neither read nor give a signal.

### 3.4 Crate layout

What the block and item tickets write; the block entity, screen, module and network files are their own parts'.

| File | Holds |
|---|---|
| `src/cards.rs` | the 23 cards as data (id, kind, channel or module number, chat words) and the click table of 3.2 as one function: held card, slot, channel in; outcome out |
| `hooks/src/lib.rs` | module list and hand-on of the hooks, nothing else |
| `hooks/src/blocks.rs` | clicks, owner, drops, wire, dust (the block states follow the slots: `hooks/src/sensor.rs` and `controller.rs`) |
| `hooks/src/cards.rs` | the sensor cards' swallowed click, the transmitter tooltip |
| `src/network.rs`, `hooks/src/network.rs` | the channel rules; the loaded members, server wide (2.1) |
| `src/reading.rs` | targets as text, probe and field choice, the flat answer (2.4) |
| `src/modules.rs` | the 11 modules as data: names, probes, field keys, block ids, saved names (2.5 to 2.8) |
| `hooks/src/reading.rs`, `hooks/src/reading/world.rs`, `inventory.rs`, `proximity.rs`, `machines.rs` | the look around the sensor and one file for each way of reading |
| `hooks/src/settings.rs` | 2.12 |
| `hooks/lua/` | our 14 Lua and help files (2.10) |

## 4. Tools, armor, items

All 30 are plain flat icons, one id each where the original used damage values: no durability, no glint. Sprites and stack sizes: 6.1. The original put none of them in the creative inventory, only the two blocks; the port's one creative tab lists the blocks, then the items in the order of 6.1.

### 4.1 Redstone chips

`ItemChip`, 7 kinds. Stack 64, no use, no tooltip. The redstone chip goes into the stone, glass and iron chips, the blank transmitter card, the remote sensor and the blank sensor card; the iron chip into the gold, obsidian and diamond chips and the controller. The other five make nothing.

### 4.2 Transmitter cards

`ItemWiFiTransmitter`, blank and ten colours; the damage value was the channel. Stack 32. Clicks: 3.2. Only the blank one is crafted; the coloured ones come from encoding.
- **Tooltip**: `Mode:Public` on all eleven. (`Private` needs a damage above 256, which nothing in play gives.)
- **Owner**: `Owner_<channel>` on the stack, written by the screen (2.3.1) and only when the stack already has a tag, which a new card has not. Otherwise it sits in the one item object all cards share. Nothing shows it.
- **Names and pictures** disagree in one place: `Transmitter Card [White]` (sprite 23) is dark grey on the item sheet, while the sensor's post for that channel is white and the controller's top (23 on the terrain sheet) and the tip are grey. Kept as drawn.
- The red card alone smelts back to a blank one.

### 4.3 Sensor cards

`ItemComputerSensorCard`, blank, ten modules and Magic. Blank stacks to 32, the others to 16. No tooltip. Clicks: 3.2.
- **Module numbers**: 1 World, 2 Inventory, 3 Buildcraft, 4 IndustrialCraft2, 5 Forustry, 6 RedPower2, 7 EquivalentExchange, 8 APS, 9 TC2, 10 Proximity, 11 Magic. The number picks the item sprite and the sensor's tip.
- **Used in the air**: only Proximity and Magic do anything. Proximity reads around the player's feet and drops the answer; Magic logs. Neither shows a player anything, so the port does nothing.
- Module cards craft whether or not their mod is loaded; whether one works is 2.6 and 2.7.

## 5. World generation & resources

None.

## 6. Complete registry

Original numbers: item ids from the settings file (the game adds 256), block 182 by default and 215 in the pack.

### 6.1 Items

Sheet `ccSensors/textures/items.png`, sprite number = the column. Stack: chips 64, transmitters 32, blank sensor card 32, module cards 16 (the original sets one shared limit while drawing the icon, so it flickers between 32 and 16; the port fixes it per item).

| Id | Name | Original | Sprite |
|---|---|---|---|
| `redstone_chip` | Computer Redstone Chip | 1238:0 | 64 |
| `iron_chip` | Computer Iron Chip | 1238:1 | 65 |
| `gold_chip` | Computer Gold Chip | 1238:2 | 66 |
| `diamond_chip` | Computer Diamond Chip | 1238:3 | 67 |
| `glass_chip` | Computer Glass Chip | 1238:4 | 68 |
| `stone_chip` | Computer Stone Chip | 1238:5 | 69 |
| `obsidian_chip` | Computer Obsidian Chip | 1238:6 | 70 |
| `blank_transmitter_card` | Blank Transmitter Card | 1237:0 | 16 |
| `red_transmitter_card` | Transmitter Card [Red] | 1237:1 | 17 |
| `purple_transmitter_card` | Transmitter Card [Purple] | 1237:2 | 18 |
| `blue_transmitter_card` | Transmitter Card [Blue] | 1237:3 | 19 |
| `cyan_transmitter_card` | Transmitter Card [Cyan] | 1237:4 | 20 |
| `green_transmitter_card` | Transmitter Card [Green] | 1237:5 | 21 |
| `yellow_transmitter_card` | Transmitter Card [Yellow] | 1237:6 | 22 |
| `white_transmitter_card` | Transmitter Card [White] | 1237:7 | 23 |
| `orange_transmitter_card` | Transmitter Card [Orange] | 1237:8 | 24 |
| `black_transmitter_card` | Transmitter Card [Black] | 1237:9 | 25 |
| `pink_transmitter_card` | Transmitter Card [Pink] | 1237:10 | 26 |
| `blank_sensor_card` | Blank Sensor Card | 1236:0 | 0 |
| `world_sensor_card` | World SensorModule | 1236:1 | 1 |
| `inventory_sensor_card` | Inventory SensorModule | 1236:2 | 2 |
| `buildcraft_sensor_card` | Buildcraft SensorModule | 1236:3 | 3 |
| `industrialcraft_sensor_card` | IndustrialCraft2 SensorModule | 1236:4 | 4 |
| `forestry_sensor_card` | Forustry SensorModule | 1236:5 | 5 |
| `redpower_sensor_card` | RedPower2 SensorModule | 1236:6 | 6 |
| `equivalent_exchange_sensor_card` | EquivalentExchange SensorModule | 1236:7 | 7 |
| `aps_sensor_card` | APS SensorModule | 1236:8 | 8 |
| `thaumcraft_sensor_card` | TC2 SensorModule | 1236:9 | 9 |
| `proximity_sensor_card` | Proximity SensorModule | 1236:10 | 10 |
| `magic_sensor_card` | Magic SensorModule (only with `reflect`) | 1236:11 | 11 |

### 6.2 Blocks

Sheet `ccSensors/textures/terrain.png`. Both are drawn by code (`mod_ccSensors#cRenderBlock`, in the hand `SensorRenderer`).

| Id | Name | Original | Shape and sprites |
|---|---|---|---|
| `remote_sensor` | Sensor | 215:0 (default 182:0) | outline 4.8..11.2 wide, 12.8 high. Post (6.4..9.6, height 8) sprite 80 + channel; head (5.6..10.4, 8..12) sprite 0; tip (6.4..9.6, 12..12.8) sprite 128 + module number |
| `sensor_controller` | Sensor Controller | 215:1 (default 182:1) | full cube. Sides 51, or 50 while a computer is attached; top 16 + channel (16 with none); bottom 7. Item: top 16, sides and bottom 50. Details: 3.1 |

Block entities: `computersensor` (`TileEntityComputerSensor`), `sensorcontroller` (`TileEntitySensorController`). Both sit in the creative inventory. The port's block states: sensor `channel` 0..10 and `module` 0..11, controller `channel` 0..10 and `attached`.

### 6.3 Entities

None.

### 6.4 Screens

3 live: remote sensor (1254), controller (1255), SensorNet (key, no container).

## 7. Recipes

21 shaped and 2 furnace recipes, all from `mod_ccSensors#load` (`addComputerChipRecipe`, `addSensorCard`); no machine recipe types. `/` parts the rows, `_` is an empty slot.

| Makes | Count | Grid | Key |
|---|---|---|---|
| redstone chip | 1 | `SSS/RRR/SSS` | S stick, R redstone |
| stone, glass, iron chip | 1 | `SSS/RIR/SSS` | S stick, R redstone chip, I stone, glass, iron ingot |
| gold, obsidian, diamond chip | 1 | `SSS/RIR/SSS` | S stick, R iron chip, I gold ingot, obsidian, diamond |
| blank transmitter card | 4 | `A_A/BCB/BBB` | A redstone torch, B cobblestone, C redstone chip |
| remote sensor | 1 | `T/C/S` in the middle column | T cobblestone, C redstone chip, S stick |
| sensor controller | 1 | `CMC/MTM/CMC` | C cobblestone, M iron chip, T blank transmitter card |
| blank sensor card | 2 | `BBB/BCB/BBB` | B paper, C redstone chip |
| World card | 1 | `DCD/C#C/DCD` | # blank sensor card, D dirt, C cobblestone |
| Inventory card | 1 | `PPP/P#P/PPP` | P planks |
| Buildcraft card | 1 | `PPP/G#G/CRC` | P planks, G glass, C cobblestone, R redstone |
| IndustrialCraft2 card | 1 | `IGI/G#G/IGI` | I iron ingot, G glass |
| Forustry card | 1 | `SGS/G#G/SGS` | S sapling, G glass |
| RedPower2 card | 1 | `RGR/G#G/RGR` | R redstone, G glass |
| EquivalentExchange card | 1 | `RGI/G#G/IGR` | R redstone, I iron ingot, G glass |
| APS card | 1 | `SGS/G#G/SGS` | S stone, G glass |
| TC2 card | 1 | `OGO/G#G/OGO` | O obsidian, G glass |
| Proximity card | 1 | `DDD/C#C/DDD` | D dirt, C cobblestone |

Furnace: a **red** transmitter card gives a blank one (only damage 1 is registered); in the original either block also gives 4 iron ingots; the port leaves that one out (Q7).

World card, checked against the argument list: dirt, cobblestone, dirt / cobblestone, card, cobblestone / dirt, cobblestone, dirt. The seven compat cards craft whether or not their mod is loaded.

## 8. Hazards

No explosions, damage or griefing. Bugs, by `planning/classic-bug-policy.md` 24:

- **Dupe, fix**: the cards in a block are dropped both by its drop list (`BlockSensor#getBlockDropped`) and by its removal hook (`b_`). When the drops are listed before the block goes (explosions, by 1.2.5's order; inferred, not tested), the cards come out twice. A third path (`BlockSensor#b` with metadata) drops contents and block again. The port drops once.
- **Crash, fix**: that third path casts a controller to the sensor's class.
- **Crash, fix**: `getSensorInfo` with `probes`, `SensorRange` or no keys, and `setTarget`, `setSensorRange`, `setReading`, on a sensor without a module card: no null check. Answer "no card in slot" or false.
- **Crash, fix**: a card with a channel above 10 has no name.
- **Crash, fix**: the network's refresh removes from the map it is walking.
- **Leak, fix**: the static network maps keep every sensor and controller whose chunk unloaded, and leave one world's entries in the next. The port clears the list when the world closes and lists only loaded members; an unloaded one keeps its channel taken, so New never hands it to another controller in the same session.
- **Desync, fix**: sensor name, probe, target and range are set only on the client (2.13), and the card owner is kept in a field of the item object, shared by all cards. The port sets them on the server and on the stack.
- **Trust, fix**: any client may send the controller's messages; check that the sender has the screen open, and is the owner for SetOwner.
- **Load guard**: range 10 is 9,261 positions a call, on every Lua call. Use the box query of 9 and at most one scan per sensor and probe a tick.
- **Block entity part**: more to fix in 2.2.1 (pipes, cast), 2.3.1 (screen left open, null owner) and 2.3.2 (number arguments, detach).
- **Leave as is**: a channel has no range and crosses dimensions, a whole held stack is encoded at once, equal sensor names hide each other, the red-only furnace recipe.

## 9. Hooks needed

`mod_api` (Horizon 26.4.1), in `mods/ccrustsensors/hooks`. Names checked with `make hook-find` and `planning/mod-api.md`; signatures not read.

| mod_api | Feature |
|---|---|
| `use_item_on` / `use_without_item` | putting cards in, encoding a held stack, opening the screens |
| `set_placed_by` | owner |
| `block_container`, `can_place_item`, `menu_slot_rules` | card slots, disabled cards refused |
| `screen`, `screen_draw_v2`, `menu_button`, `widget_text_field`, `screen_key_pressed_pre`, `screen_char_typed_pre` | the two block screens, arrow keys, name box |
| `register_key_mapping`, `key_mapping_pre`, `payload_handlers` | SensorNet key and screen, its data, the sensor's name |
| `block_entity_ticks`, `block_entity_tick`, `block_entity_update_tag`, `on_chunk_unloaded` | network membership, saved state |
| `block_drops` | cards dropped once |
| `set_block_property` | channel, module and attached looks |
| `level_block_entities`, `block_entity_data` | target scan and values |
| `level_entities_in`, `level_all_entities` | Proximity, creature counts |
| `level_sea_level`, `level_brightness`, `level_weather`, `level_is_thundering`, `level_day_time`, `level_biome_at`, `level_biome_properties`, `level_precipitation_at`, `chunk_heightmap` | World card |
| `level_send_particles`, `player_tell`, `tooltip`, `mod_configs` | dust, chat lines, "Mode:" line, settings |

No engine gap found.

### 9.1 The ComputerCraft peripheral API

**The shared side is being added**: `rekkit_hooks::peripheral` (`PERIPHERAL`, the trait `Peripheral`, `Value`, `Reply`, `Mount`, `Caller`); what the controller does with it is 2.3.3. ComputerCraft must still ask its neighbours for it, which blocks 2.3 and 2.10. As mapped, our port knew only its own blocks:
- `mods/computercraft/hooks/src/glue/around.rs`: `Around::look` strips `computercraft:` from the neighbour's id and gives up on anything else; `World::methods` and `World::call` match on `computercraft:` ids. The domain side is ready for more: `World`, `Attached { kind, key, disk }`, `Answer` and `Data` in `mods/computercraft/src/computer.rs`.
- Only a disk drive's disk can be mounted (`Attached.disk`); the ROM is compiled in (`mods/computercraft/src/rom.rs`).

What the controller needs: a shared capability in `rekkit_hooks`, in the shape of `rekkit_hooks::rf::RF` (an extension trait under a `CapabilityKey`), that ComputerCraft asks of a neighbour it does not know:
1. **type**: a string (`SensorController`), for `peripheral.getType` and `isPresent`.
2. **methods**: the list of 2.3, for `getMethods` and `wrap`.
3. **call**: method, arguments, the server host and the calling computer's place and side; answers a list of values (nil, boolean, number, string, table) or an error string. The value type must move out of the ComputerCraft crate, or have a shared twin.
4. **mounts**: read-only files under a path (2.10), there **before** the computer loads `rom/apis`, so a rebooted computer has `sensors`, `sensorsUI` and `sensorsData`.
5. **attach and detach**, with the computer's identity: for `getConnectedComputers` and the lit sides. A call each tick while the computer is on would also do.

Queued `misc_peripherals` needs the same capability.

### 9.2 Reading other mods' machines
`block_entity_data` gives a block entity's saved data. A value our port does not keep is left out of the reading, as the original leaves out a field it does not find (`BaseSensor#getValuesEx`).

| Way | Answers today | For |
|---|---|---|
| the block's items, `level_block_entities` | container contents | Inventory card, `ReactorContent`, disk in a drive |
| the game's fluid capability | fluid and amount | BuildCraft tanks, engines, pump, refinery |
| `rekkit_hooks::power::MJ` (`store`) | stored, capacity, least and most in | `MAX_ENERGY` of quarry and well |
| `rekkit_hooks::eu::EU`, `rf::RF`, `conduit` | what a machine takes, not what it is doing | nothing here: `EuTile` has demand only, no stored amount |
| `rekkit_hooks::machine::load` on that data, read as plain JSON | everything a port saves in `state` | BuildCraft, IndustrialCraft 2, Equivalent Exchange 2, Forustry |
| the data's own texts | RedPower 2, which has no `state` | battery, furnaces, drive, display, processor, expander |

The two last ways lean on another mod's private names: a rename there silently empties a reading. **Wanted** (follow_up for the lead): `rekkit_hooks::readings`, in the shape of `peripheral`: an extension trait `Readings` with one method, `values(&self, host) -> Vec<(String, peripheral::Value)>`, under the key `rekkit:readings`, asked without a side. Each port answers for its own machine with the keys of 2.6. The modules then ask it first and fall back on the table's ways. Values only it can give: engine speed limits and redstone state, builder robot and blueprint, frame motor, wire mask, reactor's last output, the EE machines' display values.

Per module: Buildcraft `mods/buildrust`; IndustrialCraft2 `mods/inrustrialcraft_2`; RedPower2 `mods/rustpower_2`; EquivalentExchange `mods/equivalent_rust_2`; Forustry `mods/forestry` (Q6). `mods/rustyrails` and `mods/applied_energistics` have no card. Everything is found by block id at run time: the crate depends on none of them.

## 10. Uses from rekkit_core

- `hooks`: the `HorizonNativeMod` trait. `util`: `TickTimer` (scan guard, dust). `inventory`: `ItemStack`, `Inventory` for the card slots and the Inventory readings.
- `frequency`: `DyeColor` for names only; the channels are ten numbers in the mod's own order, so `FrequencyKey` and `ChannelOwner` do not fit.
- Nothing from energy, fluid, side, grid or multiblock.
- **Lacks**: the peripheral capability of 9.1, in `rekkit_hooks`, with its value type in `rekkit_core`.

## 11. Open questions

- **Q1**: no licence for the code, art or Lua files. The plan is our own code, art and Lua.
- **Q2**: who builds 9.1, and is `mods/computercraft` reopened for it? Without it the controller cannot be proved.
- **Q3**: how many channels? Proposed: 10, one per coloured card, as a setting. The original gives 14 or 1 by accident.
- **Q4**: range and target are shared by all sensors with the same card, so two reactor sensors fight. Proposed: keep them per sensor, saved.
- **Q5**: `BiomeProbe` reads the wrong column. Proposed: read the sensor's own.
<<<<<<< HEAD
- **Q6**: Forustry is ported (`mods/forestry`), Thaumcraft 3 may be. Proposed: enable the Forustry card when that port is loaded, keep APS and TC2 disabled always (Thaumcraft 2 and 3 share no machines by these names).
=======
- **Q6**: Forestry is ported (`mods/forestry`), Thaumcraft 3 may be. Proposed: enable the Forestry card when that port is loaded, keep APS and TC2 disabled always (Thaumcraft 2 and 3 share no machines by these names).
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
- **Q7**: smelting blocks into 4 iron ingots makes iron from a remote sensor that costs none (cobblestone, sticks, redstone). It is the original's recipe, but an iron source from nothing; does the dupe rule cover it? It also limits an EMC value. What the Java does: one furnace recipe on the block id with any damage, so both blocks, 4 ingots each, no experience. Decided: an iron source from nothing is a dupe, so no recipe is written.
- **Q9**: a module card right-clicked on a sensor does nothing, but for Proximity (3.2), though the block has the code to take any. The contracts follow the original. Keep it, or let every enabled module card go in by a click? The second changes `world_sensor_card`'s scenario and one line of `src/cards.rs`.
- **Q8**: the Magic card: port it behind `reflect`, or drop a card that only prints to the log? The outline lists it. Decided: the item exists, uncraftable and out of the creative tab, stops the click on a block entity and logs nothing; no `reflect` setting.
- **Q10**: small wrong answers in the readings that are neither crash nor dupe, so the bug policy does not settle them: `Animals` says `type` = `bla` for every entity; a double chest with its partner to the east is listed twice; EquivalentExchange's `TargetInfo` leaves out the relays; a reactor's `size` counts chambers while programs read it as its size; `maxheat` may never have been given. Proposed: right values for the first two and the last, the other two as they are. No contract tests them.
