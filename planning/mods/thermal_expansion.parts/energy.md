# Thermal Expansion: energy facts

Source: `assets/decompiled/ThermalExpansion-[1.7.10]4.1.5-248` (units RF; the 1.4.7 build in `assets/decompiled/thermalexpansion` used MJ). Paths are under `cofh\thermalexpansion\`. `UNSURE` = not read.

Loss rule: conduits and tesseracts lose 0% in the port (see `planning/classic-bug-policy.md`).

## Dynamos (block/dynamo)

### Block and items

- `BlockDynamo extends BlockTEBase`, 5 metas (`BlockDynamo#Types`): 0 STEAM, 1 MAGMATIC, 2 COMPRESSION, 3 REACTANT, 4 ENERVATION. Internal names `steam, magmatic, compression, reactant, enervation`.
- Tile per meta (`BlockDynamo#func_149915_a`): `TileDynamoSteam`, `TileDynamoMagmatic`, `TileDynamoCompression`, `TileDynamoReactant`, `TileDynamoEnervation`. Tile IDs: `thermalexpansion.DynamoSteam`, `...DynamoMagmatic`, `...DynamoCompression`, `...DynamoReactant`, `...DynamoEnervation` (each `initialize()`, called from `BlockDynamo#initialize`).
- Creative tab (`BlockDynamo#func_149666_a`): all 5 metas, each with default NBT (`ItemBlockDynamo#setDefaultTag`).
- Block IDs and the `enable` toggle: `BlockDynamo` static block reads `ThermalExpansion.config` key `Dynamo.<Name>` / `Recipe.Enable` (default true) per meta. Block ID config: UNSURE (in `BlockTEBase`, not read).
- Item-stack names: `ItemBlockDynamo#func_77624_a` (tooltip) and `func_77667_c` (name) UNSURE.

### Config (`TileDynamoBase#configure`, lines 63-76)

- `Security` / `Dynamo.All.Securable` = true: dynamos are securable (`enableSecurity`).
- Per meta `Dynamo.<Name>` / `BasePower` default 80, clamped to 10..160, then rounded down to a multiple of 10. This is `maxPower`.
- The base energy config (`TileTEBase$EnergyConfig#setParamsDefault(P)`, `TileTEBase.java:217-225`), with P = BasePower:
  - maxPower = P (80)
  - minPower = P / 10 (8)
  - maxEnergy = P * 500 (40000)
  - minPowerLevel = maxEnergy / 10 (4000)
  - maxPowerLevel = 9 * maxEnergy / 10 (36000)
  - energyRamp = maxPowerLevel / P (450)

### Shape, facing, placement

- Bounding boxes (`BlockDynamo` static, 256-283): body `Cuboid6(0,0,0 -> 1,0.625,1)`; coil `Cuboid6(0.25,0.5,0.25 -> 0.75,1.0,0.75)`. `boundingBox[0..5]` = body rotated to each facing, `[6..11]` = coil rotated the same way. Selection (`func_149743_a`, 78-89) adds the body and coil boxes for the tile's current `facing`.
- `TileDynamoBase.facing` default 1. Facing rotates via `rotateBlock` (571-610, UNSURE) and `allowYAxisFacing` (567-569, UNSURE).
- `isSideSolid` (129-137): a side is solid only on the face that points at the facing side (`facing == SIDE_OPPOSITE[side]`).
- Placement (`func_149689_a`, 98-107): reads augments and `Energy` from the item NBT, `installAugments()`, `setEnergyStored(Energy)`.
- Breaking (`getItemStackTag`, 150-163): the item keeps `Energy` (stored RF) and the augments (`writeAugmentsToNBT`). Default augment (below) is in the item too.
- Right-click (`func_149727_a`, 110-115): if the held item is a fluid container and the tile is an `IFluidHandler`, it fills the tank from the container (`FluidHelper.fillHandlerWithContainer`); otherwise the normal GUI.
- Light: `TileDynamoBase#getLightValue` (91-93) and `TileDynamoMagmatic#getLightValue` (34-36): UNSURE (values not read).
- Comparator: `getComparatorInput` (87-89) UNSURE; the tile fires neighbour updates whenever `getScaledEnergyStored(15)` changes (see tick below).

### Textures

- Registered icons (`BlockDynamo#func_149651_a`, 140-147): `thermalexpansion:dynamo/Dynamo_Steam`, `Dynamo_Magmatic`, `Dynamo_Compression`, `Dynamo_Reactant`, `Dynamo_Enervation`, plus `thermalexpansion:dynamo/Dynamo_Coil_Redstone`.
- Which face uses which sprite (`getIcon`, `getActiveIcon` 256-258): UNSURE.

### Redstone control and augments

- Every dynamo has `TileRSControl` (redstone control). `defaultRedstoneControl = true` (BlockDynamo static): new items carry the `generalRedstoneControl` augment in slot 0 (`BlockDynamo#initialize` 172-174).
- 4 augment slots (`augments[4]`). Augment effects (`TileDynamoBase#installAugment`, 441-501):
  - DYNAMO_EFFICIENCY: `fuelMod += DYNAMO_EFFICIENCY_MOD[level]`. Rejected if the same augment also has DYNAMO_OUTPUT.
  - DYNAMO_OUTPUT: `energyMod = max(energyMod, DYNAMO_OUTPUT_MOD[level])`; `energyStorage` max transfer = max(maxExtract, maxPower*2*OUTPUT_MOD); `fuelMod -= DYNAMO_OUTPUT_EFFICIENCY_MOD[level]`.
  - DYNAMO_COIL_DUCT: sets `augmentCoilDuct` (effect UNSURE).
  - DYNAMO_THROTTLE: needs GENERAL_REDSTONE_CONTROL installed first (else rejected); sets `augmentThrottle` (uses `calcEnergyAugment`).
  - GENERAL_REDSTONE_CONTROL: sets `augmentRedstoneControl`.
  - ENDER_ENERGY: empty branch.
  - Duplicate level or broken chain rejects the augment (`hasDuplicateAugment`, `hasAugmentChain`).
  - The `*_MOD` numeric tables (`TEAugments`) UNSURE.
- `FUEL_MOD = 100`: `fuelMod` starts at 100 (percent); `energyMod` starts at 1.

### Tick (`TileDynamoBase#func_145845_h`, 136-170)

1. If active and redstone allows and `canGenerate()`: `generate()`, then `transferEnergy(facing)`.
2. If active but blocked: deactivate, mark time.
3. If not active and redstone allows and `canGenerate()`: activate, `generate()`, `transferEnergy(facing)`.
4. Otherwise `attenuate()`.
5. Every time check, compare `getScaledEnergyStored(15)` to last value and notify neighbours if changed.

- `transferEnergy` (231-241): pushes up to `min(maxExtract, stored)` RF per tick to the adjacent `IEnergyReceiver` on the facing side.
- `attenuate` (222-229): when not running and fuel > 0, `fuelRF -= 10` per time check, floor 0. (Steam overrides, see below.)
- `calcEnergy` (192-204), output per tick:
  - inactive: 0
  - augmentThrottle: `calcEnergyAugment`
  - stored < minPowerLevel: maxPower
  - stored > maxPowerLevel: minPower
  - otherwise: (maxEnergy - stored) / energyRamp
- `calcEnergyAugment` (206-216): stored >= maxEnergy: 0; stored < minPowerLevel: maxPower; stored >= maxEnergy - energyRamp: 1; otherwise (maxEnergy - stored) / energyRamp.
- Energy stored is `EnergyStorage` (`energyStorage`), max = maxEnergy from the config.
- Fuel burn is `fuelRF`; `generate()` adds `calcEnergy() * energyMod` to stored each tick and burns the same amount of fuel.

### Recipes (`BlockDynamo#postInit`, 189-246)

- Each type uses `RecipeAugmentable(output, defaultAugments, shape)`, shape `" C "`, `"GIG"`, `"IRI"`:
  - C = `TEItems.powerCoilSilver`, R = `dustRedstone`.
  - STEAM: G `gearCopper`, I `ingotCopper`.
  - MAGMATIC: G `gearInvar`, I `ingotInvar`.
  - COMPRESSION: G `gearTin`, I `ingotTin`.
  - REACTANT: G `gearBronze`, I `ingotBronze`.
  - ENERVATION: G `gearElectrum`, I `ingotElectrum`.
- All five are secure-recipe items (`TECraftingHandler.addSecureRecipe`).

### Inventory and GUI

- `SLOTS = {0}`: one fuel/input slot (slot 0). Container slot layout and screen size: UNSURE (`gui/container/dynamo/*`, `gui/client/dynamo/*` not read).
- Steam slot validator: `ContainerDynamoSteam#isItemValid` (20-22), Reactant `ContainerDynamoReactant#isItemValid` (20-22), Enervation `ContainerDynamoEnervation#isItemValid` (20-22): UNSURE.

### Steam dynamo (`TileDynamoSteam`)

- Tanks: `steamTank` 4000 mB, `waterTank` 4000 mB.
- Registration: `TileDynamoSteam#initialize` (47-49).
- `canGenerate` (63-71): steam > 2000 mB: true. Water < maxPower: false. Otherwise: fuelRF > 0 or the slot item has a fuel value.
- `attenuate` (74-83): every time check, `fuelRF -= 10` (floor 0) and `steamTank.drain(minPower)`.
- `generate` (86-121):
  - If steam >= 2000 + steamAmount*energyMod: energy += calcEnergy*energyMod; steam drained by (energy / 2). If fuel remains, steam is filled from water and fuel is reduced by 2 per steam mB; water drained on time check.
  - Else: when fuelRF <= 0 and slot has fuel, `fuelRF += getEnergyValue(item) * fuelMod / 100`, slot item consumed. If fuelRF > 0: steam filled, fuel reduced by 2 per mB, water drained on time check. If steam > 2000: energy += min((steam - 2000)*2, calcEnergy) * energyMod, steam drained by energy/2.
- Fuel values `getEnergyValue` (252-271) and statics (`TileDynamoSteam` 37-41):
  - coal (item 0): 48000 RF (config `Fuels.Steam` / `coal`)
  - charcoal (item 1): 32000 RF (`charcoal`)
  - block of coal: 480000 RF (coal * 10, not configurable)
  - wooden blocks (material wood): 4500 RF (`wood`)
  - other burnable items: UNSURE branch (`GameRegistry.getFuelValue * 10 * 3 / 2`, or 1500 = wood/3 for the excluded case)
- `addFuel(ItemStack, rf)` (243-250): accepted if rf in 640..200,000,000.

### Magmatic dynamo (`TileDynamoMagmatic`)

- Tank: `tank` 4000 mB, render fluid lava 1000 mB. Registration 25-27.
- `canGenerate` (39-41): fuelRF > 0, or tank >= 50 mB.
- `generate` (44-53): when fuelRF <= 0: `fuelRF += getFuelEnergy(fluid) * fuelMod / 100`, drain 50 mB. Then energy += calcEnergy*energyMod, fuelRF -= same.
- Fuels (config `Fuels.Magmatic`, `FuelManager#parseFuels` 60-69): lava 180000 RF; pyrotheum 2000000 RF; any other listed fluid defaults to 180000. Fluid must be registered.

### Compression dynamo (`TileDynamoCompression`)

- Tanks: `fuelTank` 4000 mB, `coolantTank` 4000 mB; render lava 1000. Registration 28-30.
- `canGenerate` (37-43): fuelRF > 0 -> need coolantRF > 0 or coolant >= 50; else coolantRF > 0 ? fuel >= 50 : (fuel >= 50 && coolant >= 50).
- `generate` (46-61): refill fuel (50 mB) when fuelRF <= 0 with `getFuelEnergy*fuelMod/100`; refill coolant (50 mB) when coolantRF <= 0 with `getCoolantEnergy*fuelMod/100`. Then energy += calcEnergy*energyMod, fuelRF and coolantRF each reduced by the same amount.
- Fuels (`Fuels.Compression`): coal 1000000 RF; biofuel 500000; bioethanol 500000; fuel 1500000; oil 150000; other 500000.
- Coolants (`Coolants`): water 400000 RF; cryotheum 4000000; ice 2000000; other 400000. Coolants are used only here.

### Reactant dynamo (`TileDynamoReactant`)

- Tank: `tank` 4000 mB (fluids), render lava 1000. `reactantMod` starts 100. Registration 39-41.
- Fluids (`Fuels.Reactant`): redstone 600000 RF; glowstone 750000; mobessence 500000; sewage 12000; sludge 12000; seedoil 250000; biomass 450000; creosote 200000; other 200000.
- Item reactants (static 250-256): sugar 16000 RF; gunpowder 160000; blaze powder 640000; ghast tear 1600000; nether star 6400000. Reactant modifier `getReactantMod` (246-248): UNSURE.
- `canGenerate` (52-58): fuelRF > 0 -> reactantRF > 0 or slot has reactant; else reactantRF > 0 ? tank >= 50 : (tank >= 50 && slot has reactant).
- `generate` (61-79):
  - When fuelRF <= 0: `fuelRF += fuelEnergy * reactantMod/100 * fuelMod/100`, drain 50 mB.
  - When reactantRF <= 0: `reactantRF += reactantEnergy/100 * fuelMod`, set `reactantMod` from the item, consume the slot item.
  - Then energy += calcEnergy*energyMod; fuelRF and reactantRF each reduced.

### Enervation dynamo (`TileDynamoEnervation`)

- No tank. Registration 32-34.
- Slot fuel: redstone 64000 RF (`Fuels.Enervation` / `redstone`, the only configurable value). Redstone block 640000 RF (= redstone * 10, derived). Other items: `getEnergyValue` (138-151) UNSURE beyond these.
- Any `IEnergyContainerItem` in the slot is drained fully into fuelRF (`extractEnergy(all)`); the item is kept.
- `canGenerate` (46-48): fuelRF > 0, or slot has a fuel value.
- `generate` (51-69): when fuelRF <= 0: container item gives all its energy; otherwise `getEnergyValue*fuelMod/100` and the item is consumed. Then `energy += min(fuelRF, calcEnergy*energyMod)`, fuelRF reduced by that.

## Energy cells (block/cell)

### Block, tiles, items

- `BlockCell extends BlockTEBase`, 5 metas (`BlockCell#Types`): 0 CREATIVE, 1 BASIC, 2 HARDENED, 3 REINFORCED, 4 RESONANT. Names `creative, basic, hardened, reinforced, resonant`.
- Hardness (`BlockCell` static, `HARDNESS`): creative -1 (unbreakable), basic 5, hardened 15, reinforced 20, resonant 20. Resistance (`RESISTANCE`): 1200, 15, 90, 120, 120.
- Tile: `TileCell` (`thermalexpansion.Cell`, `TileCell#initialize` 43-46). Creative meta uses `TileCellCreative extends TileCell`.
- Per-meta enable: `BlockCell` static `enable[]` (config `Recipe.Enable`, as for dynamos).
- Creative tab (`func_149666_a` 70-79) and placement (`func_149689_a` 82-104): UNSURE.
- Break (`getItemStackTag` 167-182): UNSURE.
- Item (`ItemBlockCell implements IEnergyContainerItem`): stores energy in NBT; `getDisplayDamage`/`getMaxDamage`/`isDamaged` (43-55) show an energy bar. `receiveEnergy` 109-127, `extractEnergy` 129-147, `getEnergyStored` 149-155, `getMaxEnergyStored` 157-159: UNSURE in detail. Rarity (57-68) and tooltip (70-107): UNSURE.

### Capacity, send, receive (`TileCell` static 29-32, config 382-404)

| Meta | Capacity (RF) | MaxSend (RF/tick) | MaxReceive (RF/tick) |
|---|---|---|---|
| 0 creative | infinite (-1) | 100000 (config `MaxValue`) | = MaxSend |
| 1 basic | 400000 | 200 | 200 |
| 2 hardened | 2000000 | 800 | 800 |
| 3 reinforced | 20000000 | 8000 | 8000 |
| 4 resonant | 80000000 | 32000 | 32000 |

- Config section `Cell.<Name>`: `Capacity`, `MaxSend`, `MaxReceive` (creative: `MaxValue`). Clamps: capacity >= old/10 and <= next tier's capacity; send/receive >= old/10 and <= old*1000 (creative `MaxValue` same).
- Security: config `Security` / `Cell.All.Securable` default true (`enableSecurity`).

### Sides and transfer (`TileCell#func_145845_h` 99-133, `transferEnergy` 140-150)

- Side config array `DEFAULT_SIDES` = {1, 2, 2, 2, 2, 2} (index = side). Creative: {1,1,1,1,1,1}.
- Only a side whose `sideCache[side] == 1` pushes energy. Meaning of mode 2 and the other modes (`setSide`, `incrSide`, `decrSide`, 329-353): UNSURE.
- Push (`transferEnergy`): `min(energySend, stored)` to the adjacent `IEnergyReceiver` through `VALID_DIRECTIONS[side ^ 1]`. Send value `energySend` set from `MAX_SEND` (where: UNSURE).
- Each tick, if redstone control allows, it walks the 6 sides starting from `outputTracker` (wrapping), pushing while stored > 0, then advances `outputTracker` by 1 mod 6.
- Comparator: `getScaledEnergyStored(15)` changes notify neighbours.
- Light: `getLightValue` stored in `meterTracker`; a change calls `updateLighting` and sends a packet to the client. Light values UNSURE.
- `IEnergyHandler`: `receiveEnergy` (294-298), `extractEnergy` (300-304), `canConnectEnergy` (307-309): UNSURE.
- Creative cell (`TileCellCreative`): own tick (32-44), `transferEnergy` (47-53), `receiveEnergy` (62-64) and `extractEnergy` (67-69): UNSURE.
- Facing: `allowYAxisFacing` (317-319), `rotateBlock` (322-326): UNSURE.
- Portable NBT (`readPortableTagInternal` 180-200, `writePortableTagInternal` 203-209): UNSURE.

### Recipes (`BlockCell#postInit` 211-298)

- BASIC: `" I "`, `"IXI"`, `" P "`: I `ingotCopper`, X `BlockFrame.frameCellBasic`, P `TEItems.powerCoilElectrum`. Pulverizer (4000 energy): 8 redstone + 3 lead ingots.
- HARDENED (three recipes):
  - Shaped: `" I "`, `"IXI"`, `" P "`: I copper, X `frameCellHardened`, P coil electrum.
  - Upgrade from basic: `" I "`, `"IXI"`, `" I "`: I `ingotInvar`, X `cellBasic`. `RecipeUpgradeOverride` integers "Send" (MAX_SEND[1] -> MAX_SEND[2]) and "Recv" (MAX_RECEIVE[1] -> [2]).
  - Shaped alt: `"IYI"`, `"YXY"`, `"IPI"`: I invar, X `frameCellBasic`, Y copper, P coil electrum.
  - Pulverizer (4000): 8 redstone + 3 invar ingots.
- REINFORCED: `" X "`, `"YCY"`, `"IPI"`: C `frameCellReinforcedFull`, I lead ingot, P coil electrum, X and Y `ingotElectrum`. No upgrade recipe.
- RESONANT (two recipes):
  - Shaped: same shape as reinforced with C `frameCellResonantFull`.
  - Upgrade from reinforced: `" I "`, `"IXI"`, `" I "`: I `ingotEnderium`, X `cellReinforced`, Send MAX_SEND[3] -> [4], Recv MAX_RECEIVE[3] -> [4].
- CREATIVE: no craft recipe (secure recipe only).
- All five: `TECraftingHandler.addSecureRecipe`.

### Look and GUI

- Textures: `BlockCell#func_149651_a` (141-164) UNSURE. Renderer `RenderCell` uses 2 centre sprites and `types*2` frame sprites: which sprite is used when, UNSURE.
- Config tab names `CellConfig_` and `CellConfig_CB_` (colour-blind) are texture prefixes (`BlockCell` 44-45, `textureSelection` 46).
- GUI: `GuiCell`, texture `thermalexpansion:textures/gui/Cell.png` (22-23). Slots, screen size, element layout (`updateElementInformation` 71-120, `func_146979_b` 174-236): UNSURE. Side config tab `TabConfigCell` (14-125), `handleSideChange` (106-124).

## Tesseracts (block/ender) — partly read

- `BlockEnder extends BlockTEBase`, static `enable` true and `recipe` true (`BlockEnder` 36-37), `tesseract` item (38).
- Recipes: `postInit` (166-175) and `initialize` (159-164): UNSURE (not read).
- Modes: `ItemBlockEnder.MODES` (15) names the modes; `TransferMode` enum (`TileTesseract` 875-880) and `PacketInfoID` (870-873) are in `TileTesseract.java`.
- `TileTesseract` in the 1.7.10 tree: the outline shows no methods (the class is 46-46 at outline level); the body is not read. Frequency, access (public/friends/private), send/receive behaviour: UNSURE in the 1.7.10 tree.
- `GuiTesseract` (31-206): frequency slider `sl_freq`, text fields `tf_freq` and `tf_name`, buttons assign, clear, add, remove; `TabConfigTesseract` modes `IconSendOnly`, `IconRecvOnly`, `IconSendRecv`, `IconBlocked` (`TabConfigTesseract` 19; `modeSendAll`/`modeReceiveAll` 36-42).
- Tesseract loss: the older tree's transmission loss is removed per `planning/classic-bug-policy.md`.

## Not read yet

- Cells: `ItemBlockCell` energy methods, `TileCell` `receiveEnergy`/`extractEnergy`/`canConnectEnergy`, side mode meanings (`setSide`, mode 2), `getLightValue`, `updateLighting`, `TileCellCreative` tick, cell textures, `BlockCell` place/break NBT, GUI slot layout.
- Tesseracts: the `TileTesseract` body (frequency, access modes, transfer rules), `BlockEnder#postInit` recipes, `ItemBlockEnder#func_77624_a` tooltip. Older tree (`cofh`... `thermalexpansion/transport/block/BlockTeleport`, `TileTeleport`, `GridEnergy`) not read.
- Dynamo: `getLightValue` values, `getComparatorInput`, face sprites per side (`getIcon`), `rotateBlock`, `allowYAxisFacing`, `getActiveIcon`, `TEAugments` numeric tables, `getReactantMod`, the Enervation `getEnergyValue` branches, the Steam `ItemBlockDynamo` tooltip, the `Container`/`Gui` slot and screen sizes, `BlockTEBase` (IDs, base textures).
- Tank (block/tank, partly read, fluid storage): see the `## Tanks` section above.
- Not started: block/strongbox, block/cache, block/device, block/plate, the older `thermalexpansion/energy` (energy cell, restrictor, engines) and `thermalexpansion/transport` (redstone energy conduit `BlockConduit`, `GridEnergy`).

- Dynamo: `getLightValue` values, `getComparatorInput`, face sprites per side (`getIcon`), `rotateBlock`, `allowYAxisFacing`, `getActiveIcon`, `TEAugments` numeric tables, `getReactantMod`, the Enervation `getEnergyValue` branches, the Steam `ItemBlockDynamo` tooltip, the `Container`/`Gui` slot and screen sizes, `BlockTEBase` (IDs, base textures).
- Not started: block/cell, block/ender, block/tank, block/strongbox, block/cache, block/device, block/plate, and the older `thermalexpansion/energy` (cells, engines, restrictor) and `thermalexpansion/transport` (conduits, tesseract).

## Tanks (block/tank, partly read)

- `BlockTank extends BlockTEBase`, 5 metas (`BlockTank#Types` 223-229): 0 CREATIVE, 1 BASIC, 2 HARDENED, 3 REINFORCED, 4 RESONANT.
- Hardness (`BlockTank` 35): creative -1, basic 1, hardened 3, reinforced 4, resonant 4. Resistance (36): 1200, 15, 90, 120, 120.
- Capacity (`TileTank` 30, mB): 1000, 8000, 32000, 128000, 512000 by meta (index 0 = creative array slot, but creative is `TileTankCreative`; its capacity handling UNSURE).
- Tiles: `TileTank` (fluid, `IFluidHandler`, `ITileInfo`), `TileTankCreative` (subclass). Tile registration IDs in `initialize` (40-42): UNSURE.
- Constants: `UPDATE_FACTOR` 4, `RENDER_LEVELS` 128 (fill-level render, 28-29).
- Item: `ItemBlockTank implements IFluidContainerItem`; `getCapacity` (94-96), `fill` (98-150), `drain` (152-180); tooltip 45-86, rarity 32-43, stack limit 24-26 UNSURE values.
- Placement (`func_149689_a` 74-89) and right-click (`func_149727_a` 92-105, fills from containers): UNSURE details.
- Recipes (`postInit` 185-212), creative tab (63-71), textures (137-146), GUI: UNSURE.

## Not read yet (tanks)
- Tank recipes, tile tick and fluid rules, GUI, textures, creative-tank behaviour.
