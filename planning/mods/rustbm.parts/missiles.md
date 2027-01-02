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

- RDaoDan (renderer): texture "/icbm/textures/<name>.png" from models[haoMa].texture (haoMa <= 21) or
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

### Missiles: unread and open

- Not read here: ZhaPin.createBaoZha and kind blast effects (blasts slices); TFaSheDi and TXiaoFaSheQi launch receivers and
  their own target code (launchers slice); RadarRegistry (radar slice); ItGenZongQi (tracker, its getTrackingEntity and item
  id "tracker", not in this slice's list: owner to name); RustBMFlags and the ModFlags registry (protection flags, owner unclear);
  IC2 electric item base (ItIC2ElectricItem, energy ratio); MShouFaSheQi and RDaoDan model classes (geometry, not texture);
  the DAO_DAN_ZUI_YUAN config "Max Missile Distance" (10000), read in ZhuYao only; isCruise() callers.
- Vanilla BlockFluid (akx) and EntityTNTPrimed (pz) identified from names.tsv; no other vanilla guesses.
