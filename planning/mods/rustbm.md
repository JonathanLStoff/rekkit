# rustbm

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### base

# rustbm base slice (shared bases, camouflage look, follow-ups)

Source: assets/decompiled/RustBM_Contraption_v1.0.6.168 (universalelectricity/prefab/*, rustbm/wanyi/*). Only the multiblock filler (bJia) is a block a player meets; the rest are the bases the other slices extend. Vanilla names from target/fleet/mcp/147/names.tsv.

### Base: BlockMachine (click passes, wrench, break drops)
- Class universalelectricity/prefab/BlockMachine.java:8-115, extends BlockContainer (akb). Ctors (id, material) and (id, texture, material) set hardness 0.6 (c(0.6F)). Deprecated name ctors also set the block name and creative tab.
- Click, in order (a(world,x,y,z,player,side,hitX,hitY,hitZ)):
  1. Held item is IToolConfigurator (wrench): re-place the same block id (neighbour notify), wrenchUsed(player,x,y,z), return onUseWrench(...). Sneaking changes nothing: onSneakUseWrench just calls onUseWrench.
  2. Held item is IItemElectric and onUseElectricItem(...) is true: return true.
  3. Player sneaking and onSneakMachineActivated(...) is true: return true.
  4. Return onMachineActivated(...).
  Every hook returns false here; subclasses override. A false from step 2 falls through to 3 and 4.
- createNewTileEntity (a(world)) returns null here; subclasses supply the tile.
- Break (breakBlock(world,x,y,z,id,meta), :75-78): dropEntireInventory, then vanilla breakBlock.
- dropEntireInventory (:80-114): for each slot of an IInventory tile with a stack, repeatedly take a chunk of nextInt(21)+10 (10..30, capped at what is left), spawn an EntityItem at a random point in the block (0.1..0.9 on each axis) with velocity x and z = gaussian*0.05, y = gaussian*0.05+0.2. The stack's tag is copied onto each chunk. Unseeded new Random() (kept). Nothing else is dropped by this method; the block itself drops by vanilla rules (idDropped not overridden).

### Base: RustBMBlock (metadata textures, creative stacks)
- Class rustbm/core/RustBMBlock.java:5-31, extends Block (amq). Ctors (id, texture, material) and (id, texture, material, maxMetadata); texture file /rustbm/textures/blocks.png.
- Texture (getBlockTextureFromSideAndMetadata): maxMetadata > 0 ? base texture + meta : base texture. Side ignored.
- damageDropped(meta) = meta: each metadata drops its own item.
- addCreativeItems: stacks with meta 0..maxMetadata-1; none when maxMetadata is 0.

### Base: TileEntityDisableable (disabled ticks, not saved)
- Class universalelectricity/prefab/tile/TileEntityDisableable.java:5-29, extends TileEntityAdvanced, implements IDisableable.
- disabledTicks (int, 0). g() (each tick, after super): if disabledTicks > 0, decrement, then whileDisable() (subclass hook, empty here).
- onDisable(duration) sets disabledTicks = duration (replaces, does not add). isDisabled() = disabledTicks > 0.
- No NBT override: a reload clears a disable.

### Base: TileEntityElectricityReceiver (voltage, unregister)
- Class TileEntityElectricityReceiver.java:9-28, extends TileEntityDisableable, implements IVoltage. Constructor registers the tile with ElectricityConnections on all six directions (DOWN..EAST).
- getVoltage() = 120.0 V (default; subclasses set their own voltage).
- w_() (invalidate): Electricity.instance.unregister(this), then super.

### Base: TileEntityElectricityRunnable (receive into a wattBuffer)
- Class TileEntityElectricityRunnable.java:9-46, extends Receiver. Fields prevWatts (copy of wattsReceived at tick start) and wattsReceived (0.0). Neither is saved; the base never lowers wattsReceived (the subclass consumes it).
- g() (server only, world not remote): prevWatts = wattsReceived. If not disabled: pack = ElectricityNetwork.consumeFromMultipleSides(this, getConsumingSides(), getRequest()), then onReceive(pack). If disabled: consume an empty pack (takes nothing).
- getRequest() = empty pack. getConsumingSides() = ElectricityConnections.getDirections(this) (every connected side).
- onReceive(pack): if UniversalElectricity.isVoltageSensitive and pack.voltage > getVoltage(): world explosion at the tile (xCoord, yCoord, zCoord), power 1.5, smoking, not flaming (a(null,x,y,z,1.5F,true)). Else wattsReceived = min(wattsReceived + pack watts, getWattBuffer()).
- getWattBuffer() = getRequest().getWatts() * 2.0 (two ticks of the request).

### Base: TileEntityElectricityStorage (joules store)
- Class TileEntityElectricityStorage.java:10-63, extends Receiver, implements IJouleStorage. Field joules (0.0); prevJoules (copy at tick start, not saved).
- g(): as Runnable, with the same disabled and server-only rules.
- getRequest() = pack(amps = (getMaxJoules() - joules) / getVoltage(), volts = getVoltage()): asks for the room left.
- onReceive(pack): over-voltage explosion as above; else setJoules(joules + pack watts). One pack watt adds one joule per tick (the Java unit).
- setJoules(j) clamps j to [0, getMaxJoules()]. getMaxJoules() is abstract (subclass).
- NBT: "joules" (double) written in b(), read in a(). prevJoules not saved.
- Port: capacity and transfer convert with UniversalElectricity IC2_RATIO = 40.0 J per EU (TO_IC2_RATIO = 1/40). Stores are EuStorage with capacity = joules / 40.

### Base: ItemElectric (charge bar, tooltip, creative stacks)
- Class universalelectricity/prefab/ItemElectric.java:7-122, extends Item, implements IItemElectric (IJouleStorage, IVoltage). Ctor: max stack 1 (d(1)), max damage 100 (e(100)) used as the charge bar, no repair. getMaxJoules is the subclass's.
- Stored joules: item tag "electricity" (double). getJoules(stack): no tag gives 0; else the tag value, and it sets damage = (int)(100 - stored / max * 100) as a side effect. Non-stack argument gives -1.
- setJoules(j, stack): clamp j to [0, max(stack)], create the tag if missing, write it, damage = (int)(100 - stored / getMaxJoules() * 100). The bar is the damage: full charge shows no bar, empty shows the full bar.
- onReceive(amps, volts, stack): joules += amps * volts * 1.0 s, capped at max; returns the rejected part. onUse(needed, stack): takes min(stored, needed) and returns it. canReceive true, canProduce false.
- Tooltip (a(stack, player, list, advanced)): one line = colour + ElectricInfo.getDisplay(joules, JOULES) + " - " + round(joules / max * 100) + "%". Colour: joules <= max/3 is §4 (dark red); joules > max*2/3 is §2 (dark green); else §6 (gold).
- Creative tab (a(id, tab, list)): [uncharged stack, stack charged to getMaxJoules]. getUncharged() = getWithCharge(0).
- onCreated (d(stack, world, player)) assigns a local and does nothing (kept: no effect).

### Base: GuiBase (screen size, centring, tooltip)
- Class universalelectricity/prefab/GuiBase.java:10-118, extends GuiContainer (aul). Defaults xSize 176, ySize 166.
- initGui (A_): guiLeft = (width - xSize) / 2, guiTop = (height - ySize) / 2 (integer division).
- drawScreen (a(mouseX,mouseY,partial)): (1) drawBackgroundLayer in screen coordinates; (2) translate to (guiLeft, guiTop), lighting off, lightmap 240/240, drawForegroundLayer (labels, gauges, title) in gui coordinates; (3) restore and call super (slots, buttons).
- Title: not drawn by the base; subclasses draw it in drawForegroundLayer.
- keyTyped (a(char,int)): Escape (1) or the inventory key closes the screen. doesGuiPauseGame (f()) = false. updateScreen (c()) closes the screen when the player is not alive or its dead flag is set (two player fields, kept as the Java; vanilla names not resolved).
- drawTooltip(lines, x, y): nothing when empty. Width = widest line. Box origin (x + 12, y - 12); height 8, plus 2 + (lines - 1) * 10 when more than one line; moved up when guiTop + y + height + 6 would pass the screen bottom. Dark purple frame (-267386864) and a two-colour border gradient (the vanilla tooltip look). Each line is grey (§7) text, first line followed by a 2 px gap.

### Base: BlockMulti and TileEntityMulti (multiblock filler, bJia)
- BlockMulti.java:8-61, extends BlockContainer (akb), material UniversalElectricity.machine. Ctor: hardness 0.8 (c(0.8F)), name "MultiBlock". No resistance set. Registered in ZhuYaoZhaPin#preInit as bJia (BlockID6, default 3886), registerBlock(bJia, "bJia") with no item class.
- makeFakeBlock(world, pos, main): sets the cell to the filler id and its tile's mainBlockPosition = main.
- Break (a(world,x,y,z,id,meta), :19-23): tile.onBlockRemoval(): if mainBlockPosition set and the main tile is IMultiBlock, main.onDestroy(this). Then vanilla breakBlock. The Java casts the tile with no null check (fixed: skip when the tile is not a filler).
- Click (a(world,x,y,z,player,...), :25-28): tile.onBlockActivated(player): if mainBlockPosition set and the main tile is IMultiBlock, return main.onActivated(player); else false. A wrench on a filler reaches the main block's onActivated, not a wrench use. No fall-through.
- Drops: quantityDropped(random) = 0: breaking drops nothing. Render type -1 (no world model), isOpaqueCube false, renderAsNormalBlock false. Hitbox and collision: default full cube (no bounds override).
- getPickBlock (:50-61): if mainBlockPosition set and the block there has id > 0, the main block's getPickBlock at the main position; else null.
- Tile TileEntityMulti.java:9-69: canUpdate false. NBT "mainBlockPosition" (Vector3 read and write). writeToNBT dereferences mainBlockPosition with no null check (kept as a crash risk; fixed: write only when set). setMainBlock sends the position to clients; handlePacketData reads three doubles and prints a failure.

### Base: Camouflage look (RBYinXing, BYinXing, TYinXing)
- Block BYinXing (camouflage) extends BlockMachine: hardness 0.3, resistance 1.0, material cloth (agi.n), cloth sound (amq.k), tab RustBMTab, texture blocks.png, own texture index cl. Not opaque (c() false), not a normal cube (b() false). Render type RBYinXing.ID (d()).
- Collision (e()): the box when TYinXing.isYing is true (default), null when false; the outline always shows. Sneak-wrench toggles isYing (setYing), so a block can be walked through.
- Face culling (a(world,x,y,z,side)): no face against a camouflage block of the same id; else the base rule.
- Texture per side (d(world,x,y,z,side), side index = ForgeDirection ordinal): if the tile's flag for that side is set, the texture of Block.glass (amq.P, index P.cl). Else if a copied block id exists, that block's texture for the side and the copied metadata. Else the camouflage's own cl.
- Flags: qingBian[6], all false by default, saved in NBT. A wrench on a side toggles that side (setQing(side)). The wrench path always returns true.
- Copy (onMachineActivated): held item is a block with isOpaqueCube true and render type 0 or 31. Stores its id and metadata (setFangGe, sent only when changed) and marks the block for update. Anything else returns false.
- Colour (b(world,x,y,z)): with no copy, 0xFFFFFF. If the copied block is grass (amq.x): average BiomeGenBase grass colour (k()) over the 3x3 columns around (x,z). Else the copied block's colour multiplier, called with x where z belongs (kept: block.b(world, x, y, x)). Renderer tint: a static flag ban.a turns the tint to a greyscale mix.
- Renderer (RBYinXing.java): renderWorldBlock calls renderStandardBlock (67-82) then the lit face pass (renderStandardBlockWithAmbientOcclusion, lines 166-811, not read in this pass). Each face calls renderSpecial (84-110) with a direction: top UP, bottom DOWN, north WEST, south EAST, west SOUTH, east NORTH (kept: the four side faces test the opposite-named flag). The flag set picks the bound texture file: glass file, else the copied block's file, else blocks.png; then the face is drawn.
- Not in this pass: the lit face index per side (AO path) and TYinXing NBT (a/b at 107-129, saves jiaHaoMa, jiaMetadata, isYing, qingBian).

### Base: Follow-up corrections (other slices)
- missiles: right. ItTeBieDaoDan (ItTeBieDaoDan.java:5-26): metadata 0 = missile module; metadata m >= 1 is DaoDan.list[m + 100]: 1 anti_ballistic (101, DFanDan), 2 cluster (102), 3 nuclear_cluster (103), 4 homing (104). Quirk for the port: DaoDan.getItemStack() returns ItDaoDan with damage = ID (101..104), which ItDaoDan names as "" (only 22 kinds); no recipe in ZhuYaoZhaPin#load uses it for specials.
- radar_emp: its "not read" note for TLeiDaTai#getType/getMethodNames/callMethod is now resolved. getType "RustBMRadar" (:304-306). getMethodNames ["getEntities", "getBlocks"] (:309-311). callMethod (:314-341): throws "Radar has insufficient electricity!" when prevWatts < request watts; method 0 = entities within alarmBanJing (2D RadarRegistry); method 1 = tile entities in the square +/-500; keys x_N, y_N, z_N. Java never increments count, so only the last hit survives: fixed in the port (increment per entry). Other method number: "Invalid RustBM Radar Function.".
- registry: bJia is BlockMulti at BlockID6 3886, no item class, correct. "BFuShe" does not exist in any of the three RustBM folders: the filler is bJia.
- Defuser (ItJieJa.java:24-62, item in missiles): left-click with more than 2000 J: EZhaDan drops bZhaDan with metadata haoMa and dies; pz (EntityTNTPrimed) drops Block.tnt (amq.ap) and dies; EChe is set unprimed with fuse -1. Then 2000 J used. Low power: "Defuser out of electricity!" (returns false).

### blasts_basic

# rustbm slice blasts_basic: what the basic explosions do, tick by tick

Source: assets/decompiled/RustBM_Explosion_v1.0.6.168 (rustbm/zhapin/ZhaPin.java and ex/ subclasses, ESuiPian.java, Du.java, po/PDaDu.java,
po/PChuanRanDu.java, po/PDongShang.java, EZhaPin.java, ZhuYaoZhaPin.java shiBaoHu only) and
assets/decompiled/RustBM_Contraption_v1.0.6.168 (atomicscience/api/Poison.java).

Vanilla names (target/fleet/mcp/147/names.tsv), obfuscated class to name:
yc World, lq Entity, md EntityLiving, qx EntityPlayer, pd EntityPig, qk EntityPigZombie, qu EntityVillager, qr EntityZombie,
px EntityItem, lj EntityDamageSourceIndirect, lh DamageSource, ll Potion, amq Block, agi Material, aoe AxisAlignedBB, aoj Vec3,
aoh MovingObjectPosition, yv ChunkPosition, ke MathHelper, qw InventoryPlayer. RustBM-own: EDaoDan (missile), EShouLiuDan (grenade),
IRotatable, IAntiPoisonArmor, CustomPotion, CustomPotionEffect, Vector3.

Kinds in this slice (ZhaPin static constructors, ID and tier): condensed 0/1 (ExYaSuo), shrapnel 1/1 (ExQunDan), incendiary 2/1 (ExHuo),
chemical 3/1 (ExDuQi, tier 1), anvil 4/1 (ExQunDan), repulsive 5/1 (ExTuiLa), attractive 6/1 (ExTuiLa), fragmentation 7/2 (ExQunDan),
contagious 8/2 (ExDuQi, tier 2), breaching 10/2 (ExTuPuo). ExBianZhong (ID 30, tier 3, "mutateLiving") is the mutation step that
contagious calls; it is not a kind of its own here. ID 9 sonic, 11 rejuvenation and the rest belong to other slices.

## Dispatch: how ZhaPin runs a blast

ZhaPin is the base class; its methods (dispatch order):
- proceduralInterval(world, callCount) returns proceduralInterval() = -1 in the base. No basic kind overrides it, so -1 always.
  A value > 0 means the blast runs as an EZhaPin entity every that many ticks; the entity passes its jiaoShuMu (callCount) in and
  adds countIncrement() (1) after each continuing call.
- createBaoZha(world, pos, source, explosiveID): if the kind is disabled, nothing. If proceduralInterval(world, -1) > 0 and the
  world is server-side, spawn EZhaPin(world, pos, id, isMobile). Otherwise, synchronously: baoZhaQian (PreExplosionEvent), then
  doBaoZha(world, pos, source, explosiveID, -1), then baoZhaHou (PostExplosionEvent). All basic kinds take this synchronous path.
- doBaoZha has three overloads. The 5-argument one (world, pos, source, metadata, callCount) returns boolean and calls the
  4-argument one (callCount); that returns doBaoZha(world, pos, source) (3-argument, void) and returns false. A kind overrides at
  whichever level it needs: ExQunDan overrides the 5-argument, ExTuiLa/ExTuPuo/ExYaSuo/ExHuo/ExDuQi the 3-argument. A boolean true
  from the 5-argument means "continue": EZhaPin then adds countIncrement to callCount and resets its tick counter; false ends the blast
  (baoZhaHou, then the entity is removed). Base and all basic kinds return false, so the blast is one shot.
- radius: the blast reads getRadius() (a per-kind constant; ExBianZhong takes the radius as a parameter instead, because
  ExDuQi passes its own radius to it).
- gengXin(world, pos, ticksExisted) runs every tick of an EZhaPin entity (no-op here). countIncrement and onBeiZha give the fuse time.
- ZhuYaoZhaPin.shiBaoHu (protection check) is also consulted by EZhaPin each tick: a protected place removes the entity without a blast.

EZhaPin.j_ (each tick, server only for the protection check):
1. If ZhuYaoZhaPin.shiBaoHu(world, pos, ZHA_DAN, haoMa) is true: setDead and stop.
2. If isMobile and the motion is not zero: move by the motion.
3. If the age counter ab == 1: ZhaPin.baoZhaQian(...) (pre event).
4. If tickCallCounter >= proceduralInterval(world, jiaoShuMu): if not endExplosion and doBaoZha(... metadata, jiaoShuMu) is true,
   add countIncrement to jiaoShuMu and reset tickCallCounter; else baoZhaHou and setDead.
5. tickCallCounter += 1; gengXin(pos, ab); ab += 1.
endExplosion() sets the flag that skips the blast and goes straight to step 4's else branch.

### blasts_basic: explosive tick and ray

Shell ray field (ExYaSuo, ExTuiLa, ExTuPuo; the same loop text in all three):
- Grid 16 x 16 x 16; only the surface cells are rays (x, y or z equal to 0 or 15): 16^3 - 14^3 = 1352 rays.
- Ray direction: (x/15*2-1, y/15*2-1, z/15*2-1), normalised by its length.
- Each ray starts at the centre with energy e = 2.0 * (0.7 + rand*0.6), i.e. 1.4 to 2.6 (rand = World.rand, nextFloat).
- Step length s = 0.3 (fixed). Per step, in this order:
  a. cell = floor(current point); id = World.getBlockId(cell).
  b. if id > 0: e -= (Block.getExplosionResistance(source, world, cell x,y,z, centre x,y,z as doubles) + 0.3) * s.
     (the 1-argument Block.getExplosionResistance(Entity) is in names.tsv; the 8-argument form is Forge's, read as the same rule.)
  c. if e > 0: add the cell (ChunkPosition) to blownBlocks. Air cells are added too; the removal pass skips them.
  d. advance the point by dir * s.
  e. the loop update: e -= s * 0.75 (so e drops 0.225 per step on top of the resistance cost).
  The loop runs while e > 0 after the update.
- blownBlocks keeps order and duplicates (a cell hit by several rays appears several times).

Blast order inside ExYaSuo.doBaoZha (ExTuiLa and ExTuPuo use their own damage or push step):
1. (server, !World.isRemote) build blownBlocks from all 1352 rays.
2. (all sides) World.playSoundEffect(centre, "random.explode", volume 4.0, pitch (1 + (rand - rand)*0.2) * 0.7) (ExTuPuo: volume 5.0).
3. damage step (below). ExYaSuo: doDamageEntities(centre, 2.0, 10.0, destroyItem=false). ExTuiLa: pushEntities(centre, 20.0).
   ExTuPuo: per layer, see breaching.
4. (server) removal pass, from the last blownBlocks entry to the first: client particles via World.spawnParticle("explode", ...)
   at the midpoint between the cell and the centre, and "smoke"; then if the id > 0: Block.onBlockDestroyedByExplosion(world, x,y,z)
   (k), Block.dropBlockAsItemWithChance(world, x,y,z, meta, chance 1.0, fortune 0) (a), World.setBlockWithNotify(x,y,z, 0) (e).
   ExTuPuo calls the drop before k (the reverse of ExYaSuo and ExTuiLa); kept.
   A duplicate entry reads the cell after its first removal, sees air, and does nothing.
5. The crater equals the original's: blocks are removed only where the ray energy stayed positive.

Constants: 16 grid, 1352 rays, step 0.3, decay 0.75*0.3 per step, start 2.0 * (0.7..1.3), resistance offset 0.3.
The rand calls per ray: the start energy; the pitch uses two rand calls (step 2), once per blast.

### blasts_basic: entity damage

ZhaPin.doDamageEntities(world, pos, radius, power, destroyItem) (the 4-argument overload calls it with destroyItem=true):
1. radius *= 2.0 (so the passed 2.0 is 4 blocks, the passed 3.5 is 7 blocks).
2. box = pos +/- (radius + 1.0); every Entity (lq) in it (World.getEntitiesWithinAABB(Entity, box)), in list order.
3. if onDamageEntity(entity) returns true, skip (the base returns false; no basic kind overrides it).
4. if the entity is EDaoDan (a missile), entity.explode() (sets it off) and nothing else.
5. else if it is not an item entity (EntityItem, px) or destroyItem is true:
   distance = Entity.getDistance(pos) / radius; if distance <= 1.0:
   - unit vector d from pos to the entity (x, y, z); length 0 gives NaN (not guarded; kept, see Quirks).
   - exposure = World.getBlockDensity(pos vec, entity.boundingBox), 0..1.
   - v = (1 - distance) * exposure.
   - damage = (int)((v*v + v) / 2.0 * 8.0 * power + 1.0); Entity.attackEntityFrom(DamageSource.explosion, damage).
   - entity motionX/Y/Z += d * v.
Power used: ExYaSuo 10.0 (radius 4), ExTuPuo 3.5 per layer (radius 4). ExTuiLa does not call this.

### blasts_basic: condensed blast

ExYaSuo (condensed, ID 0, tier 1): getRadius 2.0, getEnergy 4000.0 (joules; the explosive's energy as the Java declares it).
doBaoZha (3-argument): shell ray field, then the sound, then doDamageEntities(centre, 2.0, 10.0, false), then the removal pass.
The 2.0 radius means entities within 4 blocks take damage; the explosion itself only changes blocks the rays reach.
Overrides: getMissileName, getMinecartName (names only), init (recipe, not part of this slice).

### blasts_basic: breaching blast

ExTuPuo (breaching, ID 10, tier 2): getRadius 6.0, getEnergy 6000.0, constants NENG_LIANG 7.0, MAX_BAN_JING 16, BAN_JING 2.0.
doBaoZha (3-argument), server only:
1. difference = unit step along the source's direction if the source is IRotatable (IRotatable.getDirection()), else
   ForgeDirection.DOWN.
2. sound "random.explode" volume 5.0, pitch as above.
3. targetPosition = centre clone. Loop i = 0..7 (`i < 8`) while the target is a drill target: continue while the target block is air
   (Block table entry null) or its explosion resistance, Block.getExplosionResistance(source, ...), is not greater than the threshold
   Block.obsidian.getExplosionResistance(source) (amq.as is Block.obsidian: a cap at obsidian's resistance), and the block is not an
   IForceFieldBlock. Per layer:
   a. shell ray field from targetPosition (the same 1352-ray code, with ray start energy 2.0 * (0.7..1.3) and the same
      per-step resistance), collecting blownBlocks.
   b. doDamageEntities(targetPosition, 2.0, 3.5, destroyItem=false) (radius 4, power 3.5).
   c. removal pass in reverse order: particles as before; then Block.dropBlockAsItemWithChance (a), onBlockDestroyedByExplosion (k),
      setBlockWithNotify(0) (e). Note: this order is drop, then k.
   d. targetPosition += difference (one block step).
4. So it digs up to 8 layers in a line through blocks it can break, each layer a full shell blast.

### blasts_basic: repulsive and attractive blasts

ExTuiLa (repulsive ID 5, attractive ID 6, both tier 1): getRadius 16.0 (unused by the blast; see below), getEnergy 2000.0,
constants NENG_LIANG 10.0, MAX_BAN_JING 16, BAN_JING 2.0.
doBaoZha (3-argument), server only for the blocks:
1. sound "random.explode" volume 4.0, pitch (1 + (rand - rand)*0.2) * 0.7 (the same formula as condensed).
2. pushEntities(centre, 20.0): the radius is the literal 20.0, not getRadius.
3. the same 1352-ray field and the same removal pass as condensed. No damage call.
pushEntities(world, pos, radius):
- box = pos +/- (radius + 1.0) as Region3; every Entity (lq) in it.
- ratio = distance(entity, pos) / radius; act only when ratio <= 1.0.
- unit direction d from pos to the entity (length 0 gives NaN; kept, see Quirks).
- attractive (ID == la.getID(), 6): modifier = ratio * 4.0; motionX/Y/Z -= d * modifier (pulls in; strongest at the edge).
- repulsive (any other ID): modifier = (1 - ratio) * 3.0; motion += d * modifier (pushes out; strongest at the centre).
- sets entity.isAirBorne = true (the velocity-changed flag, so the change is sent to clients) on both.

### blasts_basic: shrapnel, anvil and fragmentation blasts

ExQunDan (shrapnel ID 1 tier 1, anvil ID 4 tier 1, fragmentation ID 7 tier 2): getRadius 20.0 (unused by the spray), getEnergy 0.0.
doBaoZha (5-argument, returns false; server only):
1. amount = 30; tier 2 (fragmentation) -> 15; anvil (ID 4, tested with ZhaPin.zhen.getID()) -> 20.
2. if the source is EShouLiuDan (a grenade): amount /= 2 (integer) and position.y += 0.5.
3. amountToRotate = 360 / amount (integer division, then float; 360/7 = 51 for a grenade fragmentation).
4. for i in 0..amount-1 (yaw = amountToRotate * i) and ii in 0..amount-1 (pitch = amountToRotate * ii): spawn one fragment (ESuiPian)
   at position: amount^2 fragments (shrapnel 900, anvil 400, fragmentation 225; grenade halves amount: 225, 100, 49).
   - ESuiPian(world, x, y, z, isExplosive = (tier == 2), isAnvil = (ID == 4)).
   - non-anvil: arrowCritical = true; Entity.setFire(100).
   - ESuiPian.setLocationAndAngles(x,y,z, yaw, pitch); then nudge: posX -= cos(yaw) * 0.16, posY -= 0.1, posZ -= sin(yaw) * 0.16;
     setPosition(posX, posY, posZ); inAir flag cleared (M = 0; rotation field).
   - direction: motionX = -sin(yaw)*cos(pitch), motionZ = cos(yaw)*cos(pitch), motionY = -sin(pitch).
   - setArrowHeading(motionX * rand, motionY * rand, motionZ * rand, speed 0.5 + 0.7*rand, inaccuracy 1.0):
     normalise; add gaussian noise (0.0075 * inaccuracy) to each axis; scale by speed; set motion; set the facing angles;
     ticksInGround = 0.
   - World.spawnEntityInWorld(arrow).
Fragments do not use the blast ray and do no block damage themselves (except the explosive ones, see the fragment entity).
Notes: anvil uses the same spray but its fragments are anvil fragments: they damage entities they fall on (5 damage, DamageSource.anvil)
and play the anvil landing sound.

### blasts_basic: fragment entity

ESuiPian (the flying arrow-shaped entity; base Entity). Fields and defaults: damage 11 (the arrow damage base, read from the Java
as unused by this path), explosionSize 1.5, ticksInAir 0, arrowShake 0, inGround false, isExplosive, isAnvil, isExploding false,
arrowCritical false, xTile/yTile/zTile -1 (the stuck cell), inTile/inData 0.

Per tick (j_), in order:
1. super tick. If isAnvil: every other entity in the box boundingBox takes DamageSource.anvil damage 5.
2. If the facing angles are both 0 (first tick): set yaw and pitch from the motion: yaw = atan2(motionX, motionZ) deg, pitch =
   atan2(motionY, horizontal speed) deg; both the current and the previous values.
3. If the stuck cell's block has a box that contains the fragment: inGround = true.
4. arrowShake -= 1 while > 0.
5. If inGround:
   a. if the stuck cell's current block id or meta differs from inTile/inData (the block was changed or broken): inGround = false;
      motion *= rand * 0.2 on each axis (per axis rand); ticksInGround = 0; ticksInAir = 0.
   b. else if isExplosive: explode().
   c. else: if isAnvil and rand > 0.5: World.playAuxSFX(1022, stuck cell) (vanilla world event 1022, anvil landing); then setDead().
6. Else (flying):
   a. ticksInAir += 1.
   b. ray from the position to position + motion (Vec3 a, b).
   c. candidate entities: the list in the box (position, position + motion) grown by 1.0 on each axis, excluding self; a candidate
      counts when canBeCollidedWith() and ticksInAir >= 5; its box grown by 0.3 must intersect the ray; the nearest hit wins.
   d. if a block was hit along the ray (World.rayTraceBlocks, liquids included), the end point becomes that block's hit vector
      (MovingObjectPosition.hitVec) before the entity is chosen.
   e. entity hit (MovingObjectPosition.entityHit): speed = |motion|; damage = ceil(speed * 11.0); if arrowCritical: damage +=
      rand-int(damage/2 + 2); source = EntityDamageSourceIndirect("arrow", this, this).setProjectile(); if the fragment is burning
      (isBurning), target.setFire(5); target.attackEntityFrom(source, damage): on success, if the target is living: its arrow count
      (EntityLiving.setArrowCountInEntity(getArrowCountInEntity() + 1), only server-side), and knockback when knowBackStrength > 0
      (0 by default, so nothing). Play "random.bowhit" pitch 1.2 / (rand*0.2 + 0.9). setDead().
      on failure (invulnerable target): motion *= -0.1 on each axis; yaw += 180, pitch += 180; ticksInAir = 0.
   f. block hit: stuck cell = hit block (blockX/Y/Z), inTile/inData = its id and meta; motion = hit point minus position (per axis);
      position moves back by motion / speed * 0.05; play "random.bowhit"; inGround = true; arrowShake = 7; arrowCritical = false.
7. If arrowCritical: 4 client "crit" particles along the trail.
8. position += motion; yaw and pitch from the motion (atan2, degrees); both wrapped to the range -180..180 relative to the
   previous value; smoothed: pitch = previous + (new - previous) * 0.2; yaw likewise.
9. drag: motion *= 0.99 (air) or 0.8 (in water, with bubble particles); motionY -= 0.05 (gravity); setPosition.

Explode (private, called from j_ and from f(entity)): if not exploding and server: isExploding = true;
World.createExplosion(this, xTile, yTile, zTile, 1.5, smoking true) (the vanilla explosion with smoke, not the ZhaPin ray);
setDead.
f(entity) (collision hook): super, then if isExplosive and ab < 40 (ab is the entity's age counter): explode().
Save/load: writeEntityToNBT and readEntityFromNBT store xTile, yTile, zTile, inTile, inData, shake, inGround and the damage fields.
Spawn data: writeSpawnData/readSpawnData send the isExplosive and isAnvil flags and the stored sizes.

### blasts_basic: incendiary blast

ExHuo (incendiary, ID 2, tier 1): getRadius 14.0, getEnergy 1000.0.
doBaoZha (3-argument), no server check (see Quirks):
1. radius = (int) 14.0; if the source is EShouLiuDan: radius /= 2 (7).
2. shell ray field over a grid of radius^3 (surface cells only; normalisation by radius - 1.0): ray start energy
   e = radius * (0.7 + rand*0.6); step s = 0.3; decay 0.225 per step as before.
3. per step: target point; distance d = distance(centre, target); id = block id at target.
   - if id > 0: e -= (resistance + 0.3) * s (resistance via getExplosionResistance with the target and centre ints).
   - if e > 0: chance = radius - rand * d; if chance > d * 0.55:
     - if (id == 0 or id == Block.snow) and World.getBlockMaterial(x, y-1, z).isSolid(): World.setBlockWithNotify(x,y,z, Block.fire).
     - else if id == Block.ice: World.setBlockWithNotify(x,y,z, 0).
4. sound "rustbm.explosionfire" volume 4.0, pitch (1 + (rand - rand)*0.2) * 1.0, at centre + 0.5 on each axis.
No entity damage, no pushing. onYinZha (fuse lit, before the blast): the base smoke particle plus client "lava" particle at
centre + 0.5 height.
Constants: radius 14 (7 grenade), step 0.3, chance cut at distance * 0.55, air ignition needs solid below.

### blasts_basic: chemical and contagious blasts

ExDuQi (chemical ID 3, tier 1; contagious ID 8, tier 2): getRadius 14.0 (tier 1) or 20.0 (tier 2); getEnergy 0.0.
doBaoZha (3-argument):
1. isContagious = tier == 2; radius = (int) getRadius(); if the source is EShouLiuDan: radius /= 2.
2. bounds = cube pos +/- radius; every EntityLiving in the bounds: DU_CHUAN_RAN (contagious) or DU_DU (chemical) .poisonEntity(pos, entity).
   (poisonEntity is the Poison base method, below; it calls Du.doPoisonEntity.)
3. sound "rustbm.gasleak" volume 4.0, pitch (1 + (rand - rand)*0.2) * 1.0, at centre + 0.5.
4. if contagious: ExBianZhong.doBaoZha(world, pos, null, radius, -1) (below).
Note: the chemical blast is a poison cloud over a cube (not a sphere), no block change, no entity damage.

Poison base (atomicscience/api/Poison.java; Du, PoisonRadiation and the others extend it):
- Poison(name, id) registers into the static Poison.list (32 slots).
- armorRequired = the range HELM..BOOTS (the four ArmorType values HELM, BODY, LEGGINGS, BOOTS; UNKNOWN is the fifth).
- poisonEntity(emitPosition, entity, amplifier):
  armorWorn = {UNKNOWN}; if the entity is a player (EntityPlayer), every armour piece in its inventory (InventoryPlayer.armorInventory,
  from EntityPlayer.inventory) that implements IAntiPoisonArmor and reports isProtectedFromPoison adds its getArmorType() and gets
  onProtectFromPoison called. If armorWorn does not contain all of armorRequired, doPoisonEntity(emitPosition, entity, armorWorn,
  amplifier) runs. So only a complete suit protects, and mobs (armorWorn {UNKNOWN}) are always poisoned.
- poisonEntity(emitPosition, entity) = poisonEntity(emitPosition, entity, 0).
- doPoisonEntity is abstract; Du implements it below.

Du.doPoisonEntity(emitPos, entity, armorWorn, amplifier) (Du extends Poison; Du("Chemical", 1, false) and Du("Contagious", 1, true)):
- contagious: entity gets PChuanRanDu (Virus, id 22) for 900 ticks at amplifier; plus Potion.blindness (ll.q) for 300.
- chemical: entity gets PDaDu (Toxin, id 21) for 600 ticks at amplifier; plus Potion.confusion (ll.k) for 400.
- both: Potion.hunger (ll.s) and Potion.weakness (ll.t) for 400 each, at amplifier.
- CustomPotionEffect(id, duration, amplifier[, null]) (the 4th argument null appears on the two custom effects only: it is the
  custom effect's no-source argument, as the constructor takes it).

ExBianZhong ("mutateLiving", ID 30 tier 3; getRadius 0.0, getEnergy 0.0; doBaoZha (5-argument) returns false):
- server only. bounds = cube of the given radius at pos. For each entity in bounds:
  - if it is EntityPig (pd): an EntityPigZombie (qk) is created at its position with Entity.preventEntitySpawning = true
    (the Java's m field, the vanilla name); the pig is setDead().
  - else if it is EntityVillager (qu): an EntityZombie (qr) is created at its position with the same flag; the villager is setDead().
  Note: preventEntitySpawning on the new mutant makes it a non-spawning entity, so the mutant is never placed.
- Quirk: the new mutant is never spawned into the world (no World.spawnEntityInWorld call on it in this method). The original mob
  disappears and no replacement appears. Kept as written in the Java for now; flagged as a bug.
Contrast: PChuanRanDu (below) does spawn its mutant (spawnEntityInWorld) before setDead.
DECISION: the port fixes the lost mutant: a villager becomes a zombie and a pig a zombified piglin in its place, so no mob vanishes.

### blasts_basic: poison, contagion and frostbite effects

These are potion effects (CustomPotion subclasses). Their apply test a(duration, amplifier) decides the ticks they act on; a false
result means no call.

Toxin (PDaDu, id 21, name "Toxin", colour 5149489, bad effect true, applied by Du chemical):
- acts when duration % 40 == 0.
- if the entity is not a mutant (EntityZombie qr or EntityPigZombie qk): attackEntityFrom(DamageSource.magic, 1). 1 damage
  (half a heart) every 40 ticks.

Contagion / Virus (PChuanRanDu, id 22, name "Virus", colour 5149489, bad effect false, applied by Du contagious):
- acts when duration % 40 == 0.
- non-mutant entity: 1 damage (DamageSource.magic), same as Toxin.
- spread: nearest EntityLiving within the box +/-13 of the infected (excluding the infected). If the spread check passes:
  - a pig (pd) nearest is replaced by a pig zombie (qk) and a villager (qu) nearest by a zombie (qr): each is created with the
    nearest's position and rotation, spawned (spawnEntityInWorld), then the old one setDead.
  - then DU_CHUAN_RAN.poisonEntity(the infected's position, the nearest): the nearest gets the contagious effects too.
- The spread check: ZhuYaoZhaPin.shiBaoHu(world, pos, QUAN_BU, ZhaPin.duQi) (protection check; true means protected).
  The Java runs the spread when the check returns TRUE, which is the protected case. That inverts the intent: a protected zone should
  stop the spread. Port: spread when the check returns false (not protected). Flagged in Open questions and as a bug follow-up.

shiBaoHu(world, pos, type, explosive) (ZhuYaoZhaPin, the shared protection check, used by EZhaPin and PChuanRanDu):
- if the ModFlags registry is null: false.
- true when any of: the global ban flag (FLAG_BAN_GLOBAL) is "true" at pos; the type's flag is "true": QUAN_BU = minecart, missile,
  grenade or explosive flags; CHE = minecart; DAO_DAN = missile; SHOU_LIU_DAN = grenade; ZHA_DAN = explosive; or the explosive's own
  flag (qiZi) is "true" at pos.

Frost Bite (PDongShang, id 23, name "Frost Bite", colour 5149489, bad effect false): not applied by any Du in this slice; its
application source is in another slice (not read here). Its behaviour is here:
- acts when duration % 20 == 0.
- a player (EntityPlayer) gets addExhaustion(3.0 * (amplifier + 1)).
- if the entity is burning (isBurning): extinguish() and removePotionEffect(this id).
- if the block under the feet (floor x, floor y - 1, floor z) is Block.ice: attackEntityFrom(DamageSource.magic, 2).
- if health (getHealth, half-hearts) is below 6: attackEntityFrom(DamageSource.magic, 999999999), i.e. kill. Below 3 hearts the
  effect kills. Kept (the Java does it); flagged in the report.

## Quirks, kept or flagged

- Kept: air cells are in blownBlocks and removal skips them (no effect).
- Kept: removal order differs in breaching (drop before k) from condensed and repulsive (k before drop).
- Kept: pushEntities uses radius 20 while getRadius says 16.
- Kept: ExHuo and ExDuQi do not check the server flag before block or potion work (fire blocks set on the client are local only).
- Flagged bug: ExBianZhong never spawns the mutant (vanish).
- Flagged bug: PChuanRanDu spread check inverted (spreads only when protected).
- Flagged: ESuiPian.explode() uses xTile/yTile/zTile; an explosive fragment that hits a mob before it sticks explodes at its
  last stuck cell (-1,-1,-1 when it never stuck). Kept until checked against the original.
- Flagged: NaN directions when an entity is at the exact centre (doDamageEntities and pushEntities divide by distance 0).
- Flagged: Frost Bite kills below 3 hearts; kept as the Java does it.

## Not in this slice

- The EZhaPin entity's constructors and NBT (only its tick and the dispatch were read).
- Block amq.as is obsidian and is only used as the threshold; the blast-resistance numbers of the other blocks are the world's.
- init() recipes (ExQunDan, ExDuQi), getMissileName/getMinecartName (carriers or registry slice).
- The Forge 8-argument Block.getExplosionResistance and the IForceFieldBlock class (names not in names.tsv; read as Forge's).
- The application source of Frost Bite (another slice).

### blasts_big

# blasts_big: the big blasts, tick by tick

Java: rustbm/zhapin/zhapin/EZhaPin.java (the blast entity), rustbm/zhapin/EGuang.java (light beam),
rustbm/zhapin/zhapin/ZhaPin.java (base class, registry), rustbm/zhapin/zhapin/ex/{ExYuanZi,ExTaiYang,ExTaiYang2,ExBingDan,ExBingDan2,ExFanWuSu,ExHongSu}.java,
rustbm/zhapin/render/{RZhaPin,RGuangBang}.java. Decompiled folder: assets/decompiled/RustBM_Explosion_v1.0.6.168.
Vanilla names from target/fleet/mcp/147/names.tsv: World yc, Entity lq, EntityLiving md, NBTTagCompound bq, Block amq,
BlockFluid akx, Vec3 aoj, MathHelper ke, DamageSource lh, Potion ll.

## Kind to class (from the ZhaPin constructors)

| kind (id, tier) | class | role |
|---|---|---|
| nuclear (13, 3) | ExYuanZi | ray-cast blast, delayed block removal |
| exothermic (15, 3) | ExTaiYang | light beam, lifts blocks, then conflagration |
| endothermic (16, 3) | ExBingDan | light beam, lifts blocks, frost |
| antimatter (20, 4) | ExFanWuSu | clears a cube in one tick |
| red_matter (21, 4) | ExHongSu | eats blocks 6 a tick, pushes entities |
| conflagration stage (28, 3) | ExTaiYang2 | fire and netherrack stage, spawned by exothermic |
| endothermic frost stage (31, 3) | ExBingDan2 | ice and snow stage, spawned by endothermic |

Other ids in ZhaPin's list that these blasts call (not this slice): fuLan (decayLand, 29), bianZhong (mutateLiving, 30),
EFeiBlock (flying block, another slice), EZhaDan (the explosive block, carriers slice), EDaoDan (missile).

## The blast entity (EZhaPin)

### blasts_big: EZhaPin entity and its tick
- ZhaPin base (ZhaPin.java:180-205): countIncrement() = 1; the 5-argument doBaoZha(world, pos, source, metadata, callCount) returns the 4-argument one, which calls the 3-argument void form and returns false, so the base 5-argument form returns false; getRenderData() returns null.
- endExplosion() (EZhaPin.java:100-102) only sets endExplosion. java-find finds no caller in the Explosion, Contraption or Sentry folders, so nothing ends a blast through it.
- Entity "blast". Size 0.98 x 0.98 (ctor). Fields: haoMa (explosion id), jiaoShuMu (call counter), tickCallCounter,
  metadata (default -1), endExplosion (false), entityList (lifted blocks, light beam at index 0), dataList (ray deltas),
  dataList2 (blocks to remove), isMobile (false). Ctors: (world), (world, pos, id, isMobile), (+ metadata).
- NBT save/load (a/b at 104-120): isMobile, explosionID, callCounter, ticksExisted (ab), metadata, tickCallCounter.
  dataList, dataList2 and entityList are NOT saved. A blast reloaded mid-explosion has no rays: its next doBaoZha sees
  i > size and ends. Quirk kept in the port? No: fix, see Hazards.
- Tick (j_, 72-98), in order:
  1. Server: if ZhuYaoZhaPin.shiBaoHu(world, pos, ZHA_DAN, haoMa) is true: setDead and stop. (Protection check, not read: open question.)
  2. Else: if isMobile and motion (w,x,y) is not zero: moveEntity(w, x, y).
  3. If ticksExisted (ab) == 1: list[haoMa].baoZhaQian(world, pos, this) (the pre-blast stage).
  4. If tickCallCounter >= list[haoMa].proceduralInterval(world, jiaoShuMu):
     - if !endExplosion and doBaoZha(world, pos, this, metadata, jiaoShuMu) is true:
       jiaoShuMu += countIncrement(); tickCallCounter = 0;
     - else: baoZhaHou(world, pos, this); setDead.
  5. tickCallCounter++; gengXin(world, pos, ab); ab++.
- endExplosion() sets endExplosion = true. Who calls it: not read (open question).
- Base defaults (ZhaPin): proceduralInterval() -1, gengXin empty, baoZhaQian posts ExplosionEvent.PreExplosionEvent,
  baoZhaHou posts PostExplosionEvent (no gameplay effect in the port), onDamageEntity false.
- Base doDamageEntities(world, pos, radius, power, destroyItem=true): radius *= 2. Box = pos +- (radius+1). For each
  living/any lq in the box: skip if onDamageEntity; EDaoDan.explode(); skip EntityItem (px) when !destroyItem; if
  distance (entity.getDistance(pos) / radius) <= 1: dir = (entity - pos) normalised; exposure = World.a(Vec3 pos, entity box)
  (block density, name not looked up); v = (1 - d) * exposure; damage = (int)((v*v + v)/2 * 8 * power + 1);
  entity.attack(DamageSource.explosion, damage); entity motion += dir * v. Note: a dir of length 0 gives NaN (Hazards).

### blasts_big: EZhaPin rendering (RZhaPin.a)
- If haoMa == red_matter: black sphere radius 5, 32x32 segments, at the entity; then a bright animated star: frame
  var41 = (5 + (ab mod 200-ish)) / 200, glow var51 = (var41-0.8)/0.2 when var41 > 0.8; count = (var41 + var41^2)/2*60
  triangle fans from Random(432) with rotations, radius 1..21 random plus var51*10, colour white at alpha 255*(1-var51).
- Else: data = list[haoMa].getRenderData() (model and texture, base method at 180-182, not read for the kinds here);
  if null draw nothing; else translate (x, y+1, z), rotate by the entity's rotation field A around Z, bind texture data[1],
  draw model data[0] (RustBMModelBase) with scale 0.0625.

### blasts_big: light beam entity (EGuang) and RGuangBang
- Entity "light_beam". Fields life (int), red, green, blue (floats). Ctor (world, pos, life, r, g, b) sets position.
  Spawn data: life, red, green, blue. NBT (75-78) not read.
- Tick (j_): if life > 0: life--; else setDead. Created with life 400 by exothermic and endothermic.
- Render (RGuangBang.a): bind the beam texture, no lighting, no texture, blend SRC_ALPHA ONE. 4 spokes (i 0..3) x 3 rings;
  radius 0.1 + i*0.2; in ring 0 the radius grows by (iii*0.1 + 1) with the segment index; each ring is 16 units tall,
  eight segments (y from 0 to 128); quads coloured (red, green, blue) with alpha argument 10.0 as in Java.

## Nuclear (ExYuanZi, kind nuclear)

### blasts_big: nuclear blast
- Constants: BAN_JING 35 (radius), NENG_LIANG 200 (energy, unused here), CALC_SPEED 500 (rays per call). getRadius 35,
  getEnergy 100000 (J). proceduralInterval 1 (every tick). init: crafting recipe (registry slice, not here).
- baoZhaQian (server, after super): steps = ceil(pi / atan(0.02857142857142857)) (about 110). For phi_n in 0..2*steps-1 and
  theta_n in 0..steps-1: phi = 2pi/steps * phi_n, theta = pi/steps * theta_n; add unit ray
  (sin theta cos phi, cos theta, sin theta sin phi) to dataList. About 2 * steps^2 rays (about 24,000).
  Then doDamageEntities(pos, 35, 200000). Sound rustbm.explosion, volume 7, pitch (1 + (rand - rand)*0.2)*0.7.
- doBaoZha(callCount) (server only; i = callCount*500 is the first ray of this call):
  for i in [callCount*500, min(size-1, (callCount+1)*500)] (inclusive upper bound, kept):
    delta = dataList[i]; power = 200 - 200*rand/2 (100..200); target = pos;
    while power > 0 and distance(target, pos) <= 35:
      id = getBlockId(target); if id > 0:
        if id == bedrock: break (ray stops);
        resistance = 1 if BlockFluid; 80 if obsidian; else block.getExplosionResistance(source, world, target, pos) * 4;
        power -= resistance; if power > 0 and target not in dataList2: dataList2.add(target)
      target += delta; power -= 0.3*0.75*10 (= 2.25) each step.
  Afterwards (server): if i > size return false (the ray list is used up: ends the blast). Client: draws particles
  (hugeexplosion, or smoke for the second half): ring radius r = callCount/2, reversed past 35, only in high graphics.
  Sound rustbm.redmatter 4.0 pitch (1 + (rand-rand)*0.2)*0.7 per call. Returns true.
- baoZhaHou (server): for each pos in dataList2 with id > 0: setBlockWithNotify(pos, 0); block.onBlockDestroyedByExplosion.
  Then doDamageEntities(pos, 35, 200000); sound rustbm.explosion 10.0; then ZhaPin.fuLan.doBaoZha(world, pos, null, 50, -1)
  and ZhaPin.bianZhong.doBaoZha(world, pos, null, 55, -1) (other kinds, another slice); client ring of smoke particles.
- Crater: every block on each ray up to its power is removed, in ray order, in baoZhaHou. The ray list is built in
  baoZhaQian, so the crater is the union of all rays. Ray-per-call timing: 501 rays a tick, about 49 ticks in all.

## Exothermic (ExTaiYang, kind exothermic) and its conflagration stage (ExTaiYang2)

### blasts_big: exothermic blast
- getRadius 5, getEnergy 1000 (J) (ExTaiYang.java:169-176).
- radius 5 (a field and a local in doBaoZha). getEnergy/getRadius at 169-176 (radius field value). init not read.
- baoZhaQian (server): EGuang light beam (life 400, red 0.7, green 0.3, blue 0) spawned at pos, inserted at index 0 of
  entityList; createExplosion(null, pos, 4.0, true) (a real world explosion of power 4 with fire: keep the crater).
- doBaoZha(callCount): if client return false. If canFocusBeam(pos): for x,y,z in [-5, 5) with dist in [2, 5]
  (dist = sqrt(x^2+y^2+z^2)): block id at pos+offset; if id != 0 and != bedrock and != obsidian: meta = getBlockMetadata;
  with chance 2/3 (rand.nextInt(3) > 0): setBlockWithNotify(air); spawn EFeiBlock at pos+offset+0.5 with (id, meta),
  pitchChange = 50*rand; add to gravityBlocks. Then entityList.addAll(gravityBlocks) (see Hazards: inside the x loop).
  Then for each EFeiBlock in entityList: xDiff = x - pos.x, zDiff = z - pos.z; r = 5 (negated if the diff is negative);
  if xDiff > 4: motionX += (r - xDiff) * -0.02 * rand; if y < pos.y+15: motionY += 0.5 + 0.6*rand, and if y < pos.y+3
  motionY += 1.5 more; zDiff likewise on motionZ when zDiff > 4; yawChange += 3*rand.
  Sound rustbm.beamcharging 4.0, pitch 0.8. Return callCount <= 35 (36 ticks in all, pull or not).
  canFocusBeam: (world time mod 23999) < 12000 and canBlockSeeTheSky(x, y+1, z) and not raining.
- baoZhaHou (server): entityList[0] (the beam) setDead; sound rustbm.powerdown 4.0 0.8; if canFocusBeam: every entity in
  entityList but EGuang: motionX += sign * 5 * rand (sign from xDiff, 1 if >= 0), motionZ += sign * 5 * rand; then
  ZhaPin.taiYang2.spawnZhaDan(world, pos, 0) (the conflagration stage, below).
- Crater: a vanilla explosion of power 4 at the start; the lifted blocks are EFeiBlock entities that fall back, placed by their own tick (flying block slice).

### blasts_big: conflagration stage (ExTaiYang2, kind conflagration, id 28, tier 3)
- getRadius 50, getEnergy 0 (ExTaiYang2.java:162-169).
- Note: spawned as a block by spawnZhaDan; the explosive block that carries it is in the carriers slice.
- baoZhaQian (server): rays from the surface of a cube of side getRadius() into the ground: power = R * (0.7 + 0.6*rand);
  each step power -= 0.3*0.75; power -= (resistance + 0.3)*0.3 for solid blocks (resistance 1 for BlockFluid, else
  getExplosionResistance); points with power > 0 added to dataList. Cube side getRadius() (162-164, value not read).
- doBaoZha(callCount) (server): for each ray point with distance d from pos in [R - 2, R]: chance = R - rand*d;
  if chance > d*0.55: if id is ice or water (amq.aW, amq.E, amq.D) set air; if id is air or snow and the block below is
  solid (getBlockMaterial(below).isSolid, not looked up: open question): with chance 0.001 set lava (amq.F), else set
  fire (amq.au) and if the block below is stone, grass or dirt, and createNetherrack, with chance 0.25 set netherrack
  (amq.be) under it; if id is ice set air. Sound rustbm.explosionfire 6.0, pitch 1.0 (rand-rand)*0.2 range.
  Return callCount <= R (R = getRadius, see above). Exceptions are logged ("Conflagration explosive failed!") and the
  tick goes on.
- gengXin (each tick): time = world time mod 23999; if time < 18000: world time += 150 (the day runs on while it burns).

## Endothermic (ExBingDan, kind endothermic) and its frost stage (ExBingDan2)

### blasts_big: endothermic blast
- getRadius 40, getEnergy 0 (ExBingDan.java:183-190). The block work uses the field `radius` = 5; getRadius 40 sizes the potion box (line 144). Each entity in the box gets PDongShang = PotionRadiation.INSTANCE (custom potion "Radiation", id 20, atomicscience/api), Potion.confusion (ll.k, field H) for 200 ticks at amplifier 2, and Potion.moveSlowdown (ll.d, field H) for 900 ticks at amplifier 4 (ExBingDan.java:147-149).
- radius 5; halved (2, integer) when the source is a grenade (EShouLiuDan). getRadius (not read at this point).
- baoZhaQian (server, after super): EGuang light beam (life 400, red 0, green 0.3, blue 0.7) at index 0; sound
  createExplosion(null, pos, 4.0, true) as in exothermic.
- doBaoZha(callCount): if !canFocusBeam(pos): return false (ends the blast at once). Server: the same shell pull as
  exothermic (dist in [r-3, r]; not air, bedrock or obsidian; 2/3 chance to set air and spawn EFeiBlock with
  pitchChange 50*rand); addAll once, after the loops (correct here). Then the same motion pass as exothermic for
  EFeiBlocks (client too). Sound rustbm.redmatter 4.0 pitch 0.8. Return callCount <= 35.
- baoZhaHou (server): entityList[0] setDead; if canFocusBeam: the same motion push as exothermic (5*rand on X and Z).
  Then every living entity (EntityLiving) in the box pos +- getRadius(): potion effect PDongShang (custom, 1200 ticks,
  amp 1; owner not read: open question), potion ll.k 200 ticks amp 2, potion ll.d 900 ticks amp 4 (vanilla potions; the
  ll.k and ll.d names are not looked up: open question). Then ZhaPin.bingDan2.spawnZhaDan(world, pos, 0) (the frost stage).

### blasts_big: frost stage (ExBingDan2, kind endothermic, id 31, tier 3)
- getRadius 40, getEnergy 0 (ExBingDan2.java:133-140).
- baoZhaQian (server): the same cube-surface ray fill as conflagration, into dataList (power = R*(0.7 + 0.6 rand)).
- doBaoZha(callCount) (server): for each ray point with distance in [R - 2, R]: chance = R - rand*d; if chance > d*0.55:
  if id is fire, lava (moving or still: amq.au, amq.F, amq.G) set snow (amq.aV); else if id is air and the block below
  is neither ice nor air: set ice (amq.aW). Sound rustbm.redmatter 6.0 pitch (1 + (rand-rand)*0.2)*1.0. Return callCount <= R.
  Exceptions logged ("Endothermic Explosives Failure!") and the tick goes on.

## Antimatter (ExFanWuSu, kind antimatter, id 20, tier 4)

### blasts_big: antimatter blast
- getRadius 40, getEnergy 1000000 (J) (ExFanWuSu.java:93-100). R = 40 is used throughout.
- baoZhaQian (server, after super): sound rustbm.antimatter 7.0, pitch rand*0.1 + 0.9; the blast entity's posY += 5.0 (it
  rises 5 blocks); doDamageEntities(pos, 2R, 2147483647 as float).
- doBaoZha(callCount): server, callCount == 1 only: for x,y,z in [-R, R) with dist = distance(pos+offset, pos) < R: id =
  getBlockId; if id > 0 and (id != bedrock or destroyBedrock) and (dist < R - 1 or rand > 0.7): setBlock air. Return false
  (the blast ends this tick). For any other callCount return callCount <= R (true). Client: nothing.
- baoZhaHou (server, after super): doDamageEntities(pos, 2R, 2147483647).
- Crater: one tick of clearing, no fall-in. destroyBedrock: public boolean, default false, set from config general "Destroy Bedrock" in the constructor (ExFanWuSu.java:11, 17). Bedrock (amq.C = Block.bedrock) is skipped unless it is true (line 39).

## Red matter (ExHongSu, kind red_matter, id 21, tier 4)

### blasts_big: red matter blast
- getRadius 35, getEnergy 4000 (J), MAX_TAKE_BLOCKS 5 (unused by name, the limit is 6 below).
- proceduralInterval 1. init: recipe (registry slice).
- baoZhaQian (server): createExplosion(this blast entity, pos, 5.0, true).
- doBaoZha(callCount, metadata) (5-argument form; the blast calls it directly):
  1. Server: takenBlocks = 0; for r in 1..34 (r < 35) and for x,y,z in [-r, r) with dist in [r-2, r]: id = getBlockId;
     if id != 0 and block exists and not force-field-protected (MFFS: not in this port, see Hazards):
       if IForceFieldBlock: weakenForceField; else if block hardness (getBlockHardness) > -1 (unbreakable blocks skipped):
       meta = getBlockMetadata; setBlockWithNotify(air); if the block is not a fluid: with chance 0.2 (rand > 0.8) spawn
       EFeiBlock at pos+offset+0.5 with yawChange and pitchChange 50*rand each; then if ++takenBlocks > 5: break all loops.
     So at most 6 blocks are removed per tick, and always the innermost shell first.
  2. Every EntityLiving-or-other lq in the box pos +- 35 except the source and creative-mode players:
     - motionX -= (r - xDiff) * |xDiff| * 0.0005, r = 35 (negated if xDiff < 0);
     - motionY += (r - yDiff) * |yDiff| * 0.0012, r = 35 (negated if entity above pos);
     - motionZ -= (r - zDiff) * |zDiff| * 0.0005, r = 35 (negated if zDiff < 0);
     - if distance to pos < 4: once per call when callCount % 5 == 0: createExplosion(source, entity, 3.0, true);
       a living entity: fallDistance = 0; another blast (EZhaPin): sound rustbm.explosion 7.0 and, with chance 0.15 on the
       server, setDead on it and return false (ends this blast); an EZhaDan: explode(); anything else: setDead.
  3. Sound rustbm.redmatter 4.0, pitch (1 + (rand-rand)*0.2)*1.0. Return true.
- baoZhaHou: the base (post event) only. The blast ends only when doBaoZha returns false, or endExplosion() is set (Hazards).

## Hazards and quirks (for the tickets)
DECISION: the port skips shells already found empty and rescans from the centre every 200 calls (server load only).

### blasts_big: quirks found in the Java
- Fix, a dupe: ExTaiYang.doBaoZha calls entityList.addAll(gravityBlocks) inside the x loop (line 70), so the lifted blocks
  are added up to 10 times over. The endothermic version adds them once. Port: add once.
- Fix, a desync: EZhaPin does not save dataList, dataList2 or entityList. A blast reloaded mid-explosion loses its rays
  and lifted blocks. Port: save the ray list (delta list, index) and the lifted-block ids, or end the blast cleanly on load.
- Fix, a NaN: doDamageEntities divides the direction by its length; an entity exactly at the centre gives NaN motion.
  Port: skip the division when the length is 0.
- Kept: the red matter blast returns true forever unless a nearby blast is killed (15% chance, return false). endExplosion() has no caller, so it never ends the blast. Kept as the Java.
- Kept: the 501-ray (inclusive) batch in nuclear. Kept: exothermic and endothermic call createExplosion(4.0) at the start.
- Hazard: MFFS (ModularForceFieldSystem) protection and the Loader check: not in this port; the Java skips protected
  blocks when MFFS is loaded. Port: no MFFS, so no skip.

### blasts_big: open questions
- ZhuYaoZhaPin.shiBaoHu: the protection check at the start of each tick (not read).
- Entity flags set in the constructors (fields m, al, l) and EZhaPin readSpawnData/writeSpawnData, EZhaPin.an() name:
  not read (lines 45-59).
- init bodies of the non-recipe parts: not read.
- Block.getBlockMaterial(...).isSolid (the "g(...).a()" check in conflagration): name not looked up.
- fuLan (decayLand) and bianZhong (mutateLiving) are other kinds: named here for the registry only.
- EFeiBlock (flying block) is the carriers/flying-block slice; its tick is not in this slice.

## Constants summary
- Radii (getRadius): nuclear 35, red matter 35, exothermic 5, endothermic 40 (its block field is 5), antimatter 40, conflagration 50, frost 40.
- Energy in J (getEnergy): nuclear 100000, red matter 4000, antimatter 1000000, exothermic 1000, endothermic, conflagration and frost 0.
- Rays: nuclear about 2*steps^2 (steps about 110) in one list, 501 per tick.
- Light beam life 400; beam colour exothermic (0.7, 0.3, 0), endothermic (0, 0.3, 0.7).
- Sounds: rustbm.explosion, rustbm.redmatter, rustbm.antimatter, rustbm.beamcharging, rustbm.powerdown, rustbm.explosionfire,
  rustbm.alarm (nuclear onYinZha, every 25 fuse ticks, volume 4).

### blasts_waves

# blasts_waves: what the wave, flow and decay blasts do, tick by tick

Source: RustBM_Explosion_v1.0.6.168 (Voltz 1.4.7). Classes: rustbm/zhapin/zhapin/ex/ExShengBuo, ExChaoShengBuo, ExWenYa,
ExHuanYuan, ExWan, ExPiaoFu, ExFuLan, ExDianCi, ExDianCiSignal, ExDianCiWave; entity rustbm/zhapin/EFeiBlock (flying block).
Each blast extends ZhaPin. Its explosion entity is EZhaPin (the explosive tick and ray casting belong to blasts_basic);
this slice only reads EZhaPin.dataList (ray end points, Vector3) and dataList2 (blocks the rays broke, thermobaric only).
Base-class methods these blasts call but that are not in this slice: ZhaPin.baoZhaQian (default), ZhaPin.baoZhaHou
(default), ZhaPin.doDamageEntities(world, pos, radius, power) (blasts_basic or other slice).

Shared conventions used by every blast below:
- `worldObj.I` is isRemote. A block change happens only when `!isRemote`. Entity pushes run on both sides unless stated.
- Ray marching (sonic, hypersonic, anti-gravitational, thermobaric) is one routine: for a unit direction d, start at the
  centre, step 0.3 along d; each step: if block id > 0 and not bedrock, subtract its resistance (see per blast); if power
  > 0 after that, record the point in dataList; advance 0.3 along d; power -= 0.3 * 0.75 = 0.225 per step. The shell
  rays start from the faces of an N-cube: a cell (x,y,z) in [0,N) is a start if x or y or z is 0 or N-1; its direction is
  (x,y,z) mapped to [-1,1] per axis (step = index / (N-1) * 2 - 1), normalised. Power per ray = P * (0.7 + rand * 0.6).
- Shell test in doBaoZha: a recorded point at distance d from the centre is active when r - k <= d <= r, r = callCount
  (k = 3 sonic and hypersonic, 2 anti-gravitational, 1 for the ray points of thermobaric, which uses its own loop).
- Random draws use the world random `worldObj.t`; the order of draws is the Java order, but the port only needs the same
  distributions.

### blasts_waves: sonic blast
- Class ExShengBuo, ZhaPin id 9, tier 2, radius 8.0, getEnergy 0.0. Constant NENG_LIANG = 40 is declared but unused.
- Ray field (baoZhaQian, once, server only): cube of side 8, shell rays with power 40 * (0.7..1.3). Resistance per step:
  air-like id 0 skipped; bedrock (Block.bedrock) stops the ray; BlockFluid class (akx) resistance 2.0 (not scaled by 0.3);
  any other block resistance = (getExplosionResistance(...) + 0.3) * 0.3. Points with power > 0 go to dataList.
  Sound "rustbm.sonicwave", volume 4.0, pitch (1 + (rand - rand) * 0.2) * 0.7 (world origin position).
- Tick (doBaoZha, proceduralInterval 4, so one call every 4 ticks; callCount r = 0..8, returns callCount <= 8, so 9 calls,
  36 ticks total). Server only, for each point p in dataList with r - 3 <= dist(p, centre) <= r:
  - skip if air, bedrock, obsidian (Block.obsidian) or IForceFieldBlock.
  - if dist < r - 1 or rand(3) > 0 (two in three): if the block is the explosive block (ZhuYaoZhaPin.bZhaDan) call
    BZhaDan.yinZha(x,y,z, tile.haoMa, 1); otherwise set the block to air (setBlockWithNotify, id 0).
  - p += 0.5 on each axis; with chance 0.3 * (8 - r) spawn a flying block (EFeiBlock, gravity 0.045 default) with
    yawChange = 50 * rand, pitchChange = 100 * rand.
- Entity push (both sides): cube of half-size 2r around the centre. For each entity: if it is an EDaoDan (missile) call
  explode() and stop the loop (entities after it are not pushed this tick). Otherwise with r0 = 8 (sign of x offset):
  motionX += (r0 - dx) * 0.02 * rand; motionY += 3 * rand; then r0 = 8 (sign of z offset): motionZ += (r0 - dz) * 0.02 * rand.
- Ends when the tick loop stops; blocks already changed are not restored (crater = the changes made).
- Crater budget: one call up to 9 times; each call walks up to the dataList points (bounded by the ray count), so the
  port spreads the work over calls and keeps the block budget per tick.

### blasts_waves: hypersonic blast
- Class ExChaoShengBuo, id 19, tier 3, radius 12.0, getEnergy 500.0 (NENG_LIANG = 70 declared, unused).
- Clear (baoZhaQian, once, server): every block in the cube [-24, 24) around the centre (x,y,z) with id > 0, not bedrock,
  not BlockFluid, and (its explosion resistance > 70 or its material is glass (Material.glass)) is set to air with notify.
  This is a full 48^3 = 110592-cell scan in one call; the port must spread it, see Open questions.
- Rays: shell of side 12, power 70 * (0.7..1.3), same resistance rule as sonic (bedrock stops, BlockFluid 2.0, else
  (res + 0.3) * 0.3). Sound "rustbm.hypersonic", volume 6.0, pitch (1 + (rand - rand) * 0.1) * 0.9.
- Tick (proceduralInterval 4, callCount r = 0..12, returns callCount <= 12, so 13 calls, 52 ticks). Identical to sonic
  except: the block-change chance is 0.2 * (12 - r) for the flying block, and the entity push uses motionY += 4 * rand
  (not 3). Break-to-air rule and the shell window (r - 3 to r) are the same as sonic.

### blasts_waves: thermobaric blast
- Class ExWenYa, id 12, tier 2, radius 20.0, getEnergy 80000.0. Constants BAN_JING 20, NENG_LIANG 150 (unused),
  CALC_SPEED 800. Constructor calls setYinXin(120) (ZhaPin field yinXin; its use is in the explosive slice).
- Ray directions (baoZhaQian): calls base baoZhaQian, then steps = ceil(pi / atan(0.05)) = ceil(62.87) = 63. For phi_n in
  [0, 126) and theta_n in [0, 63): phi = 2 pi / 63 * phi_n, theta = pi / 63 * theta_n; direction = (sin theta cos phi,
  cos theta, sin theta sin phi). That is 2 * 63 * 63 = 7938 unit directions into dataList.
  Then doDamageEntities(world, pos, 20.0, 150000.0) (base); sound "rustbm.explosion" 7.0, pitch (1 + (rand - rand) * 0.2)
  * 0.7.
- Tick (proceduralInterval 1, callCount c). Rays processed per tick: i from 800c to 800(c+1) inclusive (801 rays; the
  rays at the boundary index are processed in two ticks, kept as is). For each ray with delta (its direction):
  power = 150 - 150 * rand / 2; p = centre. Loop while power > 0 and dist(p, centre) <= 20; power -= 2.25 per step:
  - id > 0: bedrock stops the ray; BlockFluid resistance 1.0; obsidian resistance 80.0; else resistance =
    getExplosionResistance(...) * 5.0. power -= resistance; if power > 0 and p is not yet in dataList2, add p to dataList2.
  - p += delta (step 1).
  The rays do not change blocks in the tick; they only mark dataList2 (blocks the blast is to remove at the end).
- Particles (client only, when high quality is on): with r = c, reversed when c > 20 (r = 40 - c). Ring at distance (r-1, r]:
  while not reversed, "hugeexplosion" with probability max(6e-4 * r, 0.005); reversed, "smoke" with probability
  max(0.001 * r, 0.05).
- Sound "rustbm.redmatter" (a copy of the redmatter sound, kept as is), volume 4.0, pitch (1 + (rand - rand) * 0.2) * 0.7,
  every tick it returns true.
- Ends: returns false when r <= 0 and i > dataList.size (c = 40, 41 calls, 41 ticks).
- baoZhaHou: base baoZhaHou; then for each p in dataList2: if id > 0 set to air (setBlockWithNotify 0) and call
  Block.onBlockDestroyedByExplosion(world, x, y, z) on the old block's type. Then doDamageEntities(20.0, 150000.0);
  sound "rustbm.explosion" 10.0.

### blasts_waves: ender blast
- Class ExWan, id 18, tier 3, radius 20.0, getEnergy 0.0, isMobile = true (the explosive moves; movement is in the
  explosive slice). Constant SHI_JIAN = 160 (the duration in ticks).
- baoZhaQian (once, server): createExplosion(source entity, x, y, z, power 5.0, fire flag true) (World.createExplosion).
- Tick (proceduralInterval 1, callCount c, returns c <= 160, so 161 ticks):
  - Client: r = (int)(20 - c / 160.0 * 20), so r runs 20 down to 0. Points with r - 1 < dist < r and air: with probability
    max(0.001 * r, 0.01) spawn "portal" with velocity (rand - 0.5) * 0.5 on each axis, size 5.0.
  - Both sides: entities in the cube of half-size 20 (not the source entity). Let dx, dy, dz be offsets from the centre.
    motionX -= (r0 - dx) * |dx| * 6e-4 with r0 = -20 if dx < 0 else 20. motionY += (r0 - dy) * |dy| * 0.0011 with r0 = -20
    if the entity is above the centre (posY > centre Y), else 20. motionZ -= (r0 - dz) * |dz| * 6e-4 with r0 = -20 if dz < 0.
    So the entities are pulled toward the centre.
  - Within 4 blocks of the centre: once per tick (when c % 5 == 0) spawn "hugeexplosion" at the entity; then teleport:
    if the entity's world provider dimension is 1 (the End) travelToDimension(0), else travelToDimension(1). Failure logs
    "Failed to teleport entity to the End." (FMLLog.severe).
  - Sound "portal.portal", volume 2.0, pitch rand * 0.4 + 0.8, not repeated.
- baoZhaHou (after the last tick): base; then if the source's world is server: 20 Enderman (EntityEnderman) are spawned at
  the centre (setPosition, then spawnEntityInWorld).
- Note: the blast's pull is applied to every entity in the box each tick, even ones that never reach the 4-block teleport.

### blasts_waves: rejuvenation blast
- Class ExHuanYuan, id 11, tier 2, radius 16.0, getEnergy 0.0. Does not override proceduralInterval (base default;
  not read in this slice) and always returns false: one call, one tick.
- Server only, when the world is a WorldServer: the chunk at the centre (World.getChunkFromBlockCoords) is replaced: a
  new chunk is generated from the world's own generator: the ChunkProviderServer's current chunk provider (private field
  read reflectively as "currentChunkProvider" or "d") provideChunk(old.xPosition, old.zPosition). For x, z in [0,16) and
  y in [0, world height (World.getHeight)): setBlockAndMetadataWithNotify(worldX, y, worldZ, id, meta) from the new chunk
  and, if the new chunk has a tile entity there, setBlockTileEntity. Then the old chunk's modified flag is cleared and
  populate(provider, x, z) is run on the generator (ores, trees and other features are placed again).
- Any exception: print "RustBM Rejuvenation Failed!" and the stack trace; nothing else.
- Only the centre chunk is regenerated, not a 16-block radius. The crater is the regenerated chunk.

### blasts_waves: anti-gravitational blast
- Class ExPiaoFu, id 17, tier 3, radius 15.0, getEnergy 0.0, proceduralInterval 1.
- baoZhaQian: calls base baoZhaQian, then (server) shell rays of side 15 with power 15 * (0.7..1.3) (the radius, not 40), with
  BlockFluid resistance 1.0 (unscaled) and the shared rule (res + 0.3) * 0.3 for other blocks; points to dataList. Sound
  "rustbm.antigravity", volume 6.0, pitch (1 + (rand - rand) * 0.2) * 0.7.
- Tick (callCount r, returns r <= 2400: 2401 ticks, about two minutes). Server only; blocksToTake = 20 per tick. For each
  point p in dataList while blocksToTake > 0 and r - 2 <= dist(p, centre) <= r; skip air, bedrock, obsidian, IForceFieldBlock:
  - if dist < r - 1 or rand(3) > 0: set the block to air; p += 0.5; with chance 0.3 * (15 - r) spawn EFeiBlock(p, id, meta,
    gravity 0.0F) with yawChange 50 * rand, pitchChange 100 * rand, and motionY += max(0.15 * rand, 0.1); blocksToTake -= 1.
    (The explosive-block special case of sonic does not apply here: the explosive block is simply set to air.)
- Lift (both sides): every entity in the box x,z in +-15, y from -15 (AABB top is absolute y = 100 rather than centre + 100)
  that is not an EFeiBlock and has posY < centre Y + 100 and motionY < 0.4 gets motionY += 0.15 each tick.
- Ends at 2401 ticks. Blocks that flew up are placed again at their end positions by EFeiBlock.

### blasts_waves: EMP blast
- Class ExDianCi, id 14, tier 3, radius 50.0, getEnergy 0.0; the blast is a wrapper: on call with radius < 0 it uses 50.
  It calls ExDianCiSignal then ExDianCiWave with the same radius and callCount and returns false (one tick). Its
  init recipe is the registry slice's; the Signal and Wave halves are ids 27 and 26 (both "emp", tier 3, radius 50).
- Signal (ExDianCiSignal, server and client, same call):
  - RadarRegistry.getEntitiesWithinRadius(centre as Vector2, radius): each IMissile with ticksInAir > -1 is turned back into
    its item (dropMissileAsItem).
  - Entities in the cube of half-size radius: an EntityPlayer's inventory, every slot: an item that is IEMPItem gets
    onEMP(stack, player, dianCi); an IItemElectric gets setJoules(0, stack); an ICustomElectricItem is discharged
    (discharge(stack, getMaxCharge, 0, true, false)). An EZhaDan (the explosive block entity) is killed (setDead).
  - Sound "rustbm.emp", volume 4.0, pitch (1 + (rand - rand) * 0.2) * 0.7.
- Wave (ExDianCiWave, same tick, after the Signal): for x, y, z in [-r, r) (r = radius, 50), with d = sqrt(x*x + y*y + z*z)
  and d <= r (the test is "not greater than"): if round(centreX + y) == centre Y, spawn "largesmoke" at the cell; the
  cell's block: if it is an IForceFieldBlock: weakenForceField; else if IEMPBlock: onEMP(world, pos, dianCi); else
  if the cell has a tile entity: IJouleStorage setJoules(0); IDisableable onDisable(400); IForceEnergyStorageBlock
  consumePowerfromStorage((int) rand * maxPower, false) (quirk: (int) of a float in [0,1) is 0, so this drains nothing;
  kept); IForceFieldBlock (tile) weakenForceField; IEnergyStorage setStored(0); TileEntityElectricityRunnable
  wattsReceived = 0. Sound "rustbm.emp" 4.0 again.
- Quirks: the smoke test compares round(x + y) against the centre Y (kept); the drain in the forcefield branch is a no-op
  (kept). The cube is about 523k cells in one tick in Java; the port needs the per-tick budget (Open questions).

### blasts_waves: decay blast
- Class ExFuLan, id 29 ("decayLand"), tier 3, radius 50.0, getEnergy 0.0. One call, one tick (returns false), server only.
- For x, y, z in [-50, 50): with d = sqrt(x*x + y*y + z*z) and d <= 50 (not greater):
  - grass (Block.grass) or sand (Block.sand) with rand > 0.9: set to the decay block ZhuYao.bFuShe (the decay block
    belongs to the carriers or main-class slice; id not confirmed in this slice).
  - stone (Block.stone) with rand > 0.97: decay block.
  - leaves (Block.leaves): air.
  - tall grass (Block.tallGrass): with Math.random() * 100 > 50, cobblestone (Block.cobblestone), else air.
  - tilled field (Block.tilledField): decay block.
  All with setBlockWithNotify.
- Note: no other blocks change. Decay is not used by the other blast classes read here; the other slices' blasts
  (conflagration, mutateLiving) were not read by this slice, so whether they call ExFuLan is not found in this slice.
- The one-tick scan is about 523k cells in Java; the port has to spread it (Open questions).

### blasts_waves: flying block entity
- Class EFeiBlock extends Entity (lq), id "flying_block", a block in flight. Entity name "Flying Block".
- Constructors: (world) for loading; (world, pos, blockId, meta) sets size 0.98 x 0.98, yOffset = height / 2, position
  pos + 0.5 on x and z, motion 0, gravity 0.045 (default); (world, pos, blockId, meta, gravity) same with the gravity given.
  ExShengBuo and ExChaoShengBuo use the 4-arg form (gravity 0.045). ExPiaoFu uses the 5-arg form with gravity 0.0F
  (the block floats). ExFuLan, ExHuanYuan, ExDianCi and the EMP halves spawn no flying blocks. Fields: blockID, metadata, yawChange, pitchChange, gravity.
- Spawn data: writeSpawnData writes blockID (int), metadata (int), gravity (float); readSpawnData reads them in the same
  order. NBT (writeEntityToNBT / readEntityFromNBT): "metadata" (int), "blockID" (int), "gravity" (float).
- Tick (onUpdate):
  - if blockID >= the block table length, or posY > 400, or the block is null, or it is the multiblock block
    (ZhuYaoZhaPin.bJia), piston extension (Block.pistonExtension), water moving (Block.waterMoving) or lava moving
    (Block.lavaMoving): the entity is removed (setDead), the block is NOT placed (the block is lost).
  - else: motionY -= gravity. If isCollided: pushOutOfBlocks at the box middle, (box.minY + box.maxY) / 2, and the
    entity's z. moveEntity(motionX, motionY, motionZ). If yawChange > 0: rotationYaw += yawChange, yawChange -= 2. If
    pitchChange > 0: rotationPitch += pitchChange, pitchChange -= 2.
  - Life: if (!onGround or ticksExisted <= 20) and ticksExisted <= 2400: ticksExisted += 1; otherwise setBlock().
- setBlock (server only): world.setBlockAndMetadataWithNotify(floor x, floor y, floor z, blockID, metadata); then setDead.
  A flying block that never lands is placed after 2401 ticks wherever it is.
- Collision with living entities (getCollisionBox(entity)): returns null; when the entity is a living entity (EntityLiving)
  and the block is not BlockFluid and (|motionX| > 2 or |motionY| > 2 or |motionZ| > 2): damage = int(1.2 * (|mx| + |my| +
  |mz|)) with DamageSource.fallingBlock.
- Entity flags: canBeCollidedWith true, canBePushed true, canTriggerWalking true, shadow size 0.5, entityInit empty.

### carriers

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

`BZhaDan extends Block`, texture file `/rustbm/textures/blocks.png`, `getRenderType` = RHZhaPin.ID (client). Not a cube: `getCollisionBoundingBox` and bounds are full 1x1x1 cubes except the S-mine (below). Not opaque: `c()` returns false. `d()` (render id) client only.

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

S-mine blast: an explosion of power 1.5 with fire when the fuse (40) ends, then the mine jumps: horizontal speed -0.125..0.125 on each axis, up 0.6..0.9, losing 0.03 per call, passing through blocks. Calls count from 0, one per tick. On every even call from 40 to 60 inclusive it sprays 25 fragments (yaw and pitch in 72 degree steps): 11 volleys, 275 fragments. They are EXPLOSIVE fragments (power 1.5 on lodging in a block), burning and critical, speed 1.5..2.2, inaccuracy 2.0. After call 60's volley the blast ends.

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

`ItShouLiuDan` item: ctor `(id, texture 64)`: `maxStackSize 64`, `maxDamage 0`, `hasSubtypes`, texture file `/rustbm/textures/items.png`. Names `rustbm.grenade.<mingZi>`. Creative list: damage 0-6 (7 kinds). Damage maps to the kind id.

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

The missile (DaoDan, DAO_DAN) asks in the missile slice, not read here. The shiBaoHu rule is the shared function `mods/rustbm/src/protection.rs` (carriers-registry ticket); the other tickets call it and do not copy the flag names.

### Unresolved

Nothing in this slice is marked unsure. Not read: the kind classes' bodies beyond getRadius, getEnergy, fuse and interval (blasts slices), the render classes, ZhaPinPacketGuanLi.

### contraption

# RustBM slice: contraption (Voltz 1.1.4 / RustBM 1.0.6.168, Java `rustbm/wanyi`)

Source: `assets/decompiled/RustBM_Contraption_v1.0.6.168/rustbm/wanyi/` (classes BBuoLiPan, BEnNiu, BZha, IBZha, BYinGanQi,
TYinGanQi, GYinGanQi, BYinXing, TYinXing, ItHuoLuanQi, GFrequency) and `rustbm/core/RustBMRenderBlocks`.
Class names are pinyin: BBuoLiPan = glass pressure plate, BEnNiu = glass button, BZha = spikes, BYinGanQi/TYinGanQi/GYinGanQi =
proximity detector (block/tile/screen), BYinXing/TYinXing = camouflage (block/tile), ItHuoLuanQi/GFrequency = signal disrupter and its screen.

Vanilla names come from `target/fleet/mcp/147/names.tsv` (1.4.7 MCP): `alo` = BlockPressurePlate, `ajf` = BlockButton, `amq` = Block,
`agi` = Material, `alp` = EnumMobType, `lh` = DamageSource, `ll` = Potion, `lq` = Entity, `md` = EntityLiving, `qx` = EntityPlayer,
`up` = Item, `vq` = ItemBlock, `ur` = ItemStack, `any` = TileEntity.

Not read here (these are the mod's own Java base classes, not vanilla, so the notes below say "base, not read"): `RustBMBlock`,
`BlockMachine`, `TIC2Runnable` (detector energy and state: `wattsReceived`, `prevWatts`, `isDisabled()`, `getVoltage()`),
`ItIC2ElectricItem`, `IEMPBlock`, `GuiBase`, the registrations in `ZhuYaoWanYi` (ids; GUI ids are taken from the calls here), the
packet handlers (`RustBM|E`, `RustBM|C`), and the renderer `render/RBYinXing` (824 lines, the camouflage look: a separate slice).

Block ids decided by the spec: the Java has ONE spike block with metadata 0, 1, 2; the port keeps three ids, each = one metadata:
`spikes` = 0, `poison_spikes` = 1, `flammable_spikes` = 2. Its item form (`IBZha`) is one item with three variants.

Energy: the detector uses Universal Electricity (`ElectricityPack`), not the IC2 interface, so its numbers are watts and volts.
The signal disrupter is an IC2-style electric item (joules, volts) with `EuStorage`.

## Quirks (kept unless named "fixed")

- Camouflage colour (`BYinXing#b`): the single-block branch calls `block.b(world, x, y, x)` (x passed as z). Kept: the colour
  of a camouflaged block with a colour multiplier is taken at the wrong column. Upgrade: fix it if a player sees the bug.
- Detector client state: the GUI writes the min and max coordinates into its local tile without clamping (`GYinGanQi#a(char,int)`),
  so the screen can show a negative or large value until the next sync. Fixed: the port clamps 0..30 on both sides.
- Detector GUI status: the default `"Idle"` is always overwritten, so "Idle" never shows. Kept as "On", "Disabled" or
  "Insufficient electricity!".
- Detector wrench (`BYinGanQi#onUseWrench`) flips `isInverted` on the tile without sending a packet. It changes no look, so
  only the open screen sees it (on its next 20-tick sync). Kept.
- Signal disrupter drains 1 J per server tick while it is in ANY inventory slot of any player (the held flag is unused), not only
  when held (`ItHuoLuanQi#a(ItemStack,World,Entity,int,boolean)`). Kept.
- Frequency screen (`GFrequency#a(char,int)`) rewrites the typed text to the clamped number on every key (a "-5" becomes "0").
  Kept.

### Contraption: Glass pressure plate

Class `BBuoLiPan` extends `alo` = BlockPressurePlate. Ctor(id) calls `super(id, 0, alp.a, agi.r)`: texture index 0 (blocks.png),
sensitivity `EnumMobType.everything` (players and mobs both press it), material `agi.r` = Material.glass. Then `b(true)` =
setTickRandomly(true) (the plate gets random ticks, which is how it releases), `b(1.0F)` = setResistance 1.0, `c(0.3F)` =
setHardness 0.3, `a(j)` = setStepSound soundGlassFootstep (`amq.j`), tab RustBMTab, name `glassPressurePlate`.
- Trigger: a living entity standing on it (base `alo.a` onEntityCollidedWithBlock with the everything sensitivity) turns it on
  for output; the base `updateTick` turns it off after `r_()` = tickRate 10 ticks (vanilla plates use 20).
- Drops: `a(Random)` = quantityDropped 0, so breaking it drops nothing.
- Render: `n()` = getRenderBlockPass 1 (the transparent pass); `c()` = isOpaqueCube false.
- `q_()` = getMobilityFlag 1 (the piston mobility flag, value 1; the piston rule itself is in the base and not read here).
- No state, no tile entity, no energy, no GUI, no sides. Items: one block item, default stack size.

### Contraption: Glass button

Class `BEnNiu` extends `ajf` = BlockButton. Ctor(id) calls `super(id, 0, true)`: texture index 0 (blocks.png) and `sensible` = true.
`sensible` is BlockButton's flag for the wooden-button behaviour: a sensible button is also pressed by an arrow touching it
(`ajf.a` onEntityCollidedWithBlock; the body of that method is not read here). Then `b(true)` = setTickRandomly(true), name
`glassButton`, `a(j)` = setStepSound soundGlassFootstep, tab RustBMTab.
- Pressing: a player click (BlockButton's `onBlockActivated`, inherited) and an arrow (sensible). Press time = `r_()` tickRate, which
  this class does not override, so it is the BlockButton tickRate (its number is not read here; the port takes it from BlockButton).
- Drops: `a(Random)` = 0 (nothing). `c()` = isOpaqueCube false, so it is see-through.
- No state, no tile entity, no energy, no GUI, no sides.

### Contraption: Spikes

Class `BZha` extends `RustBMBlock` (base, not read). Ctor(id, texture) calls `super(par1, par2, agi.y)`: material `agi.y` =
Material.cactus, texture base `par2`; `c(1.0F)` = setHardness 1.0; name `Zha`; tab RustBMTab.
- Metadata 0 = spikes, 1 = poison spikes, 2 = flammable spikes. Texture index = texture base + metadata (`a(side, meta)` =
  getBlockTextureFromSideAndMetadata).
- Creative list: three stacks, meta 0, 1, 2 (`a(int, CreativeTabs, List)` = getSubBlocks).
- Boxes (Block method names): `e` is getCollisionBoundingBoxFromPool and returns null, so the spikes have NO collision: entities
  walk through them. `b_` is getSelectedBoundingBoxFromPool, the outline: from (x, y, z) to (x+1, y+0.5, z+1), a half-high outline.
- Not opaque (`b()` renderAsNormalBlock false, `c()` isOpaqueCube false). `d()` = getRenderType 1 (the render type 1 model,
  vanilla meaning not read here). `q_()` = getMobilityFlag 0 (normal: a piston can move it).
- Support rule (`d(world,x,y,z)`, true = supported): any one of the six faces is solid on the side facing the spike
  (`isBlockSolidOnSide`, orientations 5,4,3,2,1,0 for x-1, x+1, z-1, z+1, y+1, y-1), OR any of those six neighbours has block id
  `amq.ad` (pistonExtension), `amq.ac` (pistonBase) or `amq.Y` (pistonStickyBase): 18 checks in all.
- Neighbour change (`a(world,x,y,z,int)`, onNeighborBlockChange): if not supported, drop the spike as an item with its current
  metadata (`dropBlockAsItem`, fortune 0) and set the block to air.
- Touch (`a(world,x,y,z,Entity)`, onEntityCollidedWithBlock), for living entities only (`md`), on every touch:
  - all metas: damage 1 with `lh.g` = DamageSource.cactus (`attackEntityFrom`);
  - meta 1: potion `ll.u` = Potion.poison, applied with its id (`ll.u.H`) for 140 ticks (7 s), amplifier 0;
  - meta 2: `setFire(7)` (`lq.c(7)` = Entity.setFire).
  The touch is the only effect of a spike, since it has no collision. The port must test the entity's box against the cell, not
  the collision box.
- Saved: nothing beyond the block metadata. No tile entity, no energy, no GUI, no sides.
- Item form `IBZha` extends `vq` = ItemBlock: `e(0)` = Item.setMaxDamage(0), `a(true)` = setHasSubtypes(true), icon and metadata
  = the damage (`a(int)` = getMetadata), unlocalised name `tile.spike.<damage>` (`d`, from `ItemStack.j()` = getItemDamage),
  base name `tile.spike`. The three ids above each use the same item form with a fixed metadata.

### Contraption: Signal disrupter

Class `ItHuoLuanQi` extends `ItIC2ElectricItem` implements `IItemFrequency`. Ctor(id, icon): icon index `cl`, name `signalDisrupter`,
tab RustBMTab, items.png.
- Electric: voltage 25.0 V (`getVoltage`), maximum 80000.0 J (`getMaxJoules`), `canProduceElectricity` = true (it can discharge).
  Store as joules (IC2 ratio: base class, not read); the port's `EuStorage` takes the same J and V.
- Frequency: stored in the stack's NBT under `frequency` (int). `getFrequency` = 0 when there is no tag. `setFrequency` writes
  the tag (created if missing) with no clamp (the screen clamps to 0..9999). Tooltip: `Frequency: <n>` added to the base tooltip.
- Drain (`a(ItemStack,World,Entity,int,boolean)`): server side only. Calls the base update, then if joules > 1.0, drains 1 J
  (`onUse(1.0)`). Any inventory slot of any player, held or not (see quirks).
- Right-click use (`a(ItemStack,World,EntityPlayer)`): opens GUI id 5 at the player's position and returns the stack unchanged.
- Frequency range: stored value is an int; the detector reads it as a short (0..32767), and the screen allows 0..9999.
- Stack size: default (1, it has NBT). No sides, no tile entity, no slots of its own.

### Contraption: Signal disrupter screen

Class `GFrequency` (GUI id 5, opened by the disrupter) extends `GuiBase`. Holds the stack. `xSize`/`ySize` from GuiBase (not read).
Background: `gui_empty.png`, drawn centred at the full xSize x ySize. No slots, no buttons.
- Title text "Frequency" at (62, 6), colour 4210752. Label "Frequency:" at (15, 52).
- One text field at (80, 50), 40 x 12, max 4 characters, initial text = the stack's frequency.
- On each typed character: parse the text as a short, clamp to >= 0 (`Math.max(0, ...)`), rewrite the field with that number. If it
  differs from the stack's frequency: set it on the stack and send `HUO_LUAN` with the value over channel `RustBM|C`. A parse error is
  ignored (no change).
- Mouse clicks go to the field. The field has no slot, no energy, no sides.

### Contraption: Proximity detector

Class `BYinGanQi` extends `BlockMachine` (machine name `proximityDetector`, material `UniversalElectricity.machine`, tab
RustBMTab). Ctor(id, texture): texture base `cl`.
- Textures: bottom (side 0) = `cl`; top (side 1) = `cl+1`; the four sides = `cl+2` (blocks.png).
- Not opaque (`b()` false). `i()` = true (BlockMachine override, base not read). Tile entity: `TYinGanQi`. One creative item.
- Right-click (`onMachineActivated`): opens GUI id 4 at the block and returns true.
- Wrench (`onUseWrench`): toggles the tile's `isInverted` (Exclude / Include mode), returns true. No tile: returns false.
- Redstone: `c(...)` (strong power on a side) = tile `isPoweringTo(side)`; `b(...)` (weak power) = tile `isIndirectlyPoweringTo(side)`.
  Both return the tile's `isDetect` on every side (a boolean: on or off; the strength value is the base class's, not read).

Tile entity `TYinGanQi` extends `TIC2Runnable`, implements the redstone provider and packet receiver. Constants: `MAX_DISTANCE` = 30.
State: `frequency` (short, 0), `isDetect` (false), `minCoord` and `maxCoord` (Vector3, each axis 9 by default, 0..30 on sync),
`mode` (byte, 0), `isInverted` (false), `yongZhe` (count of open screens, not saved).
- Modes: 0 = All, 1 = Players, 2 = Mobs.
- Energy: the check needs 8 W at the base voltage (`getRequest()` = ElectricityPack(8.0 / V, V), so 8 W at V volts, where V comes
  from the base class, not read). Power is measured as `wattsReceived`; it is used up at each check (see below). Which sides accept
  power: the class does not restrict sides (base class, not read).
- Initiate: base initiate, then notify the neighbours of its own block (`world.h`).
- Tick (`g()`), server side, only when `ticks % 20 == 0`:
  1. If `yongZhe > 0`: send the state to clients within 15 blocks.
  2. If not disabled: `detected = false`. If `wattsReceived >= 8 W`: scan the box from (x - minX, y - minY, z - minZ) to
     (x + maxX, y + maxY, z + maxZ), both ends inclusive (the AABB is built with +1.0 at the far corner). For each living entity in it:
     - player (`EntityPlayer`) and mode 0 or 1: search its main inventory for an `ItHuoLuanQi` whose frequency equals `frequency`.
       Found: if `isInverted`, detect and stop. Not found: if not `isInverted`, detect (keep scanning).
     - any other living entity and `!isInverted` and mode 0 or 2: detect and stop.
     - otherwise nothing. So inverted mode detects only players that carry a matching disrupter, and never mobs.
     Then (server) `wattsReceived = 0`.
  3. If not powered enough, `detected` stays false, so `isDetect` turns off.
  4. If `detected != isDetect`: store it and notify the neighbours of its block (`world.h`, redstone update).
- Packets in (`handlePacketData`, server): id -1 = screen opened (bool true: `yongZhe++`, sends state) or closed (false: `yongZhe--`);
  id 1 = full sync (watts double, frequency short, mode byte, inverted bool, min x y z, max x y z); id 2 = mode (byte); id 3 =
  frequency (short); id 4 = min x y z; id 5 = max x y z. Each coordinate int is clamped to 0..30 (`Math.max(0, Math.min(30, v))`).
  Exceptions are printed and ignored.
- Saved (NBT): `frequency` (short), `mode` (byte), `isInverted` (bool), `minCoord` and `maxCoord` (Vector3 under those names).
  Loaded values are not clamped.
- Sides: power out on all six sides (both strong and weak). Power in: base class, not read (see Energy).

### Contraption: Proximity detector screen

Class `GYinGanQi` (GUI id 4) extends `GuiBase`, holds the tile. Background `gui_empty.png`, drawn centred at xSize x ySize (GuiBase, not read).
No slots.
- Title "Proximity Detector" at (48, 6). Labels: "Detection Range" (12, 25); "Min" (75, 40); "Max" (130, 40); "X-Coord:" (15, 51);
  "Y-Coord:" (15, 68); "Z-Coord:" (15, 83); "Frequency:" (15, 102); "Exclude" or "Include" (120, 102) by `isInverted`; "Target:" (15, 120);
  the status line at (12, 138); the power line at (12, 150) (watts x 20 shown as an ElectricInfo string, then the voltage).
- Text fields (max characters): frequency (75, 100), 40 x 12, 4 chars; min X (75, 50), min Y (75, 67), min Z (75, 82),
  max X (130, 50), max Y (130, 67), max Z (130, 82), each 20 x 12, 2 chars.
- Mode button: id 0, label "All" / "Players" / "Mobs" (set from the tile's mode), 45 x 20, placed at (screen centre x - 15,
  screen centre y + 32). Click: mode = mode + 1, wrapped to 0 after 2; sends packet 2.
- Opening sends packet -1 true; closing sends -1 false (see Packets in above).
- Each typed key: the min fields parse as three ints (on success, set local `minCoord` and send id 4); the max fields the same
  (id 5); the frequency field parses as a short clamped to >= 0 (id 3). Each parse is in its own try: one bad field blocks only its
  own update.
- Refresh each client tick: a field that is not focused is rewritten from the tile; the mode button label is refreshed.
- Status: "Disabled" if the tile is disabled; "Insufficient electricity!" (red) if `prevWatts < request watts`; otherwise "On" (green).
- Power line: the request (8 W) x 20 shown in ElectricInfo watt units, then the tile's voltage in volts.

### Contraption: Camouflage

Class `BYinXing` extends `BlockMachine` (base, not read) implements `IEMPBlock` (base, not read). Ctor(id, texture) calls
`super("camouflage", id, agi.n)`: material `agi.n` = Material.cloth; hardness 0.3 (`c(0.3F)`), resistance 1.0 (`b(1.0F)`),
sound `k` = soundClothFootstep (`amq.k`), tab RustBMTab, texture base `cl`, blocks.png.
- Not opaque, not a normal cube (`c()` = isOpaqueCube override false, `b()` = renderAsNormalBlock override false). Client render id
  `RBYinXing.ID` from `d()` = getRenderType (the renderer is another slice).
- Outline: the block's own selection box (`b_`, not overridden), always shown.
- Collision: `e` (getCollisionBoundingBoxFromPool) returns the block's own box only while the tile's `isYing` is true, otherwise
  null. So `isYing` false means the block has NO collision: entities walk through it.
- Face culling (`a(world,x,y,z,side)`): a face is not drawn against a camouflage block of the same id; else the base rule.
- Texture per side (`d`): if the tile's face flag for that side is set, use the texture of block `amq.P` (Block.glass);
  else if the copied block id is a valid block, use that block's texture for the side with the copied metadata; else
  (exception or none) the camouflage's own texture `cl`.
- Colour (`b`, colour multiplier): no copied block, or id out of range: 0xFFFFFF. Copied block is `amq.x` (Block.grass):
  average the grass colour of the 3 x 3 biome samples around (x, z) (integer division by 9 per channel). Other blocks: their
  colour multiplier, called with (x, y, x) (quirk, kept).
- Right-click (`onMachineActivated`): if the held item's id is a block id (< `amq.p.length`), that block is non-null, `block.c()`
  (isOpaqueCube) is true and `block.d()` (getRenderType) is 0 or 31 (0 = the normal cube model, 31 = the render type used for
  grass-like blocks, per vanilla; not read here), the tile copies it: block id and the held stack's damage (`ItemStack.j()`). Returns true; the held stack is NOT used up. Otherwise returns false.
- Wrench (`onUseWrench`): toggles the face flag of the clicked side only (the face that shows block `amq.P`). Returns true.
- Sneak wrench (`onSneakUseWrench`): toggles `isYing` (collision on/off). Returns true.
- EMP (`onEMP`): on its tile: copied block set to (0, 0), all six face flags cleared, the block is refreshed. Only the disguise is
  removed; the block stays.

Tile entity `TYinXing`: no ticks (`canUpdate` false). State: `jiaHaoMa` (int, 0 = none), `jiaMetadata` (int, 0), `isYing` (true),
six face flags `qingBian` (false).
- `setFangGe(id, meta)`: clamps both to >= 0 (no upper bound check), syncs when changed (server only).
- `setQing(side, bool)` / `setQing(side)` (toggle) / `setQing(bool)` (all six): sync (server only).
- `setYing(bool)` / `setYing()` (toggle): sync (server only).
- Packet (sync): int id, int meta, six bools, bool isYing (received as the same fields, then the block is refreshed).
- Saved (NBT): `jiaHaoMa` (int), `jiaMetadata` (int), `qingBian0`..`qingBian5` (bool), `isYing` (bool).
- Energy: none. Sides: none (a face flag only changes the texture). Slots: none. GUI: none.

## Contraption: contents by kind

- Blocks (7): glass_pressure_plate, glass_button, spikes, poison_spikes, flammable_spikes, proximity_detector, camouflage.
- Items (1): signal_disrupter (the spike item form is the same item for the three spike ids; no extra id).
- Features (1): frequency_key (shared by the disrupter and the detector).
- Entities: none in this slice. Multiblocks: none.
- Not in this slice: the gravity render helper `rustbm/core/RustBMRenderBlocks` (`renderBlockGravity`: draws one block's six faces with
  side shading: bottom 0.5, top 1.0, north and south 0.8, west and east 0.6; texture per face from the block). It draws falling
  blocks only; it has no game logic. Owned by the entity slice that draws the flying block (which class: not read); no ticket here.

### launchers

# RustBM slice: launchers

Source: RustBM_Explosion_v1.0.6.168 (rustbm/zhapin/jiqi, rongqi, gui). ForgeDirection ordinals: DOWN 0, UP 1, NORTH 2, SOUTH 3, WEST 4, EAST 5.
Launch flight, the missile entity and EDaoDan internals belong to the missiles slice. Radar, EMP and coordinator tiles belong to radar_emp.
Keep the original's quirks unless named "fixed".

### Launchers: machine block
Block `machine` (Java BJiQi extends BlockMachine, name "RustBM Machine", material UniversalElectricity.machine). It holds 7 kinds in a
JiQi enum; block metadata = enum ordinal: 0 FaSheDi (platform, ITier), 1 FaSheShiMuo (control panel, ITier), 2 FaSheJia (frame, ITier),
3 LeiDaTai (radar, radar_emp), 4 DianCiQi (EMP, radar_emp), 5 XiaoFaSheQi (cruise, not ITier), 6 YinDaoQi (coordinator, radar_emp).
- Item `machine_item` (Java the BJiQi item, damage 0..12, creative list has 13 entries = values().length + 6):
  item damage 0..2 = platform tiers (tier = damage), 3..5 = control panel tiers (tier = damage-3), 6..8 = frame tiers (tier = damage-6),
  9..12 = metadata 3..6 with no tier (radar, EMP, cruise at 11, coordinator).
  Item to block (break and pick block, getJiQiID): tile is ITier -> tier + metadata*3; otherwise 9 + metadata - 3. Null tile -> 0.
- Placement (IBJiQi.placeBlockAt): jiQiMetadata = damage<3 ->0, <6 ->1, <9 ->2, else damage-6. Facing direction = round(yaw*4/360 + 0.5) & 3.
  canBePlacedAt(world, x, y, z, metadata, direction) must pass, then world.d places the block with that metadata. If the new block is this
  block: damage<9 sets tier on the ITier tile (damage<3 -> tier=damage; <6 -> damage-3; <9 -> damage-6).
  Then onBlockPlacedBy: yaw index 0 -> SOUTH, 1 -> WEST, 2 -> NORTH, 3 -> EAST on IRotatable tiles (setDirection); IMultiBlock tiles get onCreate(pos).
- canBePlacedAt by metadata (all cells must have block id 0 unless noted):
  - 0 platform: if direction is 0 or 2: (x,y,z), (x+1,y..y+2,z), (x-1,y..y+2,z) air. If direction is 1 or 3: same with z+-1.
  - 2 frame: solid block below (x,y-1,z) and (x,y..y+2,z) air.
  - 3 and 4 (other slices), 1 and 5 and 6 and default: 1, 5, 6 and default: solid block below only (x,y-1,z). 4: (x,y,z),(x,y+1,z) air (no ground).
  - 3: solid below and 9 air cells (radar, other slice).
  - Quirk kept: canBePlacedAt is also called by d() with the tile's ForgeDirection ordinal (2..5), not the yaw index 0..3. So for SOUTH (3) and
    EAST (5) and WEST (4) the re-check reads the Z layout. Name it in the port: the re-check uses the stored facing, as the Java does.
- Right click and wrench: onMachineActivated. If the held item is ItLeiSheZhiBiao or ItLeiDaQiang it returns false (the tool acts instead).
  Else the tile's onActivated (IBlockActivate) runs; a non-IBlockActivate tile returns false. onUseWrench is the same call: the wrench does not rotate.
- Redstone: neighbour change and placement call isBeingPowered: a tile that is IRedstoneReceptor gets onPowerOn when the block is powered
  (world.B) and onPowerOff otherwise. Strong power (c) and indirect power (b) come from IRedstoneProvider tiles only (none in this slice).
  The block is opaque (i() true).
- Break (a(world,x,y,z,id,meta)): drop the item (above) with the same damage mapping, then onDestroy for IMultiBlock tiles, then super.
  The block itself drops 0 items (quantity a(Random) returns 0).
- createNewTileEntity(meta): reflection on JiQi.get(meta).tileEntity; null for an unknown meta (fixed: no exception, empty tile).
- Creative list: 13 items, damage 0..12.

### Launchers: platform
Tile TFaSheDi (name "Launcher Platform"), block tiers t1..t3 = tier 0..2 (items 0..2). Implements IRotatable, ITier, IMultiBlock, ISidedInventory.
- Facing: orientation byte, default 3 (SOUTH). Facing 2 or 3 gives the X layout, else the Z layout (below).
- Multiblock 3x3 (onCreate, base at (x,y,z)): 7 cells counting the base. X layout (facing 2/3): (x+-1, y..y+2, z) plus base. Z layout:
  (x, y..y+2, z+-1) plus base. Stored cells are BJiQi-level MB cells with setMainBlock(base). onDestroy clears all 7 cells (base included)
  and removes the missile in flight (eDaoDan.x()).
- Support frame: found each tick (g) on the four horizontal sides (orientation indices 2..5) as TFaSheJia; if none, it looks again. When the
  frame is gone (r()) the link is cleared. The frame is the only thing that changes accuracy.
- Inventory: 1 slot (slot 0), stack limit 1 (c() returns 1). Slot accepts ItDaoDan and ItTeBieDaoDan only (GUI SlotSpecific). The same
  rule applies on every side: start 0, size 1 for every ForgeDirection (automation sees slot 0 on all six sides).
- Missile sync (setMissile, server, every tick): if slot 0 holds ItDaoDan or ItTeBieDaoDan, haoMa = its damage (ItTeBieDaoDan with damage >0
  adds 100), unless ZhuYaoZhaPin.shiBaoHu(world, platform, DAO_DAN, haoMa) protects it. If there is no missile in flight, spawn EDaoDan at
  (x+0.5, y+2, z+0.5) and add it to the world, then return. If one exists with the same haoMa, keep it. Otherwise remove it, set null.
- launchMissile(target, gaoDu): inaccuracy = frame.getInaccuracy() if a frame is linked, else 30; times Math.random(); negated when
  Math.random() > 0.5. target.x += inaccuracy; target.z += inaccuracy (the same value; target.y unchanged). Slot 0 gives one item
  (a(0,1)). eDaoDan.faShe(target, gaoDu), then eDaoDan = null.
- Range (isInRange(target), used by the control panel): target not null and not too close and not too far.
  - Too close (shiTaiJin): horizontal distance from (x,z) to (target.x,target.z) < 10 blocks.
  - Too far (shiTaiYuan): tier 0: distance >= DAO_DAN_ZUI_YUAN/10; tier 1: >= DAO_DAN_ZUI_YUAN/5; tier 2: >= DAO_DAN_ZUI_YUAN
    (integer division for tier 0 and 1 as the Java has it). DAO_DAN_ZUI_YUAN is a ZhuYao constant, not read here: "not found in these methods".
- Right click: if the player holds a missile and slot 0 is empty and the stack is not a special missile with damage 0, it is inserted
  (the hand stack goes in, the hand is cleared). Otherwise the GUI opens (id 7). Returns true.
- NBT: tier, facing (orientation), Items list. The launcher has no energy.

### Launchers: support frame
Tile TFaSheJia (block tiers t1..t3 = tier 0..2, items 6..8). Implements ITier, IMultiBlock, IRotatable. Not ticking (canUpdate false).
- Inaccuracy by tier (getInaccuracy): tier 0 -> 15 blocks, tier 1 -> 7, tier 2 -> 0.
- Placement (metadata 2 rule): solid block below and (x,y..y+2,z) air.
- Multiblock: onCreate sets two MB cells above it: (x,y+1,z) and (x,y+2,z) (3 tall in total). onDestroy clears (x,y,z), (x,y+1,z), (x,y+2,z).
- Right click returns false (no GUI). No inventory, no energy, no redstone.
- Facing: orientation (default 3), setDirection/getDirection as ForgeDirection.

### Launchers: control panel
Tile TFaSheShiMuo extends TFaSheQi (the shared launcher base: target, frequency, computer peripheral). Name "Launcher Control Panel".
Block tiers t1..t3 = tier 0..2 (items 3..5). Implements IBlockActivate, IPacketReceiver, ITier, IRotatable, IRedstoneReceptor (via base).
- Link: each tick, when not linked, scan the four horizontal sides for TFaSheDi and link it (fangXiang = side index). When the link is invalid,
  it is cleared (fixed: a dead link no longer keeps a stale reference).
- Redstone: onPowerOn sets isPowered; in the tick, if isPowered, it is cleared and launch() runs. onPowerOff clears it. A pulse launches once.
- Target: default (x, 0, z) for a traditional launcher. Packet 2 sets the target; y is forced to 0 when tier < 2.
- Detonation (gaoDu, "Lock Height" in the GUI): short, default 3, clamped to [3, 99] by packet 3.
- canLaunch(): linked base, not disabled, base.eDaoDan != null, joules >= getMaxJoules(), base.isInRange(target).
- launch(): if canLaunch: joules set to 0, base.launchMissile(target.clone(), gaoDu).
- Energy (IC2 storage, TIC2Storable; 40 J per EU, UniversalElectricity IC2_RATIO):
  - t1 tier 0: max 400000 J (10000 EU), voltage 120 V.
  - t2 tier 1: max 60000 J (1500 EU), voltage 240 V. Quirk kept: smaller than t1.
  - t3 tier 2: max 800000 J (20000 EU), voltage 480 V.
- getStatus (text, first match): Disabled; Not connected!; Insufficient electricity! (joules < max); Missile silo is empty!; Target is invalid!
  (target null); Target too close! (base.shiTaiJin); Target too far! (base.shiTaiYuan); else Ready to launch! (green).
- Viewers: yongZhe counts open GUIs (packet -1, true adds one, false removes). While viewers > 0 every 3 ticks it sends the energy packet
  (joules, disabled ticks, target) to clients within 15 blocks; every 600 ticks it sends a block update.
- Packets: ID 0 sets facing, tier, frequency, gaoDu (server and client). ID 1 sets frequency (server only). ID 2 sets target (server only),
  y zeroed below tier 2. ID 3 sets gaoDu (server only, clamped 3..99). ID 3 on the client sets joules, disabled ticks and target.
- GUI (GFaSheShiMuo, no container, no slots): texture gui_empty.png; title "Launcher Control Panel" drawn at (30,6); text "Missile Target" (12,25);
  "X-Coord:" (25,40), "Z-Coord:" (25,55); text fields 45x12 at x=110: X y=37 (6 chars), Z y=52 (6 chars), Y y=67 (2 chars, tier>=1),
  gaoDu y=82 (2 chars, tier>=1, label "Lock Height:" at (12,83)), frequency y=97 (4 chars, tier>=2, label "Frequency:" at (12,98)).
  "Detonation Height:" label at (12,68) is shown with the Y field (tier>=1). Lines: "Inaccuracy: N blocks" (12,113), "Status: ..." (12,125),
  "Voltage: Nv" (12,137), joules/max joules in ElectricInfo short form (12,150). The GUI size is not in the read methods: "not found".
  Field values refresh each tick unless the field has focus.
- NBT: frequency and target (TFaSheQi), tier, facing, gaoDu, disabled ticks.

### Launchers: cruise launcher
Tile TXiaoFaSheQi extends TFaSheQi (launcher type CRUISE, aim target default = own position). Block XiaoFaSheQi, metadata 5, item 11 (one
item, not ITier, so no tier). Implements IBlockActivate, IPacketReceiver, ISidedInventory, redstone receptor (onPowerOn/Off).
- Slots: slot 0 missile (SlotSpecific: ItDaoDan only, stack 1) at (151,23); slot 1 battery (SlotElectricItem) at (151,47). Player inventory
  3x9 at (8+x*18, 84+y*18), hotbar at (8, 142). Shift-click: from slot 0 or 1 to the player (slots 2..37). From the player: a missile goes to
  slot 0 if it fits, else a battery to slot 1 (IItemElectric) if it fits, else nothing.
- Sided inventory: start 0, size 1 for every side: automation sees the missile slot only; the battery is not exposed.
- Energy: max 800000 J (20000 EU) fixed (getMaxJoules). Voltage: not overridden in these classes, the base default applies ("not found").
- Battery charge (g, each tick when not disabled): if slot 1 holds IItemElectric that can produce electricity, it gives
  min(item max J * 0.01, request watts) to the store (onUse), and the store receives received watts / voltage at voltage.
- Missile (setMissile, server, each tick): slot 0 holds ItDaoDan (item id check), haoMa = damage. If not protected by shiBaoHu: no missile in
  flight and DaoDan.list[haoMa] isCruise() and tier <= 3 -> spawn EDaoDan at (x+0.5, y+0.2, z+0.5) and add it. If one exists with the same
  haoMa, its y is set to y+0.2. Otherwise remove it and set null. Fixed: DaoDan.list[haoMa] null is treated as no missile (the Java throws).
- canLaunch(): eDaoDan != null, slot 0 not null, missile = DaoDan.list[damage] non-null, item id ItDaoDan, missile.isCruise(), tier <= 3,
  joules >= max, and not isTooClose(target) (horizontal distance from (x,z) < 8 blocks).
- launch(): if canLaunch: slot 0 gives one (a(0,1)), joules set 0, eDaoDan.faShe(target), eDaoDan = null.
- Redstone: onPowerOn sets isPowered; the tick calls launch() and clears it.
- Aim (each tick, rotationYaw/Pitch ease 10% toward the target): yaw = atan2(target.z - (z+0.5), target.x - (x+0.5)) in degrees;
  pitch = atan((target.y - (y+0.5)) / horizontal distance) in degrees. Quirk kept: distance 0 gives infinity/NaN as the Java does.
- Status (getStatus, no too-close check, so "Ready!" can show while canLaunch refuses): Disabled; No Power! (joules < max); Silo Empty!
  (eDaoDan null); Invalid Target! (target null); else Ready! (green).
- Viewers: l_ (open) and f (close) change yongZhe; while viewers > 0 every 3 ticks a block update.
- Packets: ID 0 sets joules, frequency, disabled ticks, target (client sync). ID 1 sets frequency (server). ID 2 sets target (server).
- Insert from hand (onActivated): if the held item is a cruise-capable missile (cruise, tier <= 3) and slot 0 is empty, the hand stack goes in
  and the hand is cleared. Otherwise GUI id 1 opens. Returns true.
- GUI (GXiaoFaSheQi, container CXiaoFaSheQi): title "Cruise Launcher" (52,6); "X:" (8,23), "Y:" (8,39), "Z:" (8,54); text fields 35x12:
  X at (20,21), Y at (20,37), Z at (20,52) (6 chars each); "Frequency:" label (70,20), frequency field at (70,33) (4 chars).
  Status text (70,50), voltage "Nv" (70,60), joules/max (70,70). Inventory label at (8, ySize-96+2). Texture gui_cruise_launcher.png.
  Field values refresh each tick unless focused. ySize and xSize: not in the read methods ("not found").
- NBT: joules, frequency, target (TFaSheQi), Items list (2 slots), disabled ticks.
- DECISION (battery): the port takes what the battery itself gives per tick (IC2's own transfer limit, 100 EU of 10000 for the plain battery, the same 1%).

### Launchers: registry
Class FaSheQiGuanLi (static, no tile). A list of live TFaSheQi, no frequency index (the Java has no index by frequency; the frequency is a
field on each launcher). Used to find launchers in an area.
- jiaFaSheQi(launcher): purge, then add if not already listed.
- naFaSheQiInArea(min, max): purge, then return launchers with min.x < l < max.x and min.y < n < max.y (strict; l = x, n = z).
- getFaSheQi(): purge, then return the list.
- qingLiFaSheQi(): remove null entries and launchers whose tile is invalid (r()). Quirk: the Java removes by index while it iterates, so it
  skips the next entry. Fixed in the port: purge every invalid entry in one pass (the skip is a desync, not a rule).
- Frequency lookup: the frequency comparison, if any, is in the frequency slice (contraption-disrupter-logic owns frequency.rs). "not found" here.

### Launchers: computer peripheral
TFaSheQi implements IPeripheral (shared by platform-less launchers: the control panel and the cruise launcher). Type name "RustBMLauncher"; methods launch, getTarget, setTarget, canLaunch, setFrequency, getFrequency, getMissile:
0 launch() (no return); 1 getTarget() -> x, y, z; 2 setTarget(x, y, z) (doubles; null args ignored; bad args throw "Target Parameter is Invalid.");
3 canLaunch() -> bool; 4 setFrequency(f) (clamped to -32768..32767 as short; bad args throw "Frequency Parameter is Invalid.");
5 getFrequency() -> f; 6 getMissile() -> missile name (an()) or nil. Unknown: "Invalid RustBM Launcher Function.".
canAttachToSide is true for every side; attach and detach do nothing.
- DECISION (peripheral): too few arguments count as nil (ignored); a target is rounded down to whole blocks; launch() fires on the next tick; a wrong method number cannot occur (ComputerCraft refuses unknown names).

### Launchers: screens
The GUI methods belong to the three launcher screens (client only). Their numbers are in the sections above: platform GUI (GFaSheDi,
container CFaShiDi), control panel (GFaSheShiMuo, no container), cruise launcher (GXiaoFaSheQi, container CXiaoFaSheQi).
- Platform GUI: title "Launcher Platform" (48,6) (the tile name); "Place Missile" label (63,28); player inventory label (8, ySize-96+2);
  texture gui_launcher.png. Slot 0 at (84,47) (SlotSpecific: ItDaoDan or ItTeBieDaoDan). Player 3x9 at (8,84), hotbar (8,142).
  Shift-click (CFaShiDi.b): from slot 0 to the player (slots 3..37); from the player into slot 0 (stack limit 1). Size: "not found".
- Control panel GUI: section "Launchers: control panel"; no container.
- Cruise GUI: section "Launchers: cruise launcher"; container shift-click (CXiaoFaSheQi.b): from slots 0..1 to the player (2..37); from the
  player to slot 0 if it fits, else slot 1 if it fits; from slot 0 or 1 back to the player.
- Redraw only on the client; the tile sync packets are in the sections above.

### Launchers: machine block bounds
Shared with the other machine sections: the item sizes stay one per damage value; BJiQi does not set a stack size in the read methods
(stack size "not found"). The machine block is one BJiQi block for all 7 kinds (13 items).

### missiles

# Missiles (slice of rustbm part "missiles")

Java: rustbm/zhapin/daodan/ (EDaoDan, DaoDan, DFanDan, DFenZhiDan, DYuanZiFenZhiDan, DZhuiZhong, ItDaoDan, ItTeBieDaoDan),
rustbm/zhapin/dianqi/ItFaSheQi.java (hand-held rocket launcher), rustbm/zhapin/dianqi/ItJieJa.java (defuser),
rustbm/zhapin/render/RDaoDan.java, RItDaoDan.java, RItFaSheQi.java, rustbm/zhapin/ZhuYaoZhaPin.java (registration, protection).
Vanilla names (1.4.7 obfuscated): lq Entity, yc World, in WorldServer, qx EntityPlayer, ur ItemStack, up Item, bq NBTTagCompound,
aoe AxisAlignedBB, amq Block, akx BlockFluid, px EntityItem, pz EntityTNTPrimed, vs EnumAction.
Entity fields: t,u,v posX/Y/Z; w,x,y motionX/Y/Z; z rotationYaw; A rotationPitch; B,C prevRotationYaw/Pitch; H isCollided;
Y noClip; T,U,V lastTickPos; ai,ak chunkCoordX/Z; p worldObj; ag dataWatcher; k entityId; l renderDistanceWeight; af isImmuneToFire;
al ignoreFrustumCheck. World: I isRemote; t rand; e(int,int) getChunkFromChunkCoords; a(int,int,int) getBlockId;
a(Entity,double,double,double,float,boolean) newExplosion; a(Entity,String,float,float) playSoundAtEntity;
a(String,double x6) spawnParticle; d(Entity) spawnEntityInWorld; a(Class,AABB,Entity) findNearestEntityWithinAABB;
in.a(int) getEntityByID. Entity methods: d(double,double,double) moveEntity; b(double,double,double) setPosition; b(float,float)
setRotation; a(float,float) setSize; x() setDead; j_() onUpdate; L() canBeCollidedWith; R() getShadowSize; g(Entity) getCollisionBox.

Overview: ZhaPin.DaoDan is one class per missile id: each ZhaPin kind (22 of them, ids 0..21) creates its own DaoDan with the same
id in its constructor, and the four specials are DaoDan static fields with ids 101..104 (DFanDan, DFenZhiDan, DYuanZiFenZhiDan, DZhuiZhong). The
entity EDaoDan (one class) flies every kind; DaoDan.list[haoMa] supplies the kind's behaviour (flight hook, explosion, interact).
haoMa == 0 is the "condensed" kind but its explosion branch is the plain path (see quirks).

### Missiles: overview and item ids

- Entity "missile": class EDaoDan, registered in ZhuYaoZhaPin.load as mod entity id 51, name "RustBMMissile", tracking range 100,
  update frequency 1, velocity updates true. Global id registered as "RustBMMissile".
- Items (ZhuYaoZhaPin.preInit, config ids): itDaoDan = ItDaoDan, config "ItemID4" default 3903, icon index 32;
  itTeBieDaoDan = ItTeBieDaoDan, "ItemID5" default 3904, icon index 32; itFaSheQi (hand-held rocket launcher) "ItemID12" default 3911;
  itJieJa (defuser) "ItemID6" default 3905, icon index 5. Note: itChe (minecart) "ItemID15" also defaults to 3911 (config clash).
- Kind missile items: ItDaoDan meta 0..21 = ZhaPin kind id (22 items). Special items: ItTeBieDaoDan meta 0 = missile_module,
  1..4 = anti_ballistic (DaoDan 101), cluster (102), nuclear_cluster (103), homing (104). Missile item stack size 1, subtypes yes,
  creative tab RustBMTab, texture file items.png.
- Kind list (meta = haoMa = ZhaPin id, render texture = RDaoDan.models index): 0 condensed (MissileConventional), 1 shrapnel
  (MissileShrapnel), 2 incendiary (MissileIncendiary), 3 chemical (MissileChemical), 4 anvil (MissileAnvil), 5 repulsive
  (MissileRepulsive), 6 attractive (MissileAttractive), 7 fragmentation (MissileFragmentation), 8 contagious (MissileContagious),
  9 sonic (MissileSonic), 10 breaching (MissileBreaching), 11 rejuvenation (MissileRejuvenation), 12 thermobaric (MissileIon),
  13 nuclear (MissileNuclear), 14 emp (MissileEMP), 15 exothermic (MissileConflagration), 16 endothermic (MissileEndothermic),
  17 anti_gravitational (MissileAntiGravity), 18 ender (MissileEnder), 19 hypersonic (MissileHypersonic), 20 antimatter
  (MissileAntimatter), 21 red_matter (MissileRedMatter).
- Specials: anti_ballistic (DFanDan, id 101, tier 2, texture MissileAntiBallistic), cluster (DFenZhiDan, 102, tier 2,
  MissileCluster), nuclear_cluster (DYuanZiFenZhiDan, 103, tier 2, texture index 2 = MissileCluster), homing (DZhuiZhong, 104,
  tier 1, MissileHoming). Kind tiers come from the ZhaPin kind (blasts/carriers slice).
- Recipes (registry slice): missile = module + kind explosive (shapeless, per kind 0..21); module = 'Fuel' or 'Oil' container
  item + steel + basic circuit (liquid lookup at load); module meta 1..4 from module + explosive / cluster / nuclear / homing parts.

### Missiles: entity EDaoDan

- Class EDaoDan extends lq (Entity), implements IMissileLockable, IExplosiveContainer, IEntityAdditionalSpawnData, IMissile.
- Hitbox: setSize(1.0, 1.0) in the constructor; renderDistanceWeight l = 2.0; isImmuneToFire true; ignoreFrustumCheck true.
  R() shadow size 1.0; L() canBeCollidedWith true.
- Enum XingShi { DAO_DAN (ballistic), XIAO_DAN (cruise/terminal dive), HUO_JIAN (hand-held straight) }.
- Fields and defaults: haoMa 0; tianGao 200; baoHuShiJian 20 (protection ticks, 10 for hand-held); feiXingTick -1 (not launched);
  qiFeiGaoDu 3.0 (climb height left); daoDanGaoDu 2.0 (smoke distance); JIA_KUAI_SU_DU 0.012F (climb constant);
  genZongE -1 (homing target entity id); daoDanCount 0; xiaoDanMotion new Vector3(); lockedTarget null; chunkTicket null.
- Constructors: (World) for loading from NBT and spawn sync; (World, Vector3 diDian, Vector3 faSheQiDiDian, int haoMa) sets kaiShi, faSheQi and sets position
  and rotation pitch 90; (World, int haoMa, Vector3 diDian, float yaw, float pitch) sets xingShi HUO_JIAN, baoHuShiJian 10,
  faSheQi = kaiShi = diDian, position and rotation (yaw, pitch).
- DataWatcher: entityInit adds int slot 16 = -1 (flight tick, synced to clients) and requests a forced-chunk ticket (below).
- getExplosiveType returns ZhaPin.list[haoMa]; canLock() = feiXingTick > 0; getTicksInAir = feiXingTick.
- Display name an(): "rustbm.missile.<kind name>.name" for kinds, "rustbm.missile.<DaoDan name>.name" for haoMa > 100.

### Missiles: launch and arc formulas

faShe(muBiao) (launch, server or client call from launcher):
1. kaiShi = (t, u, v) current position; muBiao = target; baoZhaGaoDu = (int) muBiao.y (see impact quirk).
2. xXiangCha = muBiao.x - kaiShi.x; yXiangCha = muBiao.y - kaiShi.y; zXiangCha = muBiao.z - kaiShi.z.
3. diShangJuLi = horizontal distance from kaiShi.xz to muBiao.xz.
4. tianGao = 160 + (int)(diShangJuLi * 3.0).
5. feiXingShiJian (flight ticks) = max(100.0, 2.0 * diShangJuLi) as float.
6. jiaSu = tianGao * 2.0F / (feiXingShiJian * feiXingShiJian)  (gravity per tick).
7. feiXingTick = 0.
8. world.playSoundAtEntity(this, "rustbm.missilelaunch", 4.0F, (1.0F + (rand.nextFloat() - rand.nextFloat()) * 0.2F) * 0.7F)
   (left random first, then right).
9. RadarRegistry.register(this); FMLLog fine line (no effect).
faShe(muBiao, qiFeiGaoDu): sets qiFeiGaoDu, then faShe(muBiao).

Pending cruise setup (feiXingTick < 0, xingShi XIAO_DAN, claimed by a TXiaoFaSheQi each tick): noClip Y = true;
xXiangCha = target.x - kaiShi.x (same for y, z); diShangJuLi = horizontal distance kaiShi to target;
tianGao = 150 + (int)(diShangJuLi * 1.8); feiXingShiJian = max(100.0, 2.4 * diShangJuLi); jiaSu = tianGao * 2.0F / (T*T);
motionX w = xXiangCha / (T * 0.6); motionY x = yXiangCha / (T * 0.6); motionZ y = zXiangCha / (T * 0.6);
pitch target = atan(x / sqrt(w*w + y*y)) in degrees; yaw target = atan2(w, y) in degrees; rotation moves 10% toward each
target per tick (skipped when equal).

Ballistic motion after the climb: see "ballistic flight".

### Missiles: ballistic flight

Every tick (EDaoDan.j_), in this order:
1. If DaoDan protection says the spot is banned (ZhuYaoZhaPin.shiBaoHu with DAO_DAN and haoMa; server only): if feiXingTick >= 0
   drop the missile as an item (dropMissileAsItem); then setDead. No explosion.
2. Else if setNormalExplode: normalExplode(). Else if setExplode: explode(). (Both flags set by contact, see impact.)
3. Else: sync flight tick (client reads dataWatcher slot 16; server writes it); updateLoadChunk(ai, ak); then:
   a. feiXingTick < 0 (pending): see launch pending rules below.
   b. feiXingTick >= 0 (flying): RadarRegistry.register(this) on both sides; server-only motion below.
4. Both sides at the end: T,U,V (last pos) = t,u,v; spawnMissileSmoke (client only); baoHuShiJian -= 1; feiXingTick += 1.
   Then super.j_() (Entity.onUpdate).

Pending (feiXingTick < 0):
- If xingShi != HUO_JIAN: faSheQi null -> setDead. Tile at (int) faSheQi x,y,z null -> setDead. Tile invalid (r()) -> setDead.
  Tile TFaSheDi (platform) with eDaoDan null -> it takes this missile (eDaoDan = this). Tile TXiaoFaSheQi (cruise launcher) with
  eDaoDan null -> takes it, xingShi = XIAO_DAN, then the cruise setup above. Any other case: waits.
- HUO_JIAN waits for nothing: the hand-held launch already set feiXingTick 0.

Flying, server only, DAO_DAN (ballistic):
- Climb while qiFeiGaoDu > 0: motionY x = 0.012F * feiXingTick * (feiXingTick / 2) (integer division of the tick count);
  qiFeiGaoDu -= x; motionX w = 0; motionZ y = 0; moveEntity(w, x, y). When qiFeiGaoDu <= 0 after that subtraction:
  x = jiaSu * (feiXingShiJian / 2.0F); w = xXiangCha / feiXingShiJian; y = zXiangCha / feiXingShiJian (applies next tick).
- Ballistic (qiFeiGaoDu <= 0 at tick start): x -= jiaSu (gravity); pitch A = atan(x / sqrt(w*w + y*y)) degrees;
  yaw z = atan2(w, y) degrees; DaoDan.list[haoMa].onTickFlight(this); moveEntity(w, x, y);
  if H (isCollided) -> explode(). Then if baoZhaGaoDu > 0 and x < 0: blockId at (int)t, (int)u - baoZhaGaoDu, (int)v;
  if > 0: baoZhaGaoDu = 0 and explode().

Note the climb branch does not call onTickFlight; the ballistic branch does, each tick after gravity.

### Missiles: cruise and hand-held flight

For xingShi XIAO_DAN or HUO_JIAN (server only, flying):
- On the first flight tick (feiXingTick == 0): xiaoDanMotion = (xXiangCha, yXiangCha, zXiangCha) / (feiXingShiJian * 0.3).
- motionX w, motionY x, motionZ y = xiaoDanMotion; pitch A and yaw z as above; DaoDan.list[haoMa].onTickFlight(this);
  block = Block.blocksList[world.getBlockId(t, u, v)] (may be null for air).
- Explode and return when baoHuShiJian <= 0 and (block != null and not BlockFluid, or u > 1000.0, or H,
  or feiXingTick > 20000, or motion is exactly zero).
- Else moveEntity(w, x, y). No gravity.
- Cruise (TXiaoFaSheQi) missile: noClip true; terminal motion from the launcher's target.
- Hand-held: launched by ItFaSheQi (below); HUO_JIAN flies in a straight line with the same rules.

### Missiles: impact, collision and protection

- explode(): once per missile (zhengZaiBaoZha). haoMa == 0: server only world.newExplosion(this, t, u, v, 5.0F, true)
  (the plain path; ZhaPin kind 0's own effect is not called). haoMa != 0: DaoDan.list[haoMa].onExplode(this), which by default
  is ZhaPin.createBaoZha(world, pos, missile, haoMa) (blast slices); anti-ballistic, cluster, nuclear cluster and homing call
  newExplosion(this, t, u, v, 6.0F, true) instead. Then the log lines and x() (remove). Exceptions are caught and printed.
  The haoMa != 0 branch has no isRemote guard in the Java.
- normalExplode(): once, server only newExplosion(this, t, u, v, 5.0F, true), then remove.
- Contact: g(Entity other) runs on contact (vanilla collision-box hook, returns null so no box). If the other is not an
  EntityItem and baoHuShiJian <= 0: if other is EDaoDan -> other.setNormalExplode(); this.setExplode(). Explosion happens on the
  next tick in j_. Missiles hitting missiles therefore blow each other up (the other one plain-explodes).
- Ground hit: H (isCollided) while ballistic or cruise explodes (cruise also needs protection to be over).
- Protection (defusing): the only path against a missile. ZhuYaoZhaPin.shiBaoHu(world, pos, DAO_DAN, haoMa): true when the
  ModFlags global ban is set at the spot, the missile ban flag (RustBMFlags.FLAG_BAN_MISSILE) is "true", or the kind's own flag
  ("ban_<kind>") is "true". A banned missile in flight is dropped as an item (dropMissileAsItem); a pending one is just removed.
- dropMissileAsItem(): server only, not while exploding; item = ItDaoDan meta haoMa (haoMa < 100) or ItTeBieDaoDan meta haoMa-100;
  EntityItem at the missile position, velocity x,z gaussian * 0.05, y gaussian * 0.05 + 0.2; then remove.
- The defuser (ItJieJa) does not touch EDaoDan (see defuser section).

### Missiles: chunk loading

- ticket: entityInit requests ForgeChunkManager ticket (ZhuYaoZhaPin.instance, world, Type.ENTITY) and daoDanInit(ticket) binds
  it and force-loads the chunk (ai, ak) (only when the ticket is not null).
- updateLoadChunk(newChunkX, newChunkZ) each tick on the server when ZhuYao.ZAI_KUAI (config "Allow Chunk Loading", default true)
  and a ticket exists: world.getChunkFromChunkCoords (yc.e) for the 5x5 square around the chunk (x, z in -2..2), then
  ForgeChunkManager.forceChunk for the 3x3 square (x, z in -1..1).
- Ticket released in x() (remove). Forced-chunk callback ticketsLoaded re-binds each reloaded missile via daoDanInit.
- Note: updateLoadChunk loads the 5x5 area (generating it if needed), not only the forced 3x3.

### Missiles: sound and smoke

- "rustbm.missilelaunch": volume 4.0F, pitch (1.0F + (rand - rand) * 0.2F) * 0.7F, at the launch call (server).
- "rustbm.targetlocked": volume 5.0F, pitch 0.9F, when an anti-ballistic missile locks a target (server).
- Client only, every tick: spawnMissileSmoke: distance = -daoDanGaoDu - 0.2 = -2.2; delta.y = sin(pitch) * distance;
  dH = cos(pitch) * distance; delta.x = sin(yaw) * dH; delta.z = cos(yaw) * dH; particle "smoke" (ParticleSpawner) and
  vanilla "flame" at position + delta.

### Missiles: what is saved

- NBT write (b(NBTTagCompound)): kaiShi (always), muBiao (if not null), faSheQi (if not null), jiaSu, haoMa, baoZhaGaoDu,
  feiXingTick, qiFeiGaoDu, xingShi (ordinal).
- NBT read (a(NBTTagCompound)): kaiShi, muBiao, faSheQi (Vector3 from NBT), jiaSu, baoZhaGaoDu, haoMa, feiXingTick, qiFeiGaoDu, xingShi.
- Not saved: motion w,x,y, xXiangCha/yXiangCha/zXiangCha, feiXingShiJian, tianGao, daoDanCount, genZongE, lockedTarget,
  didTargetLockBefore, setExplode, setNormalExplode, xiaoDanMotion, baoHuShiJian, chunkTicket (rebinds on load).
- Spawn data (IEntityAdditionalSpawnData): writes haoMa (int), xingShi ordinal (int), kaiShi x,y,z and faSheQi x,y,z (doubles).
  Read builds kaiShi and faSheQi. muBiao and feiXingTick are not sent (the flight tick uses the watcher).

### Missiles: kind missile items

- ItDaoDan(id, texture 32): setMaxStackSize 1; setHasSubtypes; creative tab RustBMTab; items.png. getMetadata returns the damage.
- getName: "rustbm.missile." + ZhaPin.list[meta].getName() (blasts slice name) for meta < ZhaPin.list.length.
- creative list adds meta 0..21 (22 items).
- Hand-held and launcher stacks compare items by itemID (cj) and meta.
- Kinds 0..21 are 22 items: condensed_missile, shrapnel_missile, incendiary_missile, chemical_missile, anvil_missile,
  repulsive_missile, attractive_missile, fragmentation_missile, contagious_missile, sonic_missile, breaching_missile,
  rejuvenation_missile, thermobaric_missile, nuclear_missile, emp_missile, exothermic_missile, endothermic_missile,
  anti_gravitational_missile, ender_missile, hypersonic_missile, antimatter_missile, red_matter_missile.

### Missiles: module, special items

- ItTeBieDaoDan(id, 32) extends ItDaoDan; getName: meta 0 -> "rustbm.missile.missileModule", meta j -> "rustbm.missile." + DaoDan
  list[j+100] name. Creative list meta 0..4 (5 items).
- missile_module (meta 0): no entity. Used as the first ingredient of every missile recipe; renders as a plain item.
- anti_ballistic_missile (meta 1 = id 101), cluster_missile (meta 2 = 102), nuclear_cluster_missile (meta 3 = 103),
  homing_missile (meta 4 = 104): each dropMissileAsItem and launchers use haoMa = meta + 100.
- Meta j > 0 items render as specialModels[j - 1]: anti-ballistic model index 0, cluster 1, nuclear cluster 2 (MissileCluster
  texture), homing 3.

### Missiles: rocket launcher

- ItFaSheQi (item "rocket_launcher"): extends ItIC2ElectricItem; max joules 100000.0, voltage 25.0; one shot costs 5000.0 J
  (YONG_DIAN_LIANG 5000 is the same constant). Constructed with no icon index and unlocalized name "launcher"; creative tab RustBMTab.
- Use action b_ = EnumAction.bow (cosmetic pose; the launch happens on the right-click call a(ItemStack, World, Player)).
- Rule (server only, joules >= 5000): scan the player inventory in slot order. First stack whose itemID is itDaoDan and meta < 13
  (kinds 0..12; nuclear (13) and up are skipped, and so are the specials) and ZhaPin.list[meta] not null is used.
  shiBaoHu check first: when banned, player gets "Region being is protected." and the scan continues to the next slot.
- Launch: diDian = player pos + (0, 0.5, 0); kan = player look vector (1.0 partial); kaiShi = diDian + kan * 2.0;
  muBiao = diDian + kan * 100.0; new EDaoDan(world, zhaPin.getID(), kaiShi, player yaw z, player pitch A); world.spawnEntityInWorld;
  faShe(muBiao). The missile stack is removed from the inventory unless the player is in creative (capabilities.isCreativeMode).
  onUse(5000.0, stack) draws the energy. Returns the stack.
- Render (RItFaSheQi): model MShouFaSheQi, texture "RocketLauncher.png". Inventory: translate (0, 1.5, 0), rot Z 180,
  scale (0.8, 1.0, 0.8), translate (0, 0.3, 0). Equipped in first person by its own holder: translate (0, 2.0, 0), rot Z 180,
  rot Y 20. Equipped in third person or by others: translate (0, -0.2, 1.0), rot Y -120. Else: no offset.

### Missiles: defuser

- ItJieJa (item "defuser"): extends ItIC2ElectricItem; max joules 80000.0, voltage 20.0; uses 2000.0 J per use; icon index 5.
- onLeftClickEntity: needs more than 2000.0 J (else "Defuser out of electricity!" and false).
  EZhaDan (lit explosive): server drops the explosive block item (bZhaDan meta = haoMa) with gaussian velocity and removes it.
  pz (EntityTNTPrimed): server drops a TNT block item and removes it. EChe (minecart): setPrimed(false), setFuse(-1).
  Missiles are not defused by it (EDaoDan is not handled). Missiles are only stopped by protection.
- Any entity clicked with more than 2000.0 J is charged 2000.0 J and the click returns true, even when no branch handles it
  (a missile is charged and nothing happens).

### Missiles: anti-ballistic

- DFanDan (id 101, tier 2, isCruise false, ABMRange 30). Behaviour: onTickFlight.
- With lockedTarget set: if the target is an EDaoDan that is already detonating (zhengZaiBaoZha) -> explode self and return.
  Else aim: guJi = target.guJi(4) (predicted spot 4 ticks ahead); motionX w = (gx - t) * 0.3; motionY x = (gy - u) * 0.3;
  motionZ y = (gz - v) * 0.3.
- Without lock: bounds = AABB of +-30 around (t, u, v); nearest = world.findNearestEntityWithinAABB(EDaoDan.class, bounds, missile).
  If nearest is IMissileLockable: if canLock() (feiXingTick > 0) -> lockedTarget = nearest, didTargetLockBefore = true,
  sound "rustbm.targetlocked" 5.0F pitch 0.9F. Nothing else this tick.
  Else (none, or not lockable): w = xXiangCha / feiXingShiJian; y = zXiangCha / feiXingShiJian (steer horizontal toward the
  original target); if didTargetLockBefore -> explode().
- onExplode: newExplosion(this, t, u, v, 6.0F, true) (no ZhaPin effect).

### Missiles: cluster

- DFenZhiDan (id 102, tier 2, isCruise false, MAX_CLUSTER 12). onTickFlight: only while x < -0.5 (falling faster than 0.5).
- If daoDanCount < 12: server spawns a child EDaoDan(world, pos, pos, 0) (kind 0), xingShi XIAO_DAN, baoHuShiJian 20;
  child.faShe(muBiao + (c - 6) * random * 6.0 per axis) where c = daoDanCount; world.spawnEntityInWorld(child).
  Then parent baoHuShiJian = 20; daoDanCount += 1.
- Else (12 children done): parent setDead silently (no blast).
- onExplode: newExplosion(this, t, u, v, 6.0F, true).
- Children explode as kind 0: plain 5.0 blast (see impact).

### Missiles: nuclear cluster

- DYuanZiFenZhiDan (id 103, tier 2, isCruise false, MAX_CLUSTER 4, extends DFenZhiDan). onTickFlight: only while x < -0.5.
- If daoDanCount < 4: server spawns child EDaoDan(world, pos, pos, ZhaPin.yuanZi.getID()) (nuclear kind) before faShe;
  child xingShi XIAO_DAN, baoHuShiJian 20; faShe(muBiao + (c - 2) * random * 30.0 per axis); parent baoHuShiJian = 20; count += 1.
- Else parent setDead silently.
- onExplode inherited from DFenZhiDan: newExplosion 6.0F.
- Texture: specialModels[2] (index 2 = MissileCluster), so it draws the cluster model.

### Missiles: homing

- DZhuiZhong (id 104, tier 1, isCruise false). Targeting by tracker:
  onInteract(missile, player): when feiXingTick <= 0, server, held item is ItGenZongQi (tracker) and
  ItGenZongQi.getTrackingEntity(world, held) != null and different from genZongE: genZongE = target.entityId;
  player chat "Missile target locked to: <name>"; returns true. Else false.
- onTickFlight: when feiXingTick > feiXingShiJian / 2.0F and xingShi == DAO_DAN, server: trackingEntity = worldServer.getEntityByID(genZongE).
  If found: if it is the missile itself -> setExplode(); muBiao = target position; xingShi = XIAO_DAN;
  xXiangCha = muBiao.x - t; yXiangCha = muBiao.y - u; zXiangCha = muBiao.z - v (current position, not kaiShi);
  diShangJuLi = horizontal distance kaiShi to muBiao; tianGao = 150 + (int)(diShangJuLi * 1.8);
  feiXingShiJian = max(100.0, 2.4 * diShangJuLi); jiaSu = tianGao * 2.0F / (T*T);
  if xiaoDanMotion is zero or null: xiaoDanMotion = (xXiang, yXiang, zXiang) / (feiXingShiJian * 0.3F).
- Without a target id the missile flies ballistic and explodes on ground.
- onExplode: newExplosion 6.0F (no ZhaPin effect).

### Missiles: rendering

- RDaoDan (renderer): texture "/rustbm/textures/<name>.png" from models[haoMa].texture (haoMa <= 21) or
  specialModels[haoMa - 101] (haoMa > 100). The model and texture of each kind are listed in the kind table above.
- Entity render: translate to (x, y, z); rotate yaw = prevYaw + (yaw - prevYaw) * partial - 90 around Y; rotate pitch
  = prevPitch + (pitch - prevPitch) * partial + 90 around Z; scale 0.5 when xingShi == XIAO_DAN; model render at 0.0625.
- Item render (RItDaoDan): drawn for itDaoDan (any meta) and itTeBieDaoDan with meta > 0. Scale: tier 3 -> 0.25 with right
  offset 0.4; tier 2 and specials/module -> 0.3; otherwise 0.4 with right offset 0.15 (tier comes from ZhaPin.list). Inventory:
  translate (right, 0, 0). Equipped: translate (-0.15, 1.2, 0.5), rot Z 180. Ground: rot Z -90. Texture: kinds by meta,
  specials by meta - 1. Module (meta 0) is not drawn by this renderer.

### Missiles: quirks kept and fixed

Kept (the original does these):
- Kind 0 (condensed) and the cluster children (kind 0) explode with a plain 5.0 newExplosion, not ZhaPin's kind 0 effect.
- Nuclear cluster draws the cluster model (specialModels index 2).
- Cluster and nuclear cluster remove the parent silently after their last child (no blast from the parent itself).
- baoZhaGaoDu is the target's Y as an int, and the ground check looks at (u - targetY) below the missile: a fuse depth
  equal to the target height. Kept literally; intent not known.
- The climb speed uses integer division of the tick count ((feiXingTick / 2)).
- The pending path computes currentDistance and never uses it (dead code); kept as no effect.
- Save and load keep position, not motion or target: a reloaded flying missile loses its motion (falls straight down)
  and a reloaded cruise or hand-held missile sits still, so it explodes after its 20 protection ticks.
- Launcher scan: a protected stack sends the message and the scan continues to the next slot.
- Item config clash: rocket launcher ItemID12 and cart ItemID15 both default to 3911.
- DaoDan.onExplode runs on both sides (explode has no isRemote guard); ZhaPin decides what happens.

Fixed: none (no fixes are made in this slice; every quirk above is kept).
Port decisions: a ballistic missile that never lands bursts below y -128 or after 20000 ticks (a world floor below 0 stays reachable); only the 3x3 chunks are loaded, not the 5x5.

### Missiles: unread and open

- Not read here: ZhaPin.createBaoZha and kind blast effects (blasts slices); TFaSheDi and TXiaoFaSheQi launch receivers and
  their own target code (launchers slice); RadarRegistry (radar slice); ItGenZongQi (tracker, its getTrackingEntity and item
  id "tracker", not in this slice's list: owner to name); RustBMFlags and the ModFlags registry (protection flags, owner unclear);
  IC2 electric item base (ItIC2ElectricItem, energy ratio); MShouFaSheQi and RDaoDan model classes (geometry, not texture);
  the DAO_DAN_ZUI_YUAN config "Max Missile Distance" (10000), read in ZhuYao only; isCruise() callers.
- Vanilla BlockFluid (akx) and EntityTNTPrimed (pz) identified from names.tsv; no other vanilla guesses.

### radar_emp

# radar_emp slice (RustBM v1.0.6.168, Minecraft 1.4.7 Voltz)

Sources: RustBM_Explosion_v1.0.6.168 rustbm/zhapin/jiqi (TLeiDaTai, TDianCiQi, TYinDaoQi), rustbm/zhapin/gui (GLeiDaTai, GDianCiQi),
rustbm/zhapin/render (RLeiDaTai, RDianCiQi, RYinDaoQi: models only), rustbm/zhapin/dianqi (ItLeiDaQiang, ItLeiSheZhiBiao, ItYaoKong, ItJieJa);
RustBM_Contraption_v1.0.6.168 rustbm/core (ItGenZongQi, TIC2Runnable), rustbm/wanyi (FXGenZhongQi).
Energy: UniversalElectricity IC2_RATIO = 40.0 J per EU, TO_IC2_RATIO = 1/40.
Radar and EMP tiles are on the machine block BJiQi (enum JiQi: LeiDaTai, DianCiQi, YinDaoQi); the block itself is owned by the launchers slice.

## Shared energy base

### radar_emp: IC2 energy base (TIC2Runnable)
- Class TIC2Runnable extends TileEntityElectricityRunnable implements IEnergySink (Contraption rustbm/core/TIC2Runnable.java:12-56).
- initiate: base initiate, then posts EnergyTileLoadEvent. w_ (unload): posts EnergyTileUnloadEvent, then base.
- acceptsEnergyFrom(emitter, dir): if getConsumingSides() != null, true only for those sides; else true (all sides).
- isAddedToEnergyNet: ticks > 0.
- demandsEnergy = ceil(getRequest().getWatts() * TO_IC2_RATIO) EU per tick.
- injectEnergy(dir, i): given = i * 40 (J); rejects = 0; if given > getWattBuffer(): rejects = given - getRequest().getWatts(). Then onReceive(ElectricityPack(given/V, V)). Returns (int)(rejects / 40).
- getMaxSafeInput = 2048 EU per tick.
- The consuming sides list and the buffer are in the base class, not read here.

## Radar station

### radar_emp: radar station
- Class TLeiDaTai (zhapin/jiqi/TLeiDaTai.java:27-371) extends TIC2Runnable; implements IPacketReceiver, IRedstoneProvider, IMultiBlock, IPeripheral.
- Constants and fields: MAX_BIAN_JING = 500 (declared, no clamp in the members read); alarmBanJing = 100; safetyBanJing = 50; xuanZhuan = 0 (float); emitAll = false; yongZhe = 0 (GUI viewers); lists weiXianDaoDan (dangerous missiles), xunZhaoEntity, xunZhaoJiQi; Ticket ticket.
- Constructor: registers itself in RadarRegistry.
- initiate: base initiate; if the block is in a world, request a NORMAL chunk ticket once and force chunk (x>>4, z>>4) (chunk loading: the radar keeps its own chunk loaded).
- Power: getRequest() = ElectricityPack(15 / V, V): 15 W per tick at voltage V. The GUI shows getWatts()*20 (per second). getVoltage() is inherited from the base (not in this slice's members).
- Power tests: "powered" is wattsReceived >= getRequest().getWatts(). The GUI calls it "Radar On!" when prevWatts >= that value.

### radar_emp: radar tick (g)
Order inside g():
1. base g().
2. Server (k.I false): if ticks % 40 == 0 send full description packet (range 35); else if ticks % 3 == 0 and yongZhe > 0 send description packet (range 12).
3. If not disabled:
   a. If wattsReceived >= needed: xuanZhuan += 0.05 (wrap to 0 when > 360); server only: wattsReceived -= needed; prevShuMu = xunZhaoEntity.size(); doScan(); if the size changed, block update (k.h).
   b. Else: if xunZhaoEntity.size() > 0 block update; clear xunZhaoEntity and xunZhaoJiQi.
4. If ticks % 40 == 0 block update.
5. The whole body is in try/catch(Exception) that prints the stack (kept: Java behaviour is swallow and print; the port must not crash the server tick).
Quirk: the spin and the scan both run only while powered; the lists are cleared when unpowered, so the GUI shows nothing without power.

### radar_emp: radar scan (doScan)
1. Clear weiXianDaoDan, xunZhaoEntity, xunZhaoJiQi.
2. Entities: RadarRegistry.getEntitiesWithinRadius(position2D, 500) (circle radius 500 blocks, 2D).
   - An EDaoDan (missile) with feiXingTick > -1 (in flight): add to xunZhaoEntity once (no duplicates); if isWeiXianDaoDan: add to weiXianDaoDan.
   - A missile with feiXingTick <= -1 is not added. Any other entity: added to xunZhaoEntity (no dedup).
3. Players: every qx in the box (x-500..x+500, y-500..y+500, z-500..z+500). A player is added unless one of their inventory slots (bJ.k_() slots) holds an item implementing IItemFrequency (the laser designator and the signal disrupter): their holders are hidden.
4. Tile entities: RadarRegistry.getTileEntitiesInArea(square x-500..x+500, z-500..z+500). Another TLeiDaTai is added to xunZhaoJiQi only if it is not disabled and its prevWatts > 0; every other tile is added.

### radar_emp: missile alarm (isWeiXianDaoDan)
- daoDan null: false. daoDan.muBiao (target) null: false.
- Otherwise true when BOTH: dist2D(missile, radar) < alarmBanJing AND dist2D(target, radar) < safetyBanJing. Strict less-than on both.
- Defaults: alarm 100 blocks, safety 50 blocks. The GUI accepts 0..500 (clamped) for both.

### radar_emp: radar redstone (isPoweringTo / isIndirectlyPoweringTo)
- isIndirectlyPoweringTo(side) = isPoweringTo(side).
- isPoweringTo(side): requires (prevWatts > 0 OR wattsReceived > 0) AND weiXianDaoDan not empty; otherwise false.
  - If emitAll: true on every side.
  - Else, for each dangerous missile: find the horizontal neighbour (ForgeDirection orientations 2..5) nearest to the missile's 2D position (first minimum wins; distance measured to the neighbour cell (x + offsetX, z + offsetZ)). If that neighbour's opposite == side: true.
  - So the output is on the face opposite the missile's nearest side (the face away from the threat). Returns false otherwise.
- emitAll toggles with a tool configurator (wrench) right-click, message "Radar redstone all side emission: <bool>" (server only). Not saved to the lists, saved to NBT (see below).

### radar_emp: radar block placement and removal
- onCreate(position): places the fake-block multiblock bJia (BlockMulti) at the 9 cells of the 3x3 layer y+1, centred on the radar (offsets x,z in {-1,0,1}^2 all nine), each linked to this tile.
- onDestroy(callingBlock): sets air at the radar cell and the same 9 cells of the layer above (10 writes in total, the radar cell first).
- Shape: 1 block tall base, 3x3 top layer of fake blocks at y+1 (multiblock).

### radar_emp: radar activation
- onActivated(player): if the held item is an IToolConfigurator: toggle emitAll (server), message above, return true (no GUI).
- Otherwise open GUI id 3 at the tile, return true.

### radar_emp: radar NBT
- Saved: "safetyBanJing" (int), "alarmBanJing" (int), "emitAll" (boolean), via base read/write.
- Not saved: xuanZhuan, lists, ticket.

### radar_emp: radar peripheral (IPeripheral)
- getType "RustBMRadar"; getMethodNames ["getEntities", "getBlocks"]; it attaches on every side; neither method reads an argument.
- Both raise "Radar has insufficient electricity!" while prevWatts < getRequest().getWatts(); an unknown method raises "Invalid RustBM Radar Function.".
- getEntities: one table of the RadarRegistry entities within alarmBanJing blocks (2D circle, <=). Only missiles register, so it lists missiles. safetyBanJing plays no part.
- getBlocks: one table of the RadarRegistry tiles in the square +/-500. Only EMP towers and radar stations register; the radar itself is listed, and unpowered ones too.
- Table keys: x_N, y_N, z_N as numbers (entity position, or whole block coordinates). The original never raises N, so only the last hit survives.
- DECISIONS (port): N counts up from 0; missiles are those in flight; the block list is the radar's own scan, refreshed every 20 ticks; "powered" is whether the radar's last tick had its 15 J.

### radar_emp: radar packets
- handlePacketData (lines 181-209) and getDescriptionPacket/l() (167-178): sync of lists to the GUI. Not read in this pass; the GUI reads the lists from the tile directly on the client.

### radar_emp: radar model
- RLeiDaTai.renderAModelAt: MLeiDa model, texture "Radar.png", spins by xuanZhuan. Model file names only.

## Radar screen

### radar_emp: radar screen (GLeiDaTai)
- Class GLeiDaTai extends GuiBase (zhapin/gui/GLeiDaTai.java:18-211). Opened by GUI id 3.
- Ctor: xSize = 256; radarCenter = (containerPosX + xSize/3 - 14, containerPosY + ySize/2 + 4); radarMapRadius = 500/63.8 (overwritten each frame in drawBackgroundLayer; the ctor value is used only before the first draw).
- ySize: not set in the members read (GuiBase default; "not found in read members").
- A_ (init): base init; textFieldSafetyZone = TextField at (155, 83) size 30x12, max 3 chars, text = safetyBanJing; textFieldAlarmRange = TextField at (155, 110) 30x12, max 3 chars, text = alarmBanJing; sends packet "RustBM" with id -1 (request sync).
- b() (close): sends packet "RustBM" id -1 false (viewer leaves).
- Background (drawBackgroundLayer): texture "/rustbm/textures/gui_radar.png", drawn at containerPos = ((width - xSize)/2, (height - ySize)/2), full xSize x ySize. Then radarCenter = (containerPosX + xSize/3 - 10, containerPosY + ySize/2 + 4); radarMapRadius = 500/71 blocks per pixel; info strings reset.
- If prevWatts >= getRequest().getWatts():
  - Each entity in xunZhaoEntity: px = radarCenter.x + (entity.x - tile.x)/radius; py = radarCenter.y - (entity.z - tile.z)/radius. A dangerous missile (isWeiXianDaoDan) is drawn with "reddot.png", any other missile and any other entity with "yellowdot.png", a 2x2 dot at (px, py). Hover within 4 px: info = entity name; a player's name is prefixed with a colour code; a missile with a target adds "(target x, target z)" in info2.
  - Each tile in xunZhaoJiQi: same mapping (y uses tile.z), a 2x2 "whitedot.png"; hover within 2 px: BJiQi.getJiQiMing(tile) for launcher machines, else tile name.
- Foreground (drawForegroundLayer), colours as codes:
  - Title: TranslationHelper "rustbm.machine.9.name" at (xSize/2 - 30, 6).
  - "Coordinates:" (155, 18); "X: <round mouse x> Z: <round mouse z>" (155, 30); info (155, 42) gold; info2 (155, 54) dark red.
  - "Safe Zone:" (155, 70); safety field; "Blocks" (190, 85).
  - "Alarm Range:" (155, 98); alarm field; "Blocks" (190, 112).
  - Watts: ElectricInfo.getDisplay(getRequest().getWatts()*20, WATT) at (155, 128); voltage display at (155, 138).
  - Status at (155, 150): "Disabled!" if disabled; else "Radar On!" (green) if prevWatts >= needed; else "No Electricity!" (dark red).
- Text entry (a(char, int)): sends each field to the server as it changes: safety = clamp(int(text), 0, 500), packet "RustBM|E" id 2; alarm = clamp(int(text), 0, 500), packet "RustBM|E" id 3. NumberFormatException ignored (the field keeps its last value).
- Mouse (a(int, int, int)): forwards to both fields with coordinates minus containerPos.
- c() (tick): mouse to map: if the mouse is inside the window and the event button is -1: mouse = (mouseX * width / display width, height - mouseY * height / display height - 1); if inside the square radarCenter +/- 500/radarMapRadius: mouseOverCoords = (tile.x + (int)(dx * radius), tile.z - (int)(dy * radius)). Text fields: if not focused, reset text to the stored value.
- Tile setup on the server: the GUI packets above write safetyBanJing and alarmBanJing; the tile NBT stores them.

## EMP tower

### radar_emp: EMP tower
- Class TDianCiQi (zhapin/jiqi/TDianCiQi.java:14-154) extends TIC2Storable (base not read); implements IPacketReceiver, IMultiBlock, IRedstoneReceptor.
- Constants and fields: MAX_RADIUS = 150 (declared; the GUI clamps to 10..150); banJing = 60 (radius, blocks); muoShi = 0 (mode, byte); yongZhe = 0; xuanZhuan float, xuanZhuanLu float, prevXuanZhuanLu.
- Constructor: registers in RadarRegistry.
- Voltage: 240 V (getVoltage). Max store: getMaxJoules = max(2000000.0F * (banJing / 150.0F), 1000000.0F) J.
  - banJing 10 -> 1,000,000 J (25000 EU); banJing 60 (default) -> 1,000,000 J; banJing 150 -> 2,000,000 J (50000 EU). EU = J / 40.
- Modes (muoShi): 0 = Both (label "Debilitate Electronics"), 1 = Missiles ("Disrupt Missiles"), 2 = Electricity ("Deplete Electricity").
- Tick (g), in order:
  1. base g().
  2. If not disabled: every 20 ticks with joules > 0, play "rustbm.machinehum" at the tile, volume 0.5, pitch 0.85 * J / Jmax.
  3. xuanZhuanLu = (J / Jmax)^2 * 0.5 (degrees per tick); xuanZhuan += xuanZhuanLu; wrap to 0 when > 360.
  4. Server: every 3 ticks with yongZhe > 0, description packet (range 12); every 60 ticks if xuanZhuanLu changed, description packet (range 35).
  5. prevXuanZhuanLu = xuanZhuanLu.
  6. No joules are drained by the tick. The forcefield drain of the original is always 0 (kept, see the blasts slice).
- Discharge (onPowerOn, on a redstone signal rising): only if J >= Jmax:
  - if mode 0 or 1: blast "dianCiSignal" at the tile with radius banJing, no source entity (the disrupt-missiles signal).
  - if mode 0 or 2: blast "dianCiWave" at the tile with radius banJing, no source entity (the electricity wave).
  - setJoules(0).
  - Otherwise nothing: the tower does not discharge partly and does not drain. onPowerOff: nothing.
  - The blast bodies are in the blasts slice (EMP blast: ZhaPin.dianCiSignal / dianCiWave).
- onActivated: open GUI id 6, return true.
- onDestroy(callingBlock): not overridden here (base behaviour).
- onCreate: not overridden (no fake blocks; the tower is a single block).
- NBT: saved "banJing" (int), "muoShi" (byte). Joules and disabled state are the base's.
- handlePacketData (lines 62-85), packet IDs: -1 viewer on/off (true: sends description, yongZhe++; false: yongZhe--); 1 sync: setJoules(double), disabledTicks (int), banJing (int), muoShi (byte); 2: banJing (int); 3: muoShi (byte).
- Model RDianCiQi: MDianCiQi, texture "EMPTower.png", spins by xuanZhuan.

## EMP screen

### radar_emp: EMP screen (GDianCiQi)
- Class GDianCiQi extends GuiBase (zhapin/gui/GDianCiQi.java:10-126). Opened by GUI id 6.
- Ctor: stores the tile. xSize/ySize are not set in the members read (GuiBase default; "not found in read members").
- A_ (init): base init; buttons: id 0 "Missiles" at (width/2 - 77, height/2 - 10) size 50x20; id 1 "Electricity" at (width/2 - 25, height/2 - 10) 65x20; id 2 "Both" at (width/2 + 43, height/2 - 10) 35x20. Field textFieldBanJing at (72, 28) 30x12, max 3 chars, text = banJing. Sends packet "RustBM|E" id -1 (viewer on).
- Button actions: id 0 sets muoShi = 1 (Missiles); id 1 sets muoShi = 2 (Electricity); id 2 sets muoShi = 0 (Both). Then packet "RustBM|E" id 3 with muoShi.
- Typing (a(char, int)): after base key handling, radius = clamp(int(text), 10, 150); banJing = radius; packet "RustBM|E" id 2 with banJing. NumberFormatException ignored.
- Mouse (a(int, int, int)): field click at (x - containerWidth, y - containerHeight).
- Background: texture "/rustbm/textures/gui_empty.png", drawn at containerWidth/Height = ((width - xSize)/2, (height - ySize)/2), full size.
- Foreground:
  - Title "EMP Tower" at (65, 6); "EMP Radius:          blocks" at (12, 30); the field sits in that gap.
  - "EMP Effect:" (12, 55); "Mode: <label>" at (12, 105), label from muoShi as above.
  - Status at (12, 120): "Disabled" if disabled; "Insufficient electricity!" (dark red) if J < Jmax; else "Ready to blast!" (green) with "Status: " prefix.
  - "Voltage: <V>v" at (12, 135) (240.0v).
  - Energy "J/Jmax" short-format joules at (12, 150).
- c() (tick): if the field is not focused, reset its text to banJing.

## Missile coordinator

### radar_emp: missile coordinator
- Class TYinDaoQi (zhapin/jiqi/TYinDaoQi.java:9-35) extends TIC2Runnable implements IPacketReceiver, IRotatable.
- Field fangXiang = 3 (byte): stored ForgeDirection ordinal; 3 = SOUTH by default.
- getDirection = ForgeDirection.values()[fangXiang]; setDirection(dir) stores dir.ordinal() as a byte. Rotatable: 6 facings.
- NBT: "fangXiang" (byte), read and written.
- handlePacketData: empty.
- No tick, no GUI, no own getRequest or getVoltage in these 35 lines: energy comes from TIC2Runnable (the base's getRequest is not in this slice; "not found").
- Its use by the launchers (the missile path that reads it) is not in this class; the launchers slice reads it.
- Model RYinDaoQi: MYinDaoQi, texture "missile_coordinator_off.png" and "missile_coordinator_on.png" (on/off by whether it is powered, from the render's branch, lines 15-46 not read).
- Shape: single block.

## Hand tools

### radar_emp: radar gun
- Class ItLeiDaQiang extends ItIC2ElectricItem (zhapin/dianqi/ItLeiDaQiang.java:15-119). Id from ctor (int par1, int par2); name "radarGun"; creative tab RustBMTab; texture "/rustbm/textures/items.png".
- Constants: YONG_DIAN_LIANG = 1000 (scan threshold), JU_LI = 1000 (scan range, blocks).
- Electricity: max 80000 J, voltage 20 V.
- Tooltip (addInformation): "Saved Coordinates:" and "X: .., Y: .., Z: .." from the saved coordinate (ints).
- Right-click in air (onItemRightClick, client): ray 1000 blocks from the eye. If it hits a block that is not a launcher TFaSheQi (the launcher check): if joules > 1000: send packet "RustBM|E" RADAR_GUN with the block's x, y, z; message "Scanned Coordinates: X:.., Y:.., Z:..". Else "Radar gun out of electricity!".
  - The joule cost of the scan is taken on the server by the packet handler (not read in this slice).
- Right-click on a block (onItemUse, both sides):
  - Only if the block id is the launcher machine block (bJiQi).
  - If the tile is TFaSheShiMuo (control panel): if the saved coordinate is not (0,0,0): target created if null; target.x = saved x; target.z = saved z (y kept); client sends packet "RustBM|E" id 2 with the saved x, the target y and z; message "Coordinate information transfered!". If not saved: client message "You must scan a coordinate!".
  - If the tile is TXiaoFaSheQi (cruise launcher): target = saved (x, y, z) in full; same packet and messages.
  - Return false (the block is not consumed).
- getSavedCoord(stack): NBT x, y, z (ints, default 0 when no tag).

### radar_emp: laser designator
- Class ItLeiSheZhiBiao extends ItIC2ElectricItem implements IItemFrequency (zhapin/dianqi/ItLeiSheZhiBiao.java:18-240). Id and icon from ctor; name "laserDesignator"; texture "items.png".
- Constants: BAN_JING = 200 (declared, air-strike radius not used in members read); YONG_DIAN_LIANG = 5000.
- Electricity: max 60000 J, voltage 30 V.
- Frequency: NBT "frequency" (int), getFrequency (0 if none), setFrequency(f, stack) writes NBT.
- Tooltip: "Frequency: <n>" or "Frequency: Not Set".
- Right-click on a launcher (onItemUse, server side): if the block is TFaSheQi (any launcher) and its getFrequency() > 0: set this designator's frequency to it; message "Laser designator frequency Set: <n>"; if 0: "Frequency must be greater than zero." Returns false.
- Right-click in air (onItemRightClick, client): ray 400 blocks, block hit only:
  - If countdown (NBT launcherCountDown) > 0: nothing.
  - If the hit block is the launcher machine block bJiQi: nothing.
  - If frequency > 0 and joules > 5000: find all launchers within the square +/-200 blocks around the player (FaSheQiGuanLi.naFaSheQiInArea); for each with the same frequency: a cruise launcher (TXiaoFaSheQi) gets target = hit block (x, y, z); other launchers get target = (hit x, previous target y or 0, hit z). Each sends packet "RustBM" id 2 with the target. Launcher with canLaunch() counts toward doAirStrike; else errorCount++.
  - If doAirStrike and countdown >= 0: send packet "RustBM|E" LASER_DESIGNATOR type with the hit block's x, y, z; message "Calling air strike into designated position!".
  - Else (joules <= 5000): "Laser designator out of electricity!". If frequency not set: "Laser designator frequency not set!".
- Air strike on the server (inventory tick, a(ur, yc, lq, int, bool), server only):
  - Count connected launchers: if countdown > 0 or count > 0: FaSheQiGuanLi.naFaSheQiInArea(±200 blocks around the holder) filtered to same frequency and canLaunch().
  - If countdown > 0 and launchers exist: every 20 ticks message "Calling air strike in: <floor(countdown/20)>"; when countdown == 1: count = number of launchers; delay = 0; message "Incoming air strike!". countdown -= 1.
  - If count > 0 and launchers exist: when delay % 40 == 0: launch the launcher at index count-1, count -= 1. When count == 0: delay = 0, clear the launcher list. delay += 1 each tick.
  - Each launch is one missile every 40 ticks (2 s).
- getLauncherCountDown/getLauncherCount/getLauncherDelay: NBT ints (count-down, count, delay); setters write NBT, creating the tag if missing.
- Electricity cost per strike: not found in these members (the server packet takes it).

### radar_emp: remote detonator
- Class ItYaoKong extends ItIC2ElectricItem (zhapin/dianqi/ItYaoKong.java:14-127). Id from ctor; name "remoteDetonator"; texture "items.png".
- Constants: BAN_JING = 100 (not used in members read); YONG_DIAN_LIANG = 1500.
- Electricity: max 50000 J, voltage 20 V.
- nengZha(tile): true when the tile is an explosive block TZhaDan with haoMa (kind id) == ZhaPin.yaSuo.getID() or ZhaPin.tuPuo.getID() (the two explosives it can fire: yaSuo and tuPuo).
- Saved coordinate: NBT x, y, z (ints).
- Right-click on a block (onItemUse, the block-use method at lines 41-58):
  - Player sneaking (entityPlayer.ah()) and the tile is nengZha: if joules > 1500: save the coordinate, onUse(1500 J); client message "Remote Locked to: X:.., Y:.., Z:..". Returns true. Else "Remote out of electricity!" on client. Returns true.
  - Otherwise false.
- Right-click in air (onItemRightClick, lines 60-96), client side:
  - Not sneaking: ray 100 blocks; if the hit is an explosive TZhaDan (haoMa explosiveID) and the tile is not the launcher machine block and nengZha: if joules > 1500: packet "RustBM|E" id 2 for the tile; return stack. Else "Remote out of electricity!".
  - Sneaking: if joules > 1500: saved tile = tile at saved coordinate; if nengZha: packet "RustBM|E" id 2 for the tile, then packet "RustBM|E" REMOTE type. Else "Remote out of electricity!".
- Tooltip: "Linked Explosive:" plus coordinates, or "No Linked Explosive" (red) when the saved tile is not nengZha.
- Costs: lock 1500 J; detonation cost is not found in these members (the server packet).

### radar_emp: defuser
- Class ItJieJa extends ItIC2ElectricItem (zhapin/dianqi/ItJieJa.java:10-73). Id from ctor; name "defuser"; texture "items.png"; no texture file override beyond it.
- Constant: YONG_DIAN_LIANG = 2000 (cost per use, onUse(2000)).
- Electricity: max 80000 J, voltage 20 V.
- Left-click on an entity (onLeftClickEntity), only when joules > 2000 (else "Defuser out of electricity!", return false):
  - EZhaDan (lit or placed explosive entity): server drops an item of the explosive block kind (ZhuYaoZhaPin.bZhaDan, meta = haoMa) at its position with small random velocity (gauss * 0.05; y +0.2); then entity removed (x()).
  - pz (entity class not resolved in this pass): drops one ItemStack of vanilla block amq.ap (obf name, not resolved) at its place, then removed.
  - EChe (cart): setPrimed(false), setFuse(-1) (the fuse is cut).
  - Always onUse(2000) then return true.
- Only the server side drops items (guard: !world.I).
- Quirk: the pz drop uses the vanilla block amq.ap, not a thing this slice named; kept as is until the pz entity is identified.

### radar_emp: tracker
- Class ItGenZongQi extends ItIC2ElectricItem (Contraption rustbm/core/ItGenZongQi.java:9-94). Id from ctor (int id); c(0) meta; name "tracker"; tab RustBMTab; texture "/rustbm/textures/tracker.png".
- Electricity: max 100000 J, voltage 20 V.
- Tracking target: NBT "trackingEntity" = the entity's session id (lq.k). setTrackingEntity(stack, entity) writes the id when the entity is non-null; getTrackingEntity(world, stack): world.a(id) (lookup by id) or null when no world or no tag.
- Tooltip: "Tracking: <entity name>" when a target resolves (client world).
- Created (d, onCreated): setTrackingEntity(stack, player): the player tracks themself.
- Held drain (inventory tick, server or client, a(ur, yc, lq, int, bool)): if the holder is a player holding this item in hand (bJ.g().c == item id) and a target resolves: onUse(0.05 J) each tick; if joules < 0.05: setTrackingEntity(null) (tracking cleared; the NBT keeps the old id).
- Left-click on an entity (onLeftClickEntity, server only): if joules > 0.05: track the entity, message "Now tracking: <name>", return true. Else "Tracker out of electricity!", return false.
- Quirk: the target is stored as the session entity id, so after a relog or a chunk reload the id points at nothing and the tracking is lost (kept; the port uses the same rule unless the contract says otherwise). Flagged.
- Needle (FXGenZhongQi, rustbm/wanyi, lines 15-160): an FMLTextureFX (16 px tiles, the tracker icon atlas tile at ((e % tileSizeBase) * tileSizeBase, (e / tileSizeBase) * tileSizeBase) from tracker.png).
  - Each frame: copy the base icon (ARGB) to the output; when the flag f is set, grey it (r,g,b -> (30r+59g+11b)/100 for r, (30r+70g)/100 for g, (30r+70b)/100 for b, names as in the Java).
  - Target direction: if the held item is this tracker and the tracked entity resolves: dx = entity.x - player.x, dz = entity.z - player.z; if both are 0: return (icon only, no needle). Else angle = (player yaw - 90) in radians - atan2(dz, dx). If the world flag (mc.e.u.d(), unresolved) is false: angle = random * 2pi (the needle jitters).
  - No target: return (no needle, icon only).
  - Spring: diff = angle - needleAngle wrapped to [-pi, pi), clamped to [-1, 1]; velocity += diff * 0.1; velocity *= 0.8; needleAngle += velocity.
  - Needle, s = sin(needleAngle), c = cos(needleAngle), h = tileSizeBase, half = h/2:
    - Grey line (100,100,100, alpha 255), k from -(h>>2) to h>>2: x = (int)(half + 0.5 + c*k*0.3), y = (int)(half - 0.5 - s*k*0.15).
    - Tip line, k from -(h>>2) to h: x = (int)(half + 0.5 + s*k*0.3), y = (int)(half - 0.5 + c*k*0.15); colour red (255,20,20) when k >= 0, grey (100,100,100) when k < 0.
    - Each pixel: index = y*h + x, written as RGBA bytes (greyed when f is set).
  - Bind: texture "/rustbm/textures/tracker.png".

## Open questions

- The world flag in the needle (mc.e.u.d()) is not resolved from names.tsv; left as "unresolved".
- ySize of both GUIs and getVoltage of the radar tile (from TileEntityElectricityRunnable) are not in this slice.
- The EMP's TIC2Storable base (sides, store) is not read in this slice.

### registry

## Registry slice of RustBM (Voltz 1.0.6.168, Minecraft 1.4.7)

Read here: ZhuYao (core init), ZhuYaoWanYi (preInit and load), ZhuYaoZhaPin (preInit and load), RustBMSentry (preInit and init), BLiu, RustBMBlock, GenLiu, ShengYin, MingLing, ItYao, TIC2Runnable, TIC2Storable, ItIC2ElectricItem, ItGenZongQi, the RustBMTab class, and the constructors of every block and item they register. Vanilla items are named from their use: "unsure" marks a guess.

### Registry: config keys
Defaults, as the Java loads them (RustBM.CONFIGURATION, saved after each preInit):

| Key | Entry | Default | Java |
|---|---|---|---|
| general | Allow Chunk Loading | true | ZhuYao#init |
| general | Max Missile Distance | 10000 | ZhuYao#init |
| BlockID1 | sulfur_ore | 3880 | ZhuYao#init |
| ItemID1 | sulfur | 3901 | ZhuYao#init |
| ItemID2 | poison_powder | 3900 | ZhuYao#init |
| Radioactive Block | radioactive block (only if no oredict blockRadioactive) | BlockRadioactive.RECOMMENDED_ID (value not found) | ZhuYao#init |
| BlockID2 | glass_pressure_plate | 3881 | ZhuYaoWanYi#preInit |
| BlockID7 | glass_button | 3882 | ZhuYaoWanYi#preInit |
| BlockID5 | proximity_detector | 3885 | ZhuYaoWanYi#preInit |
| BlockID8 | spikes (poison and flammable use the same block) | 3887 | ZhuYaoWanYi#preInit |
| BlockID9 | camouflage | 3888 | ZhuYaoWanYi#preInit |
| ItemID3 | antidote | 3902 | ZhuYaoWanYi#preInit |
| ItemID10 | signal_disrupter | 3909 | ZhuYaoWanYi#preInit |
| ItemID11 | tracker | 3910 | ZhuYaoWanYi#preInit |
| BlockID3 | explosives (all kinds) | 3883 | ZhuYaoZhaPin#preInit |
| BlockID4 | machines (launcher, radar, emp, cruise, coordinator) | 3884 | ZhuYaoZhaPin#preInit |
| BlockID6 | bJia (UE BlockMulti, id not in brief) | 3886 | ZhuYaoZhaPin#preInit |
| ItemID4 | missile (all kinds) | 3903 | ZhuYaoZhaPin#preInit |
| ItemID5 | missile_module and special missiles | 3904 | ZhuYaoZhaPin#preInit |
| ItemID6 | defuser | 3905 | ZhuYaoZhaPin#preInit |
| ItemID7 | radar_gun | 3906 | ZhuYaoZhaPin#preInit |
| ItemID8 | remote_detonator | 3907 | ZhuYaoZhaPin#preInit |
| ItemID9 | laser_designator | 3908 | ZhuYaoZhaPin#preInit |
| ItemID12 | rocket_launcher | 3911 | ZhuYaoZhaPin#preInit |
| ItemID13 | grenade (all kinds) | 3912 | ZhuYaoZhaPin#preInit |
| ItemID15 | minecart (all kinds), SAME ID as ItemID12 | 3911 | ZhuYaoZhaPin#preInit |
| block Turret | gun_turret, railgun | 3517 | RustBMSentry#preInit |
| block Platform | turret_platform | 3518 | RustBMSentry#preInit |
| block Sentry Multiblock | sentry fake block (internal) | 3519 | RustBMSentry#preInit |
| item Ammunition | bullet_shell, bullet, railgun_bullet, antimatter_bullet | 20949 | RustBMSentry#preInit |
| RecipeHelper toggles | EMP Tower; '<kind> Missile', '<kind> Grenade', '<kind> Minecart' (default true) | true | ZhuYaoZhaPin#load |

### Registry: block ids and metas
Block ids (brief ids). Item meta of a machine is the tile tier and ordinal: tier-TE item meta = tier + 3 * ordinal; plain TE item meta = 6 + ordinal (BJiQi#getJiQiID); the JiQi enum order is FaSheDi 0, FaSheShiMuo 1, FaSheJia 2, LeiDaTai 3, DianCiQi 4, XiaoFaSheQi 5, YinDaoQi 6.

| Id | Java class | Meta | Texture | Shape | GUI | Energy | Java member |
|---|---|---|---|---|---|---|---|
| sulfur_ore | BLiu | 0 | 10 | cube | none | none | BLiu#BLiu |
| glass_pressure_plate | BBuoLiPan | 0 | 0 | plate | none | none | BBuoLiPan#BBuoLiPan |
| glass_button | BEnNiu | 0 | 0 | button | none | none | BEnNiu#BEnNiu |
| camouflage | BYinXing | 0 | 11 | cube | none | none | BYinXing#BYinXing |
| proximity_detector | BYinGanQi | 0 | 7 | cube | not read in this slice | machine, power via TIC2 bridge | BYinGanQi#BYinGanQi |
| spikes | BZha | 0 | 1 | cube | none | none | BZha#BZha |
| poison_spikes | BZha | 1 | 1 | cube | none | none | BZha#BZha |
| flammable_spikes | BZha | 2 | 1 | cube | none | none | BZha#BZha |
| launcher_platform_t1 | BJiQi / TFaSheDi | 0 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_platform_t2 | BJiQi / TFaSheDi | 1 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_platform_t3 | BJiQi / TFaSheDi | 2 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_control_panel_t1 | BJiQi / TFaSheShiMuo | 3 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_control_panel_t2 | BJiQi / TFaSheShiMuo | 4 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_control_panel_t3 | BJiQi / TFaSheShiMuo | 5 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_support_frame_t1 | BJiQi / TFaSheJia | 6 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_support_frame_t2 | BJiQi / TFaSheJia | 7 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_support_frame_t3 | BJiQi / TFaSheJia | 8 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| radar_station | BJiQi / TLeiDaTai | 9 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| emp_tower | BJiQi / TDianCiQi | 10 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| cruise_launcher | BJiQi / TXiaoFaSheQi | 11 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| missile_coordinator | BJiQi / TYinDaoQi | 12 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| condensed_explosives | BZhaDan | 0 | 16 | cube | none | none | BZhaDan#BZhaDan |
| shrapnel_explosives | BZhaDan | 1 | 16 | cube | none | none | BZhaDan#BZhaDan |
| incendiary_explosives | BZhaDan | 2 | 16 | cube | none | none | BZhaDan#BZhaDan |
| chemical_explosives | BZhaDan | 3 | 16 | cube | none | none | BZhaDan#BZhaDan |
| anvil_explosives | BZhaDan | 4 | 16 | cube | none | none | BZhaDan#BZhaDan |
| repulsive_explosives | BZhaDan | 5 | 16 | cube | none | none | BZhaDan#BZhaDan |
| attractive_explosives | BZhaDan | 6 | 16 | cube | none | none | BZhaDan#BZhaDan |
| fragmentation_explosives | BZhaDan | 7 | 16 | cube | none | none | BZhaDan#BZhaDan |
| contagious_explosives | BZhaDan | 8 | 16 | cube | none | none | BZhaDan#BZhaDan |
| sonic_explosives | BZhaDan | 9 | 16 | cube | none | none | BZhaDan#BZhaDan |
| breaching_explosives | BZhaDan | 10 | 16 | cube | none | none | BZhaDan#BZhaDan |
| rejuvenation_explosives | BZhaDan | 11 | 16 | cube | none | none | BZhaDan#BZhaDan |
| thermobaric_explosives | BZhaDan | 12 | 16 | cube | none | none | BZhaDan#BZhaDan |
| nuclear_explosives | BZhaDan | 13 | 16 | cube | none | none | BZhaDan#BZhaDan |
| emp_explosives | BZhaDan | 14 | 16 | cube | none | none | BZhaDan#BZhaDan |
| exothermic_explosives | BZhaDan | 15 | 16 | cube | none | none | BZhaDan#BZhaDan |
| endothermic_explosives | BZhaDan | 16 | 16 | cube | none | none | BZhaDan#BZhaDan |
| anti_gravitational_explosives | BZhaDan | 17 | 16 | cube | none | none | BZhaDan#BZhaDan |
| ender_explosives | BZhaDan | 18 | 16 | cube | none | none | BZhaDan#BZhaDan |
| hypersonic_explosives | BZhaDan | 19 | 16 | cube | none | none | BZhaDan#BZhaDan |
| antimatter_explosives | BZhaDan | 20 | 16 | cube | none | none | BZhaDan#BZhaDan |
| red_matter_explosives | BZhaDan | 21 | 16 | cube | none | none | BZhaDan#BZhaDan |
| gun_turret | BlockTurret | 0 | not read | not read | not read in this slice | not read | RustBMSentry#preInit |
| railgun | BlockTurret | 1 | not read | not read | not read in this slice | not read | RustBMSentry#preInit |
| turret_platform | BlockTurretPlatform | 0 | not read | not read | not read in this slice | not read | RustBMSentry#preInit |

### Registry: item ids and metas
Item ids. Explosive kinds (meta order, brief list): 0 condensed, 1 shrapnel, 2 incendiary, 3 chemical, 4 anvil, 5 repulsive, 6 attractive, 7 fragmentation, 8 contagious, 9 sonic, 10 breaching, 11 rejuvenation, 12 thermobaric, 13 nuclear, 14 emp, 15 exothermic, 16 endothermic, 17 anti_gravitational, 18 ender, 19 hypersonic, 20 antimatter, 21 red_matter.

| Id | Java class | Meta | Texture | Stack | Energy | Java member |
|---|---|---|---|---|---|---|
| sulfur | ZhuYao | 0 | 1 | 64 | none | ZhuYao#init |
| poison_powder | ZhuYao | 0 | 0 | 64 | none | ZhuYao#init |
| antidote | ItYao | 0 | 2 | 32 | none | ItYao#b |
| radar_gun | ItLeiDaQiang | 0 | 3 | 1 | IC2 electric item, max joules not read in this slice | ItLeiDaQiang#ctor |
| remote_detonator | ItYaoKong | 0 | 4 | 1 | IC2 electric item, max joules not read in this slice | ItYaoKong#setSavedCoords |
| defuser | ItJieJa | 0 | 5 | 1 | IC2 electric item, max joules not read | ItJieJa#ctor |
| laser_designator | ItLeiSheZhiBiao | 0 | 6 | 1 | IC2 electric item, max joules not read | ItLeiSheZhiBiao#ctor |
| tracker | ItGenZongQi | 0 | 0 | 1 | 100000 J max, 20 V (getMaxJoules, getVoltage) | ItGenZongQi#onLeftClickEntity |
| signal_disrupter | ItHuoLuanQi | 0 | 7 | 1 | IC2 electric item, max joules not read | ItHuoLuanQi#ctor |
| rocket_launcher | ItFaSheQi | 0 | 0 | 1 | IC2 electric item, max joules not read | ItFaSheQi#ctor |
| bullet_shell | ItemAmmo | 0 | 0 | 64 | none | RustBMSentry#init |
| bullet | ItemAmmo | 1 | 0 | 64 | none | RustBMSentry#init |
| railgun_bullet | ItemAmmo | 2 | 0 | 64 | none | RustBMSentry#init |
| antimatter_bullet | ItemAmmo | 3 | 0 | 64 | none | RustBMSentry#init |
| condensed_missile | ItDaoDan | 0 | 32 | 1 | none | ZhuYaoZhaPin#load |
| shrapnel_missile | ItDaoDan | 1 | 32 | 1 | none | ZhuYaoZhaPin#load |
| incendiary_missile | ItDaoDan | 2 | 32 | 1 | none | ZhuYaoZhaPin#load |
| chemical_missile | ItDaoDan | 3 | 32 | 1 | none | ZhuYaoZhaPin#load |
| anvil_missile | ItDaoDan | 4 | 32 | 1 | none | ZhuYaoZhaPin#load |
| repulsive_missile | ItDaoDan | 5 | 32 | 1 | none | ZhuYaoZhaPin#load |
| attractive_missile | ItDaoDan | 6 | 32 | 1 | none | ZhuYaoZhaPin#load |
| fragmentation_missile | ItDaoDan | 7 | 32 | 1 | none | ZhuYaoZhaPin#load |
| contagious_missile | ItDaoDan | 8 | 32 | 1 | none | ZhuYaoZhaPin#load |
| sonic_missile | ItDaoDan | 9 | 32 | 1 | none | ZhuYaoZhaPin#load |
| breaching_missile | ItDaoDan | 10 | 32 | 1 | none | ZhuYaoZhaPin#load |
| rejuvenation_missile | ItDaoDan | 11 | 32 | 1 | none | ZhuYaoZhaPin#load |
| thermobaric_missile | ItDaoDan | 12 | 32 | 1 | none | ZhuYaoZhaPin#load |
| nuclear_missile | ItDaoDan | 13 | 32 | 1 | none | ZhuYaoZhaPin#load |
| emp_missile | ItDaoDan | 14 | 32 | 1 | none | ZhuYaoZhaPin#load |
| exothermic_missile | ItDaoDan | 15 | 32 | 1 | none | ZhuYaoZhaPin#load |
| endothermic_missile | ItDaoDan | 16 | 32 | 1 | none | ZhuYaoZhaPin#load |
| anti_gravitational_missile | ItDaoDan | 17 | 32 | 1 | none | ZhuYaoZhaPin#load |
| ender_missile | ItDaoDan | 18 | 32 | 1 | none | ZhuYaoZhaPin#load |
| hypersonic_missile | ItDaoDan | 19 | 32 | 1 | none | ZhuYaoZhaPin#load |
| antimatter_missile | ItDaoDan | 20 | 32 | 1 | none | ZhuYaoZhaPin#load |
| red_matter_missile | ItDaoDan | 21 | 32 | 1 | none | ZhuYaoZhaPin#load |
| missile_module | ItTeBieDaoDan | 0 | 32 | 1 | none | ItTeBieDaoDan#d |
| homing_missile | ItTeBieDaoDan | 4 | 32 | 1 | none | ItTeBieDaoDan#d |
| cluster_missile | ItTeBieDaoDan | 2 | 32 | 1 | none | ItTeBieDaoDan#d |
| nuclear_cluster_missile | ItTeBieDaoDan | 3 | 32 | 1 | none | ItTeBieDaoDan#d |
| anti_ballistic_missile | ItTeBieDaoDan | 1 | 32 | 1 | none | ItTeBieDaoDan#d |
| condensed_grenade | ItShouLiuDan | 0 | 64 | 64 | none | ZhuYaoZhaPin#load |
| shrapnel_grenade | ItShouLiuDan | 1 | 64 | 64 | none | ZhuYaoZhaPin#load |
| incendiary_grenade | ItShouLiuDan | 2 | 64 | 64 | none | ZhuYaoZhaPin#load |
| chemical_grenade | ItShouLiuDan | 3 | 64 | 64 | none | ZhuYaoZhaPin#load |
| anvil_grenade | ItShouLiuDan | 4 | 64 | 64 | none | ZhuYaoZhaPin#load |
| repulsive_grenade | ItShouLiuDan | 5 | 64 | 64 | none | ZhuYaoZhaPin#load |
| attractive_grenade | ItShouLiuDan | 6 | 64 | 64 | none | ZhuYaoZhaPin#load |
| condensed_minecart | ItChe | 0 | 135 | 1 | none | ZhuYaoZhaPin#load |
| shrapnel_minecart | ItChe | 1 | 135 | 1 | none | ZhuYaoZhaPin#load |
| incendiary_minecart | ItChe | 2 | 135 | 1 | none | ZhuYaoZhaPin#load |
| chemical_minecart | ItChe | 3 | 135 | 1 | none | ZhuYaoZhaPin#load |
| anvil_minecart | ItChe | 4 | 135 | 1 | none | ZhuYaoZhaPin#load |
| repulsive_minecart | ItChe | 5 | 135 | 1 | none | ZhuYaoZhaPin#load |
| attractive_minecart | ItChe | 6 | 135 | 1 | none | ZhuYaoZhaPin#load |
| fragmentation_minecart | ItChe | 7 | 135 | 1 | none | ZhuYaoZhaPin#load |
| contagious_minecart | ItChe | 8 | 135 | 1 | none | ZhuYaoZhaPin#load |
| sonic_minecart | ItChe | 9 | 135 | 1 | none | ZhuYaoZhaPin#load |
| breaching_minecart | ItChe | 10 | 135 | 1 | none | ZhuYaoZhaPin#load |
| rejuvenation_minecart | ItChe | 11 | 135 | 1 | none | ZhuYaoZhaPin#load |
| thermobaric_minecart | ItChe | 12 | 135 | 1 | none | ZhuYaoZhaPin#load |

### Registry: entity ids
Global entity names and mod ids; tracking range and update frequency as registered in ZhuYaoZhaPin#load (RustBMSentry for turret_seat).

| Brief id | Java class | Mod id | Tracking | Update |
|---|---|---|---|---|
| missile | EDaoDan | 51 | 100 | 1 |
| explosive | EZhaDan | 50 | 50 | 5 |
| blast | EZhaPin | 52 | 100 | 5 |
| grenade | EShouLiuDan | 56 | 50 | 5 |
| explosive_minecart | EChe | 58 | 50 | 4 |
| fragment | ESuiPian | 55 | 40 | 8 |
| flying_block | EFeiBlock | 53 | 50 | 15 |
| light_beam | EGuang | 54 | 80 | 5 |
| turret_seat | EntityFakeMountable | 57 | 50 | 5 |

### Registry: recipes
Every crafting and smelting recipe of the slice, by id. Ingredients: oredict names are written as the Java has them (for the c: tag mapping); "unsure" marks a vanilla constant read from its use. Rows are ordered as the Java runs them; the per-kind loops are unrolled.

| Id | Output | Inputs (shape rows separated by /) | Method | Java |
|---|---|---|---|---|
| rcp-sulfur-smelt | sulfur x4 | sulfur_ore | smelting, 0.8 xp | ZhuYao#init:85 |
| rcp-gunpowder-coal | gunpowder x3 (Item.gunpowder) | ring of dustSulfur, centre coal (Item.coal meta 0) | shaped | ZhuYao#init:86 |
| rcp-gunpowder-charcoal | gunpowder x3 (Item.gunpowder) | ring of dustSulfur, centre charcoal (Item.coal meta 1) | shaped | ZhuYao#init:87 |
| rcp-tnt | TNT x1 (Block.tnt) | ring of Item.gunpowder, centre redstone (Item.redstone) | shaped | ZhuYao#init:88 |
| rcp-poison-powder | poison_powder x3 | Item.spiderEye + Item.rottenFlesh | shapeless | ZhuYao#init:89 |
| rcp-spikes | spikes x6 (meta 0) | CCC/BBB: C Block.cactus, B oredict ingotBronze | shaped | ZhuYaoWanYi#load:65 |
| rcp-spikes-iron | spikes x6 (meta 0) | CCC/BBB: C Block.cactus, B Item.ingotIron | shaped | ZhuYaoWanYi#load:66 |
| rcp-poison-spikes | poison_spikes x1 (meta 1) | 1x2: poison_powder over spikes (meta 0) | shaped | ZhuYaoWanYi#load:67 |
| rcp-flammable-spikes | flammable_spikes x1 (meta 2) | 1x2: dustSulfur over spikes (meta 0) | shaped | ZhuYaoWanYi#load:68 |
| rcp-camouflage | camouflage x12 | WGW/GCG/WGW: W Block.cloth, G Block.glass, C basicCircuit | shaped | ZhuYaoWanYi#load:69 |
| rcp-tracker | tracker x1 |  Z /SBS/SCS: Z Item.compass, C basicCircuit, B battery, S ingotSteel | shaped | ZhuYaoWanYi#load:70-72 |
| rcp-glass-pressure-plate | glass_pressure_plate x1 | 2 Block.glass side by side | shaped | ZhuYaoWanYi#load:73 |
| rcp-glass-button | glass_button x2 | 2 Block.glass stacked | shaped | ZhuYaoWanYi#load:74 |
| rcp-proximity-detector | proximity_detector x1 | SSS/S?S/SSS: S ingotSteel, ? tracker uncharged | shaped | ZhuYaoWanYi#load:75 |
| rcp-signal-disrupter | signal_disrupter x1 | WWW/SCS/SSS: W copperWire, C basicCircuit, S ingotSteel | shaped | ZhuYaoWanYi#load:76 |
| rcp-antidote-x6 | antidote x6 | 3x3 of Item.pumpkinSeeds, 9 items | shaped | ZhuYaoWanYi#load:77 |
| rcp-antidote | antidote x1 | 3x3 of Item.seeds | shaped | ZhuYaoWanYi#load:78 |
| rcp-rocket-launcher | rocket_launcher x1 | SCR/SB_: R radar_gun, C cruise_launcher (meta 11), B Block.stoneButton, S ingotSteel | shaped | ZhuYaoZhaPin#load:185-190 |
| rcp-radar-gun | radar_gun x1 | @#!/ $!/  !: @ Block.glass, ! ingotSteel, # basicCircuit, $ Block.stoneButton | shaped | ZhuYaoZhaPin#load:191-193 |
| rcp-remote-detonator | remote_detonator x1 | ?@@/@#$/@@@: @ ingotSteel, ? Item.redstone, # advancedCircuit, $ Block.stoneButton | shaped | ZhuYaoZhaPin#load:194-196 |
| rcp-laser-designator | laser_designator x1 | !  / ? /  @: @ remote_detonator uncharged, ? eliteCircuit, ! radar_gun uncharged | shaped | ZhuYaoZhaPin#load:197-201 |
| rcp-defuser | defuser x1 | I  / W /  C: C advancedCircuit, W wrench, I copperWire | shaped | ZhuYaoZhaPin#load:202 |
| rcp-launcher-platform-t1 | launcher_platform_t1 (item meta 0) | ! !/!C!/!!!: ! ingotBronze, C basicCircuit | shaped | ZhuYaoZhaPin#load:203 |
| rcp-launcher-platform-t2 | launcher_platform_t2 (item meta 1) | ! !/!C!/!@!: @ t1, ! ingotSteel, C advancedCircuit | shaped | ZhuYaoZhaPin#load:204-206 |
| rcp-launcher-platform-t3 | launcher_platform_t3 (item meta 2) | ! !/!C!/!@!: @ t2, ! plateSteel, C eliteCircuit | shaped | ZhuYaoZhaPin#load:207-209 |
| rcp-control-panel-t1 | launcher_control_panel_t1 (item meta 3) | !!!/!#!/!?!: ! Block.glass, # basicCircuit, ? copperWire | shaped | ZhuYaoZhaPin#load:210 |
| rcp-control-panel-t2 | launcher_control_panel_t2 (item meta 4) | !$!/!#!/!?!: $ t1, ! ingotSteel, # advancedCircuit, ? copperWire | shaped | ZhuYaoZhaPin#load:211-215 |
| rcp-control-panel-t3 | launcher_control_panel_t3 (item meta 5) | !$!/!#!/!?!: $ t2, ! Item.ingotGold, # eliteCircuit, ? copperWire | shaped | ZhuYaoZhaPin#load:216-220 |
| rcp-support-frame-t1 | launcher_support_frame_t1 (item meta 6) | ! !/!!!/! !: ! ingotBronze | shaped | ZhuYaoZhaPin#load:221 |
| rcp-support-frame-t2 | launcher_support_frame_t2 (item meta 7) | ! !/!@!/! !: @ t1, ! ingotSteel | shaped | ZhuYaoZhaPin#load:222 |
| rcp-support-frame-t3 | launcher_support_frame_t3 (item meta 8) | ! !/!@!/! !: @ t2, ! plateSteel | shaped | ZhuYaoZhaPin#load:223 |
| rcp-radar-station | radar_station (item meta 9) | ?@?/ ! /!#!: @ radar_gun uncharged, ! plateSteel, # basicCircuit, ? Item.ingotGold | shaped | ZhuYaoZhaPin#load:224-228 |
| rcp-emp-tower | emp_tower (item meta 10) | ?W?/@!@/?#?: ? plateSteel, ! eliteCircuit, @ batteryBox, # motor, W copperWire; config toggle 'EMP Tower' | shaped | ZhuYaoZhaPin#load:229-236 |
| rcp-cruise-launcher | cruise_launcher (item meta 11) | ?! /@@@: @ plateSteel, ! launcher_platform_t3, ? support_frame_t3 | shaped | ZhuYaoZhaPin#load:237-239 |
| rcp-missile-coordinator | missile_coordinator (item meta 12) | none in the files read (not found) | none | ZhuYaoZhaPin#load |
| rcp-missile-module-fuel | missile_module x1 |  @ /@#@/@?@: @ ingotSteel, # basicCircuit, ? a Fuel container (else Oil, else Item.coal); config-free | shaped | ZhuYaoZhaPin#load:241-262 |
| rcp-anti-ballistic-missile | anti_ballistic_missile x1 (meta 1) | !/?/@: @ missile_module, ? bZhaDan meta 0, ! basicCircuit | shaped | ZhuYaoZhaPin#load:268-272 |
| rcp-cluster-missile | cluster_missile x1 (meta 2) |  ! / ? /!@!: @ missile_module, ? ZhaPin qunDan missile, ! condensed missile | shaped | ZhuYaoZhaPin#load:273-280 |
| rcp-nuclear-cluster-missile | nuclear_cluster_missile x1 (meta 3) |  N /NCN: C cluster_missile, N ZhaPin yuanZi item (unsure) | shaped | ZhuYaoZhaPin#load:281-283 |
| rcp-homing-missile | homing_missile x1 (meta 4) |  B / C /BMB: B ingotBronze, C basicCircuit, M missile_module | shaped | ZhuYaoZhaPin#load:284-288 |
| rcp-condensed-missile | condensed_missile x1 | shapeless: missile_module + condensed_explosives meta 0 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-shrapnel-missile | shrapnel_missile x1 | shapeless: missile_module + shrapnel_explosives meta 1 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-incendiary-missile | incendiary_missile x1 | shapeless: missile_module + incendiary_explosives meta 2 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-chemical-missile | chemical_missile x1 | shapeless: missile_module + chemical_explosives meta 3 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-anvil-missile | anvil_missile x1 | shapeless: missile_module + anvil_explosives meta 4 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-repulsive-missile | repulsive_missile x1 | shapeless: missile_module + repulsive_explosives meta 5 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-attractive-missile | attractive_missile x1 | shapeless: missile_module + attractive_explosives meta 6 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-fragmentation-missile | fragmentation_missile x1 | shapeless: missile_module + fragmentation_explosives meta 7 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-contagious-missile | contagious_missile x1 | shapeless: missile_module + contagious_explosives meta 8 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-sonic-missile | sonic_missile x1 | shapeless: missile_module + sonic_explosives meta 9 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-breaching-missile | breaching_missile x1 | shapeless: missile_module + breaching_explosives meta 10 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-rejuvenation-missile | rejuvenation_missile x1 | shapeless: missile_module + rejuvenation_explosives meta 11 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-thermobaric-missile | thermobaric_missile x1 | shapeless: missile_module + thermobaric_explosives meta 12 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-nuclear-missile | nuclear_missile x1 | shapeless: missile_module + nuclear_explosives meta 13 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-emp-missile | emp_missile x1 | shapeless: missile_module + emp_explosives meta 14 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-exothermic-missile | exothermic_missile x1 | shapeless: missile_module + exothermic_explosives meta 15 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-endothermic-missile | endothermic_missile x1 | shapeless: missile_module + endothermic_explosives meta 16 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-anti-gravitational-missile | anti_gravitational_missile x1 | shapeless: missile_module + anti_gravitational_explosives meta 17 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-ender-missile | ender_missile x1 | shapeless: missile_module + ender_explosives meta 18 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-hypersonic-missile | hypersonic_missile x1 | shapeless: missile_module + hypersonic_explosives meta 19 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-antimatter-missile | antimatter_missile x1 | shapeless: missile_module + antimatter_explosives meta 20 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-red-matter-missile | red_matter_missile x1 | shapeless: missile_module + red_matter_explosives meta 21 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-condensed-grenade | condensed_grenade x1 | ?/@: @ condensed_explosives meta 0, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-shrapnel-grenade | shrapnel_grenade x1 | ?/@: @ shrapnel_explosives meta 1, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-incendiary-grenade | incendiary_grenade x1 | ?/@: @ incendiary_explosives meta 2, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-chemical-grenade | chemical_grenade x1 | ?/@: @ chemical_explosives meta 3, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-anvil-grenade | anvil_grenade x1 | ?/@: @ anvil_explosives meta 4, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-repulsive-grenade | repulsive_grenade x1 | ?/@: @ repulsive_explosives meta 5, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-attractive-grenade | attractive_grenade x1 | ?/@: @ attractive_explosives meta 6, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-condensed-minecart | condensed_minecart x1 | ?/@: ? condensed_explosives meta 0, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-shrapnel-minecart | shrapnel_minecart x1 | ?/@: ? shrapnel_explosives meta 1, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-incendiary-minecart | incendiary_minecart x1 | ?/@: ? incendiary_explosives meta 2, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-chemical-minecart | chemical_minecart x1 | ?/@: ? chemical_explosives meta 3, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-anvil-minecart | anvil_minecart x1 | ?/@: ? anvil_explosives meta 4, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-repulsive-minecart | repulsive_minecart x1 | ?/@: ? repulsive_explosives meta 5, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-attractive-minecart | attractive_minecart x1 | ?/@: ? attractive_explosives meta 6, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-fragmentation-minecart | fragmentation_minecart x1 | ?/@: ? fragmentation_explosives meta 7, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-contagious-minecart | contagious_minecart x1 | ?/@: ? contagious_explosives meta 8, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-sonic-minecart | sonic_minecart x1 | ?/@: ? sonic_explosives meta 9, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-breaching-minecart | breaching_minecart x1 | ?/@: ? breaching_explosives meta 10, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-rejuvenation-minecart | rejuvenation_minecart x1 | ?/@: ? rejuvenation_explosives meta 11, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-thermobaric-minecart | thermobaric_minecart x1 | ?/@: ? thermobaric_explosives meta 12, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-anvil-explosives | anvil_explosives x10 | SSS/SAS/SSS: S shrapnel_explosives, A any anvil (new, chipped or damaged) | shaped | gameplay behaviour (p19/p20) |
| rcp-bullet-shell | bullet_shell x16 (ammo meta 0) | T/T: T oredict ingotTin | shaped | RustBMSentry#init:99 |
| rcp-bullet | bullet x16 (ammo meta 1) | SBS/SGS/SSS: S bullet_shell, B Item.ingotIron, G Item.gunpowder | shaped | RustBMSentry#init:100 |
| rcp-railgun-bullet | railgun_bullet x2 (ammo meta 2) | D/B/B: D Item.diamond, B bullet | shaped | RustBMSentry#init:101 |
| rcp-antimatter-bullet | antimatter_bullet x1 (ammo meta 3) | A/B: A oredict antimatterGram, B railgun_bullet | shaped | RustBMSentry#init:102 |
| rcp-turret-platform | turret_platform x1 | SPS/CBC/SAS: P Block.pistonBase, A battery, S plateSteel, C Block.chest, B basicCircuit | shaped | RustBMSentry#init:103-105 |
| rcp-gun-turret | gun_turret x1 (meta 0) | SSS/CS_: C basicCircuit, S ingotSteel | shaped | RustBMSentry#init:106 |
| rcp-railgun-turret | railgun x1 (turret meta 1) | DDD/CS_/GS_: D Item.diamond, S plateSteel, C eliteCircuit, G gun_turret | shaped | RustBMSentry#init:107-111 |

### Registry: sulfur ore generation
GenLiu (the sulfur ore, oreSulfur): stack bLiu meta 0, replace 0, min level 0, max level 40 (y below 40), 25 tries per chunk (amountPerChunk), 15 steps per try (amountPerBranch), harvest pickaxe level 1. Per column and y in range: generates only when nearLava: a horizontal neighbour (sides 2 to 5) is lava (Block.lavaStill or Block.lavaMoving), or the column straight down through up to 4 air blocks has lava. placeOre then loops 15 times, placing sulfur at the start (x,y,z) when the block there is replaceable, and moves a random direction it never reads (quirk, see Quirks). The enable toggle is OreGenBase.enable(RustBM.CONFIGURATION); its key is not in these files.

### Registry: creative tab
RustBMTab (RustBMTab.INSTANCE, label "RustBM"). Its icon is RustBMTab.itemStack, set by the last preInit that runs: ZhuYaoWanYi to proximity_detector, then ZhuYaoZhaPin to explosives meta 0 (condensed), then RustBMSentry to gun_turret. The order of the three preInit calls is in the main RustBM class (not read in this slice). With no icon set, the getIconItemStack fallback is Block.tnt. Every block and item is added with the tab set. BJiQi lists 13 machine metas (JiQi count + 6) in its creative list, and RustBMBlock.addCreativeItems lists maxMetadata metas.

### Registry: sounds
ShengYin: 18 files under rustbm/, loaded on SoundLoadEvent (addSound "rustbm/<file>"): airstrike, hypersonic, missilelaunch, emp, sonicwave, machinehum, alarm, explosion1, explosionfire, gasleak, beamcharging, powerdown, targetlocked, redmatter, railgun, antigravity, antimatter, laser (.ogg). A missing file is printed as Invalid sound file.

### Registry: commands
/rustbm (MingLing, name rustbm, op level 2): "/rustbm lag <radius>". Radius must be 1 to 9999. It removes every EFeiBlock (set back to a block) and EZhaPin (kill) within radius of the sender; the success message is "Removed all RustBM lag sources within <radius> radius.". Any error is swallowed and the usage line is thrown instead. Sentry commands registered in RustBMSentry#init: CommandAccess, CommandUser, CommandDestroy, CommandHelp, CommandGet (their classes are in the sentry slice; not read here).

### Registry: damage sources and poison
This slice registers no damage source of its own; the outline hits only bundled libraries. ZhuYaoZhaPin#load registers the poison effects: PoisonRadiation.register() (bundled atomicscience, source "radiation": "%1$s died from radiation."), PDaDu, PChuanRanDu and PDongShang (explosion slice). The poison types of Du: DU_DU "Chemical" (not contagious) and DU_CHUAN_RAN "Contagious" (contagious). The electrocution damage source belongs to the bundled UE library (UEDamageSource). Their damage code is in the explosion and missile slices.

### Registry: IC2 energy bridge
Units: 1 joule converts to EU with the Java's ratio, UniversalElectricity.TO_IC2_RATIO (EU per joule) and IC2_RATIO (joules per EU). UniversalElectricity: IC2_RATIO = 40.0 J per EU, TO_IC2_RATIO = 1/40.
- TIC2Runnable (a machine that runs on demand): demandsEnergy = ceil(request watts x TO_IC2_RATIO); injectEnergy converts EU to joules, passes the charge to onReceive with voltage getVoltage(), and returns the rejects as EU; getMaxSafeInput 2048; acceptsEnergyFrom checks the consuming sides (all sides when none set); isAddedToEnergyNet is ticks > 0.
- TIC2Storable (a store): demandsEnergy = request watts x TO_IC2_RATIO (no ceil, unlike the runnable); getStored = joules x TO_IC2_RATIO; setStored and addEnergy use IC2_RATIO; getCapacity = max joules x TO_IC2_RATIO; getOutput = max safe input; not teleporter compatible.
- ItIC2ElectricItem (the base of electric items): getMaxCharge = max joules x TO_IC2_RATIO; getTransferLimit = max joules x 0.005 x TO_IC2_RATIO; charge clamps to max joules minus stored and to the transfer limit unless ignored; discharge takes at most stored joules (see Quirks); canUse false; no tooltip for charge.
- ItGenZongQi (tracker): 100000 J max, 20 V; while tracking drains 0.05 J per tick.

### Registry: texture indexes
Texture index = the second constructor argument where the Java passes one (the sprite sheet cell); the sheet is blocks.png, items.png or tracker.png (or the sentry sheet).
- Blocks: sulfur_ore 10 (BLiu super argument); glass_pressure_plate 0; glass_button 0; camouflage 11; proximity_detector 7; spikes, poison_spikes and flammable_spikes 1 (base; the meta offset is not read); explosives base 16 (BZhaDan argument, meta offset not read); the BJiQi machines and the sentry blocks: no texture argument, texture not read.
- Items: sulfur 1; poison_powder 0; antidote 2; radar_gun 3; remote_detonator 4; defuser 5; laser_designator 6; signal_disrupter 7; tracker 0; rocket_launcher no call (default, unsure); missiles and missile_module and special missiles base 32; grenades base 64 (stack 64); minecarts base 135 (stack 1); sentry ammo base 0.
- Settled: camouflage is cell 11 on every side; proximity detector 7 bottom, 8 top, 9 sides; ItChe sets no texture file, so its cell 135 is
  VANILLA items.png: every explosive minecart item looks like the plain minecart (minecraft:item/minecart). Missile items and the rocket
  launcher are drawn as their 3D models (RItDaoDan, RItFaSheQi). The turret platform and turrets use rustbm/sentry/textures. Cells are 32 px.
- Sheet of each: blocks.png for RustBMBlock and the glass blocks; items.png for the items.

### Registry: quirks kept and fixed
Kept (other quirks): ZhuYaoZhaPin and ZhuYaoZhaPin#load register antidote-style ids consistently; the rest listed here.
- Kept: ItemID 3911 is given to both rocket_launcher (ItemID12) and minecart (ItemID15). Forge would reject the second; the port uses unique ids and keeps the names.
- Kept: GenLiu placeOre checks and places at the start (x,y,z) every loop, so each try places one sulfur ore and the random walk is never used.
- Kept: GenLiu's 10-argument constructor passes replaceID into the minGenerateLevel slot; every value used here is 0, so the result is the same.
- Kept: TIC2Runnable.injectEnergy tests the buffer but computes rejects from the request watts. TIC2Storable tests max joules but computes from request watts.
- Kept: ItIC2ElectricItem.discharge overrides the requested amount with min(stored, transfer limit) when the transfer limit is not ignored.
- Kept: missile_coordinator has no recipe in the files read.
- Kept: the Java field names mislead: ItFaSheQi is named "launcher" (rocket_launcher) and ItHuoLuanQi is named "signalDisrupter" (signal_disrupter); the brief ids are used.
- Not ported: UpdateNotifier checks calclavia.com on init (network call, dropped with a note).
- Fixed: none (no crash or dupe was confirmed in these files beyond the duplicate ID above, which is kept as a conflict to resolve at port).

### Registry: unread and open
- Not read: TickHandler (explosion slice), ZhaPin.list and the kind classes, DaoDan.list, the GUI classes, BlockMachine, the sentry commands, the main RustBM preInit order, RecipeHelper, OreGenBase.
- bJia (BlockMulti, id 3886) is the UE multiblock block: no brief id. Open: launcher multiblock hitbox id.
- s_mine is not in the registry classes (in the other slices).
- Open: the kind order of the brief is assumed to be ZhaPin.list's order.

### sentry_platform

# sentry_platform: turret platform, terminal, access, screens

Source: RustBM_Sentry_v1.0.6.168 (Voltz 1.4.7, rustbm v1.0.6.168). Java files: sentry/platform/BlockTurretPlatform.java, sentry/platform/TileEntityTurretPlatform.java, sentry/container/ContainerTurretPlatform.java, sentry/gui/GuiPlatformBase, GuiPlatformContainer, GuiPlatformSlots, GuiPlatformTerminal, GuiPlatformAccess, sentry/terminal/TileEntityTerminal, AccessLevel, UserAccess, CommandRegistry, command/CommandAccess, CommandUser, CommandDestroy, CommandGet, CommandHelp, sentry/SlotAmmunition, universalelectricity/prefab/SlotSpecific, SlotModifier.

Not in this slice: the turret (TileEntityBaseTurret, ITurret: sentry_turrets), ItemAmmo and conventionalBullet (ammo items), RustBMSentry.blockTurret (turret item), the base classes BlockMachine, TileEntityIC2Runnable and the UE electricity base (registry and power slices). Values here that come from them are marked.

### sentry_platform: turret platform block (turret_platform)

- Class `BlockTurretPlatform extends BlockMachine` (sentry/platform/BlockTurretPlatform.java:10-59). Block name `turretPlatform`, hardness 50.0 (`c(50)`), blast resistance 100.0 (`b(100)`), creative tab RustBMTab, machine material `UniversalElectricity.machine`, texture file `/rustbm/sentry/textures/blocks.png`.
- Textures by side: bottom (side 0) = base index, top (side 1) = base+1, the four sides = base+2. No rotation: the block has no facing; the turret side is `deployDirection` (UP by default).
- Placement (`a(world,x,y,z,entity)`, server only): when a player places it, the platform adds the player's username as OWNER with save = true.
- Right-click (`onMachineActivated`): not a platform TE: returns false. Platform, held item is the turret block item and the clicked side equals `deployDirection.ordinal()`: returns false (the turret block places itself). Otherwise: returns true, and on the server, if a turret is present (`getTurret() != null`), opens GUI id 0 (ammunition screen). With no turret the click is consumed and no screen opens.
- Hitbox: not set in this class (BlockMachine default).

### sentry_platform: tile state and slots (TileEntityTurretPlatform)

- Class `TileEntityTurretPlatform extends TileEntityTerminal implements IAmmunition, ISidedInventory` (sentry/platform/TileEntityTurretPlatform.java:13-224).
- Fields: `deployDirection = ForgeDirection.UP` (not saved; always UP after load), `UPGRADE_START_INDEX = 12`, `containingItems = new ur[16]`.
- Inventory: 16 slots. Slots 0-11 are ammunition, slots 12-15 are upgrades. Stack limit 64 (`c()`); `a(int,ur)` clamps a stored stack to 64.
- `getTurret()`: the tile at (x + deploy.offsetX, y + deploy.offsetY, z + deploy.offsetZ); if it is a TileEntityBaseTurret it is linked, otherwise null. The link is re-read in `g()` (update, server side) only when `isRunning()` (= `!isDisabled()`, UE base).
- Energy in (`onReceive(ElectricityPack)`): if `UniversalElectricity.isVoltageSensitive` and pack voltage > `getVoltage()` (UE base): set the platform block to air at its position and `createExplosion(null, x, y, z, 1.5, smoke true)`. Otherwise `wattsReceived = min(wattsReceived + pack watts, getWattBuffer())`.
- Energy request (`getRequest()`): with a turret and `wattsReceived < turret.getRequest()`: pack of `(turret request / turret voltage, turret voltage)`; otherwise an empty pack. The platform takes exactly what the turret needs, at the turret's voltage.
- Energy store: `getWattBuffer()` = turret request (J) when a turret is linked, else 0. The store is `wattsReceived` (J). Its numbers are the turret's, so they live in sentry_turrets. IC2 side: this class adds no IC2 method; EU come from TileEntityIC2Runnable (base). Conversion: 40 J per EU (UE IC2_RATIO).
- Ammunition (`IAmmunition`): `hasAmmunition(stack)` is true when any slot 0-11 holds a stack that `isItemEqual` the given stack. `useAmmunition(stack)` takes the first such slot and removes 1 (`decrStackSize(i, 1)`), returns true; otherwise false.
- Gauge (the Slots screen text): `wattsReceived` / `getWattBuffer()` in joules, see the screens heading.
- Sides (`ISidedInventory`): `getStartInventorySide(any side)` = 0; `getSizeInventorySide(any side)` = 12. Every side exposes slots 0-11 (ammunition) and no slot 12-15. The class has no `canInsertItem` / `canExtractItem`, so the base rules apply.
- Upgrades: `getUpgrades(name)` loops `for (i = 12; i < 4; i++)`: the loop body never runs, so it always returns 0. Quirk kept (see Open questions in the report).
- `destroyTurret()`: when the linked turret exists, clears the link and calls `turret.destroy(false)` (no explosion); returns its result, otherwise false. The platform stays.
- `destroy(doExplosion)`: if `doExplosion`, explosion power 2.0 (smoke true) at the platform. Then the block's `breakBlock(world, x, y, z, meta, 0)`, then `setBlockToAir`; returns the air result (true). Whether stored items drop is decided by the base block class (not overridden here).
- Owner and player count: `playersUsing` counts open screens (`l_()` on open, `f()` on close); not saved.
- Container reach (`a_(player)`): the world holds this TE and squared distance from player to the block centre <= 64 (8 blocks).
- NBT save (`b(nbt)`, after the terminal base): `Items` list, one compound per non-null stack with byte `Slot` (0-15); load (`a(nbt)`) rebuilds the 16-slot array and ignores slot indices outside 0-15. Not saved: deployDirection, the turret link, playersUsing, the console text and scroll.

Container layout (sentry/container/ContainerTurretPlatform.java:9-88): ammunition slots 0-11 are `SlotAmmunition` at x = 8 + column*18, y = 40 + row*18 (3 rows of 4). Upgrade slots 12-15 are plain `Slot` (not SlotModifier) at x = 89 + i*18, y = 77. Player main inventory (player indices 9-35) at container slots 16-42, x = 8 + col*18, y = 97 + row*18. Hotbar (player indices 0-8) at container slots 43-51, x = 8 + col*18, y = 155. Container slot count 52.

- Ammunition slot (`SlotAmmunition`, sentry/SlotAmmunition.java): accepts only the conventional bullet item (`RustBMSentry.conventionalBullet`, metadata not sensitive: any damage of that item) on insert (SlotSpecific valid stacks). Taking a stack out (`canTakeStack`) needs access level > NONE (ordinal > 0: BASIC or higher).
- Upgrade slot: plain Slot, no item filter, so any item can be dropped in by hand (the `SlotModifier` class is not used). Shift-click is filtered (below).
- Shift-click (`transferStackInSlot`, ContainerTurretPlatform.b:43-83). From a platform slot (0-15): merge into player slots 16-51. From a player slot (16-51), with the player's access > NONE: an `ItemAmmo` goes to ammunition slots [0,12); an `IModifier` goes to upgrade slots [12,16); anything else is not moved (returns null). From a player slot with access NONE: main inventory (16-42) merges to hotbar [43,52); hotbar (43-51) merges to main [16,43). The stack is cleared when count reaches 0; when the count did not change the return is null.
- Screen rule: the container is closed at the server (`onContainerClosed`: `f()`), and the GUI closes itself on the client when the turret is gone (see screens).

### sentry_platform: screens

- Tab bar (`GuiPlatformBase`, the base of all three screens, sentry/gui/GuiPlatformBase.java:14-87): `ySize = 190`. Four `GuiButtonImage` tabs at x = left - 22 and y = top + 0 / +22 / +44 / +66, ids 0-3, image indices 3, 0, 1, 2. Tooltips: "Terminal", "Access", "Protection", "Ammunition".
- Tab actions (only when a turret is linked, on click): id 0 (Terminal) opens GUI 1; id 1 (Access) opens GUI 2; id 2 (Protection) and id 3 (Ammunition) open GUI 0. So the "Protection" tab opens the ammunition screen (quirk kept).
- Open: the screen sends GUI_EVENT true (playersUsing++, output resent). Close: GUI_EVENT false. Each frame, if the turret is null, the screen closes (`c()`).
- Background: `/rustbm/sentry/textures/gui_base.png` drawn at (left, top) size xSize x ySize. `xSize` is not set by these classes (superclass default). Ammunition and Terminal screens use `ySize` 190.

- Screen 0, Ammunition (`GuiPlatformSlots`, GUI id 0): base background plus overlay `/rustbm/sentry/textures/gui_platform_slot.png` at the same rect. Title: `tile.turret.<turret name>.name` gray, x = xSize/2 - len*2.5, y = 4. Labels: "Ammunition" at (8, 30); "Energy Per Shot" at (85, 43); value text at (87, 53): `<wattsReceived J>/<buffer J>` (ElectricInfo JOULES short form), green when not disabled and `wattsReceived >= buffer`, else red; "Upgrades" at (87, 66). Slots: container layout above. No bar is drawn; the gauge is text.
- Screen 1, Terminal (`GuiPlatformTerminal`, GUI id 1): background `/rustbm/sentry/textures/gui_platform_terminal.png`. Title "Terminal" gray, x = xSize/2 - 4*2.5, y = 4. Console: 15 lines, `drawConsole(25, 16, 15)`, line spacing 10 px, scale 0.92, colour 0xE0E0E0, first line = scroll offset. Command line text field at (left+12, top+165), 135 x 11, max 30 characters. Scroll arrows: up id 4 at (left+151, top+21), down id 5 at (left+151, top+152), each +/-1; mouse wheel +/-2 per notch; Up key -1, Down key +1. Enter sends the command text to the server (`GUI_COMMAND`) and clears the field. Escape closes. Scroll clamp: 0..console size (`TileEntityTerminal.setScroll`).
- Screen 2, Access (`GuiPlatformAccess`, GUI id 2): background as the terminal. Title "User Access" gray, x = xSize/2 - len*3, y = 4. List: up to 15 rows, `drawConsole(15, 25, 15)`, row i at (15, 25 + 10*i), text `<username> (<level displayName>)`, colour 0xE0E0E0. Row hit box: from the row point (-2, -2), 132 x 12. Same command field, arrows, wheel (+/-2), keys and Escape as the terminal; scroll clamp 0..user count.
  - Left click on a row: the level steps by one: ordinal + 1; if >= 5 it wraps to 0; if <= 0 it becomes 1. So BASIC -> USER -> ADMIN -> OWNER -> BASIC. Sends `access set <username> <new displayName>`.
  - Enter: if the typed name matches a listed user (case-insensitive), sends `users remove <name>`, else `users add <name>`. The field clears.

### sentry_platform: terminal

Dispatch (`CommandRegistry.onCommand`, sentry/terminal/CommandRegistry.java:16-43). Server side only. Empty string: nothing happens. Otherwise: the echo line `\u00A7A<player>: <command>` is added to the console; `args = cmd.split(" ")`. Each registered command whose prefix equals `args[0]` (case-insensitive) is tried in registration order:
- `canMachineUse(platform)` false: console "N/A", stop (never happens for this machine).
- `canPlayerUse(player)` false: console "Access Denied.", stop.
- `processCommand` returns true: stop.
- processCommand false: the next command with the same prefix is tried.
- Nothing handled: console "Unkown Command." (spelling kept).
After a command from the GUI, the server sends the console to clients (`sendTerminalOutputToClients`, radius 10).

Console (`TileEntityTerminal.addToConsole`): server only, returns true when added. Text longer than 23 characters is cut to its first 22 characters. The list has no cap. Not saved.

Access levels (sentry/terminal/AccessLevel.java:3-34, ordinal = rank): NONE 0 "None", BASIC 1 "Basic", USER 2 "Standard", ADMIN 3 "Admin", OWNER 4 "Owner". `AccessLevel.get(x)`: a string matches the display name or the enum name, case-insensitive; an integer is an ordinal in range; anything else (including unknown text) is NONE.

Commands (command/*.java). `help` shows a command's usage only if its `showOnHelp` and `canMachineUse` hold:

| Command | Needs | Behaviour and exact replies |
|---|---|---|
| `help` | any (NONE included) | `help` alone prints "----------------------", "Listing commands", "----------------------", "Help command", then the usage lines of every command the player may see, then "-----------------------". `help <prefix>` prints per visible command with that prefix: separator, "<prefix> commands", separator, its usage lines (duplicates dropped, case-insensitive), separator. Unknown prefix: nothing. |
| `get owner` | any | One line per OWNER username; "No owners" when none. |
| `get position` | any | "position: <x>x <y>y <z>z " (platform coordinates, trailing space). |
| `get kills` | any | "Not yet useable". |
| `get <other>` | any | Not handled: "Unkown Command.". |
| `access ?` | BASIC or higher | "Access Level: <sender's displayName>". NONE gets "Access Denied.". |
| `access set <user> <level>` | ADMIN or higher, 4 words | The user must already be listed (else "Unkown Command."). `~root` prints "WIP" and then "Unkown Command.". Target level = `AccessLevel.get(level)`; unknown text gives NONE. Allowed when (the target's current level is not OWNER, or more than one OWNER exists) and the new level is not NONE. Then sets it (saved) and replies "<user> set to <displayName>". Otherwise "Unkown Command.". An ADMIN may set any level, including OWNER (no rank check; quirk kept). |
| `users list` | ADMIN or higher | "" (blank line), "Listing Users", then " <i>) <username>" for each entry, i from 0. |
| `users add <user>` | ADMIN or higher, a name | Replaces any existing entry with the same name at USER (saved), replies "Added: <user>". The "User already exists." branch is unreachable (add always succeeds). Missing name: "Unkown Command.". |
| `users remove <user>` | ADMIN or higher, a name | Removes every entry with that name (case-insensitive): "Removed: <user>"; if none: " User not found." (leading space). Missing name: "Unkown Command.". |
| `destroy` | ADMIN or higher | No words after the command: the platform is destroyed (`destroy(false)`: block broken, no explosion), no reply. Any extra word: only the turret is destroyed (`destroyTurret`, no explosion), the platform stays, reply "Destroyed Turret". |

Packets (sentry/terminal/TileEntityTerminal.java:58-107): the client sends `GUI_EVENT` (open/close counter) and `GUI_COMMAND` (player name, command text). On the server a `GUI_COMMAND` looks up the player by name, then runs the command (see Dispatch; null player is a crash in the Java, guarded here). The server sends `TERMINAL_OUTPUT` (count + lines) to clients within 10 blocks; the description NBT (`DESCRIPTION_DATA`) is sent every 5 ticks while playersUsing > 0, within 12 blocks. The client takes a new console size as scroll = size - 15 (clamped at 0).

### sentry_platform: access levels and users

- User list: `UserAccess` (sentry/terminal/UserAccess.java:3-30): `username` (string), `level` (AccessLevel), `shouldSave` (boolean). NBT: "username" (string), "ID" (int ordinal). Load: `loadFromNBT` makes a NONE/save-true entry and reads both fields.
- Lookup (`getUserAccess`, TileEntityTerminal:110-118): first listed username equal ignoring case; otherwise NONE. A player with NONE is not listed and cannot use the terminal commands (Access Denied).
- `addUserAccess(name, level, save)` removes existing entries of that name, then adds one (always true). `removeUserAccess(name)` removes all matches, true when any was removed.
- Saved: the `Users` NBT list holds entries with `shouldSave` true. Every caller in this slice passes true (placement owner, `access set`, `users add`).
- Owner at placement: the placing player, OWNER, saved.
- Permission summary: NONE: get and help. BASIC and USER: get, help, `access ?`, and any ammunition take-out and ammunition shift-click (access > NONE). ADMIN and OWNER: all commands, `access set`, `users`, `destroy`. OWNER is only protected by the "other owner exists" rule in `access set`.
- Saved state of the platform, together: `Items` (16 slots), `wattsReceived` (J), `Users`. Nothing else in this slice is saved.

Crashes and desyncs of the original that this port guards (other behaviour kept):
- GUI_COMMAND from a player who is not found (player lookup null) crashed `CommandRegistry.onCommand` on `player.bR`: now ignored.
- The Access and Ammunition screens call `getTurret().p()` (turret name) for the title: NPE once the turret is removed while open: the title is skipped and the screen closes.
- Unchecked casts and nulls (`getTurret()` in destroy, `getUserAccess`, `ItemStack` null in `transferStackInSlot`): guarded.

Quirks kept (named): the upgrade loop (`getUpgrades` never counts); the "Protection" tab opens the ammunition screen; `access set` lets an ADMIN grant OWNER; "users add" silently resets an existing user to USER; "Unkown Command." spelling; `destroy` with words does not destroy the platform; over-voltage destroys the platform with explosion 1.5; the console keeps 23-character lines and trims longer lines to 22; the upgrade slots accept any item by hand; the ammunition shift-click accepts any ItemAmmo but a hand drop accepts only the conventional bullet; `deployDirection` is not saved.

### sentry_turrets

# rustbm slice sentry_turrets: gun turret, railgun, turret seat, turret block, ammunition

Source: assets/decompiled/RustBM_Sentry_v1.0.6.168, rustbm/sentry/turret/ (BlockTurret, TileEntityBaseTurret, TileEntityAutoTurret,
TileEntityGunTurret, TileEntityRailgun, EntityFakeMountable, ItemAmmo, ItemBlockTurret), rustbm/sentry/logic/actions/ (Action,
ActionManager, LookHelper, ActionIdle, ActionRepeat, ActionRotateBy, ActionRotateTo, ActionSearchTarget, ActionKillTarget),
rustbm/sentry/api/ITurret and IAutoSentry, RustBMSentry.java (preInit, init, isProtected, the ids and item registrations).
Names from target/fleet/mcp/147/names.tsv: yc = World, lq = Entity, md = EntityLiving, qx = EntityPlayer, ur = ItemStack, up = Item,
vq = ItemBlock, px = EntityItem, amq = Block, ke = MathHelper, lh = DamageSource, bq = NBTTagCompound, ox = EntityAnimal,
aoe = AxisAlignedBB, aoh = MovingObjectPosition. Other names read from the Java's own use.

Platform, terminal and screens (TileEntityTurretPlatform, BlockTurretPlatform, AccessLevel, ISpecialAccess) belong to the
sentry_platform slice; this part only calls them. Recipes (RustBMSentry.init) belong to registry.

### Sentry turrets: registration and ids

- Block `Turret` config id 3517 (blockTurret = BlockTurret). Block `Platform` 3518 (sentry_platform). Block `Sentry Multiblock`
  3519 (blockFake = BlockMulti, the railgun's upper half, see Railgun). Item `Ammunition` config id 20949 (itemAmmo = ItemAmmo).
- Ammo stacks made in preInit: bulletShell = ammo meta 0, conventionalBullet = meta 1, railgunBullet = meta 2, antimatterBullet = meta 3.
- GameRegistry.registerBlock(blockTurret, ItemBlockTurret.class, "RustBMTurret"): the turret's item is ItemBlockTurret.
- Entity: EntityRegistry.registerGlobalEntityID(EntityFakeMountable, "RustBMFake", next unique id), then
  registerModEntity(EntityFakeMountable, "RustBMFake", 57, mod, trackRange 50, updateFrequency 5, sendVelocityUpdates true).
- RustBMTab.itemStack = the turret block item.
- Flag: FLAG_RAILGUN = "ban_railgun" (FlagRegistry). RustBMSentry.isProtected(world, pos, banFlag) returns true when the global ban
  flag ("ban_global") or the given flag is "true" at pos (the rule lives in protection.rs, the carriers slice).

### Sentry turrets: base turret

Fields: MAX_PITCH 30 (declared, not read in this class); platformDirection = DOWN (side of the platform the turret sits on);
targetRotationYaw/Pitch (float, degrees); rotationYaw/Pitch (current, degrees); rotationSpeed 4.0 (declared; the update uses
4.0 literally); health = 100 (int).

Per tick (g(), order): super.g() (ticks++); if isRunning(): onUpdate(); if health <= 0: destroy(true); on the server, every
10 ticks (ticks % 10 == 0) send the description packet ("RustBM" channel, NBT) to clients within 50.0.

isRunning(): platform != null && platform.isRunning().

getPlatform(): the tile at (x + platformDirection.offsetX, y + offsetY, z + offsetZ), returned only if it is a
TileEntityTurretPlatform, else null.

updateRotation() (the base onUpdate; the gun uses it, the railgun does not, see Railgun):
1. Yaw: if |rotationYaw - targetYaw| > 0.001: step rotationYaw by -4 if above the target, +4 if below; if
   |rotationYaw - targetYaw| < 4.1 then rotationYaw = targetYaw (snap).
2. Pitch: the same with rotationPitch and targetPitch.
3. rotationPitch = wrap180(clamp(rotationPitch, -60, 60)); targetYaw = wrap180(targetYaw);
   targetPitch = wrap180(clamp(targetPitch, -60, 60)). wrap180 is MathHelper.wrapAngleTo180_float (ke.g).

getMuzzle() (base): position (x+0.5, y+0.5, z+0.5) + dir(targetYaw, targetPitch - 10) * 0.5, where dir is
LookHelper.getDeltaPositionFromRotation.

setRotation(yaw, pitch): sets the targets only. setDeploySide(side): platformDirection = side.opposite.
addInformation: map.put(getName(), 8978312), returns 1.0F.

destroy(doExplosion): if doExplosion, world.createExplosion(null, x, y, z, 2.0F, true) first; then the block drops
dropBlockAsItem(world, x, y, z, meta, fortune 0); then setBlock(x, y, z, 0). Returns that result.

NBT written (in this order): super's, then "yaw" (targetYaw), "pitch" (targetPitch), "hp" (health), "dir" (platformDirection
ordinal). Read: the same four keys (dir via ForgeDirection.getOrientation). rotationYaw/Pitch (current) and the ammunition
are not saved.

Packets: the description packet holds the NBT from writeToNBT; the client's handlePacketData reads int id, x, y, z, then the
NBT, and calls readFromNBT. Server-side handlers are in the railgun only.

Health and repair: health is read and written (NBT "hp") and checked in g(). Nothing in these classes lowers it and nothing
repairs it (not found in the turret, gun, railgun, action or block classes). Losing the turret is the block break (hardness
50.0, blast resistance 100.0, see Turret block).

### Sentry turrets: look helper

- lookAt(target): targetYaw = getYaw(muzzle, target); targetPitch = getPitch(muzzle, target).
- lookAtEntity(e): lookAt(e position + (0, e.getEyeHeight(), 0)).
- getPitch(pos, target): d = target - pos; h = sqrt(dx*dx + dz*dz); return -wrap180(atan2(dy, h) * 180 / pi).
- getYaw(pos, target): wrap180(atan2(dz, dx) * 180 / pi - 90).
- getDeltaPositionFromRotation(yaw, pitch): z = cos(-yaw*pi/180 - pi), x = sin(-yaw*pi/180 - pi), v = -cos(-pitch*pi/180),
  y = sin(-pitch*pi/180); return (x*v, y, z*v).
- getAngleDif(a, b): dif = max(a,b) - min(a,b); return wrap180(dif). KEPT QUIRK: there is no absolute value, so any
  difference above 180 wraps negative and passes any "<= allowed" test.
- isLookingAt(target, allowed): getAngleDif(rotationYaw, getYaw(muzzle, target)) <= allowed AND
  getAngleDif(rotationPitch, getPitch(muzzle, target)) <= allowed. isLookingAt(entity, allowed) uses
  (x, y + eyeHeight, z).
- canEntityBeSeen(target): barrel = muzzle + (sin(targetYaw), 0, cos(targetYaw)) * 1.0; true when world.rayTraceBlocks(barrel,
  target) returns null (no block in the way). canEntityBeSeen(entity) uses (x, y + eyeHeight, z).

### Sentry turrets: action queue

Action base: ticks (int). onUpdateTask(): ticks++, return false. Returning true keeps the task running this tick. Hooks:
onTaskStart, onTaskEnd. Arguments are the strings given at creation: getIntArg(i) = Integer.parseInt or 0 on error or null;
getFloatArg(i) = Float.parseFloat or 0.0 on error; getArg(i) = null when absent. getTickInterval() = 1 (unused).
NBT per action: "ticks" (base), plus its own keys below.

ActionManager (per owner): tasks list, ticks, currentTask = 0, lastTask = -1. onUpdate() runs one task per call:
1. if tasks is not empty: if currentTask < size: if currentTask < 0 then currentTask = 0 and lastTask = -1.
   task = tasks[currentTask]; if currentTask != lastTask: lastTask = currentTask, task.onTaskStart().
   if !task.onUpdateTask(): tmp = currentTask; task.onTaskEnd(); currentTask++; if the task is not an ActionRepeat,
   tasks[tmp] = a fresh copy of the same class with the same arguments (so the queue loops when its Repeat is absent).
   Otherwise (currentTask >= size): clear().
2. Any exception is logged ("Failed to execute task") and ignored. ticks++.
clear(): empties tasks, currentTask = 0, lastTask = -1, ticks = 0. addCommand(owner, class, args) builds the action with its
world, owner tile and manager, and appends it; a construction failure is logged and skipped.

ActionIdle(arg0 = ticks, default 20): onTaskStart: if arg0 > 0, idleTime = arg0. onUpdateTask: while idleTime > 0 it
decrements and returns true; at 0 it returns false. So the task lasts idleTime + 1 calls. NBT: "idleTime", "idleTotal".

ActionRotateTo(arg0 yaw, arg1 pitch; absent = 0): onTaskStart: yaw = float arg0 (absent or bad = 0), pitch = float arg1;
wrap yaw into [0, 360] by +/-360 loops; wrap pitch into [-30, 30] by +/-30 loops. onUpdateTask: sets the owner's
targetYaw and targetPitch, returns true while |rotationPitch - targetPitch| > 0.001 OR |rotationYaw - targetYaw| > 0.001.
NBT: "rotPitch", "rotYaw" (the targets).

ActionRotateBy(arg0 dyaw, arg1 dpitch; absent = +90 for yaw, no pitch change): onTaskStart: ticks = 0; targetYaw = owner.targetYaw
+ dyaw (or +90); targetPitch = owner.targetPitch + dpitch (or unchanged); yaw wrapped into [0, 360] by +/-360 loops; pitch
wrapped by +/-60 loops (a modulo, not a clamp: KEPT QUIRK). totalTicks = max(|dyaw|/4, |dpitch|/4) (never read).
onUpdateTask: sets the owner's targets when they differ by > 0.001; returns true while the turret is still turning on either
axis. FIXED (desync): the Java compared rotationYaw with the owner's targetPitch and rotationPitch with targetYaw, so a rotate-by
never finished (the comparison crosses the axes). This port compares each current angle with its own target.
NBT: "rotPitch", "rotYaw".

ActionRepeat(arg0 = tasks to repeat, arg1 = repetitions, 0 = forever): onTaskStart: tasksToRepeat = max(arg0, 0);
numReps = arg1, or -1 when 0; when not initialised: initialised = true, curReps = 0. Its own onUpdateTask finishes at once.
onTaskEnd: if curReps >= numReps and numReps != -1: initialised = false (the queue moves on). Otherwise curReps++ and
setCurrentTask(current - tasksToRepeat - 1) when tasksToRepeat > 0, else setCurrentTask(-2) (back to the start). The manager
then adds 1, so the last tasksToRepeat tasks run again. NBT: "repInitialized" (boolean), "repTasks", "repCur", "repGoal".

ActionSearchTarget (target finder, server only through the AI queue): onUpdateTask: if the owner is an IAutoSentry and
(target == null or !isValidTarget(target)): box = getTargetingBox(); entities = world.getEntitiesWithinAABB(EntityLiving, box).
(a) First pass, players: for each EntityPlayer in list: level = platform.getUserAccess(player.username); if level.ordinal >=
USER.ordinal (USER or ADMIN) and the player's attack target (player.aD(), the entity the player is attacking) is not null, valid and
not dead: that entity becomes the candidate and the pass stops. FIXED (crash): the Java called getPlatform().getUserAccess with no
null check; a turret without a platform threw inside the queue and logged. Here a null platform means no player is treated as a
user.
(b) If no candidate: smallestDistance = getDetectRange(); for each entity: d = entity.getDistance(x, y, z); if isValidTarget(entity)
and d < smallest: candidate = entity, smallest = d.
(c) setTarget(candidate, override = true) (null clears the target). Returns false (task ends at once).

ActionKillTarget extends ActionSearchTarget: runs the search first (super), then: if the owner is an IAutoSentry:
if !isValidTarget(target): if ticksTarget++ < 10 return true (wait); otherwise setTarget(null, true) and return false.
If the target is valid and canActivateWeapon(): onWeaponActivated(). Returns false. ticksTarget is per instance; the queue
copies the task each cycle, so the 10-tick grace restarts each cycle.

### Sentry turrets: auto targeting

Fields: target (Entity), AIManager (ActionManager for the targeting queue), the patrol queue is the base actionManager.

initiate() (server only): AIManager.addCommand(ActionSearchTarget), (ActionKillTarget), (ActionRepeat). So each tick the
queue runs one of Search, Kill, Repeat in turn: a 3-tick cycle while there is no target and while the target is valid
(Search at tick 1, Kill at tick 2, Repeat at tick 3, then back to Search).

onUpdate(): super.onUpdate() (updateRotation); AIManager.onUpdate(); then, if target == null and server:
actionManager.onUpdate(); if actionManager has no tasks: clear it and queue, in this order, with random values drawn at queue time:
RotateTo(yaw = nextInt(60) + 30, pitch 0), Idle(nextInt(50) + 10), RotateTo(yaw = -(nextInt(60) + 30), pitch 0),
Idle(nextInt(50) + 10), RotateTo(yaw = nextInt(60) + 30, pitch 0), Idle(nextInt(50) + 10). This is the patrol sweep:
it swings 30 to 89 degrees each side of the facing and idles 10 to 59 ticks at each stop.

getTargetingBox(): AABB from (x - R, y - 5, z - R) to (x + R, y + 5, z + R), R = getDetectRange(). (Two unused block reads
in the Java are dropped.)

getTarget(): target. setTarget(t, override): if target == null: set, true; else if override: set, true; else false.

isValidTarget(e): false if e is null; e.isDead; e.isEntityInvulnerable(); e is an EntityAnimal (ox: animals are never
targets); distance e.getDistance(x, y, z) >= getDetectRange(); !lookHelper.canEntityBeSeen(e). For a player: false if
player.capabilities.isCreativeMode (cd.d); false if platform != null and getUserAccess(player.username).ordinal >= USER.ordinal
(authorised players are not targets). Otherwise true.

canActivateWeapon() (auto): false if !isValidTarget(target) or platform == null; if !lookHelper.isLookingAt(target, 10.0): call
lookAtEntity(target) and return false. Otherwise: ticks % getCooldown() == 0 AND platform.wattsReceived >= getRequest() AND
platform.hasAmmunition(conventionalBullet).

### Sentry turrets: gun turret

Constants: getDetectRange = 15 + 10 * platform.getUpgrades("Capacity") (15 with no platform); getCooldown = 5 ticks;
getRequest = 10.0 (joules per shot, the amount taken from platform.wattsReceived); getVoltage = 120.0 V; name key
"tile.turret.0.name".

isRunning(): base && platform.wattsReceived > 0 && !world.isBlockIndirectlyGettingPowered(x, y, z) (a redstone signal stops it).
canActivateWeapon(): super && not redstone powered.

onWeaponActivated(), in order: only if platform != null and target is an EntityLiving and platform.useAmmunition(conventionalBullet)
(one bullet used, even if the hit misses):
1. if random > 0.1 (90%): target.attackEntityFrom(DamageSource.explosion2, 3).
2. look = getDeltaPositionFromRotation(targetYaw, targetPitch) * -3.0; target.knockBack(null, 0, look.intX, look.intZ): a knockback
   of strength 0 (vanilla: halves the target's motion and lifts it by up to 0.4).
3. platform.wattsReceived -= 10.0.
4. On the server, with a 90% chance: spawn an EntityItem at getMuzzle() holding bulletShell (ammo meta 0) with pickup delay 20 ticks.
5. Play sound "rustbm.machinegun" at the turret, volume 5.0, pitch 1.0.
Ammo is not used when the gun has no bullet (checked by canActivateWeapon: hasAmmunition(conventionalBullet)).

### Sentry turrets: railgun

Constants: getVoltage = 220.0 V; getCooldown = 70 ticks (the charge); getRequest = 3,000,000 J; name key "tile.turret.1.name";
addInformation returns 2.0F (the name plus a second line).

Fields: mountedPlayer (EntityPlayer, not saved), entityFake (the seat, not saved), gunChargingTicks (int, 0 = idle), redstonePowerOn,
isAntimatter, explosionSize, explosionDepth, packetGengXin (set and never read).

onUpdate() (replaces the base updateRotation: the railgun never calls updateRotation, so its rotation is never slewed):
1. If mountedPlayer != null: clamp the player's pitch (field A) to [-45, 30] in place; targetPitch = A; targetYaw = the player's
   yaw (field z); rotationPitch = targetPitch * 0.0175, rotationYaw = targetYaw * 0.0175 (radians, KEPT QUIRK: the current
   angles are in radians while the targets and the other turrets' current angles are in degrees).
   Else if entityFake != null: entityFake.setDead(), entityFake = null.
2. If platform != null:
   a. If redstonePowerOn and canActivateWeapon() and gunChargingTicks == 0: onWeaponActivated().
   b. If gunChargingTicks > 0: gunChargingTicks++; if gunChargingTicks >= 70: fire (below), then gunChargingTicks = 0.
   c. On the server every 600 ticks: a world block update at the turret position (name not checked).

Fire (step 2b), with explosionDepth = the shot depth (5 or 10), looping while explosionDepth > 0 and decrementing it each pass:
- hit = rayTrace(2000.0): from muzzle along the current target angles, world.rayTraceBlocks.
- If hit != null and !RustBMSentry.isProtected(world, hit position, FLAG_RAILGUN) and the hit is a block (aoi.a, the tile type):
  - if antimatter: for every Entity in the cube hit +/- 50 (x, y, z): if it is an IExplosive, setDead() on it. KEPT QUIRK: the
    explosives are removed silently, not detonated.
  - if the block id at the hit is not Block.bedrock.blockID (amq.C): setBlock(hit, 0).
  - world.createExplosion(mountedPlayer, hit x, y, z, explosionSize, true, true).
  The loop re-rays each pass, so each pass hits the next block along the same line.
- After the loop (server): send packet 3 to clients within 50.0 (smoke and flame at the muzzle).

onWeaponActivated(), in order: gunChargingTicks = 1; redstonePowerOn = false; isAntimatter = false; play sound "rustbm.railgun" at
the turret (volume 5.0, pitch 1.0). If platform.useAmmunition(antimatterBullet) then isAntimatter = true; else
platform.useAmmunition(railgunBullet). Then platform.wattsReceived = 0.0 (the whole store is spent, not 3,000,000 J).
explosionSize = 5.0, explosionDepth = 5; if antimatter: explosionSize = 8.0, explosionDepth = 10.

canActivateWeapon(): platform != null AND (platform.hasAmmunition(railgunBullet) OR hasAmmunition(antimatterBullet)) AND
platform.wattsReceived >= 3,000,000.

onPowerOn: redstonePowerOn = true. onPowerOff: redstonePowerOn = false (redstone is delivered by the block, see Turret block).

Rider and aim: handlePacketData (server side, from the client): int id. id 1: rotationYaw and rotationPitch = the two floats that follow
(current angles, not targets). id 2: mount(player). id 3 (client only): smoke and flame at the muzzle. Any exception is printed.
Client description packet (l()): id 1 with rotationYaw and rotationPitch.

mount(player): if mountedPlayer == null: on the server, entityFake = new EntityFakeMountable(world, (x + 0.5, y, z + 0.5),
controller = this, sit = false), spawn it, and player.mountEntity(entityFake). Then mountedPlayer = player; player.yaw (z) = 0;
player.pitch (A) = 0.

onActivated(player) (returns true): if mountedPlayer == player: unmount (mountedPlayer = null; player.mountEntity(null); kill the
seat if any; the player is moved 3 blocks up with player.d(0, 3, 0)). Otherwise mount(player). The block calls this on a right click (TileEntityRailgun is an IBlockActivate through IMultiBlock).

getMuzzle(): (x + 0.5, y + 1, z + 0.5) + dir(targetYaw, targetPitch - 10) * 1.9 (the upper half of the two-block shape).
rayTrace(d): from getMuzzle() along dir(targetYaw, targetPitch) for length d, world.rayTraceBlocks.

onCreate(position): setBlock(x, y + 1, z, blockFake) (the upper half, no check of what was there), then the upper tile's
setMainBlock(position). onDestroy(callingBlock): setBlock(x, y, z, 0) and setBlock(x, y + 1, z, 0): breaking either half removes both.

NBT: base keys (yaw, pitch, hp, dir), then the railgun writes "rotationYaw" and "rotationPitch" (targets) and an empty "Items"
list; it reads "rotationYaw" and "rotationPitch" back into the targets and the current angles (times 0.0175).

### Sentry turrets: turret seat

Registered as "RustBMFake", mod entity id 57, track range 50, update frequency 5, velocity updates on. Entity name "Seat" (an()).
Size 1.0 wide, 0.5 high, mount offset = height / 2 (0.25). Created only by the railgun's mount(), server side.

Spawn data (to the client): if controller != null: its x, y, z as ints; then the shouldSit boolean. Client read: controller =
world.getBlockTileEntity(x, y, z); shouldSit read.
Update: if controller == null: setDead(). Else if the controller tile is invalid (r()): setDead(). So the seat dies with its turret.
shouldRiderSit() = shouldSit (false for the railgun). Not collidable and no fall damage (f_() returns false; not read further).
NBT: none (a, read, write are empty): the seat is not saved; the railgun loses its rider on reload.

### Sentry turrets: turret block

Shape and render: custom render (the BlockRenderingHandler id via d(), the renderer is not in this slice). c() and b() return
false (not opaque, not a normal cube). Hardness c(50.0), blast resistance b(100.0). Name "turret". Creative tab RustBMTab.
damageDropped(meta) = meta (each turret keeps its type). ItemBlockTurret: getMetadata(damage) = damage; name = "<item>.<meta>".

Types: meta 0 = GUN (TileEntityGunTurret), meta 1 = RAILGUN (TileEntityRailgun). createNewTileEntity(meta): the matching tile, null
when meta is out of range. Creative list: both metas.

Placement: canPlaceBlockAt: super && the block below is the sentry platform block (blockPlatform, id 3518). Placed by a player:
onBlockPlacedBy computes angle = floor(entity yaw * 4 / 360 + 0.5) & 3 and calls setDirection(...) only when the tile is IRotatable; the
turret tiles do not implement IRotatable (not stored). Then onCreate(position) when the tile is IMultiBlock (the railgun).
Facing: none stored; the turret's side on the platform is set by the platform (setDeploySide), not by the block.

Neighbour change (5-argument a(world, x, y, z, side)): tile = world tile. If !canPlaceBlockAt (no platform below): if tile is
IMultiBlock: onDestroy(tile); drop the block as an item (dropBlockAsItem with the meta, fortune 0); setBlock(x, y, z, 0). Else, if the
tile is IRedstoneReceptor: world.isBlockIndirectlyGettingPowered(x, y, z) ? onPowerOn() : onPowerOff(). Redstone: the turret has no
power of its own, a redstone signal only switches the railgun's redstonePowerOn and the gun's stop-when-powered rule.

Break (6-argument a): if the tile is IMultiBlock: onDestroy(tile) (railgun: both halves); then the normal break.

Click (onMachineActivated): if the tile is IBlockActivate: its onActivated(player). Only the railgun is one; for the gun turret
the click goes to the block below: id = world block id at (x, y - 1, z); if that block is a BlockMachine: its onMachineActivated at
(x, y - 1, z) (the platform's terminal or GUI, sentry_platform). Otherwise false.

Turret GUI: none of its own. A click on the turret opens the platform's screen.

### Sentry turrets: ammunition

Four metas, each a stack of one (creative list: meta 0 to 3). ItemAmmo: setMaxDamage(0) (no durability), has subtypes, default
stack size 64 (Item default, not overridden), texture items.png, icon = base icon + meta. Unlocalized name "ammo." + the stack's
meta name (d()).
- meta 0 bullet_shell: dropped by the gun (90% per shot) as an item, never used as ammunition.
- meta 1 bullet (conventionalBullet): used by the gun (one per shot) and checked by the gun's canActivateWeapon.
- meta 2 railgun_bullet (railgunBullet): used by the railgun (one, when no antimatter bullet is used).
- meta 3 antimatter_bullet (antimatterBullet): used by the railgun first (sets isAntimatter), else railgunBullet.
Platform stock and use: platform.hasAmmunition / useAmmunition (sentry_platform). Recipes (RustBMSentry.init): ammo 1 = tin ingots
(T pattern); bullet = bullet shells plus gunpowder and steel (registry); railgun bullet and antimatter bullet need the bullets above (registry).

### Sentry turrets: quirks and fixes

- FIXED (desync): ActionRotateBy compares crossed axes, so a rotate-by never ends (see Action queue).
- FIXED (crash): ActionSearchTarget and the auto turret's isValidTarget call getPlatform() without a null check in one path; guarded.
- FIXED (crash): TileEntityRailgun.onCreate casts world.getBlockTileEntity to TileEntityMulti with no check; guarded (no tile means no
  setMainBlock).
- FIXED (crash): TileEntityRailgun.onWeaponActivated calls getPlatform() without a null check; guarded (no platform, no shot).
- KEPT: LookHelper.getAngleDif has no absolute value (yaw/pitch pass any difference above 180).
- KEPT: ActionRotateBy wraps pitch with +/-60 loops (a modulo) instead of a clamp.
- KEPT: railgun rotation fields are radians while targets are degrees, and the railgun never slews (no updateRotation).
- KEPT: antimatter removes explosives with setDead (silent, no detonation).
- KEPT: onCreate overwrites the block above the railgun without checking it.
- KEPT: ActionRepeat's "tasks to repeat" arithmetic (cur - n - 1, then +1).
- DEAD: health (100, NBT "hp") is never lowered, and nothing repairs it; only the block break removes a turret.
- DEAD: packetGengXin (never read); totalTicks in ActionRotateBy (never read); MAX_PITCH (never read here).
- DEAD: BlockTurret.a(world, x, y, z, entity) (entity placement hook, empty body; the check against rf is unused).

### Sentry turrets: open questions

- The railgun's second block (RustBMFake, id 3519 "Sentry Multiblock") has no decided block id in the registry list; the ticket
  writer must ask for one (railgun_upper) before its contract is written.
- Whether the sentry_platform slice's TileEntityTurretPlatform gives the turret its tickets through ISpecialAccess
  (getUserAccess) with the same return values; this part reads only.
- Which side calls packet id 2 (mount) on the client for the railgun; the client-side key or GUI is not in this slice.

### Sentry turrets: corrections
- Right click DOES mount: TileEntityRailgun implements IMultiBlock, which extends IBlockActivate, so BlockTurret#onMachineActivated calls
  TileEntityRailgun#onActivated: not mounted: mount(player); the rider again: dismount, seat removed, player moved up 3.0.
  A turret that is not an IBlockActivate passes the click to the machine block below it (the platform).
- The railgun's upper half is the block multiblock_filler. Turret health is never lowered in the Java: kept.
<!-- parts:end -->
