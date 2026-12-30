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
