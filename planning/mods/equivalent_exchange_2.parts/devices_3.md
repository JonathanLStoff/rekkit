# Equivalent Rust 2: devices, part 3

## 1. Transmutation (portable tablet)

### Item: transmutation tablet (ItemTransTablet, ItemEECharged)
- Right click in air, or use on a block: opens the tablet GUI (GuiIds.PORT_TRANS_TABLE). Server side only opens it. ItemTransTablet#a, #a(block use)
- doAlternate and doExtra also open it. Left click, toggle, charge tick and uncharge do nothing. ItemTransTablet#doLeftClick..doUncharge
- Constructor passes damage/charge 0 to ItemEECharged. ItemTransTablet#ctor (the base class was not read: NOT READ)

### Grid data (TransTabletData, one per player, saved in world map data under "tablet_" + player name)
- Fields: latentEnergy, currentEnergy, learned (ticks, 0-60), items[0..25], isFuelLocked, isMatterLocked, knowledge map, readTome.
- Lock states: 0 = no lock, 1 = matter lock (accepts non-fuel only), 2 = fuel lock (accepts fuel only).
  - matchesLock: fuel lock -> only EEMaps.isFuel items match. Otherwise matter lock -> only non-fuel items match. Otherwise all match. TransTabletData#matchesLock
  - fuelLock / matterLock / unlock set the flags and refresh the grid. TransTabletData#fuelLock..unlock
  - The GUI label: fuel lock "Fuel", matter lock "Matter", both "Full Lock", none "No Lock". GuiTransmutation#d
- Tick (server): if latent + current == 0, unlock. Then calculateEMC, then displayResults(latent + current). TransTabletData#onUpdate

### Learning an item
- An item is learned (added to the player's knowledge) when it is in input slots 0-7 and it has EMC > 0, or it is a klein star. calculateEMC, SlotConsume#d(stack)
- Learning sets learned = 60 (the "Learned!" banner ticks down by 1 per GUI draw). TransTabletData#calculateEMC, GuiTransmutation#d
- Player knowledge: pushKnowledge(id, meta). If the item has subtypes (yr.e[id].i()), meta is forced to 0. Does nothing if the item id is not an item. TransTabletData#pushKnowledge
- Knowledge is per (id, meta). If meta is "ist.e()" the meta is forced to 0 (the meaning of e() was not read: NOT READ). TransTabletData#playerKnows
- Alchemy tome (EEItem.alchemyTome): when it is put in, readTome = true and every item counts as known. TransTabletData#pushTome, #playerKnows

### Which items cannot be learned or fed in
- Items with EMC 0 are rejected from input slots 0-7 (dropped as an item on the player), unless they are klein stars or the tome. TransTabletData#calculateEMC, TransTabletData#rejectItem
- Consume slot (9) rejects klein stars and EMC 0 items (the tome is allowed). SlotConsume#a(stack)
- Input slots (0-8) accept any klein star, and any item that matches the lock (tome always accepted). SlotTransmuteInput#a(stack)
- Items not matching the lock are rejected from slots 0-7. TransTabletData#calculateEMC
- Output slots (10-25) never take a stack from the player. SlotTransmute#a(stack) returns false.

### Latent energy: in and out
- In, from the consume slot (9): for each item placed, latent += EMC of one item, repeated for the stack size; the item is consumed. Only if the item matches the lock. Then the lock is set from the item (fuel or matter) if the grid was unlocked. SlotConsume#d(stack)
- In, from klein stars (slots 0-7): each klein star is topped up from latent energy up to its max points. latent -= moved amount. TransTabletData#calculateEMC
- currentEnergy = sum of EMC of matching items in slots 0-7, plus klein points of klein stars there. TransTabletData#calculateEMC
- Out, when a result is taken (slots 10-25): latent = latent + (current - klein total) - EMC(result).
  - Then each input stack in slots 0-7 loses 1 (klein stars instead drain klein points if latent is negative, up to what is needed). Input stacks at 0 are removed.
  - Then calculateEMC and grid refresh. SlotTransmute#b(result)
- Taking a result is blocked if latent + current < EMC(result). ContainerTransmutation#grabResult
- Shift-click of a result into the inventory: same EMC check. ContainerTransmutation#a(slot, ...) (the full shift-click path, lines 433-546 of slotClick, was NOT READ)
- Taking a player-side output into the grid: the stack moves to slot 9 target only if affordable. NOT READ in full.
- Closing the GUI returns every grid stack (slots 0-24 in the grid) to the player, dropping what does not fit. ContainerTransmutation#a(player)

### Output grid: what it shows and in what order (TransTabletData#displayResults)
- Runs on every grid change and every tick. Energy = latent + current.
- Slots 0-7 are cleared of any item whose EMC is above energy, not matching the lock, duplicated on the grid (isOnGridBut), or above the target EMC.
- Slot 9 (echo): when the target (slot 8) has EMC > 0, energy > target EMC, and it matches the lock, slot 9 = one target.
- Slot 10 (first result): the target itself, when energy >= target EMC, EMC > 0 and matches the lock.
- Slots 10-25 then get candidates: loop item ids in ascending order, each meta from 0 to its max meta. A candidate is kept when:
  - it is not already on the grid (isOnGrid), matches the lock, and has EMC != 0,
  - EMC <= EMC of the target (when a target exists),
  - the player knows it,
  - energy >= EMC,
  - EMC > EMC of what is already in that slot.
  So each slot ends up with the most valuable affordable item seen, in id order, and a later item needs strictly more EMC to replace it.
- The grid is rebuilt from the target and energy each time, so slots are overwritten in id order. The exact ordering across slots 10-25 follows the slot loop.
- Target (slot 8) is the limit: nothing above its EMC is shown. Empty target means no limit.
- Klein stars in slots 0-7 contribute klein points, not EMC. TransTabletData#kleinEMCTotal

### Slots: index, x,y, class (container index order in ContainerTransmutation)
- 0 (43,29) SlotTransmuteInput
- 1 (34,47) SlotTransmuteInput
- 2 (52,47) SlotTransmuteInput
- 3 (16,56) SlotTransmuteInput
- 4 (70,56) SlotTransmuteInput
- 5 (34,65) SlotTransmuteInput
- 6 (52,65) SlotTransmuteInput
- 7 (43,83) SlotTransmuteInput
- 8 (158,56) SlotTransmuteInput, the target (lock) slot. Its item is the grid's target.
- 9 (107,103) SlotConsume
- 10 (158,15) SlotTransmute, the target echo / first result
- 11 (140,19) SlotTransmute
- 12 (176,19) SlotTransmute
- 13 (123,36) SlotTransmute
- 14 (158,37) SlotTransmute
- 15 (193,36) SlotTransmute
- 16 (116,56) SlotTransmute
- 17 (139,56) SlotTransmute
- 18 (177,56) SlotTransmute
- 19 (199,56) SlotTransmute
- 20 (123,76) SlotTransmute
- 21 (158,75) SlotTransmute
- 22 (193,76) SlotTransmute
- 23 (140,93) SlotTransmute
- 24 (176,93) SlotTransmute
- 25 (158,97) SlotTransmute
- 26-52 player main inventory (player slots 9-35), x = 35 + col*18, y = 123 + row*18
- 53-61 player hotbar (player slots 0-8), x = 35 + col*18, y = 181
- Stack limit of an output stack is 1 (result slots are set to size 1). ContainerTransmutation#ctor, displayResults
- The tablet's 25 grid slots and 8 input slots are sent to the grid via the item list (TransTabletData.items 0-25).

### GUI
- Texture: /ee/art/gui/transmute.png, drawn at (0,0) over the whole window.
- Window: 228 x 202 pixels.
- Text (color 4210752):
  - "Transmutation" at (28, 6)
  - lock label at (110, 6): "Full Lock" / "Fuel" / "Matter" / "No Lock"
  - "EMC: " + energy with thousands separators at (6, 106)
  - when learned > 0: vertical "Learned!" letters at x 98..107, y 36, 44, 52, 60, 68, 76, 84, and "!" at (107, 92). learned counts down by 1 per draw. GuiTransmutation#d
- Energy shown = latent + current (long). TransTabletData#getDisplayEnergy
- Container sync: latent and current are sent as 16-bit halves (ids 0-3), learned as id 4, lock as id 5 (0 none, 1 matter, 2 fuel). ContainerTransmutation#a(), #a(int,int)

## 2. Dark matter pedestal (TilePedestal, BlockEEPedestal)

### Block (BlockEEPedestal, 4 facings from meta bits 0-1; placement keeps meta bits 2-3)
- Placed with a player: the tile gets that player (its name is used later for Grimarch). BlockEEPedestal#a(place)
- Collision: base box 0.2..0.8 x 0..0.8 (y 0..0.7 full) plus, when facing bits are set, three boxes: (0.2,0,0.2)-(0.8,0.15,0.8), (0.4,0.15,0.4)-(0.6,0.65,0.6), (0.3,0.65,0.3)-(0.7,0.7,0.7). BlockEEPedestal#a(collision)
- Right click (no sneak): tile.activate(player). Sneak right click: opens GuiPedestal (ContainerPedestal, 1 slot). BlockEEPedestal#b(click)
- Redstone: on a neighbour change, if the block is indirectly powered and activationCooldown <= 0, tile.activate() (no player). BlockEEPedestal#a(neighbour). A Grimarch ring is never switched on by redstone (activate() returns early for it).
- Breaking it drops the contents (all stacks, random 10-30 size splits, 0.2 up). BlockEEPedestal#b_(break)
- Light value: BlockEEPedestal#getLightValue (not read: NOT READ). Creative items: 1 block. Stack limit of the tile slot: 64. TilePedestal#d

### Tile storage and item rules (TilePedestal)
- One slot (items[0]). Anything inserted or NBT-loaded goes there. TilePedestal#a(setItem)
- When the slot changes (TilePedestal#j):
  - Empty slot: every effect stops (resetAll).
  - Item is a pedestal item (EEMaps.isPedestalItem): effects reset, then the matching flag is set (table below).
  - Any other item: dropped as an item entity with pickup delay 10 and the slot emptied. The block is re-rendered.
- Pedestal item -> effect flag (TilePedestal#j):
  - Interdiction torch, meta 0 (BlockEETorch item): interdictionActive. The torch changes the block (updateBlock)
  - Evertide (EEItem.evertide): evertideActive
  - Grimarch ring: grimarchActive
  - Harvest ring: harvestActive
  - Zero ring: zeroActive (doZero is defined but NOT called from the tick; zero effect runs from doFreezeOverTime only if the flag is set in the tick: see below)
  - Ignition ring: ignitionActive
  - Repair charm: repairActive
  - Soulstone: soulstoneActive
  - Swiftwolf ring: swiftwolfActive
  - Volcanite: volcaniteActive
  - Watch of time: watchActive
  - Attraction ring: attractionActive
- Note: zeroActive is set in j() but the tick (n_) has no branch for it. Zero ring: no effect in this code path. (The freeze code exists as doFreezeOverTime, called from doZero.)
- Unknown pedestal items (in the list but not in the chain): updateBlock and reset, no effect. TilePedestal#j

### Switching on (activate)
- Right click or redstone toggles activated when items[0] is a pedestal item and activationCooldown <= 0. Plays "transmute" sound (0.6 vol). Particles: flame x4 on, smoke x4 off. TilePedestal#activate(player), #activate()
- Each toggle sets initActivation or initDeactivation. Cooldown after a toggle: 20 ticks for most effects, 60 for volcanite and evertide. The tick decrements cooldown.
- Redstone toggle cannot switch Grimarch on or off. Player right click can.
- Changing or removing the item resets everything (activated = false).
- Costs: no EMC, fuel or item is used anywhere in the pedestal code. Only the cooldown.
- Each tick (n_): when active and the block at the tile is this tile, ambient portal and flame particles (for display). Then each active effect runs.

### Effects (all radii are from the pedestal block, tick based; "mob" = yy class, "living" = acq)
- Attraction (ring, 10 block radius, box +-10 for living and items): every tick when active
  - Living non-player entities within a 6-block sphere are pulled toward the centre. Pull = 0.02 * 216 / dist^4 * dist-vector, capped at 0.1 per axis, then *1.4 (x,z) and *1.2 (y). Entities that are item stacks (fq): x,z *1.8 and y *2.8. TilePedestal#pullEntities
  - Loot balls and item entities within the 6-block sphere (dist^4 <= 1296) are pulled, capped at 0.1 per axis, *1.2 (TilePedestal#PullItems).
  - Items inside 1.25 blocks of the centre: GrabItems pushes them into a container (PushStack / tryDropInChest; tryDropInChest is in TileEE, NOT READ).
- Interdiction (9 block scan, 6 block effect): every tick when active
  - Scans mobs, class nm, class bt in a 9-block box. Players are skipped.
  - Each entity within 6 blocks (dist^4 <= 1296) is pushed away: x and z set to +-0.22 (sign away), y set to 0.12 if it is above 0.2 or below -0.1. TilePedestal#PushEntities
- Watch of time (10 blocks): on activate, EEBase.addPedestalCoords (time factor on). Each tick, every entity in a 10-block box has motion x,z divided by (4^4 + 1) = 257 and y falling divided by 1 + 0.002*(16+1) = 1.034 (falling only). Item entities (fq), grim arrows, philosopher, lava, water, wind essences, hyperkinesis and pyrokinesis are exempt. TilePedestal#slowEntities. Off: EEBase.validatePedestalCoords. Cooldown 20.
- Volcanite (one shot): on activation, cooldown 60, world rain and thunder are both cleared (setRaining false, rain time 0; setThundering false, thunder time 0). Stays "active" until cooldown reaches 0 (then off). TilePedestal#doVolcanite
- Evertide (one shot): on activation, cooldown 60. If not raining: rain on for 6000 ticks. If raining: rain time += 6000. Off when cooldown reaches 0. TilePedestal#doEvertide
- Swiftwolf (storms): while active, each tick, a bolt chance of 1 in N, N = 1000 / ((thundering ? 2 : 1) * (raining ? 2 : 1)). On a hit, a bolt is placed on the top block of the first non-air column found in an 11x11 search around the pedestal (the code assigns the X and Z offsets crossed: as written). Every tick, each mob (class yy) inside the 10-block box: chance 1 in 60 to be struck at its position. Bolt count per strike: thunder = 1 bolt plus a loop of extra bolts (loop bound nextInt(3), re-rolled each pass); rain only = 1 bolt plus a loop (bound nextInt(2)); clear = 1 bolt. TilePedestal#doSwiftwolf
- Soulstone (10 blocks): every 20 ticks, each player inside the 10-block box with health < 20 gets heal(1) (half a heart) and the heal sound. Cooldown 20 on activation. TilePedestal#doSoulstone, #HealForPlayer
- Ignition (10 blocks): every tick, each mob (class yy) in the 10-block box has a 1 in 5 chance of taking 3 fire damage and being set on fire for 40 seconds. Cooldown 20. TilePedestal#doIgnition
- Zero ring: zeroActive is set, but the tick (n_) has no branch for it, so the ring does nothing in this code path. doZero exists and calls doFreezeOverTime, but nothing in the tick calls doZero (other callers NOT READ). doFreezeOverTime, if called: mobs within a 5-block box have x and z motion *0.2 when moving positive. Blocks in a 9x9x9 box (x,z range -4..4, y -4..4): 1 in 20 per spot: a solid block below an air spot becomes snow (pb.aS) or ice (pb.aT) per the two material tests (acn.g, acn.h: which material is which is NOT RESOLVED); 1 in 3 for material acn.g with air above: pb.aT; 1 in 3 for acn.h with air above and meta 0: pb.ap (obsidian). TilePedestal#doFreezeOverTime
- Repair charm (10 blocks): each tick, each player in range calls RepairForPlayer. Counter repairTimer is shared: it increments per call and resets at >= 2 (so every third tick). When it resets, every inventory item (main and armour: inventory a and b arrays) that is damageable (itemstack.e()) and whose damage >= 1 gets damage reduced by 1, except stacks whose id is in EEMaps.chargedItems. TilePedestal#RepairForPlayer. (Debug prints are in the code; not part of the port.)
- Grimarch (10 blocks, needs a player set by right click): every tick, counter 40 on start. Counter 0..4 window: each living non-player entity in the box is shot with a grim arrow (EntityGrimArrow) from 2 blocks above the pedestal, one arrow per entity per window. Counter reset to 40 after 0. Counter >= 5: count down. Sound: random.bow 0.8. TilePedestal#doGrimarch, #ShootArrowAt
- Harvest ring (5 block cube, 11x11x11): each tick when active
  - Passive: wheat (pb.az) grows (meta +1 up to 7) with chance 1 in 600 per block. Sugar cane (pb.aX) and cactus (pb.aV) grow a block above (air) with chance 1 in 600, only if the block 4 below is not the same plant. Dirt (pb.v) with air above becomes grass (pb.u) with chance 1 in 800. Grass (pb.u) with air above gets a plant (qk.X, meta 1, the id is not in the letters table) with chance 1 in 4000. Flowers and mushrooms (qk.ad, qk.ae, qk.af, qk.ag) spread sideways with chance 1 in 1800 or 1 in 800 onto grass. TilePedestal#doPassiveHarvest
  - Active: fully grown wheat (meta >= 7) is broken: dropped with chance 0.05 then with chance 1.0 (two drop calls), and set to air. Wheat below 7 grows with chance 1 in 400. Sugar cane and cactus stacks above the base are broken with their drops, cutting at the stack 3 (cane) or 4 (cactus) blocks up. Flowers, mushrooms and the plant (qk.X) are broken with drops. TilePedestal#doActiveHarvest
- The pedestal does nothing while a container is not loaded. No cost. Time constants are by value in the code above.


## 3. Interdiction torch (BlockEETorch)
- Random tick schedules itself again with delay 1, so it runs every tick. BlockEETorch#b and #a(tick)
- Each tick: if powerCycle > 0, one extra push pass (superInterdiction = true) and powerCycle--. Then always one push pass. The field powerCycle is set outside the read code (NOT READ). BlockEETorch#a(tick)
- Scan box: 5 blocks each way (11 x 11 x 11), classes yy (mobs), nm, bt. Players are skipped. BlockEETorch#doInterdiction
- Effect (PushEntities): applied only when dist^4 <= 6^4, so dist <= 6 blocks. Vector: d = (torch - entity), force = -(d * 0.02 / d^4) * 216 per axis.
  - x and z: set to +-0.22 (sign of the force), zero stays zero.
  - y: set to 0.12 when the force is above 0.2 or below -0.1 (the y sign is not kept).
  - Added to the entity's motion each tick. BlockEETorch#PushEntities
- Same push as the pedestal's interdiction (see section 2); the pedestal scans 9 blocks.
- Placement: canPlaceTorchOn and the neighbour test e(world) check solid faces at x-1, x+1, z-1, z+1, or the block below. BlockEETorch#e
- Light value, drop and placement details beyond these lines: NOT READ.

## 4. ExplosionNova and the nova entities
- EntityNovaPrimed: fuse = 120 ticks (set in both constructors with a player; saved as "Fuse"). EntityNovaPrimed#fields, #ctor
- Spawn with a player: random horizontal motion (x, z = -sin/cos(angle) * 0.02), up motion 0.2. EntityNovaPrimed#ctor(player)
- Each tick: motion y -= 0.04, drag 0.98 on each axis; on ground x and z *0.7, y *-0.5. EntityNovaPrimed#J_ (tick)
- Fuse: fuse-- each tick. At fuse <= 0: removed and explode(). Otherwise a "smoke" particle at (x, y+0.5, z). EntityNovaPrimed#J_
- explode(): size 8.0, not flaming, ExplosionNova doExplosionA then doExplosionB. EntityNovaPrimed#explode, #newExplosionNova
- ExplosionNova constructor stores world, player, centre, size, dropList (64 slots), destroyedBlockPositions. ExplosionNova#ctor
- doExplosionA (blocks):
  - Rays from the centre to every cell on the faces of a 16x16x16 cube (6 faces). Each ray starts with strength = size * (0.7 .. 1.5 random), steps 0.6 along the ray and loses (0.75 * 0.6) per step.
  - Each step: the block there costs (its explosion resistance + 0.3) * 0.6 from the strength (special resistance via ISpecialResistance when present). A cell is marked destroyed when strength > 0, or its resistance is below 30. ExplosionNova#doExplosionA
- Knockback: size becomes size * 1.7 (13.6 blocks at size 8). Entities in the box with normalised distance d4 <= 1: pushed along the normal, with strength (1 - d4) * exposure (world.a(vec3d, bounding box)). Motion added, no damage here. ExplosionNova#doExplosionA
- Size is then reset to the original value. Flaming is off for nova (isFlaming false), so no fire is set. ExplosionNova#doExplosionA
- doExplosionB (block removal, drops into dropList, item spawn): NOT READ. Drops therefore NOT READ.

## 5. Drops, hardness and redstone: BlockEEStone, BlockEEChest, BlockEEDevice
- Hardness is by meta, as returned by getHardness(meta). The tool speed effect is in the base block class (not read): NOT READ.
- BlockEEStone (meta: hardness):
  - 0, 1, 2: 1.5
  - 3: 3.0
  - 4: 4.5
  - 5, 6, 7: 5.0
  - 8: 1000000.0
  - 9: 2000000.0
  - 10, 11: 0.0
  - other: 3.0
  BlockEEStone#getHardness
- BlockEEStone drops: the block itself (same id, the meta is kept). quantityDropped = 0 for meta 10 and 11, else 1. BlockEEStone#a(id), #quantityDropped
- BlockEEStone explosion resistance: getSpecialExplosionResistance is defined (line 197) but its value was NOT READ.
- BlockEEStone redstone: the neighbour handler (line 185) and the powered test (d, line 117) were NOT READ.
- BlockEEChest hardness: meta 0: 1.5; meta 1: 3.5; other: 3.0. BlockEEChest#getHardness
- BlockEEChest drops: the block itself. Quantity 1 (a(Random) returns 1). Meta mapping c(meta) returns meta. BlockEEChest#a(id), #a(quantity), #c
- BlockEEChest redstone (d(world) at line 98): NOT READ.
- BlockEEDevice hardness: meta 0: 1.5; meta 1: 3.5; other: 3.0. BlockEEDevice#getHardness
- BlockEEDevice drops: the block itself. Quantity 1. BlockEEDevice#a(id), #a(quantity)
- BlockEEDevice redstone (line 94-97): NOT READ.

## 6. Collector helpers, relay, condenser, alchemical chest
- Sun progress (TileCollector, same in Collector2 and Collector3), getSunProgressScaled(i):
  - canUpgrade false: 0.
  - Fuel difference <= 0: 24 if the slot 0 item is a klein star, else 0.
  - Otherwise collectorSunTime * i / (fuelDifference * 80), capped at 24. Called with i = 24 each tick. TileCollector#getSunProgressScaled
- Klein star point: when kleinDump > 0 and collectorSunTime >= 80, EEBase.addKleinStarPoints(slot 0, 1). Constant 80 (Collector2, Collector3 the same). TileCollector#tick
- receiveEnergy(f, side, doAdd) (TileCollector, Collector2, Collector3): if !isUsingPower(): false. If doAdd: accumulate += f. Returns true when using power. isUsingPower body: NOT READ. TileCollector#receiveEnergy
- sendEnergy(f, side, doAdd): neighbour at side: side 5 = -x, 4 = +x, 1 = -y, 0 = +y, 3 = -z, 2 = +z; calls neighbour.receiveEnergy(f + neighbour.relayBonus(), side, doAdd). TileCollector#sendEnergy
- Condenser receiveEnergy(f, side, doAdd): accepts when canCondense() and scaledEnergy + f <= 800000000. If doAdd: scaledEnergy += f. TileCondenser#receiveEnergy
- Relay extractItem(doRemove, side): side YPos: if the last slot is empty, null. If it holds a klein star, returns a copy, and clears the slot when doRemove. Other sides: NOT READ. TileRelay#extractItem
- Relay klein point: when scaledEnergy >= 80 and EEBase.addKleinStarPoints(last slot, 1). Constant 80. TileRelay#tick (Relay2, Relay3 the same)
- Condenser AnalyzeTier(goed, i) (TileCondenser:161): body NOT READ.
- AlchemyBagData#AnalyzeTier (the bag variant): if goed is null: false. Sums EMC*count for each valid material whose EMC < i. If tier + emc(goed) < i: false. Otherwise loops up to 10 times, consuming materials below the tier (ConsumeMaterialBelowTier). AlchemyBagData#AnalyzeTier (the rest of the loop: NOT READ)
- Alchemical chest (TileAlchChest) flowing time / watch: NOT READ (not located by the search text "flowing"). TileAlchChest#AnalyzeTier (line 328) body NOT READ.
- Alchemical chest extractItem (TileAlchChest:73): signature only, NOT READ.

