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
