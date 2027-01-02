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
