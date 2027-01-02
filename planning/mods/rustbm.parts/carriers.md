# RustBM spec slice: carriers

Source: RustBM_Explosion_v1.0.6.168, package rustbm/zhapin (zhapin/, cart/). Classes read: ZhaPin (base, the kind constants, setYinXin, doDamageEntities, createBaoZha), ZhuYaoZhaPin (preInit, load, shiBaoHu), BZhaDan, TZhaDan, IBZhaDan, EZhaDan, EZhaPin, EShouLiuDan, ItShouLiuDan, EChe, ItChe, RustBMFlags, and the getRadius, getEnergy, proceduralInterval and fuse members of the 23 kind classes (see the kinds table). Not read: the kind classes' other bodies (blasts slices), the render classes (client only), the missile recipes (registry slice), ZhaPinPacketGuanLi.

Vanilla names are obfuscated 1.4.7 (yc = World, lq = Entity, amq = Block, ur = ItemStack, md = EntityLiving, qx = EntityPlayer, py = EntityMinecart). Every vanilla name below is resolved from target/fleet/mcp/147/names.tsv; the obfuscated letter is given in brackets.

### Carriers: ZhaPin base and registry

`ZhaPin` (abstract, implements ITier, IExplosive) is the base of every explosive kind. Its static `list` is `ZhaPin[32]`, indexed by explosive id. Each kind is a static constant built with `new Ex...(mingZi, id, tier)`.

Constructor `ZhaPin(String mingZi, int ID, int tier)` (lines 86-105), in order:
1. create `list` if null (size 32).
2. throw IllegalArgumentException if `list[ID]` is taken.
3. `list[ID] = this`; `mingZi`, `tier`, `ID` set.
4. `yinXin = 100` (the default fuse, read by `getYinXin`).
5. `daoDan = new DaoDan(mingZi, ID, tier)` (the missile of the same kind).
6. `qiZi = FlagRegistry.registerFlag("ban_" + mingZi)`.
7. config `Disable <mingZi>` (boolean, default false) → `isDisabled`. Saved.

Names: `getExplosiveName` = lang key `rustbm.explosive.<mingZi>.name`; grenade `rustbm.grenade.<mingZi>.name`; missile `rustbm.missile.<mingZi>.name`; minecart `rustbm.minecart.<mingZi>.name`.
`setYinXin(f)` (ZhaPin.java:147) / `getYinXin()`: the fuse. `onBeiZha()` = `(int)(yinXin / 2 + random * yinXin / 4.0)`: the fuse of a block that a blast set off (with yinXin 100: 50 to 74 ticks).
`yinZhaQian` plays `random.fuse` (1.0, 1.0). `onYinZha` spawns `smoke` at position + 0.5 y.
`proceduralInterval()` = -1 (a single instant blast). `proceduralInterval(world, n)` delegates.
`baoZhaQian` posts PreExplosionEvent; `baoZhaHou` posts PostExplosionEvent; `doBaoZha(world, pos, src)` is empty in the base; the 4-argument form calls it and returns false; the 5-argument form `(world, pos, src, metadata, callCount)` returns the 4-argument result, so the base returns false. `gengXin` is empty. `countIncrement()` = 1. `init()` empty. `getRenderData()` returns null (client).
`getRadius()` and `getEnergy()` are IExplosive methods that ZhaPin does not implement: each kind class does (values in the kinds table below). Not found in the base.
`getItemStack()` = `new ur(bZhaDan, 1, id)`; `getItemStack(n)` the same with amount n.
`getExplosiveByName(name)`: first kind whose getName equals the name, ignoring case, else null.
`createBaoZha(world, pos, src, id)` (lines 252-264): if the kind is not `isDisabled`: if `proceduralInterval(world, -1) > 0`, on the server, spawn an `EZhaPin` (the blast entity) at a clone of pos; else run `baoZhaQian`, `doBaoZha(world, pos, src, id, -1)`, `baoZhaHou` at once.
`createExplosion(world, x, y, z, entity, id)` calls createBaoZha.
`spawnZhaDan(world, pos, orientation, cause)` (207-221): if not disabled: pos + 0.5; new `EZhaDan(world, pos, orientation.ordinal, id)`; cause 1: `destroyedByExplosion()` (fuse = onBeiZha); cause 2: `setFire(10)` (Entity.setFire(int), lq.c: 10 seconds of fire); spawn.
`spawnZhaDan(world, pos, byte orientation)` = the above with cause 0.

Registry (id, mingZi, class, tier). The ids are the list index; tier decides the texture row (see the explosive block):

| id | mingZi (java) | spec id | class | tier | notes |
|---|---|---|---|---|---|
| 0 | condensed | condensed | ExYaSuo | 1 | |
| 1 | shrapnel | shrapnel | ExQunDan | 1 | |
| 2 | incendiary | incendiary | ExHuo | 1 | |
| 3 | chemical | chemical | ExDuQi | 1 | |
| 4 | anvil | anvil | ExQunDan | 1 | class shared with shrapnel |
| 5 | repulsive | repulsive | ExTuiLa | 1 | class shared with attractive |
| 6 | attractive | attractive | ExTuiLa | 1 | |
| 7 | fragmentation | fragmentation | ExQunDan | 2 | |
| 8 | contagious | contagious | ExDuQi | 2 | |
| 9 | sonic | sonic | ExShengBuo | 2 | |
| 10 | breaching | breaching | ExTuPuo | 2 | |
| 11 | rejuvenation | rejuvenation | ExHuanYuan | 2 | |
| 12 | thermobaric | thermobaric | ExWenYa | 2 | |
| 13 | nuclear | nuclear | ExYuanZi | 3 | |
| 14 | emp | emp | ExDianCi | 3 | name also used by 26 and 27 |
| 15 | exothermic | exothermic | ExTaiYang | 3 | |
| 16 | endothermic | endothermic | ExBingDan | 3 | name also used by 31 |
| 17 | antiGravitational | anti_gravitational | ExPiaoFu | 3 | |
| 18 | ender | ender | ExWan | 3 | |
| 19 | hypersonic | hypersonic | ExChaoShengBuo | 3 | |
| 20 | antimatter | antimatter | ExFanWuSu | 4 | |
| 21 | redMatter | red_matter | ExHongSu | 4 | |
| 22, 23, 24 | none | none | none | none | unused gap (E_SI_ID = 22 is a constant only) |
| 25 | sMine | s_mine | ExDiLei | 2 | the S-mine, see its heading |
| 26 | emp | not decided | ExDianCiWave | 3 | EMP wave; not in the decided kind list |
| 27 | emp | not decided | ExDianCiSignal | 3 | EMP signal; not in the decided kind list |
| 28 | conflagration | not decided | ExTaiYang2 | 3 | not in the decided kind list |
| 29 | decayLand | not decided | ExFuLan | 3 | not in the decided kind list |
| 30 | mutateLiving | not decided | ExBianZhong | 3 | not in the decided kind list |
| 31 | endothermic | not decided | ExBingDan2 | 3 | not in the decided kind list |

Quirks kept: names 14, 26, 27 are all "emp" and 16, 31 are both "endothermic", so `ban_<name>` flags and `getExplosiveByName` collide (first match wins). Ids 26 to 31 are registered and get missiles, grenades and minecarts only if they fall in the first 7 or 13 (they do not: they are above 13), so they have no grenade or minecart item.

Tiers: 1 has ids 0-6; 2 has 7-12 and 25; 3 has 13-19 and 26-31; 4 has 20-21.

`ZhuYaoZhaPin.preInit` (lines 88-175), explosive part only: block `bZhaDan = new BZhaDan(BlockID3 default 3883, texture 16)`; `GameRegistry.registerBlock(bZhaDan, IBZhaDan.class, "bZhaDan")`; item `itShouLiuDan = new ItShouLiuDan(ItemID13 default 3912, 64)`; item `itChe = new ItChe(ItemID15 default 3911, 135)`. Config defaults: ItemID15 (3911) equals ItemID12 (itFaSheQi, 3911): a default ID collision, the config must fix one. Dispenser behaviour for both items (see grenade and minecart). `RustBM.explosionManager = ZhaPin.class`.

`ZhuYaoZhaPin.load` (lines 178-337), explosive part: `init()` on every non-null kind; `ShapelessOreRecipe` missile per id 0-21 (recipe owned by the registry slice); grenade recipe for i < 7; minecart recipe for i < 13. Entity registrations: `EZhaDan` "RustBMExplosive" id 50 (`registerModEntity(…, 50, 5, true)`); `EZhaPin` "RustBMProceduralExplosion" id 52 (100, 5); `EShouLiuDan` "RustBMGrenade" id 56 (50, 5); `EChe` "RustBMChe" id 58 (50, 4). Global entity ids are also reserved for each.

### Carriers: kinds table

For every kind and the S-mine. `getRadius` and `getEnergy` are the kind's own methods (the value returned, not a field). Fuse is the `setYinXin` value in the kind's constructor (java-find); a kind without one keeps the ZhaPin default 100. proceduralInterval is the kind's override; -1 is the base (no override: one instant blast). Tier is the constructor's tier.

| id | mingZi | class | tier | getRadius | getEnergy (J) | fuse (yinXin) | proceduralInterval |
|---|---|---|---|---|---|---|---|
| 0 | condensed | ExYaSuo | 1 | 2 | 4000 | 1 | -1 |
| 1 | shrapnel | ExQunDan | 1 | 20 | 0 | 100 | -1 |
| 2 | incendiary | ExHuo | 1 | 14 | 1000 | 100 | -1 |
| 3 | chemical | ExDuQi | 1 | 14 | 0 | 100 | -1 |
| 4 | anvil | ExQunDan | 1 | 20 | 0 | 100 | -1 |
| 5 | repulsive | ExTuiLa | 1 | 16 | 2000 | 120 | -1 |
| 6 | attractive | ExTuiLa | 1 | 16 | 2000 | 120 | -1 |
| 7 | fragmentation | ExQunDan | 2 | 20 | 0 | 100 | -1 |
| 8 | contagious | ExDuQi | 2 | 20 | 0 | 100 | -1 |
| 9 | sonic | ExShengBuo | 2 | 8 | 0 | 100 | 4 |
| 10 | breaching | ExTuPuo | 2 | 6 | 6000 | 10 | -1 |
| 11 | rejuvenation | ExHuanYuan | 2 | 16 | 0 | 100 | -1 |
| 12 | thermobaric | ExWenYa | 2 | 20 | 80000 | 120 | 1 |
| 13 | nuclear | ExYuanZi | 3 | 35 | 100000 | 200 | 1 |
| 14 | emp | ExDianCi | 3 | 50 | 0 | 100 | -1 |
| 15 | exothermic | ExTaiYang | 3 | 5 | 1000 | 100 | 5 |
| 16 | endothermic | ExBingDan | 3 | 40 | 0 | 100 | 5 |
| 17 | antiGravitational | ExPiaoFu | 3 | 15 | 0 | 100 | 1 |
| 18 | ender | ExWan | 3 | 20 | 0 | 100 | 1 |
| 19 | hypersonic | ExChaoShengBuo | 3 | 12 | 500 | 100 | 4 |
| 20 | antimatter | ExFanWuSu | 4 | 40 | 1000000 | 300 | 1 |
| 21 | redMatter | ExHongSu | 4 | 35 | 4000 | 100 | 1 |
| 25 | s_mine | ExDiLei | 2 | 20 | 2000 | 40 | 1 |

Notes: chemical (3) and contagious (8) share ExDuQi, whose radius is 20 at tier 2 and 14 otherwise. Repulsive and attractive share ExTuiLa. Endothermic (16) has a field `radius` = 5 that drives its block work; getRadius 40 sizes its potion box. The kinds not listed here (ids 26-31) are outside the decided list and are in the blasts slices.

### Carriers: explosive block

`BZhaDan extends Block`, texture file `/icbm/textures/blocks.png`, `getRenderType` = RHZhaPin.ID (client). Not a cube: `getCollisionBoundingBox` and bounds are full 1x1x1 cubes except the S-mine (below). Not opaque: `c()` returns false. `d()` (render id) client only.

Tile entity `TZhaDan` (no ticking: `canUpdate` false). Fields: `haoMa` (explosive id, saved as NBT `explosiveID`), `exploding` (not saved). Packet ID 1 sets haoMa from the server; packet ID 2 (remote detonator) checks the holder holds `ItYaoKong`, primes with cause 0, and charges `ItYaoKong.onUse(1500.0, stack)` (1500 J).

Facing: 6 ways through metadata 0-5 (`ForgeDirection` ordinal). `determineOrientation` on placement: from the placer's position and yaw/pitch: if the placer is within 2 blocks horizontally and its eye is 2 above or below the block, facing up (1) or down (0); otherwise `rotation = round(yaw * 4 / 360 + 0.5) & 3` maps 0→2, 1→5, 2→3, 3→4. A wrench (IToolConfigurator) cycles metadata 0→2, 1→0, 2→5, 3→4, 4→1, 5→3, then `setBlock` with the new metadata and redraws.

Texture sprite for face `side`: `index = rowPrefix + 3 * columnPrefix + sideOffset`, where sideOffset = 0 for side 0 (bottom), 1 for side 1 (top), 2 for the other four sides. `rowPrefix = 16 + 16 * (tier + displacement)` with displacement -1 for tier 1, 0 for tier 2, +1 for tier 3, +2 for tier 4. `columnPrefix = id - base`, base 0 for tier 1, 7 for tier 2, 13 for tier 3, 20 for tier 4.

Placement (`placeBlockAt` in IBZhaDan): `world.e(x,y,z,blockId)` must succeed, then the tile entity's `haoMa = stack damage` and the block's `onBlockAdded` and `neighborChanged` are called with the metadata.
`onBlockPlacedBy` (61-88): reads haoMa. If shiBaoHu for ZHA_DAN with haoMa (the explosive ban or the kind's flag): call `this.c(world, x, y, z, id, 0)` (Block.dropBlockAsItem, amq.c: drops the item) and remove the block (`world.e(x,y,z,0)`). Else set orientation metadata, and if the block is indirectly powered (`B(x,y,z)`, World.isBlockIndirectlyGettingPowered, yc.B), prime with cause 0. Then for each of the six neighbours whose block id is Block.fire, Block.lavaMoving or Block.lavaStill (amq.au, amq.F, amq.G), prime with cause 2.
`onNeighborBlockChange(blockId)` (128-135): if blockId > 0, `Block.blocksList[blockId].canProvidePower()` (amq.i() with no arguments: the power-source test the Java makes, not isOpaque) and powered: prime with cause 0. If blockId is one of the three fire/lava ids: prime cause 2.
`onBlockDestroyedByExplosion` (`k`, 148-153): prime with cause 1 (fuse = onBeiZha).
`onBlockActivated` (155-193): holding flint and steel (`Item.flintAndSteel.itemID`, up.i.cj) primes with cause 0, returns true. Holding an IToolConfigurator (wrench): rotates as above.
`yinZha(world, x, y, z, id, cause)` (137-146), the one place a block becomes a lit entity: if not server, or if shiBaoHu (ZHA_DAN, id): nothing. If the tile entity exists: set `exploding = true`, `ZhaPin.list[id].spawnZhaDan(world, pos, facing, cause)`, then `world.e(x,y,z,0)` (remove the block).
`getPickBlock` returns `new ur(bZhaDan, 1, haoMa)`. `quantityDropped` = 0. `onBlockDestroyed` (213-222) drops the item (`this.b(world,x,y,z, stack)`: Block.dropBlockAsItem_do, amq.b) only if the tile entity is not `exploding`.
Creative list (228-234): damage 0-21 and the S-mine (25). Item `IBZhaDan`: name `rustbm.explosive.<mingZi>`, no subtypes change, maxDamage 0, `hasSubtypes` true.

Per kind block: `<kind>_explosives` (ids 0-21 above). Stack: 64 (block default).

### Carriers: S-mine

The S-mine is `ZhaPin.diLei` (id 25, tier 2, class ExDiLei; its blast is in the blasts slice). It is the same block class `BZhaDan` with `haoMa == 25`: `getCollisionBoundingBox` and `setBlockBoundsBasedOnState` use a box 1x0.2x1 (y from 0 to 0.2) instead of the full cube. The id is `s_mine` (decided), not a `<kind>_explosives` block. Placement, priming, drops and textures are the same as the explosive block (its texture index 48 + 3*18 + side, see above). Creative list includes it.

### Carriers: lit explosive entity

`EZhaDan extends Entity`, implements IRotatable. Entity name `Explosives`. Entity id 50 (`RustBMExplosive`), update rate 5.
Fields: `fuse` (ticks left, NBT byte `Fuse`: values above 127 wrap, kept), `haoMa`, `metadata`, `orientation` (ForgeDirection ordinal, default 3).
Constructor (25-39): random horizontal drift `w = -sin(a) * 0.02`, `y = -cos(a) * 0.02` with `a = random * 2pi`; upward `x = 0.2`; `fuse = ZhaPin.list[id].getYinXin()`; `yinZhaQian` (sound).
`onUpdate` (50-71), server, in order:
1. if shiBaoHu(ZHA_DAN, id): `bZhaDan.c(world, x, y, z, id, 0)` (Block.dropBlockAsItem, amq.c: drops the item) and die.
2. else save the previous position; `w *= 0.95`; `x -= 0.045` (gravity); `y *= 0.95`; move by (w, x, y).
3. if `fuse < 1`: `explode()`; else `onYinZha` smoke at position.
4. `fuse--`; then the base update.
`explode()` (73-77): `hugeexplosion` particle at position; `ZhaPin.createBaoZha(world, pos, this, id)`; die.
`destroyedByExplosion` (79-81): `fuse = onBeiZha()`.
Flags: the `f_`, `L`, `M` overrides return true: `f_` is Entity.canTriggerWalking (lq.f_), `L` is Entity.canBeCollidedWith (lq.L), `M` is Entity.canBePushed (lq.M). `R()` is Entity.getShadowSize (lq.R) and returns 0.5.
NBT (83-93) and spawn data (writeSpawnData: id int, fuse int, orientation byte, metadata int).

### Carriers: blast entity

`EZhaPin extends Entity`, implements IEntityAdditionalSpawnData. Name `Explosion`. Entity id 52 (`RustBMProceduralExplosion`), update rate 5. Created only by `createBaoZha` when the kind's `proceduralInterval(world, -1) > 0`, on the server.
Fields: `haoMa`, `metadata`, `isMobile` (default false), `jiaoShuMu` (call counter), `tickCallCounter`, `ab` (ticks existed), `endExplosion` (set by `endExplosion()`, which nothing calls), the entity lists are unused.
Constructor (22-30): size 0.98; flags `m = true` (Entity.preventEntitySpawning, lq.m), `l = 2.0` (Entity.renderDistanceWeight, lq.l), `ab = 0` (Entity.ticksExisted, lq.ab), `al = true` (Entity.ignoreFrustumCheck, lq.al). Full constructor sets `jiaoShuMu = 0`, `haoMa`, `isMobile`, places it. A metadata variant also sets `metadata`.
`onUpdate` (72-98), server:
1. if shiBaoHu(ZHA_DAN, id): die.
2. if isMobile and motion is non-zero: move by motion.
3. if `ab == 1`: `baoZhaQian`.
4. if `tickCallCounter >= proceduralInterval(world, jiaoShuMu)` (the base returns -1, so the check is always true, which runs every tick): if not `endExplosion` and `doBaoZha(world, pos, this, metadata, jiaoShuMu)` returns true: `jiaoShuMu += countIncrement()`, `tickCallCounter = 0`. Else `baoZhaHou`, die.
5. `tickCallCounter++`; `gengXin(world, pos, ab)`; `ab++`.
NBT: `isMobile`, `explosionID`, `callCounter`, `ticksExisted`, `metadata`, `tickCallCounter`. Spawn data: isMobile bool, id int, metadata int. `R()` (getShadowSize) returns 0.

The blast kinds run their per-tick work in `doBaoZha` (blasts slices). This entity only keeps the tick count and ends the blast.

### Carriers: grenade

`EShouLiuDan extends Entity`, implements IExplosiveContainer. Name `Grenade`. Entity id 56 (`RustBMGrenade`), update rate 5. Size 0.25 x 0.3. Fields: `haoMa` (explosive id), `thrower` (EntityLiving, unused after the throw).
Thrown by a player (ItShouLiuDan use, 19-35): if not shiBaoHu(SHOU_LIU_DAN, id): consume one item unless creative; play `random.fuse` (0.5, 0.4 / (random * 0.4 + 0.8)); spawn `EShouLiuDan(world, player, id)`. If banned: chat message "Grenades are banned in this region.".
Player constructor (23-39): start at the eye (y + eye height) with yaw/pitch, offset 0.16 in the look direction, drop 0.1; velocity `v = 0.4 * (-sin yaw * cos pitch, -sin pitch, cos yaw * cos pitch)`, then `setThrowableHeading(vx, vy, vz, 0.9, 1.0)`.
Dispenser (`ItShouLiuDan` behaviour, preInit 106-122): spawns at the dispenser's front (`x + facing`), `setThrowableHeading(facing.x, 0.1, facing.z, 0.5, 1.0)`, consumes one. It does not check the ban.
`setThrowableHeading(dx, dy, dz, speed, inaccuracy)` (53-70): normalise the direction, add gaussian noise times 0.0075 * inaccuracy on each axis, scale by speed; set yaw and pitch from the direction (`atan2`, degrees).
`onUpdate` (96-165), server:
1. if shiBaoHu(SHOU_LIU_DAN, id): spawn an `EntityItem` of `itShouLiuDan` with damage id, pickup delay 10, at the position with random jitter (0.7 range), and die.
2. else: store previous position; move; yaw and pitch turned toward the velocity, smoothed by 0.2 each tick (the while loops keep the angle delta within ±180).
3. drag: 0.98 in air, 0.8 in water (bubbles spawned), when on the ground each velocity component is halved; in air `y -= 0.03` (gravity) and the block collision is `i(x, mid y, z)` (Entity.pushOutOfBlocks(DDD)Z, lq.i).
4. if `ab > max(60, yinXin)`: `hugeexplosion` particle, `createBaoZha(world, pos, this, id)`, die. Else `onYinZha` smoke at +0.5 y every tick.
Fuse: max(60, kind fuse), so with the default 100 it is 100 ticks (5 s).
Spawn data: id int. NBT: none beyond the base.

### Carriers: explosive minecart

`EChe extends EntityMinecart`, implements IExplosiveContainer, IExplosiveCart. Name for this entity is the cart; entity id 58 (`RustBMChe`), update rate 4. Constructed by `super(world, x, y, z, 3)` (the EntityMinecart constructor with type 3: the TNT cart; the type is kept in the field EntityMinecart.minecartType, py.a). Fields: `haoMa`, `yinXin` (fuse, the cart's own counter), `isPrimed`.
Constructor with id: `yinXin = max(kind fuse, 60)`.
Data watcher: object 20 = fuse (int), 21 = primed (byte). Server writes both each tick; client reads them.
`onUpdate` (47-78): call the base update; client reads fuse and primed; server writes. If primed: if `yinXin < 1`: `explode()`; else `onYinZha` at the cart and `largesmoke` at +0.8 y. Then `yinXin--`. If not primed and standing on block `Block.rail` (amq.aJ, the plain rail) while that block is powered (`B(x,y,z)`), prime.
`setFuse(f)`: f < 0 resets to the kind fuse, else sets it. `getBlastRadius()` = kind `getRadius()`; `setBlastRadius` logs a severe message and does nothing.
`explode()` (115-119): `hugeexplosion` particle; `createBaoZha(world, pos, this, id)`; die.
Interaction (`a(player)`, 121-128): holding flint and steel (`Item.flintAndSteel.itemID`, up.i.cj) primes it, returns true; otherwise false.
Drops (`getItemsDropped`, 130-137): if not primed, one `itChe` item with damage = id. A primed cart drops nothing.
NBT (139-151): `haoMa`, `yinXin`, `isPrimed`.
Ban: the cart does not check shiBaoHu on priming or explosion (kept: only `createBaoZha`'s disabled check applies). Its `CHE` ban type exists in shiBaoHu and is used by nothing in this file.

`ItChe` (item, 8-43): ctor `(id, texture)`: `maxStackSize 1`, texture from the argument (135), `maxDamage 0`, `hasSubtypes`. `useOnBlock` (17-29): if the target block is a rail (`BlockRail.isRailBlock(id)`, alr.e), on the server spawn `EChe(x+0.5, y+0.5, z+0.5, id)`; consume one; returns true. Else false. Names `rustbm.minecart.<mingZi>`. Creative list: damage 0-12 (13 kinds).
Dispenser (preInit 123-160): front block `var14`; if it is a rail, spawn at the same height; if it is air and the block below is a rail, spawn one block lower (y - 1); otherwise use the default dispense behaviour. Spawn at front + 1.125 blocks. Consume one; `world.f(1000, x, y, z, 0)` (World.playAuxSFX, yc.f: dispenser click sound). No ban check.

`ItShouLiuDan` item: ctor `(id, texture 64)`: `maxStackSize 64`, `maxDamage 0`, `hasSubtypes`, texture file `/icbm/textures/items.png`. Names `rustbm.grenade.<mingZi>`. Creative list: damage 0-6 (7 kinds). Damage maps to the kind id.

### Carriers: ban check and damage

`ZhuYaoZhaPin.shiBaoHu(world, pos, type, zhaPin)` (339-370): the flags and their use are in "Carriers: protection flags" below. `shiBaoHu(world, pos, type, id)` is false for an id outside 0..list.length-1.

`ZhaPin.doDamageEntities(world, pos, radius, power, destroyItem)` (270-306), in order:
1. `radius *= 2` (quirk: the box and the distance both use the doubled radius).
2. box = pos ± (radius + 1) on each axis; `world.getEntitiesWithinAABB(lq, box)`.
3. `vec = Vec3(pos)`.
4. for each entity: skip if `onDamageEntity(entity)` (base false). An `EDaoDan` is `explode()`d. Else, if the entity is not an item or `destroyItem`:
   - `distance = entity.getDistance(pos) / radius`; if distance <= 1:
   - direction = (entity - pos) normalised by its length (quirk: no guard for zero length);
   - `exposure = world.getBlockDensity(vec, entity.boundingBox)` (World.getBlockDensity(Vec3, AxisAlignedBB), yc.a: the exposure of the box to the blast point);
   - `v = (1 - distance) * exposure`; `damage = (int)((v*v + v) / 2 * 8 * power + 1)`;
   - `entity.attackEntityFrom(DamageSource.explosion, damage)`;
   - motion += direction * v (x, y, z).
The mod's blasts add their own damage through this; the kinds may override `onDamageEntity` (blasts slices).

`ZhaPin.onDamageEntity(entity)` returns false (the base). `ZhaPinType` = QUAN_BU, ZHA_DAN, SHOU_LIU_DAN, DAO_DAN, CHE (ordinal 0-4, `get(id)` returns null when out of range).

### Carriers: protection flags

`RustBMFlags` (rustbm/api/RustBMFlags.java:5-11, no methods) holds five region flags, each registered with FlagRegistry; the value "true" in a region bans that thing there:
- `FLAG_BAN_GLOBAL` = "ban_icbm": every RustBM thing (checked first).
- `FLAG_BAN_EXPLOSIVE` = "ban_explosive": explosive blocks, lit explosives, blast entities.
- `FLAG_BAN_GRENADE` = "ban_grenade": grenades.
- `FLAG_BAN_MISSILE` = "ban_missile": missiles.
- `FLAG_BAN_MINECART` = "ban_minecart": explosive minecarts.

Each kind also has its own flag, `ZhaPin.qiZi` = "ban_" + mingZi, registered in the ZhaPin constructor. Kinds with a shared name share a flag (ban_emp for 14, 26, 27; ban_endothermic for 16, 31).

`ZhuYaoZhaPin.shiBaoHu(world, pos, type, zhaPin)` (ZhuYaoZhaPin.java:339-370) reads the "ModFlags" mod flag; with no ModFlags registry it returns false. Otherwise it is true when any of these is "true" at pos:
- `FLAG_BAN_GLOBAL`;
- the type's flag: QUAN_BU = minecart, missile, grenade or explosive; CHE = minecart; DAO_DAN = missile; SHOU_LIU_DAN = grenade; ZHA_DAN = explosive;
- the kind's own `qiZi` flag.

Who asks which:

| caller | type asked | effect |
|---|---|---|
| BZhaDan.onBlockPlacedBy | ZHA_DAN, with the kind | drops the item, removes the block |
| BZhaDan.yinZha | ZHA_DAN, with the kind | nothing happens (no block is lit) |
| EZhaDan.onUpdate, step 1 | ZHA_DAN, with the kind | drops the item and dies |
| EZhaPin.onUpdate, step 1 | ZHA_DAN, with the kind | dies (the blast ends) |
| EShouLiuDan.onUpdate, step 1 | SHOU_LIU_DAN, with the kind | drops the grenade item and dies |
| ItShouLiuDan use | SHOU_LIU_DAN, with the kind | not thrown; chat "Grenades are banned in this region." |
| EChe | none | the cart does not ask (CHE is defined and used by nothing here) |
| createBaoZha | none | only the kind's `isDisabled` config applies |

The missile (DaoDan, DAO_DAN) asks in the missile slice, not read here. The shiBaoHu rule is the shared function `mods/icbm/src/protection.rs` (carriers-registry ticket); the other tickets call it and do not copy the flag names.

### Unresolved

Nothing in this slice is marked unsure. Not read: the kind classes' bodies beyond getRadius, getEnergy, fuse and interval (blasts slices), the render classes, ZhaPinPacketGuanLi.
