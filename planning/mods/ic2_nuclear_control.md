# IC2 Nuclear Control: outline of the original

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 1.4.5 (mcmod.info; archive is 1.4.7 pack) | Direwolf20 | 1.4.7 | `assets/direwolf20/mods/IC2NuclearControl.zip` | `assets/decompiled/IC2NuclearControl` |
| 1.1.10b (mod_ class, client build) | Tekkit Classic | 1.2.5 | `assets/tekkit/client/mods/IC2NuclearControl_client_v1.1.10b.zip` | `assets/decompiled/IC2NuclearControl_client_v1.1.10b` |

Authors: Shedar, based on an original idea by Nargon and Noosius (both archives' `mcmod.info` credits). Licence: no licence file in either archive; the `mcmod.info` fields seen name no licence. Treat as All Rights Reserved: write from behaviour only.

| Feature | In | Version used |
|---|---|---|
| Thermal monitor, industrial alarm, howler alarm, remote thermal monitor, info panel, info panel extender | both | 1.4.7 (same numbers and art where both have them) |
| Energy counter, average counter, range trigger | 1.4.7 only | 1.4.7 |
| Sensor kits, location cards, time card, text card, colour upgrade, multiple-sensor kit | 1.4.7 only (1.2.5 has the reactor/energy kits and cards and the time card) | 1.4.7 |
| Range upgrade, energy array location card, digital thermometer, reactor sensor cards | both | 1.4.7 |
| Industrial information panel name (1.2.5 "Reactor Information Panel") | both | 1.4.7 name |

Port name: `ic2_nuclear_control` (`planning/mod-names.json`). The mod needs IndustrialCraft 2 (EU, wrench and electric wrench ids, recipes) and is a helper add-on: it does nothing alone. The archives also ship CrossMod classes for BuildCraft, GregTech and IC2; those are optional integrations and are not ported as separate mods.

The 1.4.7 archive's `mcmod.info` says version 1.4.5 and mcversion 1.4.6; the file name says 1.4.7 pack. Read as the 1.4.7 build.

Nine blocks (one block id, meta 0 to 8) and twelve items in the merged mod. Two sounds ship as built-in alarms (`alarm-default.ogg`, `alarm-sci-fi.ogg`).

## 2. Sensor kits, cards and the panel's lines

Sensor kits, cards and the panel's lines: target/fleet/slices/ic2nc-p1-cards.md

## 3. Machines / devices

Block id `blockNuclearControlMain`, default config id 192. One block class holds all nine tile types; `BlockNuclearControlMain#createNewTileEntity` picks the tile by meta: 0 thermal monitor, 1 industrial alarm, 2 howler alarm, 3 remote thermal monitor, 4 info panel, 5 info panel extender, 6 energy counter, 7 average counter, 8 range trigger. Block: opaque full cube, not a redstone conductor on its own (the thermal monitor and the rest push a signal set by their tile). Creative tab lists all nine metas. The 1.2.5 build has metas 0 to 5 only.

Common to every redstone block: `IWrenchable`, wrench drops the block at its own meta, facing turns with the wrench only where the tile allows it (the monitors and the extender cannot be turned by a wrench: `wrenchCanSetFacing` false; the range trigger and info panel rotate). A sneak-wrench of the block returns it whole.

### 3.1 Thermal monitor (meta 0; `TileEntityIC2Thermo`, 1.4.7 and 1.2.5) [both]
- Does: watches the heat of the nuclear reactor it touches (directly, or through a reactor chamber next to it) and sets its redstone output on when the reactor's heat is at or above the level set in its GUI.
- Numbers: GUI slider over 0 to 16000 heat (`TEMP_RANGE`), steps of 100 (`HEAT_STEP`). Checks every half of the reactor's tick rate (minimum 1 tick), set from the reactor (`getReactorTickRate / 2`). No reactor: output off-state "no reactor" (texture state 2).
- Redstone out: on at or above the set heat; `invertRedstone` flips it. Texture on the front: 0 off, 16 on, 32 no reactor (1.4.7 `modifyTextureIndex`).
- Shape: full cube. Facing: none set by placing; a wrench cannot set facing (1.4.7).
- Screen: `GuiIC2Thermo`: heat slider, invert checkbox, "Save setting" button (`msg.nc.ThermalMonitorSave`), text "Signal at %s heat". Slots: none.
- Chat/hover text: "Hull heat: %s" (1.4.7, reading of the reactor hull heat), "Hull heat: %s (Water evaporate / melting)" for the digital thermometer (see section 4).
- Config: none of its own.
- Recipe: see section 7.

### 3.2 Industrial alarm (meta 1; `TileEntityIndustrialAlarm` extends the howler) [both]
- Does: the howler alarm's sound with the industrial look (same tile logic; the class adds only a texture helper).
- Numbers and redstone: as 3.3.
- Shape: full cube. Screen: `GuiIndustrialAlarm` (sound list and range; the same slider as the howler).

### 3.3 Howler alarm (meta 2; `TileEntityHowlerAlarm`) [both]
- Does: plays a looping alarm sound at its own place while it has a redstone signal (`IRedstoneConsumer`, powered). The sound and its range are set in its GUI.
- Numbers: range slider 0 to 256 in steps of 8 (`minValue` 0, `maxValue` 256, `step` 8). Sound range in blocks = range / 16 (base sound range 16 blocks). Server limit `maxAlarmRange` 128 by default; the server's `SMPMaxAlarmRange` 256 caps the range seen by a multiplayer client. Config `alarmRange` default 64 (initial range).
- Sounds: `default` and `sci-fi` built in; more sound files may be added to the config folder; unknown names fall back to `default`. Sound names are `ic2nuclearControl.alarm-<name>`.
- Redstone in: any signal turns it on; it stops when the signal stops. `invertRedstone` is not offered (no GUI checkbox).
- Shape: full cube. Facing: stored by the wrench as the side it faces (`wrenchCanSetFacing` false). Texture faces: the alarm's face is one sprite on all sides except the front.
- Screen: `GuiHowlerAlarm`: a sound list box (`GuiHowlerAlarmListBox`, scrollable, click selects) and a range slider (`GuiHowlerAlarmSlider`); label "Sound range: %s", "Sound". Slots: none.
- Config: `alarmRange` 64, `maxAlarmRange` 128, `SMPMaxAlarmRange` 256, `allowedAlarms` "default,sci-fi" (comma list of built-in sounds allowed on the server).

### 3.4 Remote thermal monitor (meta 3; `TileEntityRemoteThermo` extends the thermal monitor) [both]
- Does: the thermal monitor's output, but reads a remote reactor through a remote sensor kit's card (a 'remote sensor' card placed in its slot). It takes EU and needs power to run.
- Energy: `IEnergySink`; consumes `remoteThermalMonitorEnergyConsumption` EU per tick (config default 1). Off without power (no output).
- Numbers: heat slider as 3.1.
- Redstone out: as 3.1 (on at or above the set heat; invert option).
- Slots: one card slot (`ISidedInventory`, `ISlotItemFilter`: only a sensor card). Hopper-accessible sides per `ISidedInventory`.
- Shape: full cube. Facing: rotates with the wrench (`IRotation`).
- Screen: `GuiRemoteThermo`: heat slider `GuiRemoteThermoSlider`, invert checkbox `GuiThermoInvertRedstone`-style. Slot: the card slot at the top of the GUI.
- Config: `remoteThermalMonitorEnergyConsumption` = 1.

### 3.5 Info panel (meta 4; `TileEntityInfoPanel`, 1.4.7 name "Reactor Information Panel" in 1.2.5 renamed "Industrial Information Panel") [both]
- Does: a display panel. Its card slot's sensor cards (energy array, energy sensor, reactor sensor, multiple sensor, time card) give lines of text; the panel draws them on a screen made of the panel plus up to a set number of extenders (`ScreenManager`, `Screen`). Panels in one screen share one data set.
- Numbers: refresh every `infoPanelRefreshPeriod` ticks, default 20 (1 s). Lines per card set by display flags (1.4.7: energy, free, storage, each-card, total, percentage: flags 1, 2, 4, 8, 16, 32). Screen colours: 16 colours (`COLORS_HEX`) from the colour upgrade (1.4.7).
- Output: no redstone out. Its on/off state follows the card's own status (`turnPower`).
- Slots: card slot (0), range upgrade (1), colour upgrade (2) in 1.4.7; card slot and upgrade in 1.2.5 (the 1.2.5 panel has no colour slot).
- Shape: full cube. Facing: rotates with the wrench (1.4.7 `setFacing`).
- Screen: `GuiInfoPanel` with check boxes (`GuiInfoPanelCheckBox`: on/off status, heat level, max heat, melting temp, output, time to cycle end, energy, storage, free, each card, summary, fill percentage), labels toggle (`GuiInfoPanelShowLabels`), colour picker (`GuiScreenColor`, 1.4.7). Text: "On", "Off", "T: %s", "MaxHeat: %s", "Melting: %s", "Output: %sEU/t", "Remaining: %s", "Energy: %s", "Free: %s", "Storage: %s", "Fill: %s%%", and the "#%d" numbered forms.
- Config: `infoPanelRefreshPeriod` 20.

### 3.6 Information panel extender (meta 5; `TileEntityInfoPanelExtender`) [both]
- Does: a screen part. Placed next to a panel (or another extender) inside a rectangle, it makes the panel's screen bigger; the panel's text is drawn across the whole screen. Its own rotation follows the panel (`IRotation`, `IScreenPart`).
- Validity: only a valid rectangle of panels and extenders makes a screen (`isValidExtender`, `updateScreenBound`); otherwise its panel is "unused" (kept in `unusedPanels`).
- Redstone: none. Energy: none. Slots: none.
- Shape: full cube. Facing: rotates with the wrench (1.4.7).
- Screen: none of its own (drawn by the panel's screen).
- Config: none.

### 3.7 Energy counter (meta 6; `TileEntityEnergyCounter`) [1.4.7 only]
- Does: an EU pass-through meter. It accepts EU from its back side only (the side not facing `facing`; `acceptsEnergyFrom` is true only from the facing side) and gives EU out on the other sides. It counts all EU passed through (`counter`, a long), and an info-panel card reads that counter.
- Numbers: packet size `32 * 4^t` EU per tick, where t = transformer upgrades in the slot (max 4): 32, 128, 512, 2048, 8192. Buffer `2 * packetSize`. Demands `2 * packetSize - storage` (what it wants next). An input above the packet size blows the block up (explosion, 0.8 power) and gives back 0.
- Redstone: none.
- Slots: one upgrade slot (`isItemValid` = transformer upgrade only).
- Shape: full cube. Facing: 6 facings via the wrench (1.4.7 `setFacing`, `setSide`).
- Screen: none (read by a card and by the panel).
- Config: none of its own.

### 3.8 Average counter (meta 7; `TileEntityAverageCounter`) [1.4.7 only]
- Does: an EU pass-through meter like 3.7, but it keeps an average over a window of 11 data points (`DATA_POINTS` 11), so a panel shows an average EU per tick.
- Numbers: the same packet base as 3.7 (`BASE_PACKET_SIZE` 32) with the transformer upgrades. The exact average formula is not outlined in this pass: open question.
- Redstone: none. Slots: one upgrade slot (transformer upgrade). Facing: 6 facings. Screen: none.

### 3.9 Range trigger (meta 8; `TileEntityRangeTrigger`) [1.4.7 only]
- Does: looks at one card (a sensor card that reads a remote energy store: the energy array or energy sensor location card) and sets its redstone output from the stored energy level, with hysteresis. Output on when the card's energy is at or above the top level; off when below the bottom level; otherwise it keeps its last state. Invert option flips the output.
- Numbers: search range `8 * 2^u` blocks, where u = range upgrades in the upgrade slot (max 7, so up to 1024 blocks). Check every `rangeTriggerRefreshPeriod` ticks, default 20. The two levels (`levelStart`, `levelEnd`) are set in the GUI as long values.
- Redstone out: on/off as above. An unreachable or out-of-range card gives "off" state (-1 = no signal state).
- Slots: slot 0 the card (sensor card, `ISlotItemFilter`), slot 1 the range upgrade (`ItemUpgrade` meta 0, stack only of this item).
- Shape: full cube. Facing: rotates with the wrench (`IRotation`).
- Screen: `GuiRangeTrigger`: two levels (text fields), invert checkbox (`GuiRangeTriggerInvertRedstone`). Container slots: card, range upgrade.
- Config: `rangeTriggerRefreshPeriod` 20.

## 4. Tools, armor, items

| Item | Class | One line |
|---|---|---|
| Thermometer | `ItemToolThermometer` (1.2.5 same, 1.4.7 `ThermometerVersion.ANALOG`) | right-click a reactor or hull: chat "Hull heat: %s"; analog, 1 slot, meta 2 sprite |
| Digital thermometer | `ItemToolDigitalThermometer` (IElectricItem) | like the thermometer but also reads water evaporate and melting points; takes EU (charged with an IC2 electric item charger), 80 capacity, 18 sprite, transfer 80 (`ItemToolDigitalThermometer(id, 18, 1, 80, 80)`) |
| Remote sensor kit | `ItemKitReactorSensor` (1.4.7) / `ItemRemoteSensorKit` (1.2.5) | right-click a reactor: mounts a remote sensor on it, gives a sensor location card (chat "Remote Sensor mounted, Sensor Location Card received") |
| Energy sensor kit | `ItemKitEnergySensor` / `ItemEnergySensorKit` | mounts an energy sensor on a machine or store and gives an energy sensor location card |
| Multiple sensor kit | `ItemKitMultipleSensor` [1.4.7] | two metas (0 and 1): mounts a multi-sensor (counter) on a block and gives a multiple sensor location card |
| Sensor location card | `ItemCardReactorSensorLocation` (1.4.7) / `ItemSensorLocationCard` (1.2.5) | stores a reactor's location; read by the range trigger and the panel. Renamed in 1.2.5 to "Reactor Sensor Location Card" |
| Energy sensor location card | `ItemCardEnergySensorLocation` / `ItemEnergySensorLocationCard` | stores an energy store's location |
| Energy array location card | `ItemCardEnergyArrayLocation` / `ItemEnergyArrayLocationCard` | stores the location of a bank of energy stores (an energy array); the panel sums it |
| Multiple sensor location card | `ItemCardMultipleSensorLocation` [1.4.7] | two metas (0 and 1); a set of locations, shows many lines |
| Time card | `ItemTimeCard` | a card the panel reads for the in-game time (remaining time lines) |
| Range upgrade | `ItemUpgrade` meta 0 (1.2.5 `ItemRangeUpgrade`) | range upgrade for the range trigger and the panel's search range |
| Colour upgrade | `ItemUpgrade` meta 1 [1.4.7] | colour choice for the panel's screen |
| Text card | `ItemCardText` [1.4.7] | a card with a typed text line for the panel |

Stack sizes: all stack to 64 except the thermometers, the sensor kits and the cards (1). Durability: none. Worn/held: none.

The sensor kits, cards and the panel's lines are in another slice's file (section 2 above) and are not repeated here.

## 5. World generation & resources

None. No ores, structures or world features.

## 6. Complete registry

Config defaults are the ids the original reads from its config file (`getIdFor`); the meta column is the damage value.

### 6.1 Blocks

| Rekkit id | Original | Versions | Notes |
|---|---|---|---|
| `ic2_nuclear_control:thermal_monitor` | `blockNuclearControlMain` 192:0 | both | `TileEntityIC2Thermo` |
| `ic2_nuclear_control:industrial_alarm` | 192:1 | both | `TileEntityIndustrialAlarm` |
| `ic2_nuclear_control:howler_alarm` | 192:2 | both | `TileEntityHowlerAlarm` |
| `ic2_nuclear_control:remote_thermal_monitor` | 192:3 | both | `TileEntityRemoteThermo` |
| `ic2_nuclear_control:info_panel` | 192:4 | both | `TileEntityInfoPanel` |
| `ic2_nuclear_control:info_panel_extender` | 192:5 | both | `TileEntityInfoPanelExtender` |
| `ic2_nuclear_control:energy_counter` | 192:6 | 1.4.7 | `TileEntityEnergyCounter` |
| `ic2_nuclear_control:average_counter` | 192:7 | 1.4.7 | `TileEntityAverageCounter` |
| `ic2_nuclear_control:range_trigger` | 192:8 | 1.4.7 | `TileEntityRangeTrigger` |

### 6.2 Items

| Rekkit id | Original (config id : meta) | Versions | Class |
|---|---|---|---|
| `ic2_nuclear_control:thermometer` | itemToolThermometer 31000 | both | `ItemToolThermometer` |
| `ic2_nuclear_control:digital_thermometer` | itemToolDigitalThermometer 31001 | both | `ItemToolDigitalThermometer` |
| `ic2_nuclear_control:remote_sensor_kit` | itemRemoteSensorKit 31002 | both | `ItemKitReactorSensor` |
| `ic2_nuclear_control:sensor_location_card` | itemSensorLocationCard 31003 | both | `ItemCardReactorSensorLocation` |
| `ic2_nuclear_control:range_upgrade` | itemRangeUpgrade 31004 : 0 | both | `ItemUpgrade` |
| `ic2_nuclear_control:colour_upgrade` | itemRangeUpgrade 31004 : 1 | 1.4.7 | `ItemUpgrade` |
| `ic2_nuclear_control:time_card` | itemTimeCard 31005 | both | `ItemTimeCard` |
| `ic2_nuclear_control:energy_sensor_kit` | itemEnergySensorKit 31006 | both | `ItemKitEnergySensor` |
| `ic2_nuclear_control:energy_sensor_location_card` | itemEnergySensorLocationCard 31007 | both | `ItemCardEnergySensorLocation` |
| `ic2_nuclear_control:energy_array_location_card` | itemEnergyArrayLocationCard 31008 | both | `ItemCardEnergyArrayLocation` |
| `ic2_nuclear_control:multiple_sensor_kit` | itemCounterSensorKit 31009 : 0 and 1 | 1.4.7 | `ItemKitMultipleSensor` |
| `ic2_nuclear_control:multiple_sensor_location_card` | itemCounterSensorLocationCard 31010 : 0 and 1 | 1.4.7 | `ItemCardMultipleSensorLocation` |
| `ic2_nuclear_control:text_card` | itemTextCard 31011 | 1.4.7 | `ItemCardText` |

Twelve items in the merged mod (the 1.2.5 range upgrade is the 1.4.7 `ItemUpgrade` meta 0). 1.2.5 config ids are the same (the ids in `initBlocks`).

## 7. Recipes

Recipes are in `IC2NuclearControl#addRecipes` (1.4.7) and the same method in 1.2.5. IC2 items are named by their IC2 names; obfuscated field mappings for plates, dyes and IC2 items are not resolved in this pass (open question 2).

Blocks (1 each):
- Thermal monitor (meta 0): `GGG / GCG / GRG`: G reinforced glass, C advanced circuit, R plate (IC2 "refined" class). [both]
- Howler alarm (meta 2): `NNN / ICI / IRI`: N a 1.2.5/1.4.7 IC2 item, I plate, C electronic circuit, R plate. [both]
- Industrial alarm (meta 1): `GOG / GHG / GRG`: G reinforced glass, O orange dye, H howler alarm, R plate. [both]
- Remote thermal monitor (meta 3): `F / M / T`: F frequency transmitter, M machine, T thermal monitor. [both]
- Info panel (meta 4): `PPP / LCL / IRI`: P a plate, L lime dye, C electronic circuit, I black dye, R plate. [both]
- Info panel extender (meta 5): `PPP / WLW / WWW`: P plate, L lime dye, W a plate or copper-type block. [both]
- Energy counter (meta 6): ` A  / FTF`: A advanced circuit, F glass fibre cable, T MV transformer. [1.4.7]
- Average counter (meta 7): `FTF /  A `: same inputs as the energy counter, flipped. [1.4.7]
- Range trigger (meta 8): `EFE / AMA /  R `: E detector cable, F frequency transmitter, A advanced circuit, M machine, R plate. [1.4.7]

Items:
- Thermometer: `IG  / GWG /  GG`: G a plate, I an IC2 item, W water cell. [both]
- Digital thermometer: `I   / IC  /  GI`: G plate, I refined iron ingot, C electronic circuit. [both]
- Remote sensor kit: `  F /  D  / P  `: P plate, D digital thermometer, F frequency transmitter. [both]
- Energy sensor kit: `  F /  D  / P  `: P plate, D ecMeter (IC2 tool), F frequency transmitter. [both]
- Range upgrade (meta 0): `CFC`: C insulated copper cable, F frequency transmitter. [both]
- Colour upgrade (meta 1): `RYG / WCM / IAB`: R red, Y yellow, G green, W white, C insulated copper cable, M magenta, I black, A cyan, B blue dye. [1.4.7]
- Multiple sensor kit (meta 0): `  F /  C  / P  `: P plate, C electronic circuit, F frequency transmitter. [1.4.7]
- Multiple sensor kit (meta 1): `  F /  C  / P  `: P plate, C a circuit (second IC2 item), F frequency transmitter. [1.4.7]
- Text card: ` C  / PFP /  C `: C electronic circuit, P plate, F insulated copper cable. [1.4.7]
- Time card (shapeless): electronic circuit + a clock-type IC2 item. [both]
- Sensor location card to circuit (shapeless, 2): from the reactor sensor location card. [both]
- Energy sensor location card to circuit (shapeless, 2): from the energy sensor location card. [both]
- Multiple sensor location card meta 0 to circuit (shapeless, 2); meta 1 to circuit (shapeless, 1). [1.4.7]
- Storage array (custom `StorageArrayRecipe`, registered to the IC2 recipe manager): a recipe that makes the array item from the stored items; see the class. [both]

No machine recipe type (no `"<id>:<machine>"`).

## 8. Hazards

- An energy counter or average counter given more EU than its packet blows up at its place (explosion, power 0.8) and gives back 0 (`injectEnergy`).
- A remote thermal monitor with no power stops; no damage.
- An alarm with a bad sound name falls back to `default`; no damage.
- No griefing; no fire (the thermal monitor's "fire" value is its redstone state, not a block fire).

## 9. Hooks needed

| Horizon API level | Entrypoint | Feature |
|---|---|---|
| tile block with 9 metas | block `createNewTileEntity` by meta | all nine block tiles |
| redstone out (tile sets a signal) | block neighbour update | thermal monitor, remote thermal monitor, range trigger |
| redstone in | tile reads power | howler alarm, industrial alarm (sound on) |
| EU sink and source | energy net | remote thermal monitor (sink), energy counter and average counter (pass-through) |
| wrench rotate and drop | block drop and wrench turn | all blocks; facing only where the tile allows |
| GUI open | block right-click opens a GUI | nine GUIs, see section 3 |
| network sync | tile fields to client | heat, facing, powered, sound name, range, card state |
| sound play at a place | sound at position with range | howler and industrial alarm |
| chat message | right-click reply | thermometers, sensor kits |
| item stack limit and tool EU | item charge (digital thermometer) | digital thermometer |

## 10. Uses from rekkit_core

- energy: EU sink/source (pass-through counter, remote thermal monitor), packet sizes (32 × 4^t), buffer 2 × packet.
- stacks: item stacks and the card slots, upgrade slots (filter items).
- side config: `facing` per tile and `acceptsEnergyFrom` / `emitsEnergyTo` per facing.
- redstone: output of the monitor tiles and the range trigger, input of the alarms.
- Not in core: a sound-at-place helper (alarms), a screen with a multi-block extender (info panel), and card state (reactor heat, remote energy). Each lack goes to `make core-need`.

## 11. Open questions

1. Exact formula of the average counter's 11-point average (1.4.7 `TileEntityAverageCounter`): read later, not in this pass.
2. IC2 item names behind the obfuscated recipe fields (plates, dyes, a few circuits, the machine and the transformer): resolve before the recipe contract is written.
3. Info panel colour table (`COLORS_HEX`) values and the screen-size limit of the extender: read in the part step.
4. 1.2.5 counterparts of the thermal monitor and alarm numbers (heat slider, sound range): the same as 1.4.7 by sight of the fields, not re-read.
5. Licence: no licence file in either archive; `mcmod.info` licence field not checked beyond the first lines.
6. Default config ids (31000 to 31011, block 192) collide with other IC2 add-ons if a pack changes them: keep as config options.
