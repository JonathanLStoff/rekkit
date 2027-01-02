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
- Background (drawBackgroundLayer): texture "/icbm/textures/gui_radar.png", drawn at containerPos = ((width - xSize)/2, (height - ySize)/2), full xSize x ySize. Then radarCenter = (containerPosX + xSize/3 - 10, containerPosY + ySize/2 + 4); radarMapRadius = 500/71 blocks per pixel; info strings reset.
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
- Background: texture "/icbm/textures/gui_empty.png", drawn at containerWidth/Height = ((width - xSize)/2, (height - ySize)/2), full size.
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
- Field fangXiang = 3 (byte): stored ForgeDirection ordinal; 3 = NORTH by default.
- getDirection = ForgeDirection.values()[fangXiang]; setDirection(dir) stores dir.ordinal() as a byte. Rotatable: 6 facings.
- NBT: "fangXiang" (byte), read and written.
- handlePacketData: empty.
- No tick, no GUI, no own getRequest or getVoltage in these 35 lines: energy comes from TIC2Runnable (the base's getRequest is not in this slice; "not found").
- Its use by the launchers (the missile path that reads it) is not in this class; the launchers slice reads it.
- Model RYinDaoQi: MYinDaoQi, texture "missile_coordinator_off.png" and "missile_coordinator_on.png" (on/off by whether it is powered, from the render's branch, lines 15-46 not read).
- Shape: single block.

## Hand tools

### radar_emp: radar gun
- Class ItLeiDaQiang extends ItIC2ElectricItem (zhapin/dianqi/ItLeiDaQiang.java:15-119). Id from ctor (int par1, int par2); name "radarGun"; creative tab RustBMTab; texture "/icbm/textures/items.png".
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
- Class ItGenZongQi extends ItIC2ElectricItem (Contraption rustbm/core/ItGenZongQi.java:9-94). Id from ctor (int id); c(0) meta; name "tracker"; tab RustBMTab; texture "/icbm/textures/tracker.png".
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
  - Bind: texture "/icbm/textures/tracker.png".

## Open questions

- The world flag in the needle (mc.e.u.d()) is not resolved from names.tsv; left as "unresolved".
- ySize of both GUIs and getVoltage of the radar tile (from TileEntityElectricityRunnable) are not in this slice.
- The EMP's TIC2Storable base (sides, store) is not read in this slice.
