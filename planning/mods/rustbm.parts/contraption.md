# RustBM slice: contraption (Voltz 1.1.4 / RustBM 1.0.6.168, Java `rustbm/wanyi`)

Source: `assets/decompiled/RustBM_Contraption_v1.0.6.168/icbm/wanyi/` (classes BBuoLiPan, BEnNiu, BZha, IBZha, BYinGanQi,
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
