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
