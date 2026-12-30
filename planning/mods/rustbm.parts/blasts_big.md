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
