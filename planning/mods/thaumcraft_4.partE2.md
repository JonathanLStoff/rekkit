# Thaumcraft 4 (4.2.3.5) - Part E2: essentia tubes, jars, thaumatorium, advanced furnace, crystallizer, reservoir, mirror, essence items, essentia helper

Clean-room behaviour notes from the Java (DIR assets/decompiled/Thaumcraft-1.7.10-4.2.3.5). Coordinates in blocks; px = 1/16 block. Sections are appended in order. Items marked unverified were not confirmed in this pass.

## 1. Essentia tubes (TileTube base, TileTubeValve, TileTubeFilter, TileTubeRestrict, TileTubeOneway, TileTubeBuffer)

### TileTube base (thaumcraft\common\tiles\TileTube.java)

State: facing (default NORTH), openSides[6] (all true), essentiaType/essentiaAmount (single-aspect buffer, capacity 1), suctionType/suction (0 default), venting (ticks), count (random start 0-9), ventColor. Constant freq = 5.

Server tick, in this real order (the Java order is suction, venting check, then transfer; it is not "suction, transfer, venting"):
1. If venting > 0, venting -= 1 (every tick, before the server gate).
2. If count == 0, count = random 0..9 (server and client).
3. Server only, and only when venting <= 0:
   a. count += 1; on even count: calculateSuction(null, false, false), then checkVenting(), then clear essentiaType if essentiaAmount == 0.
   b. When count % 5 == 0 and suction > 0: equalizeWithNeighbours(false) (the transfer step).
4. Client only, while venting > 0: spawn vent particles at the tube centre with random direction from a Random seeded by hashCode*4, velocity components /5. Colour = ventColor.

calculateSuction(filter, restrict, directional): reset suction to 0 and suctionType to null. For each of the 6 sides: skip if directional and side is not the opposite of facing; skip unless isConnectable(side). Read the neighbour (via the connectable-tile helper) as IEssentiaTransport. Accept it when the neighbour's suction type on the facing side is null or equals the filter, and (for no filter) this tube's essentia is empty or matches the neighbour's suction type, or (for filter) this tube's essentia is empty or matches. Let suck = neighbour suction amount on that side. If suck > 0 and suck > this.suction + 1: the new suction type is the neighbour's type (or the filter if the neighbour has none); set suction to suck/2 when restrict, else suck-1. Exceptions are swallowed.

checkVenting(): for each connectable side with a neighbour: if this suction > 0 and neighbour suction amount equals this suction or this suction-1, and this suctionType differs from the neighbour's suction type, then play the vent event (type 1, data = index of suctionType in Config.aspectOrder, or -1) and set venting = 40 ticks.

equalizeWithNeighbours(directional): only when essentiaAmount <= 0. For each connectable side (skip the facing side when directional): the neighbour must allow output to this side; this suction type must be null or match the neighbour essentia type (or neighbour empty); this suction amount > neighbour suction amount; this suction amount >= neighbour minimum suction. Pick aspect = this suctionType, else neighbour essentia type, else neighbour essentia type of UNKNOWN. Move 1 unit: addEssentia(aspect, neighbour.takeEssentia(aspect, 1, side), side). If it moved, with 1/100 chance play the event 0 (creak) and return (one move per transfer step).

takeEssentia(aspect, amount, side): only if canOutputTo(side), essentiaType == aspect, essentiaAmount > 0, amount > 0. Remove 1; clear type at 0. Returns 1 (always moves exactly 1 unit).

addEssentia(aspect, amount, side): only if canInputFrom(side), essentiaAmount == 0, amount > 0. Store aspect, amount 1. Returns 1.

isConnectable/canInputFrom/canOutputTo: face != UNKNOWN and openSides[face]. getMinimumSuction() = 0. renderExtendedTube() = false. setSuction(aspect, n) sets both fields. getSuctionType/getSuctionAmount ignore the side (one value for all sides). getEssentiaType/getEssentiaAmount ignore the side.

Wand (onWandRightClick, the tube's wand use):
- Hit on one of the 6 side faces (subHit 0-5): toggle openSides[side]; play "thaumcraft:tool" at 0.5 volume, pitch 0.9 + rand*0.2; mirror the change onto the neighbouring TileTube on that side (its opposite face); mark both dirty and re-render them.
- Hit on the centre core (subHit 6): rotate facing. Scan a = facing ordinal +1 .. up to 20; the first side (a mod 6) that canConnectSide is not blocked becomes the new facing. (Note: the base tube uses canConnectSide(opposite side); the valve uses the plain side.) Plays the same tool sound.
- Anything else: return 0.
- The wand is a right-click tool: no sneak or hand clicks are read in this method. Hand clicks: none (tubes take no hand input in this class).

Redstone: the base tube does not read redstone. The valve does (below).

canConnectSide(side) and the cuboid shape are in addTraceableCuboids (see pixels below). The tube is a block-container that renders its own connection geometry.

Pipe shape in pixels (addTraceableCuboids, from TileTube.java:442-554):
- Core (subHit 6): box from 0.34375 to 0.65625 on all three axes = px 5.5 to 10.5 (a 5 px cube, centred).
- Each open arm (side 0-5 when canConnectSide): a 0.16-wide square, from 0.42 to 0.58 = px 6.72 to 9.28 (about 2.56 px) across the two non-arm axes, running from the centre to the block face (0.5 long = px 8 from block centre to edge). Down arm (side 0): y 0.00-0.5. Up arm (side 1): y 0.5-1.0. North (2): z 0.0-0.5. South (3): z 0.5-1.0. West (4): x 0.0-0.5. East (5): x 0.5-1.0.
- Arm cross-section: 0.42-0.58 on both axes (px 6.72-9.28).
- Arms exist only for connected, open sides (canConnectSide).

Textures and models: the valve uses ModelTubeValve (texture 64x32). ValveRod: box (-1,2,-1) size 2x2x2 at texture offset (0,10), no rotation; ValveRing also exists in the model class. Unverified: the exact pixel size and offset of the ring. The base tube model is in BlockTubeRenderer (not read in this pass).

Saved data (base): readCustomNBT/writeCustomNBT (TileTube.java:39-66) store the facing, open sides, essentia type and amount, suction type and amount, and venting. Exact key names not measured: unverified.

Oddities and bugs (base):
- Only one essentia unit ever moves per transfer step (every 5 ticks), so throughput is 1 unit / 5 ticks per tube (4 units per second at 20 ticks per second) when suction is present. The port should keep this rate.
- Suction is not stored per side; a tube reports one suction value to all six faces. Recommendation: keep the single value (matches the original behaviour).
- The wand code uses canConnectSide differently in the base tube (opposite side) and in the valve (plain side). Recommendation: keep the original per-class behaviour, or document the choice in the ticket.

### TileTubeValve (extends TileTube)

Behaviour:
- Redstone gate: the valve reads world power at its own block (gettingPower = block is powered by redstone). Checks every 5 ticks (server only).
- allowFlow starts true. When the power state goes from unpowered to powered and allowFlow is true: allowFlow = false, play "thaumcraft:squeek" (volume 0.7, pitch 0.9 + rand*0.2), mark dirty, re-render. When the state goes from powered to unpowered and allowFlow is false: allowFlow = true, same sound and update.
- wasPoweredLastTick is stored and updated every check.
- Client-side visual: rotation moves by 20 degrees per tick toward 360 when closed (allowFlow false, rotation < 360), and toward 0 when open (rotation > 0). The valve rod/ring rotation follows this value.
- isConnectable(face) = face != facing and the base rule. The facing side is never a connection.
- setSuction(aspect, n) only applies while allowFlow is true; a closed valve reports no suction.
- Wand: the same side toggle as the base tube (sides 0-5, also mirrors the neighbour tube). Centre click (subHit 6) rotates facing to the next side that is NOT connectable (plain canConnectSide, not the opposite side). This differs from the base tube.
- NBT: saves "flow" (allowFlow) and "hadpower" (wasPoweredLastTick) on top of the base save.
- The valve never touches the wand's reading of hand clicks.

Pixels: uses the same arm and core geometry as the base tube; the valve visual adds the ValveRod (2x2x2 at offset (0,10) in a 64x32 texture) and a ring (not measured).

Oddities:
- An unpowered valve is open. A powered valve (allowFlow false) reports no suction and so passes no essentia that it would otherwise pull; a valve that is already holding essentia still accepts only through addEssentia when open. The facing side is never a connection. Recommendation: keep the same rule (a closed valve stops suction; the open/closed flag is one bool).
- Sound volume and pitch are the same for open and close.

### TileTubeFilter (extends TileTube, implements IAspectContainer)

- aspectFilter: one Aspect (null default), saved as the tag string key "AspectFilter" (written only when not null; read with Aspect.getAspect).
- calculateSuction always runs with the filter set to aspectFilter (so only that aspect is sucked), and with the caller's restrict/directional flags.
- Acts as a ghost container: getAspects() returns a list with the filter at amount -1 (or null when unset); setAspects does nothing; doesContainerAccept, addToContainer, takeFromContainer (both forms), doesContainerContainAmount, doesContainerContain return false or 0. The filter never stores essentia.
- How aspectFilter is set (wand, GUI or item) is not in this class: unverified (probably set by the block's activation or a wand, not read here).

### TileTubeRestrict (extends TileTube)

- Only override: calculateSuction always passes restrict = true, so every pulled amount is halved (suck/2). Nothing else changes.

### TileTubeOneway (extends TileTube)

- calculateSuction always passes directional = true (only the facing-opposite side feeds suction).
- equalizeWithNeighbours always passes directional = true (only the side opposite facing is the transfer side, the facing side is the output).
- Result: essentia flows one way, out along the facing direction. Recommendation: map directional=true to the facing-only rule in the port.

### TileTubeBuffer (extends TileThaumcraft, implements IAspectContainer, IEssentiaTransport, IWandable)

- Storage: an AspectList of up to MAXAMOUNT = 8 units total (visSize), any mix of aspects. Unlike the tube, it holds many units and many aspects.
- openSides[6] (all true) and chokedSides[6] (byte, 0-2) per side. Neighbour check for a side: any IEssentiaTransport tile on that side (canConnectSide, no facing rule).
- Tick: count++ every tick. Bellows lookup (TileBellows.getBellows over all 6 directions) when bellows < 0 or every 20 ticks. Server only, every 5 ticks while visSize < 8: fillBuffer.
- fillBuffer: scan the 6 sides in order; take the first neighbour that has essentia on the facing side with amount > 0, whose suction on that side is below this buffer's suction on that side, and whose minimum suction is at or below this suction. Pull 1 unit into the buffer and stop (one unit per 5 ticks).
- addToContainer(aspect, am): only am == 1 is accepted; stores it while visSize < 8; returns 0 when stored, else am. Marks the tile dirty and re-renders.
- addEssentia(aspect, amount, face) = amount minus addToContainer, only if the side is open.
- takeFromContainer(aspect, am): only when the aspect amount >= am; removes it.
- takeEssentia(aspect, amount, face): refused when the face is closed. Looks at the neighbour on the given face (its suction on that face, if any). For each other open side, if that neighbour's suction type is the aspect or null, and the neighbour's suction is above the neighbour's suction on this side (suction < sa) and this side's suction is also below sa, the take is refused (returns 0) so the buffer does not drain into a stronger suction. Otherwise amount is capped to the stored amount, and removed in one go.
- setSuction(aspect, n) does nothing. getMinimumSuction = 0 (the other suction getters are not read, see Unverified). renderExtendedTube not read.
- Wand (onWandRightClick, the buffer's wand use): hit on sides 0-5:
  - Sneak plus click: play "thaumcraft:squeek" (volume 0.6, pitch 1.1 + rand*0.2), cycle chokedSides[side] 0 -> 1 -> 2 -> 0 (server only), mark dirty, re-render. Choke levels 1 and 2 are read by the choke code (not read in this pass: unverified).
  - Plain click: play "thaumcraft:tool" (volume 0.5, pitch 0.9 + rand*0.2), toggle openSides[side], mirror the value onto the neighbouring TileTube or TileTubeBuffer on that face (its opposite side), mark both dirty and re-render.
  - Centre (subHit 6) and other hits: nothing.
- Hand clicks: none in this class.
- Redstone: none read.

Pixels: the buffer uses the same tube geometry as the base (core and arms, see above), drawn with its own renderer TileTubeBufferRenderer (uses ModelTubeValve, texture 64x32, the valve rod).

Oddities and bugs (buffer):
- The buffer accepts only single units into storage (am == 1), so a bulk add is refused. Recommendation: keep the single-unit rule.
- The buffer and the tube hold different amounts (buffer 8 total; tube 1). Recommendation: port both as separate types.
- Sneak-click choke cycling is server-only, while plain clicks run the open/close toggle on both sides. Recommendation: keep the same split.


Oddities and bugs (subclass set):
- The valve, oneway and restrict classes all inherit the base tube's TileEntity tick; the valve overrides the tick entirely, so the valve's own tick must still call the base tick (it does, at the end).
- The filter's ghost aspect (-1) is only a display value: it is never counted as stored essentia.

## 2. Jars (BlockJar, ItemJarFilled, TileJarFillable, TileJarFillableVoid, TileJar, TileJarBrain, TileJarNode)

### BlockJar (thaumcraft\common\blocks\BlockJar.java)

- Block container with one block and metadata variants: 0 = fillable jar (essentia), 3 = void jar (TileJarFillableVoid), 1 = brain jar (TileJarBrain, xp), 2 = node jar (TileJarNode). Sides: iconJarTop, iconJarSide, iconJarBottom, iconLiquid, and void variants iconJarTopVoid and iconJarSideVoid (texture names from the icon register; not measured in px).
- Bounding box for selection and collision: min (0.1875, 0.0, 0.1875) to max (0.8125, 0.75, 0.8125) = px 3 to 13 horizontally, 0 to 12 px tall. The block is a glass-style, non-opaque, non-cube render (renders through the custom jar renderer; BlockJarRenderer).
- Placement (func_149689_a, on placed by entity): the jar takes its facing from the player's yaw: quarter 0 -> facing 2 (north), 1 -> 5 (east), 2 -> 3 (south), 3 -> 4 (west). Only applies to TileJarFillable.
- Right-click (func_149727_a):
  - Brain jar (TileJarBrain): sets eatDelay = 40. Server: takes a random number of xp from 0 to min(xp+1, 64)-1; spawns XP orbs (EntityXPOrb split into orbs of the game's standard sizes), marks dirty. Client: plays "thaumcraft:jar" at volume 0.2, pitch 1.0.
  - Sneak-click on the jar's facing side (side == facing) while it has an aspect filter: clear aspectFilter; drop one item of ItemResource meta 13 (the label item, "page" sound client-side, 1.0, 1.0). The label is removed and dropped at offset 1/3 block toward that face.
  - Sneak with an empty hand on a fillable jar: amount = 0; aspect cleared when no filter; client plays "thaumcraft:jar" (0.4, 1.0) and "game.neutral.swim" (0.5, pitch 1.0 + random variation * 0.3). This empties the jar.
  - Hand holds the label item (ItemResource meta 13) and the jar has no filter: if empty and the held item has no aspects: do nothing (return true). If empty and the held item has aspects: take its first aspect. Otherwise decrement the held item by 1, call the placed-by logic, set aspectFilter = aspect (the label now locks the jar to that aspect), play "thaumcraft:jar" (0.4, 1.0) client side.
- getDrops (metadata 0 or 3 = fillable/void jar): drop an ItemJarFilled. If the jar is empty and has no filter, drop a plain block item instead. Void jar: drop meta 3 of the item. If amount > 0, store the aspect and amount on the item (AspectList of one aspect). If a filter is set, store the tag string key "AspectFilter" in the item's NBT.
- getDrops (metadata 2 = node jar): only when the node jar has drop enabled and has aspects; drops an ItemJarNode with the aspects and node attributes (type, modifier, id).
- Breaking (func_149749_a): for the brain jar (md 1), drops the stored xp as XP orbs at the block, then the normal break.
- Redstone comparator value (func_149736_g): brain jar: floor(xp / xpMax * 14) + (1 if xp > 0). Fillable jar: floor(amount / maxAmount * 14) + (1 if amount > 0). Max comparator 15.
- Gets no hand clicks beyond the ones above. Sound: "thaumcraft:jar" and "thaumcraft:page" only.

### ItemJarFilled and TileJarFillable

Not read in this section yet; see section 2b when appended.

### TileJarFillableVoid (extends TileJarFillable)

- int count (ticks). Overrides addToContainer (lines 10-31), getMinimumSuction (34-36), getSuctionAmount (39-41), and the tick (44-48). Behaviour detail: read in section 2b.

Oddities (2):
- The label is an item (ItemResource meta 13) and is consumed on use; sneak-click returns it to the player. Recommendation: keep the consume and return rule.
- Brain jar xp is returned on break and on each right-click: the right-click pays out random xp (0..63) rather than a fixed amount. Recommendation: keep random payout in the port, or document the choice.

### 2b. Fillable jar tile, void jar, filled jar item

TileJarFillable (thaumcraft\common\tiles\TileJarFillable.java):
- Fields: aspect (current), aspectFilter (label lock, null = any), amount (max 64, maxAmount = 64), facing (default 2), forgeLiquid, lid (0). Ticks: canUpdate true; base tick, then every 5 server ticks while amount < maxAmount: fillJar.
- NBT: "Aspect", "AspectFilter" (tag strings), "Amount" (short), "facing" (byte).
- addToContainer(aspect, am): am 0 returns 0. Accepts when amount < 64 and the aspect matches the stored aspect, or the jar is empty (then the aspect is set). Adds min(am, 64 - amount). Returns the leftover. Marks dirty and re-renders.
- takeFromContainer(aspect, am): only when amount >= am and aspect matches. Removes; when amount hits 0 the aspect is cleared.
- doesContainerAccept(tag): true, or only the filter aspect when a label is set.
- Essentia side: only the UP face is a connection (isConnectable, canInputFrom, canOutputTo all true for UP only). renderExtendedTube = true (the tube above is drawn as connected).
- getMinimumSuction: 64 when filtered, else 32. getSuctionType: the filter when set, else the aspect. getSuctionAmount: 64 (filtered) or 32 (unfiltered) while amount < 64; 0 when full. setSuction does nothing.
- getEssentiaType = aspect; getEssentiaAmount = amount.
- takeEssentia(aspect, amount, face): UP only; takes the full amount via takeFromContainer (returns amount, or 0 when refused).
- addEssentia(aspect, amount, face): UP only; returns amount minus addToContainer result.
- fillJar (every 5 ticks): the tube above (UP) must accept output on DOWN. Pick the aspect: the filter if set, else the stored aspect when amount > 0, else the aspect of a neighbour that has essentia and whose suction is lower than this jar's suction (and this suction >= neighbour minimum). If an aspect was chosen and the neighbour's suction is lower than this jar's suction, move one unit (takeEssentia 1) into the jar.
- Clean-room note: a jar with a label pulls only its label aspect; an unlabelled jar pulls whatever it holds or the first matching neighbour aspect.

TileJarFillableVoid (extends TileJarFillable, the void jar, meta 3):
- addToContainer: accepts any amount when empty or when the aspect matches (aspect set to the new one). Adds the whole amount and clamps at 64 (the excess is lost, returns 0). The void jar never refuses; excess essentia is destroyed. Marks dirty only when it was not full.
- getMinimumSuction: 48 when filtered, else 32. getSuctionAmount: 48 when filtered and not full, else 32 (it always suctions, even when full).
- Tick: every 5 server ticks, fillJar (the same pull as the fillable jar, using the same rules).

ItemJarFilled (thaumcraft\common\blocks\ItemJarFilled.java):
- Item form of a jar. Metadata 0 (normal) and 3 (void). Tooltip (func_77624_a): one line per stored aspect "name x amount" (or the unknown-aspect string when the player has not discovered it); then the filter aspect name in purple (or unknown). Uses the research knowledge check per player.
- Placing (func_77648_a): targets the adjacent block when the clicked block is not replaceable; grass/plant-like blocks (Blocks.tallgrass-like, deadbush-like) and replaceable blocks are used directly; a lantern-like block at meta < 1 forces side 1. Checks the jar can be placed (blockJar placeable at that spot, player permission). Places the block, then on the placed TileJarFillable: if the item has exactly one aspect, set aspect and amount to it; if NBT has "AspectFilter", set aspectFilter. Plays the block's place sound. Decrements the stack by 1.
- getAspects(stack): AspectList read from the stack NBT, null when empty or no NBT. setAspects writes it back. getFilter reads "AspectFilter" tag string.
- Stack size: not measured here (unverified; expected 1 for a jar item with NBT).

Oddities and bugs (2b):
- The void jar destroys overflow essentia (returns 0). Recommendation: keep it (it is the design of the void jar).
- Filtered jars pull at 64 suction, unfiltered at 32, so filtered jars win the suction race. Recommendation: keep both numbers.
- Items with several aspects only restore a single aspect on placement (aspects.size() == 1 check): a jar item with more than one aspect loses the amount on placement. Recommendation: keep the one-aspect rule, and restore nothing when more than one aspect is stored (or store the one aspect only), recorded in the ticket.
- Placing a jar item restores the filter only; the stored amount is only written when the item has exactly one aspect.
- Unverified: exact pixel size of the jar model and the lid, the label texture, and the ItemJarFilled stack size.

## 3. Thaumatorium (TileThaumatorium, TileThaumatoriumTop, ContainerThaumatorium, GuiThaumatorium)

Structure
- Two-block machine: the base TileThaumatorium and a top block (TileThaumatoriumTop) directly above it. The top finds the base at y-1 on each tick until it links; if none is found it sets metadata 9 on itself (meaning unverified). The top proxies every IAspectContainer/IEssentiaTransport call to the base and returns 0, false or null when unlinked. The top has no slots of its own: its ISidedInventory methods are stubs (unverified detail).
- Heat source: the block two below the base (y-2) must be fire material or lava material, or the airy block with metadata 1 (ConfigBlocks.blockAiry md 1). Checked at counter 0 and every 40 ticks; stored in heated.
- Upgrades: checked every 40 ticks with getUpgrades. Counts brainboxes (blockMetalDevice md 12, TileBrainbox facing toward the base) at y 0 and y 1 on the four horizontal sides, not the facing side and not the bottom. maxRecipes = 1 + 2 per brainbox (max 17 with 8 boxes). The queue is trimmed from the end when maxRecipes drops.

GUI and container (ContainerThaumatorium.java:20-37)
- Input slot 0 (the catalyst item, one item): slot x 48, y 16.
- Player main inventory: 3 rows of 9, slot x = 8 + 18*col, y = 84 + 18*row.
- Player hotbar: 9 slots, x = 8 + 18*col, y = 142.
- The GUI texture, title and output picture positions (GuiThaumatorium, 300 lines: drawAspects, drawOutput, the recipe buttons at mouse click) are not measured here: unverified. The GUI shows the queued recipes as clickable entries with their aspect costs (drawAspects) and the output (drawOutput).

Recipe choice (ContainerThaumatorium.updateRecipes, button handler)
- The list shows crucible recipes that either (a) the player has completed research for and whose catalyst matches the current input, or (b) that are already queued (matching hash).
- Clicking a recipe that is queued removes it (and resets the current craft index to -1). Clicking one that is not queued appends its essentia copy, the clicking player's name, and its hash to the queue. The click path does not check maxRecipes: the queue can be longer than maxRecipes until the next upgrade check trims it (oddity).

Tick (TileThaumatorium.func_145845_h, server)
- Does nothing unless heated, not powered by redstone at the block, counter % 5 == 0, and the queue is not empty.
- No input item: currentSuction = null, stop.
- Selects the current craft: if the index is invalid or the recipe's catalyst no longer matches the input, the first queued recipe whose catalyst matches the input is chosen. None matches: stop.
- Output: if the block in front (facing side, same y) is an inventory, the output item is first simulated into it; if it does not fit, stop (wait).
- Missing essentia: the first aspect (sorted) where stored < required. If none is missing: completeRecipe. Otherwise currentSuction = that aspect and fill().
- fill(): scans the neighbours at y and y+1 on the three sides that are not the facing side (not down). Pulls 1 unit of the needed aspect from a neighbour that has essentia, whose suction on that side is below this block's suction, and whose minimum suction is at or below this block's suction (one unit per 5 ticks, the first hit wins).
- completeRecipe: needs the recipe to match the stored essentia and the input, and one input item to be removable. Clears essentia, fires the player-crafting event for the queued player, puts the output into the front inventory (committed); any leftover is dropped as an item at 0.66 block in front of the facing side, velocity 0.075 forward and 0.025 up. Plays "random.fizz" (volume 0.25, pitch 2.6 + (rand - rand) * 0.8). Resets currentCraft to -1 and marks dirty.
- Essentia intake (addToContainer): accepts only up to (recipe requirement - stored) of the current recipe.
- Venting: a server event with id >= 0 sets the client venting to 7 ticks; the client then draws white vent particles in front of the facing side.

Speed and essentia use
- One essentia unit per fill step, one step per 5 ticks (4 units per second) while heated and unpowered. A craft's total time is its essentia total times 5 ticks, plus the wait for the output space.

Saved data
- readCustomNBT/writeCustomNBT/func_145839_a/func_145841_b store the input, essentia, queued hashes, queued essentia lists, and queued players (exact keys not measured: unverified).

Oddities and bugs (3)
- addToContainer reads currentRecipe.aspects before the null check on currentRecipe: a null recipe throws. Recommendation: guard the null first in the port.
- The click path adds recipes without a size check (see above). Recommendation: refuse a new queue entry at or above maxRecipes, and say so in the ticket.
- Recipe index bookkeeping: removing a queued recipe resets currentCraft to -1 for every removal. Recommendation: keep the reset; it forces a rescan.
- Redstone blocks the whole machine (no craft, no fill) while powered at the base block.
- Unverified: the top's metadata 9 meaning, the ISidedInventory side rules, GUI pixel layout beyond the slots above, NBT keys.

## 4. Advanced alchemy furnace (TileAlchemyFurnaceAdvanced, nozzle partly read)

Stored state (TileAlchemyFurnaceAdvanced.java:18-181)
- aspects (AspectList of smelted object tags), vis (sum of stored units), maxVis = 500 (storage cap in units).
- heat (fire pool), power1 (entropy pool), power2 (water pool); each capped at maxPower = 500 for refill purposes (a pool can exceed 500 only through the final drain step).
- processed (ticks busy, counts down by 1 each tick), destroy (self-destruct flag), count (tick counter).
- NBT: vis, heat, power1, power2 (shorts), and the aspects list. processed, count and destroy are not saved.
- Render bounding box: x -1..+2, y 0..+2, z -1..+2 (3x2x3 area around the block).

Rates (server, every 5 ticks, counter count % 5 == 0)
- heat: heat -= 1, then drains 50 FIRE vis from the vis network into heat when heat is at or below 500 (drain amount 50 per step).
- power1: drains 50 ENTROPY vis when power1 <= 500.
- power2: drains 50 WATER vis when power2 <= 500.
- So each pool gains about 50 per 5 ticks (10 per second) while under the cap, minus 1 per 5 ticks for heat (the heat decrement).
- Block update is sent only when heat crosses a multiple of 50.

Processing (process(stack), server call from the nozzle or the item input)
- Only when processed == 0 and the item has object tags (with bonus tags added) and the stored total plus the item's visSize is at or below maxVis (500).
- Let aa = visSize of the item's tags. Accept only when aa * 2 <= heat and aa <= power1 and aa <= power2.
- Cost: heat -= 2*aa, power1 -= aa, power2 -= aa.
- Busy time: processed += 5 + max(0, (1 - heat/500) * 100) ticks, computed after the heat is spent (the lower the heat, the longer the busy time: up to 105 extra ticks).
- Adds the tags to aspects, vis = aspects.visSize(), marks dirty.

Self-destruct (destroy flag)
- When set, the furnace replaces each neighbour of its own block in the 3x2x3 area (y 0..1, all x and z, not itself) and itself with the block made from that block's dropped item (the item-to-block id), using the item's damage value as metadata and flag 3. The tick then returns. Nothing is dropped as an item; the replaced blocks are not refunded (exact drop behaviour beyond this: unverified).

Oddities (4)
- The heat drain uses "heat <= maxPower" before the add, so the pool can overshoot 500 by up to 50. Recommendation: keep the overshoot rule or clamp at 500 and say so in the ticket.
- Busy time is computed after the heat is spent, so a bigger item finishes sooner only when the heat stays high. Recommendation: keep the order.
- processed is not saved: a reload during a busy time resets it to 0 (the item then can be accepted at once). Recommendation: save it in the port.
- destroy is not saved and has no path that sets it in this class: unverified (set by a nozzle or an admin action, not read).

### 4b. Advanced alchemy nozzle (TileAlchemyFurnaceAdvancedNozzle)

- Link: on each tick, when no furnace is linked, it looks at the six neighbours for a TileAlchemyFurnaceAdvanced and links to the first one found (facing = the direction toward the furnace; facing UNKNOWN until linked, null-checked after).
- Not an input container: addToContainer returns the amount unchanged and addEssentia returns 0 (the nozzle never accepts essentia).
- Output only: getAspects returns the furnace's aspects list (null when unlinked). takeFromContainer removes the requested amount from the furnace's aspects (if present), resyncs the furnace vis, and marks the furnace dirty and re-renders. takeEssentia delegates to takeFromContainer when canOutputTo(face) (the nozzle's own output rule, not read: unverified).
- Essentia view: getEssentiaType returns the furnace's first aspect; getEssentiaAmount returns that aspect's amount. Bug: the method returns a null Integer when unlinked (see oddities).
- Suction: getSuctionType null, getSuctionAmount 0 (the nozzle pulls nothing).

Oddities (4b):
- getEssentiaAmount returns null when unlinked, which unboxes to an NPE in the caller. Recommendation: return 0 when unlinked; the port has no null int.
- getEssentiaType indexes aspects.getAspects()[0] with no empty check: it throws on an empty furnace list. Recommendation: return null for an empty list.

## 5. Essentia crystallizer, reservoir, mirror, essence items

### TileEssentiaCrystalizer (thaumcraft\common\tiles\TileEssentiaCrystalizer.java)

- One stored aspect (aspect, null when empty), capacity 1. facing (default DOWN). NBT: "Aspect" tag string and "face" byte (facing ordinal).
- progress up to progMax = 200 ticks. Visual state: spin, spinInc, and colour (tr/tg/tb, cr/cg/cb) with venting ticks.
- Essentia side: connects and accepts input only on the facing side (isConnectable, canInputFrom both face == facing). canOutputTo is always false (it never gives essentia back). takeEssentia returns 0.
- addToContainer: accepts one unit only when empty (aspect set, am reduced by 1); returns the leftover.
- takeFromContainer(aspect, 1): clears the stored aspect when set (used by the crystal output path).
- Suction (getSuctionAmount): 0 while powered by redstone; 128 on the facing side when empty; 64 otherwise. Suction type null. Minimum suction 0.
- getAspects: 1 unit of the stored aspect (or empty). doesContainerAccept: true.
- Tick (func_145845_h): calls the base tick, then progress logic (not read beyond line 200: unverified detail of the finish output; the item produced is a crystal of the stored aspect, per the essence items below).

Oddities (5a):
- The crystallizer accepts only on its facing side and gives nothing back: a full crystallizer blocks its input tube. Recommendation: keep it.

### TileEssentiaReservoir (IAspectSource, IWandable, IEssentiaTransport)

Not read yet: see section 5b when appended.

### TileMirrorEssentia (IAspectSource)

Not read yet: see section 5b when appended.

### ItemEssence (phial), ItemCrystalEssence, ItemWispEssence

Not read yet: see section 5b when appended.

## 6. Essentia drawing helper (common/lib EssentiaHandler, thaumcraft\common\lib\events\EssentiaHandler.java)

- Static helper used by machines that pull essentia from the world (drainEssentia, findEssentia). Not a tile: no state of its own beyond static caches.
- Caches: sources (per tile location, list of up to the scanned source coordinates), sourcesDelay (per tile location, a wall-clock time), sourceFX (client effect list by key string).
- DELAY = 5000 ms (5 seconds): a failed scan is not retried for 5 seconds (sourcesDelay), and a failed drain or find clears the cached source list and starts the same 5 second delay.
- Scan (getSources): called when a tile location has no cached list. Skipped while the delay is active. Scan range r (the caller's range argument):
  - Direction given: only one face direction. For a vertical direction, the square of side 2r+1 in x and z, running from offset 0 to r-1 (r cells) along y. For a horizontal direction, a square of side 2r+1 across the other two axes, running r cells (0 to r-1) forward.
  - Direction UNKNOWN: a full cube of side 2r+1 in every axis, starting from -r (the centre cell is skipped).
  - Each cell with an IAspectSource tile is added, except a mirror that is linked to this tile's own mirror (the link check on the mirror's linkX/linkY/linkZ/linkDim).
  - An empty list sets the 5 second delay.
- drainEssentia(tile, aspect, direction, range, ignoreMirror): walks the cached sources in order. Stops (break) at the first source that is no longer a source tile. Skips mirrors when ignoreMirror. The first source whose takeFromContainer(aspect, 1) succeeds sends a visual packet (source to target, colour from aspect) to players within 32 blocks and returns true. If none succeeds, the cache is cleared and the delay set.
- findEssentia: same walk, but only checks doesContainerContainAmount(aspect, 1) and returns true; no removal, no effect packet.
- refreshSources(tile): clears the cached list for that tile at once (used after a change).
- EssentiaSourceFX: start and end chunk coordinates, tick count and colour. Client effects are keyed by a string (exact key format: unverified).
- The wall-clock delay (5000 ms) is real time, not game ticks. Recommendation for the port: convert to ticks (100 ticks), and say so in the ticket.

Oddities (6):
- The drain loop breaks at the first missing source, so a single missing tile in the list hides all later sources until the next scan. Recommendation: continue past it, or drop only that entry.
- The delay is wall-clock, so a fast tick rate or a paused server behaves differently. Recommendation: ticks.
- The "cc < range" bound means a forward scan of range r covers r cells, not r+1; check the range value used by callers.

### 5b. Reservoir, mirror, essence items (read in this pass)

TileEssentiaCrystalizer tick (completes section 5a):
- Every 5 server ticks while unpowered: with no aspect stored, fillReservoir is called (not read: unverified) and progress is reset to 0. With an aspect: progress += 1 + 2 * drainVis(EARTH, amount), where amount = min(20, max(1, (200 - progress) / 2)). So progress grows fastest when it is low, and uses Earth vis from the network.
- At progress >= 200: eject() (the crystal output, not read: unverified), aspect cleared, progress 0, marked dirty.
- Client: the colour blends toward the aspect colour (divided by 220) at +0.05 per tick.

TileEssentiaReservoir (IAspectSource, IWandable, IEssentiaTransport):
- Stores an AspectList (essentia) up to maxAmount = 256 total units. facing default DOWN. displayAspect for the client.
- Server tick: every 5 ticks while visSize < 256, fillReservoir (body not read: unverified; it pulls essentia from its connected sources).
- Client only: creak sound "thaumcraft:creak" (volume 1.0, pitch 1.4 + rand*0.2) with chance 1 in (500 - visSize) per tick while it holds essentia. Every 20 ticks the display aspect cycles through the stored aspects (index = count/20 mod size) and the colour fades over 20 ticks.
- Wand: sneak-click sets facing to the clicked side; plain click sets facing to the opposite of the clicked side. Marks dirty and re-renders. Returns 0; the wand's no-target overload returns null.
- Redstone: none read. Its connection rule (which faces connect) is not read: unverified.

TileMirrorEssentia (IAspectSource), a linked remote source:
- Link state: linked, linkX/linkY/linkZ/linkDim (target mirror), linkedFacing (default UNKNOWN, set on first use from the target's metadata). Methods restoreLink, invalidateLink, isLinkValid, isLinkValidSimple, isDestinationValid (bodies not read: unverified).
- Tick: every inc ticks (inc starts at 40): if the link is not simply valid, inc += 20 (up to 600) and restoreLink; otherwise inc = 40.
- takeFromContainer(aspect, amount): only when the link is valid and amount <= 1. Gets the target world; if linkedFacing is UNKNOWN it is set from the target's metadata (mod 6). Then drains from the target mirror with EssentiaHandler.drainEssentia(target, aspect, linkedFacing, range 8, ignoreMirror = true): so a mirror takes from the sources around its partner, never from another mirror.
- Oddity: linkedFacing is set from the target world without a null check, so a target in an unloaded dimension (targetWorld null) throws at the target lookup on the next line. Recommendation: return false when the target world is null.

ItemEssence (phial, thaumcraft\common\items\ItemEssence.java):
- Stack size 64, has subtypes, no durability (max damage 0), creative tab Thaumcraft.
- Meta 0: the empty phial (icon "thaumcraft:phial", one pass). Meta 1 (and other non-zero meta): the filled phial, two passes, the second pass (overlay "thaumcraft:essence") tinted by the first aspect's colour (white when there is none). Meta 1 is the only non-zero value handled for the tint.
- Implements IEssentiaContainerItem: holds one aspect list on NBT (the same AspectList NBT as jars).

ItemCrystalEssence (thaumcraft\common\items\ItemCrystalEssence.java):
- Stack size 64, has subtypes, no durability, creative tab Thaumcraft. Creative list: one entry, meta 0. Icon "thaumcraft:crystalessence". Tooltip: one line per aspect "name x amount" (or unknown when not discovered), sorted. Holds aspects in its NBT (IEssentiaContainerItem).
- Its display list (displayAspects) is every aspect; the crystal's aspect is set by the crystallizer eject (not read: unverified).

ItemWispEssence (thaumcraft\common\items\ItemWispEssence.java):
- Stack size 64, has subtypes, no durability, creative tab Thaumcraft. Icon "thaumcraft:wispessence".
- Creative list: one stack per aspect in the registry, each holding 2 units of that aspect. Tooltip as for the crystal.
- Holds aspects in NBT (IEssentiaContainerItem).

Oddities (5b):
- The mirror's cross-dimension null target (above). Recommendation: null check.
- The crystallizer's finish output and the reservoir's fill logic are not read: marked unverified above.
- Essence phials, crystals and wisps share the same aspect NBT: a port should share one container-item helper.

## Unclear after this pass (unverified)
- TileEssentiaCrystalizer.eject, TileEssentiaCrystalizer.fillReservoir, TileEssentiaReservoir.fillReservoir and connection rule, TileMirrorEssentia link methods (bodies), TileTubeBuffer suction getters and choke use, TileThaumatorium NBT keys and GUI pixel layout, TileThaumatoriumTop side rules and metadata 9 meaning, AlchemyFurnaceAdvanced self-destruct trigger.
- Item stack sizes for the jar item and the essence items are set in code paths not read (phial/crystal/wisp: 64 confirmed).
