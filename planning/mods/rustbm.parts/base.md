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
- Class rustbm/core/RustBMBlock.java:5-31, extends Block (amq). Ctors (id, texture, material) and (id, texture, material, maxMetadata); texture file /icbm/textures/blocks.png.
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
