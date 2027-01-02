# IC2 tools: exact rules (part of planning/mods/inrustrialcraft_2)

Source: `assets/decompiled/IC2` (IC2 1.115.231-lf for Minecraft 1.4.7). Java names are obfuscated for Minecraft classes (`uq`, `amq`, `ur`, `md`, `qx` ...). The IC2 classes and methods named here are real names. Java `Class#method` references are given after each rule. "EU" is energy units. "Damage" means item damage (durability used). `e(n)` in a constructor sets max damage (durability) n, `d(1)` sets max stack size 1. `e(n)` as max damage follows the 1.4.x Item API convention; UNCLEAR: not confirmed inside this source.

Shared electric rules: an electric tool or armor piece stores EU as charge (`maxCharge`, `transferLimit`, `tier`). Each action spends `operationEnergyCost` (or a stated amount) through `ElectricItem.use`, which fails if the charge is short. A failed check usually does nothing. Tiers appear as numbers: tier 1 and tier 2 (see each entry).

Harvest tiers: a tool's material (`uq`) comes from the constructor. The IC2 source does not contain the Minecraft material values: UNCLEAR. Minecraft 1.4.7 vanilla order is WOOD, STONE, IRON, EMERALD (diamond), GOLD; by that order `uq.c` = IRON and `uq.d` = EMERALD. Verify against Minecraft 1.4.7 before porting.

Dig speed: `ItemElectricTool#getStrVsBlock` and `#a(ur,amq)` give the speed multiplier. A tool with less charge than its `operationEnergyCost` returns 1.0 (bare-hand speed). With charge, it returns the efficiency `a` when the block is effective for the tool or in `mineableBlocks`, else 1.0.

Block break cost: `ItemElectricTool#a(ur,int,int,int,int,md)` (the `onBlockDestroyed` hook). If the block's hardness (`m(world,x,y,z)`) is not 0, the player spends `operationEnergyCost` EU (if the breaker is a player; otherwise it discharges at the tool's tier with no limit). Hardness 0 blocks cost nothing. An invalid block id logs an error and returns false.

Base repair: `ItemElectricTool#isRepairable` false; `#a(ur,ur)` (repair material) false. Electric tools cannot be repaired at an anvil.

Base attack: `ItemElectricTool#a(ur,md,md)` returns true, adds no damage. (Damage per tool is in the entries below.)

### Electric tool base (ItemElectricTool)
- Fields: `operationEnergyCost`, `maxCharge`, `transferLimit`, `tier`, efficiency `a` (set by subclass), `mineableBlocks` (a set of block objects).
- Constructor `ItemElectricTool(id, sprite, material, operationEnergyCost)` (lines 20-26): sets the sprite, `e(27)`, `d(1)`.
- Stored EU/charge values set by each subclass: see the entries. Charged item and empty item ids are the same item (`getChargedItemId`, `getEmptyItemId`); an empty electric tool is the same item with no charge.
- Empty tool: no dig speed (1.0), `canUse` fails so no EU is spent, and a block break still happens with bare-hand speed.
- UNCLEAR: `#c()` enchantability, `#a(lq)` damage vs entity, `#canProvideEnergy`, getters `getMaxCharge`, `getTier`, `getTransferLimit` (lines 56-100 not read yet; they return the fields listed above).

### Mining Drill (ItemElectricToolDrill)
- Constructor (8-14): material `uq.c`, operationEnergyCost 50, maxCharge 10000, transferLimit 100, tier 1, efficiency 8.0. Second constructor (16-20) lets a subclass pass its material and cost.
- Mineable set (`#init`, 22-62): 36 block fields (obsidian-to-ore class blocks: amq fields z, an, am, aK, w, T, bT, ar, K, al, L, ak, J, az, aA, aW, be, Q, R, aQ, aR, ao, bz, bg, x, y, bB, H, I, aV, aX, aZ, aD, bp, bA, bD, bF, bf, ck). UNCLEAR: block identities (obfuscated amq fields); port the list by the block each field names.
- `#a(amq)` (65-67): the block is mineable if its material is `agi.e` or `agi.f` (always effective) or it is in the set.
- Sound: every 4 calls to `#a(ur,amq)` or `#getStrVsBlock` plays a random drill sound (cosmetic).
- Speed on blocks: 8.0 on the set, 1.0 otherwise, 1.0 when empty.
- Cost: 50 EU per block broken with hardness not 0 (base rule).

### Diamond Drill (ItemElectricToolDDrill)
- Constructor (4-10): `super(id, sprite, uq.d, 80)`, maxCharge 10000, transferLimit 100, tier 1, efficiency 16.0.
- Mineable set: the Mining Drill set plus block `amq.as` (`#init` 13-16).
- Cost: 80 EU per block broken with hardness not 0.

### Electric Hoe (ItemElectricToolHoe)
- Constructor (9-15): `super(id, sprite, uq.c, 50)`, maxCharge 10000, transferLimit 100, tier 1, efficiency 16.0.
- Mineable set (`#init`, 17-21): blocks `amq.y`, `amq.x`, `amq.bB`. UNCLEAR: identities (likely dirt, grass, and a crop/plant block).
- `#onBlockStartBreak` (23-26): always spends `operationEnergyCost` = 50 EU when the player starts breaking, and returns false (the block is not broken by this hook).
- Right-click use `#a(ur,qx,yc,int,int,int,int,float,float,float)` (28-55): UNCLEAR, not read yet (tilling rules).

### Chainsaw (ItemElectricToolChainsaw)
- Constructor (18-25): `super(id, sprite, uq.c, 100)`, maxCharge 10000, transferLimit 100, tier 1, efficiency 12.0. Registers for the event bus.
- Mineable set (`#init`, 27-38): blocks `amq.A`, `amq.aq`, `amq.M`, `amq.ax`, `amq.N`, `amq.Z`, the crop block (`Ic2Items.crop`) and rubber leaves (`Ic2Items.rubberLeaves`, if present). UNCLEAR: identities of the amq fields.
- `#a(amq)` (56-58): block class `agi.d` (leaves-type material) is always effective; else the set.
- Hit (`#a(ur,md,md)`, 41-53): if the attacker is a player and 100 EU can be spent (`operationEnergyCost`), the target takes 9 damage (`lh.a(player)`, 9). Otherwise no damage. Always returns false (no extra vanilla damage). A creeper killed this way awards the "killCreeperChainsaw" achievement.
- Shearing entities (`#onEntityInteract`, 61-78): right-click on a shearable entity while holding the chainsaw (matching item id) spends 100 EU, then drops the entity's sheared items (with the fortune value from `xe.a(...)`) and throws them with small random velocity.
- Breaking a shearable block (`#onBlockStartBreak`, 80-104): block must be shearable (IShearable): if the sheared check passes and 100 EU is spent, it drops each sheared item as an entity at the block (speed-of-drop 10 ticks), and adds the stat for the block (`jq.C[id]`, 1 use). Returns false, so the block is not broken by the normal path (see the block's own shear behaviour).
- Speed: 12.0 on its set and on shearable blocks; otherwise 1.0.

### Electric Treetap (ItemTreetapElectric)
- Constructor (7-12): `super(id, sprite, uq.c, 50)`, maxCharge 10000, transferLimit 100, tier 1.
- Use (14-25): the clicked block must be rubber wood (`Ic2Items.rubberWood`), otherwise nothing happens (returns false, no EU). Then 50 EU is spent (`ElectricItem.use`); if that fails, return false. Then `ItemTreetap#attemptExtract` runs with the clicked side. The EU is spent even when no resin hole matches (the hole rules are below). Returns true.

### Treetap (ItemTreetap) and rubber wood resin holes
- Constructor (12-16): max stack 1, max damage 16 (16 uses).
- Use (18-34): if the block is a barrel (`TileEntityBarrel.useTreetapOn`), that is its action. If the block is rubber wood: `attemptExtract(player, world, x, y, z, side, null)`, then 1 damage (only when simulating). Returns true for rubber wood even when no hole matched, so the treetap is spent on any rubber wood click.

Rubber wood block (BlockRubWood) metadata: a log face is `meta` in 0..5 (face side = `meta % 6`), wet (tapped) when `meta >= 6`. `meta` 0 and 1 are not tappable. Rules in `ItemTreetap#attemptExtract(player, world, i, j, k, side, stacks)` (57-110):
1. The clicked side must equal `meta % 6` and `meta >= 2`, else nothing happens.
2. Dry hole (`meta < 6`): the hole becomes wet (`meta + 6`), the block is updated, and resin comes out: `nextInt(3) + 1`, i.e. 1 to 3 resin (`Ic2Items.resin`). If a list is given, the resin is added to it; if not, it is ejected from the face (item entity, pickup delay 10 ticks). The achievement "acquireResin" is given to the player. Sound "Tools/Treetap.ogg". Returns true.
3. Wet hole (`meta >= 6`): with chance 1/5 the hole closes (`meta` set to 1, so it is no longer tappable). Then with chance 1/5 resin drops: one resin is ejected (only when simulating). If a list was given, one resin is also added to the list. If no list was given, a second resin is ejected (the Java calls `ejectHarz` twice). UNCLEAR: whether the double drop is an intended rule; the port should match the Java (2 resin on this path with no list). Returns true when the chance roll is hit, else false.
4. Random tick on a wet hole (`BlockRubWood#b`, 75-85): with chance 1/200 the hole dries back to `meta % 6` and the block is announced. Otherwise the block is rescheduled to tick again after `r_()` (its tick delay; UNCLEAR: the value of `r_()` at line 87-89).
- `ItemTreetap#ejectHarz(world, x, y, z, side, quantity)`: spawns `quantity` resin items just outside the face (0.3 block offset toward the clicked side).

### Wrench (ItemToolWrench)
- Constructor (14-18): max damage 160 (`e(160)`), max stack 1. `canTakeDamage` is always true for the basic wrench (20-22).
- Use on a block (`#onItemUseFirst`, 24-137), in order:
  1. Terra (`TileEntityTerra`) with a blueprint to eject: eject it, cost 1 damage. Returns true when simulating.
  2. Turn (IWrenchable tile entity). With the Alt key down, the new facing is `(getFacing + 5) % 6` if the player is sneaking, else `(getFacing + 1) % 6`. Without Alt: if sneaking, the clicked side flips to its opposite (side `s` becomes `s + 1` if even, `s - 1` if odd). If `wrenchCanSetFacing(player, side)` is true, the facing is set and 1 damage is taken. Plays "Tools/wrench.ogg". Returns true when simulating.
  3. Remove (only when the turn fails, and the wrench `canTakeDamage(10)` (always true for basic) and `wrenchCanRemove(player)`): the block is removed (world set to air), its drops are dropped. Drop rule: `dropOriginalBlock` is a roll `random <= getWrenchDropRate()`, and costs 10 damage. Lossless (`overrideWrenchSuccessRate`, false for basic): if the block's drop rate is below 1.0 and lossless is on, 200 damage is taken, the original block is always dropped, and if the wrench has less than 200 durability left it says "Not enough energy for lossless wrench operation" and does nothing. When the original block drops, its first drop is replaced by `getWrenchDrop(player)` (or added if the block had no drops). Logs the removal when `IC2.enableLoggingWrench` is set.
  4. Otherwise returns false.
- Sneak right-click still reaches the block (`#shouldPassSneakingClickToBlock` true).
- Damage: `#damage(stack, amount, player)` = normal damage.
- Note (surprising): the basic lossless removal takes 200 damage from a 160-damage wrench, and the check does not prevent it. UNCLEAR: whether the item breaks at that point (the Java does not check remaining damage before the 200 call).

### Electric Wrench (ItemToolWrenchElectric, extends the wrench)
- Constructor (10-14): max damage 27 (display only; charge is the real store, see below), max stack 1.
- Charge: maxCharge 12000, transferLimit 250, tier 1, no charged/empty split (`getChargedItemId` = `getEmptyItemId` = this item). Cannot provide energy (`canProvideEnergy` false).
- `canTakeDamage(stack, amount)`: needs `amount * 50` EU available (the check discharges that amount and requires the full amount). `damage(stack, amount)`: spends `50 * amount` EU.
- So: turning a block costs 50 EU, removing a block costs 500 EU (10 x 50), a lossless removal costs 10000 EU (200 x 50), eject blueprint costs 50 EU.
- Mode-switch key: right-click in air (`#a(ur,yc,qx)`, 16-29) toggles lossless mode stored in the item's NBT key `losslessMode`. Messages: "Lossless wrench mode enabled" or "Lossless wrench mode disabled". When the mode-switch key is held, the block use returns false (no turn or remove).
- Lossless (`overrideWrenchSuccessRate`): returns the `losslessMode` NBT flag. When lossless is on, the removal always drops the original block (see the basic wrench rule), and it costs 200 x 50 = 10000 EU.
- Creative list (`#a(int,tj,List)`, 77-82): one full charged wrench and one empty wrench.

### Insulation Cutter (ItemToolCutter)
- Constructor (11-15): max damage 512, max stack 1.
- Use on a cable (`#a(ur,qx,yc,int,int,int,int,...)`, 17-35): if the tile entity is a cable (`TileEntityCable`) and `tryAddInsulation()` succeeds, one rubber is taken from the player's inventory (`entityplayer.bJ.d(Ic2Items.rubber.c)`). If the player has rubber, the cutter takes 1 damage and the action returns true. If not, insulation is removed again (`tryRemoveInsulation`) and it returns false. UNCLEAR: `bJ.d(id)` is read as "consume one item if present"; it is named like Minecraft's `consumeInventoryItem`.
- `#cutInsulationFrom(stack, world, x, y, z)` (37-64, static): removes a cable's insulation, drops one rubber at a random spot in the block (1 rubber item, pickup delay 10 ticks), and takes 3 damage (only when simulating). Plays "Tools/InsulationCutters.ogg".
- `#damageCutter(stack, damage)` (66-78): adds damage. When damage exceeds max (512), the stack size drops by 1 (clamped to 0) and the damage resets to 0. So a single cutter is used up at the 513th damage point; a stack of cutters gets a new one each time.

### Painter (ItemToolPainter)
- One item per dye colour: 16 colours (ctor takes the colour index `color`, 0 to 15). Sprite is base sprite + colour (`b(int)`). The 16 dye names, in colour order: dyeBlack, dyeRed, dyeGreen, dyeBrown, dyeBlue, dyePurple, dyeCyan, dyeLightGray, dyeGray, dyePink, dyeLime, dyeYellow, dyeLightBlue, dyeMagenta, dyeOrange, dyeWhite.
- Constructor (36-42): max damage 32 (32 uses), max stack 1, sprite 128, registers for the event bus.
- Paint a block (`#a(ur,qx,yc,int,int,int,int,...)`, 48-72): if the block is `IPaintableBlock` and `colorBlock(world, x, y, z, color)` succeeds, it takes 1 use (`damagePainter`), plays "Tools/Painter.ogg", returns true. Else if the block is the colour-able block `amq.ae` and its metadata differs from `ajm.e_(color)` (the colour's metadata), the metadata is set to that colour, the update is announced, 1 use is taken, the sound plays, returns true. Else false.
- Sheep (`#onEntityInteract`, 75-94): when the player's held item is this painter and the target is a sheep whose colour differs from the painter's, the sheep is dyed (`sheep.s(clr)`), 1 use is taken, and the default interaction is cancelled (returns false). Same colour: no effect (returns true, so vanilla applies).
- Use in air (`#a(ur,yc,qx)`, 96-109): holding the mode-switch key toggles "autoRefill" in NBT. Messages: "Painter automatic refill mode enabled" / "Painter automatic refill mode disabled".
- Use (`damagePainter`, 115-146):
  - Not the last use (damage < max - 1): 1 damage.
  - Last use (damage >= max - 1): if autoRefill is on, the inventory is searched for a dye in this colour's ore dictionary entry (`dyes[color]`). If found, that dye stack loses 1 (removed at 0) and the painter's damage resets to 0. If auto refill is off or no dye is found, the held painter stack is replaced by a copy of `Ic2Items.painter` (UNCLEAR: whether `Ic2Items.painter.l()` is a full new painter; the Java replaces the spent painter with it, so no dye is spent in that branch).
- Tooltip: shows the dye name (`up.aW` dye, meta = colour).

### EU-Reader (ItemToolMeter)
- Constructor (13-17): sprite set, max damage 0 (`e(0)`, no durability), `ck = 1` (max stack 1).
- Use on a block (`#onItemUseFirst`, 19-63): only on energy source, conductor or sink tile entities (`IEnergySource`, `IEnergyConductor`, `IEnergySink`) when simulating. No EU cost.
- First click on a block (or a different block than last time): stores the block coordinates, the totals of energy emitted and sunken (`EnergyNet.getTotalEnergyEmitted`, `getTotalEnergySunken`) and the world time. Message: "Starting new measurement".
- Second click on the same block: measures over `measurePeriod = now - stored time` (minimum 1 tick). `in = (sunken - stored sunken) / period`, `out = (emitted - stored emitted) / period`, `gain = in - out`. Message: "Measured power [EU/t]: " + in + " in " + out + " out " + gain + " gain" + " (avg. over " + period + " ticks)". Each number uses format "0.##".
- The totals and time are stored again after every click. Returns true when a tile entity was clicked.

### OD and OV Scanner (ItemScanner, ItemScannerAdv)
- OD: `ItemScanner(id, index, tier 1)`; OV: `ItemScannerAdv(id, index, tier 2)` (IC2.java:574-575). Max charge 10000, transferLimit 50.
- Cost (`#a(ur,yc,qx)`, 17-32): OD spends 50 EU, OV spends 250 EU. A failed check does nothing (no sound, no message).
- Area: the scan centre is the player's block column (x, z rounded down). Layers are scanned from the player's block y down to y = 1. OD: range 2 (5 x 5 columns, 25 per layer). OV: range 4 (9 x 9 columns, 81 per layer).
- Score:
  - OD (`valueOfArea` with advancedMode false, 34-56): counts blocks that are valuable (`isValuable`: value > 0). Result = `(int)(1000 * count / blocksScanned)`.
  - OV (advancedMode true): sums `valueOf(blockId, meta)` over all blocks. Result = `(int)(1000 * sum / blocksScanned)`.
- Messages (exact): OD: "SCAN RESULT: Ore density in this area is " + result. OV: "SCAN RESULT: Ore value in this area is " + result.
- Value lookup (`valueOf`, 62-75): `IC2.valuableOres` maps block id to a map of meta to value. A meta key of -1 matches any meta. Missing = 0. UNCLEAR: the default values table (set from config `valuableOres`, default string built by `IC2#getValuableOreString`, format "id[-meta]:value, ..."); read IC2.java near lines 2440-2468 before porting.
- `startLayerScan` (77-79, OD: 2 layers for 50 EU; OV override, 4 layers for 250 EU). UNCLEAR: which code calls it (not in this part).

### Mining Laser (ItemToolMiningLaser)
- Constructor (20-25): material `uq.c`, operationEnergyCost 100, maxCharge 200000, transferLimit 120, tier 2.
- Modes: 7, stored in NBT `laserSetting` (0 to 6). Names, EU cost and firing (`#a(ur,yc,qx)`, 27-91; the mode-switch key is `IC2.keyboard.isModeSwitchKeyDown`):

| setting | name | EU | beam (`EntityMiningLaser`) |
|---|---|---|---|
| 0 | Mining | 1250 | range infinite, power 5.0, blocks infinite (`Integer.MAX_VALUE`) |
| 1 | Low-Focus | 100 | range 4.0, power 5.0, blocks 1 |
| 2 | Long-Range | 5000 | range infinite, power 20.0, blocks infinite |
| 3 | Horizontal | 0 (see below) | fired from `onItemUseFirst`, not from use |
| 4 | Super-Heat | 2500 | range infinite, power 8.0, blocks infinite, smelt flag true (7-argument constructor) |
| 5 | Scatter | 10000 | 25 beams, each range infinite, power 12.0, blocks infinite; yaw and pitch offsets of 20 x and 20 y for x, y in -2..2 |
| 6 | Explosive | 5000 | range infinite, power 12.0, blocks infinite, explosive flag true (6th constructor argument) |

- Mode 2 falls through into the empty case 3 (no extra effect). Mode 3 does nothing on use.
- Use (`#a(ur,yc,qx)`): if the mode-switch key is held, the mode advances (`(setting + 1) % 7`) and the message "Laser Mode: " + name is shown, and nothing fires. Otherwise the mode's EU is spent (`ElectricItem.use`); if that fails nothing happens. The beam fires and the network event is sent (`initiateItemEvent`, event = mode).
- Horizontal (mode 3) right-click on a block (`#onItemUseFirst`): only when the mode-switch key is not held and the mode is 3. If the player's eye height is within 1.5 blocks of the clicked block's centre (`|player.y + eyeHeight - 0.1 - (y + 0.5)| < 1.5`), it spends 3000 EU and fires a beam from the player's yaw at height `y + 0.5` (range infinite, power 5.0, blocks infinite). Otherwise the message "Mining laser aiming angle too steep".
- Sounds per mode (`#onNetworkEvent`): "Tools/MiningLaser/MiningLaser.ogg" (modes 0, 3, 4), "Tools/MiningLaser/MiningLaserLowFocus.ogg" (1), "Tools/MiningLaser/MiningLaserLongRange.ogg" (2), "Tools/MiningLaser/MiningLaserScatter.ogg" (5), "Tools/MiningLaser/MiningLaserExplosive.ogg" (6).
- Beam entity `EntityMiningLaser` (constructors 32-63): arguments are (world, player, range, power, blockBreaks, explosive, then optional smelt, or yaw and pitch, or yaw, pitch and y). It starts 0.16 blocks behind the player along the yaw, at the eye height minus 0.1 (when no y is given), and flies at speed 1.0 along yaw and pitch. Stores range, power, blockBreaks, explosive, smelt.
- `#canMine(blockId)` (243-251): false for blocks `amq.ao`, `amq.as`, `amq.F`, `amq.G`, `amq.D`, `amq.E`, `amq.C`, `amq.P` (the unmineable list); true otherwise.
- `#explode` (236-241): only when simulating, an `ExplosionIC2` at the beam position with strength 5.0 (further args 0.85 and 0.55, UNCLEAR names).
- Per-tick flight and block breaking (`#j_`, 82-224): not read. UNCLEAR: how many blocks each tick breaks, power falloff with range, and the smelt and explode trigger points.

### Nano Saber (ItemNanoSaber)
- Two items: off (`active = false`) and on (`active = true`, the "enabled" item). Constructor (20-26): `uq.c`, operationEnergyCost 10, maxCharge 40000, transferLimit 128, tier 2.
- Right-click (`#a(ur,yc,qx)`, 123-136): if on, switch to the off item. If off and at least 16 EU is available, switch to on and play "nanosabrePower" (1.0, 1.0). No EU is spent by switching on.
- Mining speed (`#a(ur,amq)`, 33-44): on = 4.0 on any block, off = 1.0. Harvest set: only block `amq.Z` (`#init`, 28-30; `#a(amq)` checks it). UNCLEAR: block `amq.Z` (obfuscated).
- Break a block (`#onBlockStartBreak`, 95-101): when on, drains 10 damage units (`drainSaber(10)` = 80 EU). Returns false.
- Hit (`#a(ur,md,md)`, 47-82): when off, returns true with no effect. When on, and the attacker is a player and the server check passes (UNCLEAR: `MinecraftServer.D().X()` is a server flag, probably PvP off), then:
  - For each armour slot 0 to 3 of the target that holds a NanoSuit piece (`ItemArmorNanoSuit`): the piece loses 30000 EU if it is a QuantumSuit piece, else 4800 EU (`discharge` at tier 2, ignoring transfer limit). If that piece is then empty (`canUse(1)` false), the piece is removed from the target. The saber drains 2 damage units (16 EU) per NanoSuit piece hit.
  - Then the saber drains 5 damage units (40 EU) per hit.
  - The swing sound plays on the client. Returns true (vanilla damage applies).
- Damage vs entity (`#a(lq)`, 104-106): 20 on, 4 off.
- Hold drain (`#a(ur,yc,lq,int,boolean)`, 138-146): the static `ticker` is incremented once in the IC2 tick handler (`IC2.java:1994`; UNCLEAR whether that runs every game tick). When the enabled saber is held by a living player: if it is in the hotbar (slot < 9) and `ticker % 16 == 0`, it drains 64 damage units (512 EU). Else if `ticker % 64 == 0`, it drains 16 units (128 EU). Because the check is on the ticker, these fire every 16 or 64 ticks.
- `#drainSaber(saber, damage, player)` (117-121, static): spends `damage * 8` EU; if that fails, the item is replaced by the off saber (`Ic2Items.nanoSaber`), i.e. it switches off when empty.
- Enchantability-like value: `#b(int)` icon index, with a random flicker when on (cosmetic).

### CF Sprayer (ItemSprayer) and CF Backpack (ItemArmorCFPack)
- CF Backpack (`ItemArmorCFPack`): a utility armour (chest slot, type 1), max damage 260 (`e(260)`), repairable. Holds the CF pellets as damage: `getCFPellet(player, pack)` (9-16): if the pack's damage is below max minus 1, it adds 1 damage (uses one pellet) and returns true; otherwise false. So the pack's remaining pellets = max damage minus damage minus 1.
- Sprayer (`ItemSprayer`, constructor 12-15; `ItemGradual` base): use on a block (`#a(ur,qx,yc,int,int,int,int,...)`, 17-71), simulating only:
  - Pellet source: the chest slot (`bJ.b[2]`) holds a CF Backpack that yields a pellet (`getCFPellet`). If so, no durability is used.
  - Without a pellet: refused when the sprayer's damage is above 1501. Otherwise, each spray costs 100 damage (`itemstack.a(100)`).
  - Clicking a scaffold block: sprays foam from the directions the player faces (`calculateDirectionsFromPlayer`), with scaffold true; costs 100 damage if no pellet.
  - Otherwise: the spray position is the block on the clicked face, then `sprayFoam(...)` (false). Foam mass `getSprayMass()` = 13. If the foam spreads, 100 damage (or a pellet). Returns true on success.
- UNCLEAR: `sprayFoam` spread, `generateRngSpread`, foam block placement (lines 106-201 not read).

### Toolbox (ItemToolbox)
- Constructor (9-12) and icon (`#b`, 14-16): icon index is base + 1 when damage is 0 (open state) and base otherwise.
- Use (`#a(ur,yc,qx)`, 49-65): when simulating, if damage == 0 it `pack`s the toolbox's inventory (72-97) into the item; otherwise it `unpack`s (99-121). No durability. Cannot be stored in another toolbox (`canBeStoredInToolbox` false, 68-70).
- UNCLEAR: pack and unpack rules (which items go in and how the slots are stored) not read yet (`#pack`, `#unpack`).

### Bronze tools (IC2 material IC2_BRONZE)
- Material (IC2.java:449): `EnumHelper.addToolMaterial("IC2_BRONZE", harvest 2, durability 350, speed 6.0F, damage 2, enchantability 13)`. Harvest level 2 (iron-level). Durability 350. Speed 6.0. Attack damage bonus 2. Enchantability 13.
- Pickaxe `ItemIC2Pickaxe(id, index, material, efficiency, repairMaterial)` (3-12), spade `ItemIC2Spade` (same signature), axe `ItemIC2Axe` (same signature): each sets the efficiency (speed) from the parameter and a repair material.
- Sword `ItemIC2Sword(id, index, material, damage, repairMaterial)` (3-12): sets `weaponDamage` from the parameter.
- Hoe `ItemIC2Hoe(id, index, material, repairMaterial)` (3-10).
- UNCLEAR: the efficiency and damage numbers passed at registration (in IC2.java; not read yet).

### Frequency Transmitter (ItemFrequencyTransmitter)
- Constructor (10-14): not read yet (max damage/stack).
- Air use (`#a(ur,yc,qx)`, 16-30): when simulating, if damage is 0 and the link flag `targetSet` is set in NBT, it clears the link and shows "Frequency Transmitter unlinked". If damage is above 0, the damage resets to 0 (no link change).
- Use on a Teleporter (`#onItemUseFirst`, 32-85), when simulating and the block is `TileEntityTeleporter`:
  - Stored link (targetX, targetY, targetZ, targetSet) in NBT. If a link is stored, the target chunk must still hold a teleporter block at that position, else the link is dropped.
  - No link: the stored target becomes this teleporter. Message: "Frequency Transmitter linked to Teleporter."
  - Stored target is this teleporter: message "Can't link Teleporter to itself."
  - Stored target is already this teleporter's current target: message "Teleportation link unchanged."
  - Else: this teleporter's target is set to the stored position, and the other teleporter, if it has no target, is set back to this one. Message "Teleportation link established."
  - The NBT is saved and the item takes 1 damage (`itemstack.b(1)`); the block use returns false.
- So each link uses one damage unit. UNCLEAR: max damage (constructor, lines 10-14).

### Dynamite and Sticky Dynamite (ItemDynamite)
- Constructor (14-19): `sticky` flag from the parameter (sticky = Sticky Dynamite). Max stack from IC2.java (not read).
- Place (`#a(ur,qx,yc,int,int,int,int,...)`, 25-62): sticky is not placed here (returns false). Otherwise the target is moved one block in the clicked face direction (`side` 0 to 5: down, up, north, south, west, east). If that block is empty (id 0) and the dynamite stick block can be placed there, the stick is placed (`Ic2Items.dynamiteStick`) and 1 item is consumed. Returns true in both cases.
- Throw (`#a(ur,yc,qx)`, 64-79): consumes 1 item unless creative. Plays "random.bow" (0.5, 0.4 / (random * 0.4 + 0.8)). When simulating: a sticky dynamite entity (`EntityStickyDynamite`) for sticky, else a normal `EntityDynamite` is spawned. Returns the stack.
- Toolbox: can be stored (`canBeStoredInToolbox` true).
- UNCLEAR: fuse time and blast power (entity classes not read).

### Dynamite-O-Mote remote (ItemRemote)
- Constructor (11-14): sprite and max stack from the parameter (not read).
- Right-click on a dynamite stick block (`#a(ur,qx,yc,int,int,int,int,...)`, 16-42), when simulating:
  - On a plain dynamite stick: the stick is linked to this remote (`addRemote`, the position is stored in NBT list `coords`), 1 item of the remote's stack is not consumed (the remote is used to link, the stack is unchanged), the block becomes a linked dynamite stick (`Ic2Items.dynamiteStickWithRemote`). Returns true.
  - On a linked stick with this remote (`hasRemote` finds the position): unlink (block becomes a plain stick, the position is removed). Otherwise the message "This dynamite stick is not linked to this remote, cannot unlink." Returns true.
- Use in air (`#a(ur,yc,qx)`, 44-53): when simulating, plays "Tools/dynamiteomote.ogg", `launchRemotes` (detonates every stored linked stick: each linked stick block at a stored coordinate is triggered with its own explosion method, then removed; the coordinate list is cleared and the remote's damage is reset to 0). Consumes the use (`bL.b()`), not durability.
- Tooltip (71-75): if the remote's damage > 0, shows "Linked to " + damage + " dynamite". So the damage counts linked sticks.

### Scrap Box (ItemScrapbox)
- Use (`#a(ur,yc,qx)`, 121-132): consumes 1 scrap box unless creative, rolls a drop (`getDrop`) and gives it to the player (`entityplayer.c(stack)`) if any.
- Drop roll (`getDrop`, 107-119): roll = random float * the upper bound of the last entry; the first entry whose upper bound is >= roll wins. Entries are added in `init` (18-81) in this order, with chance numbers (the chance is the weight, `addDrop(item, chance)`; default weight 1 if none is given (`addDrop(item)`)):
  1. first entry (`up.N`): 5.01, or 9001.0 when `IC2.suddenlyHoes` is set
  2. `amq.y` 5.0; `up.D` 4.0; `amq.x` 3.0; `amq.I` 3.0; `amq.be` 2.0; `up.bm` 2.0; `up.j` 1.5; `up.U` 1.5; filled tin can 1.5
  3. no chance (default): `up.r`, `up.s`, `up.t`, `amq.bf`, `up.au`, `up.aF`, `up.L`, `up.aX`
  4. 0.9: `up.ar`, `up.bj`, `amq.bd`, `up.bl`, `up.az`, `up.aC`
  5. 0.8: rubber, `up.aT`, coal dust, copper dust, tin dust
  6. 0.7: plant ball, SU battery, iron dust, gold dust
  7. 0.6: `up.aM`; 0.5: `amq.K`, `up.al`, `amq.J`, `up.aZ`; 0.1: `up.n`; 0.05: `up.bH`
  8. 0.7: copper ore, tin ore (or the first ore dictionary entry "oreCopper" / "oreTin" when the IC2 ore is not registered)
- Note: `addDrop(item)` with no chance is a weight of 1.0 in the table (`addDrop(item, chance)` pairs). UNCLEAR: whether the no-chance default is 1.0 (read `ItemScrapbox#addDrop` at lines 83-105 next).
- UNCLEAR: obfuscated item/block fields (`up.*`, `amq.*`) need mapping to vanilla items before porting.

### Fertilizer and Weed-EX
- Fertilizer (ItemFertilizer, 5-14): a plain item, stored in the toolbox (`canBeStoredInToolbox` true). It has no own use code in this file. Its effect is in the crop code (not read).
- Weed-EX: `Ic2Items.weedEx` is used by the crop-matron (`TileEntityCropmatron`: `applyWeedEx(false)` on a crop) and by the crop cards (`CropCard#isWeed`). UNCLEAR: the Weed-EX item class and its own use method (not located yet).

---

## Armour (part of the same file)

Armour types (the `a` field): 0 helmet, 1 chestplate, 2 leggings, 3 boots (armorInventory index: 0 boots, 1 legs, 2 chest, 3 helmet, as the Java reads `bJ.b[i]`). UNCLEAR: type mapping in the Minecraft 1.4.7 base; read as standard.

Shared damage rules: `ItemArmorElectric#getProperties` (45-54): a source flagged by `source.c()` (UNCLEAR name, probably unblockable) gives no absorption. Otherwise absorption ratio = base ratio x subclass ratio, and `energyPerDamage` EU is spent per armour damage point. Max absorbed damage (third field) = `25 * charge / energyPerDamage` (0 when energyPerDamage is 0). Base ratio (`#getBaseAbsorptionRatio`, 104-117): helmet 0.15, chestplate 0.4, leggings 0.3, boots 0.15. Displayed armour (`#getArmorDisplay`, 56-60): if charge >= energyPerDamage, `round(20 * base * subclass ratio)`, else 0. `#damageArmor` (62-64): spends `damage * energyPerDamage` EU, no limit. No anvil repair (`#a(ur,ur)` false, 96-98). Electric armour has no charged/empty split and cannot provide energy unless a subclass says so.

Bronze armour (IC2.java:450): `EnumHelper.addArmorMaterial("IC2_BRONZE", durability multiplier 15, damage reduction {helmet 3, chestplate 8, leggings 6, boots 3}, enchantability 9)`. Bronze armour uses the vanilla damage handling of `ItemArmorIC2` (`isMetalArmor` true, repair material passed in). Enchantability 9. Points: helmet 3, chest 8, legs 6, boots 3 (total 20).

Composite Vest: the localization name "Composite Vest" belongs to `item.itemArmorAlloyChestplate` (IC2.java localisation); the armour class was not located in `ic2/core/item/armor` (UNCLEAR: which class builds the alloy chestplate; likely `ItemArmorIC2` with the bronze-type material, not verified).

### Electric armour: BatPack, LapPack
- BatPack (`ItemArmorBatpack`): chest (type 1), maxCharge 60000, transferLimit 100, tier 1. Provides energy (`canProvideEnergy` true). Absorption 0.0 and energy per damage 0: gives no armour protection, it is a power store.
- LapPack (`ItemArmorLappack`): chest (type 1), maxCharge 300000, transferLimit 250, tier 2. Provides energy. Absorption 0.0, energy per damage 0. Client-side render override.

### NanoSuit (`ItemArmorNanoSuit`, four pieces by armour type)
- Constructor: maxCharge 100000, transferLimit 160, tier 2. Metal armour. Absorption ratio 0.9 (`getDamageAbsorptionRatio`), energy per damage 800 (`getEnergyPerDamage`). Each piece: base ratio above x 0.9 (e.g. helmet 0.15 x 0.9 = 0.135).
- Fall (boots only, type 3, `#getProperties` 22-30): for a fall source (`lh.h`), absorption is `damage < 8 ? 1.0 : 0.875` with priority 10 and max damage `25 * charge / 800`.
- Fall event (boots, `#onEntityLivingFallEvent`, 33-50): when simulating and the player's boots (armour index 0) are this item: fall damage = `(int)distance - 3`. If that is 8 or more: nothing. Else cost = 800 x fall damage EU; if the charge covers it, the cost is spent and the fall is cancelled. UNCLEAR: for falls under 3 blocks the cost is 0 or negative (not clamped in the Java), so the fall is cancelled.
- Saber interaction: see the Nano Saber entry (armour pieces are drained or removed).
- Creative list and tooltips: not read.

### QuantumSuit (`ItemArmorQuantumSuit`, four pieces)
- Constructor: maxCharge 1000000, transferLimit 1000, tier 3. Metal armour. Absorption ratio 1.1 for the chestplate (type 1), 1.0 for the other pieces. Energy per damage 900.
- Fall (boots, 33-57): with the event, `fallDamage = (int)distance - 3`, cost = 900 x fallDamage EU (no 8-point cap, unlike NanoSuit). If the charge covers the cost, it is spent and the fall is cancelled. Boots absorption on falls: 1.0 with priority 10 and max damage `25 * charge / 900`. UNCLEAR: negative cost for falls under 3 blocks (not clamped).
- Ticks (`#onArmorTickUpdate`, 79-202). Piece by piece:
  - Helmet (type 0): (a) if charge >= 1000 EU and breath (`player.al()`) is below 100, breath +200 and 1000 EU spent. If breath is 0 or less and no refill, achievement "starveWithQHelmet" (the Java gives it when breath is 0 or below). (b) If charge >= 1000 EU and food needs filling and the inventory has a filled tin can, the can is eaten (its food and saturation values), one can is used, 1000 EU spent. If food is 0 or below with no can, achievement "starveWithQHelmet". (c) For each active potion effect, the removal cost is `potionRemovalCost[effect id]` (the static table is in the class's static block, not read: UNCLEAR values) x (amplifier + 1). If charge covers it, the cost is spent and the effect removed.
  - Chestplate (type 1): each tick, the player's `B()` is called (UNCLEAR: presumably extinguish fire; not read). No EU cost.
  - Leggings (type 2): speed. When charge >= 1000 EU and the player is on the ground moving (horizontal speed > 0.1, or swimming) and sprinting (or the boost key when the config `enableQuantumSpeedOnSprint` is off), a per-player counter rises each tick; at 10 ticks it resets and spends 1000 EU (so 100 EU per tick while active). Each tick the player is pushed forward at 0.22 (0.1 in water; in water with jump held adds 0.1 upward motion).
  - Boots (type 3): jump boost. Per player, `jumpCharge` starts at 1.0. When on the ground with jumpCharge below 1 and charge >= 1000 EU, the charge is refilled to 1.0 for 1000 EU. While airborne-rising (motionY >= 0) and not in water, with jump AND boost keys held and jumpCharge > 0: on the first tick (jumpCharge == 1), horizontal motion is multiplied by 3.5. Then motionY += jumpCharge x 0.3 and jumpCharge x= 0.75. If the keys are not held and jumpCharge is below 1, jumpCharge becomes 0 (no more boost until refilled on landing).

### Jetpack (`ItemArmorJetpack`, chestplate type 1, combustion fuel)
- Constructor: max damage 18002. Fuel capacity: `getMaxCharge` = max damage - 2 = 18000 units. `getCharge` = 18000 - damage - 1 (not below 0). Use: sets damage so that charge drops by the amount.
- Thrust (`#useJetpack(player, hoverMode)`, 37-112): returns false when charge is 0. Combustion: base power 1.0, low-fuel fade at 20% (power x charge / (18000 x 0.2)). Electric: base power 0.7, fade at 5%.
- Forward key held: retruster 0.15 (flight) or 0.5 (hover); electric adds 0.15. Forward push = `0.4 x power x retruster x 2`, applied as horizontal motion when positive.
- Height: max flight height = world height (256 normally); electric = 256 / 1.28 = 200 (integer). Within 25 blocks below the max, power fades to 0 linearly at the max height; above the max, y is capped at the max.
- Vertical: motionY = min(motionY + power x 0.2, 0.6). Hover mode caps upward speed at -0.1 (electric: +0.1 while jump is held); it never pushes motionY below the previous value.
- Fuel use per tick: 9 units (flight) or 6 units (hover); electric 7 or 4 (the electric cost is 2 less). Electric jetpacks spend EU instead of units, 1 unit = 1 EU. Fall distance is reset each tick the jetpack fires.
- Tick (`#onArmorTickUpdate`, 114-167): jump + mode-switch key held with toggle timer 0 toggles hover mode (stored NBT `hoverMode`; timer set to 10 ticks). Messages: "Hover Mode enabled." / "Hover Mode disabled.". The jetpack fires when jump is held, or when hover mode is on and motionY < -0.35. Sound loop "Tools/Jetpack/JetpackLoop.ogg" on the client.

### Electric Jetpack (`ItemArmorJetpackElectric`, extends the jetpack)
- Constructor: max damage 27 (display), max stack 1. maxCharge 30000 EU, transferLimit 60, tier 1. Does not provide energy. Charged and empty ids are the same item.
- `getCharge` = EU in the item (discharge amount); `use` spends EU. Thrust and per-tick costs as the jetpack: 7 EU per tick (flight), 4 EU (hover). Power 0.7 base and 0.05 fade as above.

### Hazmat suit (`ItemArmorHazmat`, four pieces, max damage 64 each; utility armour)
- Constructor: max damage 64, repairable (`isRepairable` true). Armour value display: 1.
- Absorbed sources (`#hazmatAbsorbs`): `lh.a`, `lh.d`, `lh.c`, `lh.b` (obfuscated vanilla sources, UNCLEAR names), `IC2DamageSource.electricity`, `IC2DamageSource.radiation`.
- Complete hazmat (`#hasCompleteHazmat`, 117-132): all four slots (boots, legs, chest, helmet) are hazmat pieces.
- Protection (`#getProperties`, 22-34): if the piece is the helmet (type 0), the source is absorbed and the suit is complete: absorbs 100% (priority 10, unlimited), and for sources `lh.a` or `lh.c` gives the player a 60-tick effect (potion field `n`, amplifier 1; UNCLEAR potion). Boots (type 3) on falls (`lh.h`): priority 10, absorb 1.0 if damage < 8 else 0.875, max damage `(max - damage + 1) x 2 x 25`. Other pieces: priority 0, absorb 1.0, max damage `(max - damage + 1) / 2 x 25`.
- Durability (`#damageArmor`, 37-46): if the source is not absorbed (or the suit is incomplete) the piece takes `damage x 2`; boots on falls take `(damage + 1) / 2`. Absorbed hits cost no durability.
- Fall (boots, `#onEntityLivingFallEvent`, 49-66): fall damage = `(int)distance - 3`; if it is 8 or more, nothing. Else armour damage = `(fall damage + 1) / 2`; if that is between 0 and the remaining durability, the piece takes it and the fall is cancelled.
- Helmet tick (`#onArmorTickUpdate`, 78-100): only the helmet. If the suit is complete and the player is in a liquid (`player.af()`, UNCLEAR name; then `player.B()`, UNCLEAR), it refreshes. If lava (`#isInLava`, 102-115: the block at feet level is lava material, and the player's feet are below the fluid surface), the player gets a 20-tick effect (potion `ll.n.H`, amplifier 0). Breath: if breath is 100 or less and the inventory holds an air cell (`Ic2Items.airCell`), one air cell is used (returned as an empty cell) and breath +150.

### Rubber Boots and Static Boots
- Rubber Boots: not found as a class in `ic2/core/item/armor` (the armour list has no rubber boots): UNCLEAR, not located; search the item list for the rubber boots registration before porting.
- Static Boots (`ItemArmorStaticBoots`, boots type 3, metal): tick requires an electric item in the chest slot (`bJ.b[2]`). The reference point (x, z) is stored in NBT and reset every tick while the player is riding or in water (`isNotWalking`). When the straight-line distance from the reference is 5 or more blocks, the reference is reset and `min(3, (int)distance / 5)` EU is charged to the chest item (1 to 3 EU per 5 blocks walked). Client-only output: none.

### Solar Helmet (`ItemArmorSolarHelmet`, helmet, type 0)
- Constructor: max damage 0 (no durability), armour value 0 (`c()` returns 0).
- Tick (13-24): if the chest slot holds an electric item and the sun is visible above the player (`TileEntitySolarGenerator.isSunVisible` at the block above), 1 EU per tick is charged to the chest item. Yes, the charge rate is 1 EU per tick (20 EU per second).

### Nightvision Goggles (`ItemArmorNightvisionGoggles`, helmet, type 0)
- Constructor: utility armour, electric. maxCharge 20000, transferLimit 200, tier 1. No energy output.
- Tick (`#onArmorTickUpdate`, 45-70, server only): charges from the armour's own slot (`ElectricItem.chargeFromArmor`). If at least 1 EU is available (costs 1 EU per tick while it applies):
  - Player can see the sky: if sky light > 12, the potion `ll.r.H` is removed and potion `ll.q.H` is applied for `100 + (skylight - 13) x 50` ticks (amplifier 0). Otherwise sky light is 12 or less, nothing extra.
  - Player under a roof: potion `ll.q.H` is removed and `ll.r.H` is applied for 250 ticks.
  - UNCLEAR: the potion objects are obfuscated (`ll.q`, `ll.r`); map them to night vision and blindness before porting.

### Dynamite and Scanner and remaining checks
- Dynamite entities (fuse, blast power): not read.

## Open questions (tools)
- Mining laser beam: `EntityMiningLaser` constructors, what the 6th and 7th flags mean (smelt, explosion), blocks broken and power falloff.
- Nano saber: `MinecraftServer` PvP check; `ticker` is incremented in `IC2.java:1994` (confirm once per tick).
- Electric tool getters (lines 56-100 of ItemElectricTool) and enchantability `c()`, `a(lq)`.
- Hoe tilling rules (`ItemElectricToolHoe#a`, 28-55).
- Painter last-use replacement: what `Ic2Items.painter.l()` gives (empty or full painter).
- Scrap box `addDrop` weight default (83-105).
- Toolbox pack and unpack (72-121).
- Frequency transmitter constructor, Remote `addRemote` (55-69) and `hasRemote`.
- Dynamite entity fuse and explosion power; Weed-EX item class; Fertilizer effect.
- Bronze tool efficiency and damage numbers from IC2.java registrations.
- Obfuscated block and item fields throughout (`amq.*`, `up.*`, `uq.*`): map them to vanilla names before porting.
