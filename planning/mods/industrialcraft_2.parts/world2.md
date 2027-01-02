# IC2 world rules, part 2 (crops, cropnalyzer, cropmatron, miner, pump, teleporter, trade, barrel)

Sources: `ic2/api/CropCard.java`, `ic2/core/block/crop/*.java`, `ic2/core/block/TileEntityCrop.java`, `ic2/core/block/crop/IC2Crops.java`. Line numbers are from the decompile. `stat[0..4]` is the array the card returns from `stat(n)`; what each index means is UNCLEAR (not traced).

## 1. Crop cards

### CropCard base defaults (`ic2/api/CropCard.java`)
- `getTextureFile()` = `/ic2/sprites/crops_0.png` (L54-56)
- `growthDuration` = `tier() * 200` (L58-60)
- `weightInfluences` = `(int)(humidity + nutrients + air)` (L64-66)
- `canCross` = `size >= 3` (L68-70)
- `rightclick` = `crop.harvest(true)` (L72-74); `leftclick` = `crop.pick(true)` (L94-96)
- `dropGainChance` = `0.95^tier` (L78-86)
- `getSizeAfterHarvest` = 1 (L90-92)
- `dropSeedChance`: size 1 gives 0; else 0.5, halved at size 2, times `0.8^tier` (L98-113)
- `getSeeds` = `crop.generateSeeds(id, statGrowth, statGain, statResistance, scanLevel)` (L115-117)
- `emitRedstone` false, `getEmittedLight` 0, `tick` nothing (L122-138)
- `onEntityCollision` = entity is a mob ? `ai()` : false (L133-135)
- `isWeed` = `size >= 2 && (id == 0 || statGrowth >= 24)` (L140-142)
- `getId` = index in `cropCardList`; `registerCrop` fills the first free slot, `registerBaseSeed` maps a stack to a crop (L144-221)

### Registration (`IC2Crops.registerCrops`, L37-66)
Crop id = slot in `cropCardList`. Ids 0-21 are fixed; any add-on crop that takes one of them fails with a display error.

| id | card | tier | stat[0..4] | attributes | canGrow (size, light) | canBeHarvested | growthDuration | gain (drop) | sizeAfterHarvest | sprite index | redstone / light | special |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Weed (`CropWeed`) | 0 | 0,0,1,0,5 | Weed, Bad | size<3 | never | 300 | none | default 1 | size+8 | none | leftclick resets the crop (L51-54); collision does nothing (L72-74) |
| 1 | Wheat | 1 | 0,4,0,0,2 | Yellow, Food, Wheat | size<7 && light>=9 | size==7 | 200 (default) | wheat item `up.T` x1 | 2 | size+1 | none | seeds: if gain<=1, growth<=1, resist<=1 then `up.S` else default (L65-67) |
| 2 | Pumpkin | 1 | 0,1,0,3,1 | Orange, Decoration, Stem | size<=3 | size==4 | size3?600:200 | pumpkin block `amq.bd` x1 | 3 | size+15 | none | weight `(int)(h*1.1+n*0.9+air)`; seeds if low stats: `up.bg` x random 1-3 |
| 3 | Melon | 2 | 0,4,0,2,0 | Green, Food, Stem | size<=3 | size==4 | size3?700:250 | 1/3: melon block `amq.bu`; else `up.bf` x 2-5 | 3 | size==4?20:size+15 | none | weight as pumpkin; seeds if low stats: `up.bh` x 1-2 |
| 4 | Dandelion (CropColorFlower) | 2 | 1,1,0,5,1 | Yellow, Flower | size<=3 && light>=12 | size==4 | size3?600:400 | dye meta 11 x1 | 3 | size1:12, size2:13, size3:14, size4:15 | none | discoveredBy Notch |
| 5 | Rose (flower) | 2 | 1,1,0,5,1 | Red, Flower, Rose | as 4 | size==4 | as 4 | dye meta 1 x1 | 3 | size1:12, 2:13, 3:14, 4:21 | none | discoveredBy Notch |
| 6 | Blackthorn (flower) | 2 | 1,1,0,5,1 | Black, Flower, Rose | as 4 | size==4 | as 4 | dye meta 0 x1 | 3 | 1:12, 2:13, 3:14, 4:22 | none | discoveredBy Alblaka |
| 7 | Tulip (flower) | 2 | 1,1,0,5,1 | Purple, Flower, Tulip | as 4 | size==4 | as 4 | dye meta 5 x1 | 3 | 1:12, 2:13, 3:14, 4:23 | none | discoveredBy Alblaka |
| 8 | Cyazint (flower) | 2 | 1,1,0,5,1 | Blue, Flower | as 4 | size==4 | as 4 | dye meta 6 x1 | 3 | 1:12, 2:13, 3:14, 4:24 | none | discoveredBy Alblaka |
| 9 | Venomilia | 3 | 3,1,3,3,3 | Purple, Flower, Tulip, Poison | (size<=4 && light>=12) or size==5 | size>=4 | size>=3?600:400 | size5: grinpowder x1; size4: dye meta 5 x1; else null | 3 | size<=3: size+11; 4:23; 5:25 | none | see below |
| 10 | Reed | 2 | 0,0,1,0,2 | Reed | size<3 | size>1 | 200 (fixed) | sugar cane `up.aJ` x (size-1) | default 1 | size+27 | none | weight `(int)(h*1.2+n+air*0.8)`; collision returns false (L71-73); seeds default |
| 11 | Stickreed | 4 | 2,0,1,0,1 | Reed, Resin | size<4 | size>1 | size4?400:100 | size<=3: `up.aJ` x (size-1); else resin `Ic2Items.resin` x1 | size4: 3 - random(3); else 1 | size+27 | none | weight `(int)(h*1.2+n+air*0.8)`; collision returns false (L78-80) |
| 12 | Cocoa | 3 | 1,3,0,4,0 | Brown, Food, Stem | size<=3 && nutrients>=3 | size==4 | size3?900:400 | cocoa dye meta 3 x1 | 3 | size==4?26:size+15 | none | weight `(int)(h*0.8+n*1.3+air*0.9)` |
| 13 | Ferru | 6 | 2,0,0,1,0 | Gray, Leaves, Metal | size<3, or size==3 && block below `amq.K` | size==4 | size3?2000:800 | small iron dust x1 | 2 | size==4?35:31+size | none | dropGainChance = default / 2 |
| 14 | Aurelia | 8 | 2,0,0,2,0 | Gold, Leaves, Metal | size<3, or size==3 && block below `amq.J` | size==4 | size3?2200:1000 | `up.bq` x1 | 2 | size==4?36:31+size | none | |
| 15 | Redwheat | 6 | 3,0,0,2,0 | Red, Redstone, Wheat | size<7 && light 5..10 | size==7 | 600 | see below | 2 | size==7?27:size+1 | redstone when size==7; light 7 when size==7 else 0 | dropGainChance 0.5 fixed |
| 16 | Nether Wart | 5 | 4,2,0,2,1 | Red, Nether, Ingredient, Soulsand | size<3 | size==3 | default 1000 | `up.br` x1 | default 1 | size+36 | none | dropGainChance 2.0 fixed; tick (see below) |
| 17 | Terra Wart | 5 | 2,4,0,3,0 | Blue, Aether, Consumable, Snow | size<3 | size==3 | default 1000 | `Ic2Items.terraWart` x1 | default 1 | size==1?37:size+38 | none | dropGainChance 0.8 fixed; tick (see below) |
| 18 | Coffee | 7 | 1,4,1,2,0 | Leaves, Ingrident (sic), Beans | size<5 && light>=9 | size>=4 | size3: base*0.5; size4: base*1.5; else base (base = 1400) | size4: null; else coffee beans x1 | 3 | size5:43, size4:42, else size+31 | none | weight `(int)(0.4h+1.4n+1.2air)` |
| 19 | Hops | 5 | 2,2,0,1,1 | Green, Ingredient, Wheat | size<7 && light>=9 | size==7 | 600 | `Ic2Items.hops` x1 | 3 | size>=5?size+39:size+1 | none | |
| 20 | Carrots (CropSeedFood) | 2 | 0,4,0,0,2 | Orange, Food, Carrots | size<3 && light>=9 | size==3 | 400 | carrot `up.bK` x1 | 1 | size<3?47+size:50 | none | seed item name "Carrots" |
| 21 | Potato (extends CropSeedFood) | 2 | as 20 | Yellow, Food, Potato | as 20 | size==3 | 400 | 1/50: poisonous potato `up.bN`; else potato `up.bL` x1 | 1 | size<3?47+size:51 | none | |

Venomilia special (L86-116): right-click and left-click first call `onEntityCollision` for a non-sneaking player, then `harvest(true)` / `pick(true)`. Collision at size 5 on a mob: a sneaking player escapes with 1/50 chance skipped; otherwise the mob gets potion id 19 (Poison) for `(random(10)+5)*20` ticks, size drops to 4, `updateState()`. `isWeed` = size==5 && statGrowth>=8. The sneaking check is `ah()` (name UNCLEAR, not traced).

Nether Wart tick (L72-81): on soul sand (`amq.bf`) and canGrow: `growthPoints += calcGrowthRate()*0.5`; else on `amq.aX` with `nextInt(300)==0`: id becomes Terra Wart. Terra Wart tick (L68-77) is the mirror: on `amq.aX` grows; on soul sand with 1/300 becomes Nether Wart.

Redwheat gain (L66-68): wheat `up.T` when `!crop.k.A(x,y,z)` and a coin flip is false, else redstone `up.aC`. The `A(x,y,z)` check is UNCLEAR (not traced).

## 2. TileEntityCrop handlers (`ic2/core/block/TileEntityCrop.java`)

- `leftclick(player)` (L386-402): if id < 0: if upgraded, clear upgraded, drop `Ic2Items.crop` and return true; else false. Otherwise the card's `leftclick`.
- `rightclick(player)` (L459-555), held item checked in this order when a crop is present (id >= 0 unless noted):
  1. id < 0 only: `Ic2Items.crop` and not upgraded: consume one, set upgraded, return true. Else try `applyBaseSeed`.
  2. Cropnalyzer item: sends `getScanned()` to the player (or "Unknown Crop"), returns true.
  3. Water (`up.ax` or water cell): if waterStorage < 10 set it to 10, return true; else return whether it was `up.ax` (bucket).
  4. Nutrient item `up.S`: if nutrientStorage <= 50, add 25, consume one, return true; else false.
  5. Bone meal (`up.aW` meta 15) or Fertilizer: `applyFertilizer(true)`; consume one on success.
  6. Hydrating cell: `applyHydration(true, stack)`.
  7. Weed-Ex: `applyWeedEx(true)`; damages the item by 1; consume when broken or empty.
  8. Otherwise, if id >= 0 the card's `rightclick`; if id < 0 false.
- `harvest(manual)` (L660-697): needs id >= 0 and `canBeHarvested`. `chance = dropGainChance()`, times 1.03 per statGain; subtract a random float; `drop` = number of extra loops while chance > 0. Each drop gets `getGain()`; with `nextInt(100) <= statGain` the stack grows by 1. Then `size = getSizeAfterHarvest()`, drop the items.
- `pick(manual)` (L405-457): fails if id < 0. `bonus = harvest(false)`. `firstchance = dropSeedChance()` times 1.1 per statResistance.
  - If bonus: drop one seed when `rand <= (firstchance+1)*0.8`; second chance `chance = dropSeedChance + statGrowth/100`, times 0.8 if not manual, times 0.95 per statGain above 23 (the loop starts at 23, UNCLEAR whether intended); drop when `rand <= chance`.
  - Else: one seed when `rand <= firstchance*1.5`.
  - Each seed is `getSeeds()`. Then `reset()`; drop the items (non-cropSeed stacks lose their NBT).
- `applyBaseSeed(stack, player)` (L557-579): `CropCard.getBaseSeed(stack)`; needs `stack.a >= seed.stackSize`; `tryPlantIn(...)`; consume `stackSize` (or the container item for a container item).
- `tryPlantIn(id, size, growth, gain, resist, scan)` (L581-598): only if id <= -1, i > 0, not upgraded, and `getCrop(i).canGrow(this)`; `reset()`; set id, size, the three stats and scanLevel.
- `applyFertilizer(manual)` (L600-607): fails if nutrientStorage >= 100; adds 100 (manual) or 90.
- `applyHydration(manual, stack)` (L609-626): if (manual or water < 180) and water < 200: `apply = manual ? 200-water : 180-water`, capped at the stack's free capacity; `stack.a(apply)`; drain by one item when full; water += apply.
- `applyWeedEx(manual)` (L628-657): if (ex < 100 or not manual) and ex < 150: ex += 50. Trigger 1/3 (1/5 manual). If id > 0, ex >= 75 and triggered: pick `nextInt(5)` (fall-through cascade: case 0 lowers statGrowth, then statGain, then statResistance; case 1 lowers statGain, then statResistance; default lowers statResistance, each only above 0).
- `calcTrampling()` (L851-858): on the server only, 1/100 and `nextInt(40) > statResistance`: reset, and the block below becomes `amq.y` (dirt, meta 0).
- `onEntityCollision(entity)` (L872-878): id >= 0 and card returns true: `calcTrampling()`.
- `reset()` (L881-895): id -1, size 0, customData 16 shorts, stats 0, nutrients/airQuality/humidity -1, growthPoints 0, upgraded false, scanLevel 0.
- `calcGrowthRate()` (L825-849): `base = 3 + random(7) + statGrowth`. `need = (tier-1)*4 + statGrowth + statGain + statResistance` (min 0). `have = weightInfluences(...)*5`. If have >= need: `base *= (100 + (have-need))/100`. Else `neg = (need-have)*4`; if neg > 100 and `nextInt(32) > statResistance`: reset, base 0; else `base *= (100-neg)/100`, floored at 0.

## Surprising rules
- Redwheat, Ferru and Aurelia have fixed drop chances or half chances that differ from the base formula (see table).
- Coffee's growth is per size, not tier-based only.
- Venomilia at size 5 is the only crop that stings mobs.
- `calcGrowthRate` can reset the crop outright when the environment is very bad and resistance is low.
- Two wart crops convert into each other by block below (soul sand vs terra wart block), and each conversion is a 1/300 roll.

## Not done yet (part 2 and 3 of the order)
Missing: ItemCropSeed (NBT, scan display, names), BaseSeed list beyond IC2Crops registration (seeds given by vanilla items are listed above under `registerBaseSeeds`, L68-81: wheat seed, pumpkin seed, melon seed, nether wart, terra wart, coffee beans, reed, cocoa dye meta 3, red/yellow flowers, carrot, potato, each with stats 1,1,1,1 except reed 1,3,0,2 and cocoa 0,0,0,0; the base seed stats order is UNCLEAR), attemptCrossing, generateWeed, ItemCropnalyzer container and EU, ItemWeedEx, ItemFertilizer, TileEntityCropmatron (container, GUI, scan), TileEntityMiner, TileEntityPump, TileEntityTeleporter, ItemFrequencyTransmitter, TileEntityTradeOMat, TileEntityEnergyOMat, TileEntityLuminator, TileEntityPersonalChest, BlockBarrel, ItemBooze, ItemMugCoffee, ItemTerraWart, ItemTinCan.

## 3. Crop seeds, cropnalyzer, cropmatron

### ItemCropSeed (`ic2/core/item/ItemCropSeed.java`)
- NBT keys on the stack: `id`, `growth`, `gain`, `resistance`, `scan` (L77-87, read by the static getters L89-113).
- Display name (`d`, L19-30): no stack or scan 0: `item.cropSeedUn`; scan < 0: `item.cropSeedInvalid`; else `item.cropSeed` + id.
- Tooltip (L40-46): only when scan >= 4, lines `Gr <growth>`, `Ga <gain>`, `Re <resistance>`.
- Right-click on a crop (L48-67): `tryPlantIn(id, 1, growth, gain, resistance, scan)` on a `TileEntityCrop`; on success the held stack is cleared.
- Creative list (L69-75): every existing crop id with growth 1, gain 1, resistance 1, scan 4.

### HandHeldCropnalyzer (`ic2/core/item/tool/HandHeldCropnalyzer.java`)
- Inventory 3 slots: [0] seed in, [1] scanned seed out, [2] electric charge (L16-17).
- `tickCallback` (L167-190): runs only when slot 1 is empty and slot 0 is a crop seed. Level = scan from stack; at level 4 the seed moves to slot 1 with no charge. Else slot 2 must be an electric item; `ned = energyForLevel(level)`; discharge `ned` (tier 2, not simulated); if discharged less than `ned`, stop; else scan +1 and move the seed to slot 1.
- `energyForLevel` (L192-203): level 1 = 90 EU, 2 = 900, 3 = 9000, any other (incl. 0) = 10.
- `getSeedTier` (L217-254): tier 1-16 as Roman numerals I to XVI; other values give "0".
- Right-click on a crop with the cropnalyzer (`TileEntityCrop.rightclick`, L479-489): the scanned text (`getScanned()`) goes to the player; "Unknown Crop" if null.

### ContainerCropmatron (`ic2/core/block/machine/ContainerCropmatron.java`)
Machine slots, with [x, y] (L14-22):
- 0, 1, 2 fertilizer: [62,20], [62,38], [62,56]
- 3, 4, 5 hydrating cell: [98,20], [98,38], [98,56]
- 6, 7, 8 weed-ex: [134,20], [134,38], [134,56]

Player inventory (L24-32): rows at y = 84, 102, 120 with x = 8 + 18*k; hotbar at y = 142. `guiInventorySize()` = 9 (L66-68).

### TileEntityCropmatron (`ic2/core/block/machine/tileentity/TileEntityCropmatron.java`)
- Energy: `maxEnergy` 1000, `maxInput` 32 (L18-25). `injectEnergy` above 32 EU explodes the machine (`IC2.explodeMachineAt`), returns 0 (L162-176). Overflow above 1000 is returned, energy clamped to 1000.
- Gauge (L148-159): `energy * i / 1000`, 0 when energy <= 0, capped at i.
- Scan (L70-109), one step per call. The scan position first advances: X from -4 to 4 (fastest), then Z from -4 to 4, then Y from -1 to 1 (the start value -4 means the first position used is -3). Each call costs 1 EU. If the block at (x+scanX, y+scanY, z+scanZ) is a `TileEntityCrop`:
  1. `updateSlots()` (L117-124): slot moves, `moveFrom(1,0)`, `(2,1)`, `(4,3)`, `(5,4)`, `(7,6)`, `(8,7)` (the body of `moveFrom`, L126-131, not read: UNCLEAR beyond the name).
  2. Fertilizer in slot 0 and `applyFertilizer(false)` (adds 90 nutrients): costs 10 EU, one item removed.
  3. Hydrating cell in slot 3 and `applyHydration(false, cell)` (fills to 180 water, not 200): costs 10 EU, `checkStackSizeZero(3)`.
  4. Weed-ex in slot 6 and `applyWeedEx(false)`: costs 10 EU, damages the item by 1; when broken, one item is removed.
- Automation sides (L202-215): UP uses slots 3-5, DOWN uses 6-8, other sides 0-2; 3 slots per side.
- Scan timing: the tick that calls `scan()` is not read (UNCLEAR, g() at L63-68 not traced).

## Surprising rules
- The cropmatron scans only one crop per step, at 1 EU per step even when it finds nothing; the box is 9 x 3 x 9 (X and Z -4..4, Y -1..1).
- Hydration in the cropmatron stops at 180; manual hydration goes to 200.
- A cropseed with scan 4 is the only tier that shows growth/gain/resistance.
- Analysis at level 4 costs nothing (the seed is only moved).

## Still missing
Cropnalyzer container and its GUI texts; cropmatron GUI texts; BaseSeed stat ordering; attemptCrossing, generateWeed; sections 4 (Miner, Pump, Teleporter, frequency transmitter), 5 (Trade-O-Mat, Energy O-Mat, Luminator, Personal Chest), 6 (Barrel, Booze, Coffee mug, Terra wart, Tin can).

## 4. Trade-O-Mat (`ic2/core/block/personal/`)

Container slots, closed view (`ContainerTradeOMatClosed.java` L13-16):
- 0 wanted stock display [50,19]; 1 offer stock display [50,38] (both `SlotDisplay`)
- 2 input [143,17]; 3 output [143,53]
- player inventory and hotbar as the cropmatron (y = 84/102/120, hotbar y = 142). `guiInventorySize()` = 4 (L58-60).
- The constructor calls `updateStock()` (L12). The open view (`ContainerTradeOMatOpen`, L9-25) is not read: UNCLEAR.

`TileEntityTradeOMat.g()` (L52-125), run each tick:
1. Needs inventory[0] (want), [1] (offer), [2] (input) set; input matches want and input count >= want count; output [3] empty or matches offer with room for one more trade.
2. Loops the six directions. A target counts if it is an inventory with at least 18 slots, and if it is a `TileEntityPersonalChest` its owner must equal this owner (L67-69).
3. In the target: `inputSpace` = free room for the want item, `outputAvailable` = offer item count. `outputSpace` = room left in output.
4. `tradeCount = min(input / want, inputSpace / want, outputSpace / offer, outputAvailable / offer)` (L89-92). If > 0: remove `want * tradeCount` from input (cleared at 0); take `offer * tradeCount` from target into output; put the want stack into target; `totalTradeCount += tradeCount`; send network event 0 (EventTrade, L113); mark dirty; stop at the first target that traded.
5. A trade calls `updateStock()`.

`updateStock()` (L135-152): `stock` = total count of the offer item across qualifying adjacent inventories (same owner and 18+ slots rule). Sent to the GUI through `getNetworkedFields`.

GUI classes `GuiTradeOMatClosed` / `GuiTradeOMatOpen` (L8-43, L8-40) hold labels for "want", "offer", "stock" and total trades. Their draw code is not read: UNCLEAR.

Infinite mode: not seen in `g()`. UNCLEAR, not checked in `TileEntityTradeOMat` L1-125 beyond the trade path.

## 5. Barrel (`ic2/core/block/TileEntityBarrel.java`, `BlockBarrel.java`)

BlockBarrel: rightclick (L32-34) and placement (L36-53) are the block side; not read beyond the signatures.

`TileEntityBarrel.rightclick(player)` (L96-222), held item (`cur`) checked in this order; "sneaking" is `player.ah()` (as elsewhere):
- Vanilla item `up.ax` (bucket): needs `detailed`, `boozeAmount < 32`, `type <= 1`. Sets `type = 1`, changes the held item to `up.aw`, `boozeAmount += 1`. Returns true.
- Water cell: needs `detailed`, `type <= 1`. `type = 1`. Gives the held count, or 1 when sneaking, capped at `32 - boozeAmount`. Consumes it. Returns true.
- Wheat `up.T`: needs `detailed`, `type <= 1`. `type = 1`. Count (1 when sneaking) capped at `64 - wheatCount`. Consumes it. `alterComposition()`.
- Hops (`Ic2Items.hops`): as wheat, with `hopsCount`, cap 64. `alterComposition()`.
- Sugar item `up.aJ` (reed item in CropReed L66-68): needs `age <= 600` and `type` 0 or 2. `type = 2`. Count (1 when sneaking) capped at `32 - boozeAmount`. Consumes it.
- Anything else: false.

Other methods (not read): `alterComposition` L224-244, `drainLiquid` L246-279, `enforceUndetailed` L281-352, `useTreetapOn` L354-370, `calculateMetaValue` L376-411, `timeNedForRum` L413-415.

## Still missing
Trade-O-Mat open container and GUI draw; infinite mode check; Energy O-Mat; Luminator; Personal Chest container; Miner, Pump, Teleporter cost and getAvailableEnergy, frequency transmitter; Booze drink effects; Coffee mug; Terra wart item; Tin can; barrel alterComposition / type names; cropnalyzer and cropmatron GUI texts; BaseSeed stat ordering; attemptCrossing, generateWeed.
