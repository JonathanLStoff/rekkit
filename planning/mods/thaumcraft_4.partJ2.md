# Thaumcraft 4 part J2: mirrors, arcane doors and wards, hungry chest and magic box, lifter, hole, candles, crystals, nitor, tables, cosmetic blocks, arcane furnace, pure and death fluids

Source: assets/decompiled/Thaumcraft-1.7.10-4.2.3.5 (behaviour only, written in our own words). Sections follow the J2 slice order.

## 1. Mirrors (BlockMirror, TileMirror, TileMirrorEssentia, BlockMirrorItem, ItemHandMirror, GuiHandMirror)

### Block and metadata
- BlockMirror is a container block with a tile entity. Metadata 0 to 5 is a wall-mounted item mirror (the facing is the side it hangs on); metadata 6 is the essentia mirror (TileMirrorEssentia). Metadata 6 uses a second tile class and drops as metadata 6 (essentia) or 0 to 5 (item).
- Item variant (BlockMirrorItem) has five icons, one per item-mirror facing set; it uses its own placement hook (onItemUseFirst) that performs linking on right click. Renders with a render-pass split (one pass for the frame, one for the glowing face). Not hidden in creative.
- Placement: the item-mirror block is only allowed where the face it attaches to is a solid side (the six faces are checked by the placement test). Mirror metadata for placement is 0 to 5 for item mirrors and 6 for the essentia mirror; the placement remap clamps any placed meta above 6 to 6 and any meta from 1 to 5 to 0.
- Neighbour update: when the attached face stops being solid, the block drops itself (as the item with its saved link) and removes itself from the world. Solid-side test is exactly the attach face in the facing direction.
- The block has no collision, uses a thin box along the attach face, and is not opaque. Right-click on the block itself is consumed (returns true) and does nothing by itself; linking is done with the item.
- Drops: the mirror always drops one item. If the tile has a valid link, the drop carries NBT: linkX, linkY, linkZ, linkDim, and dimname (the dimension provider name). The item's metadata is set to 1 (item mirror, linked) or 7 (essentia mirror, linked). The tile's link is then invalidated (the other end is unlinked).

### TileMirror (item mirror, 1.7.10 Thaumcraft 4)
- Stored fields: linked (bool), linkX, linkY, linkZ, linkDim, instability (int), count (tick counter, starts 0), inc (retry interval, starts 40), outputStacks (list of stacks), plus an output stack list (outputStacks) that holds transported items and is exposed through the inventory methods.
- Saved NBT: linked, linkX, linkY, linkZ, linkDim, instability. The output stacks are saved with the inventory save path.
- Ticks every tick (canUpdate true, server side only for logic):
  - tickrate = instability / 50. If tickrate is 0, or count is a multiple of tickrate squared, eject() runs.
  - checkInstability() runs every tick.
  - count increments. Every inc ticks: if the link is not valid in the simple sense, inc grows by 20 (max 600) and restoreLink() runs. If the link is valid, inc resets to 40.
- eject(): if there are output stacks and count is above 20, pick a random output stack, spawn one copy (count 1) into the world at the mirror's facing side as an item entity (offset 0.3 out of the wall, velocity 0.15 along the facing, pickup delay 20 ticks). On success the stack shrinks by 1, the instability rises by 1, and the block sends a block event (redstone-style visual pulse). Empty stacks are removed.
- Instability: addInstability adds to the local value; if the other end is in a loaded chunk, it adds the same amount to the other end and clamps that at 0. checkInstability decays instability by 1 every 20 ticks (on count % 20 == 0), and if instability is still above 0 it drains 1 point of Order vis from the local node each tick (VisNetHandler drain), and passes the drained amount back as negative instability to the other end.
- Link check (isLinkValid): if the target dimension or tile is missing, or the other end is not linked back at this exact position and dimension, the link is cleared on both sides that can be reached and the block is marked for update. isLinkValidSimple is the same check without clearing.
- restoreLink(): if the destination is valid, it sets the other mirror to linked to this position and dimension, and sets this one linked too. Used by the retry timer.
- isDestinationValid(): the target dimension must exist, the target must be a mirror, and the target must not already be linked elsewhere (its isLinkValid must be false). If the target tile is missing, this mirror clears its link.
- transport(EntityItem): if this mirror is linked and valid, it moves the whole item stack into the linked mirror's output list (addStack), adds instability equal to the stack size, kills the item entity, marks both ends dirty and sends a block event to this block. Returns false otherwise, so the item stays in world.
- Changing the other end: destroying either end invalidates the link (both sides cleared, chunk must be loaded to clear the other side).

### TileMirrorEssentia (essentia mirror, metadata 6)
- Fields: linked, linkX, linkY, linkZ, linkDim, linkedFacing (default UNKNOWN), count, inc (40).
- Saved NBT: link fields and linked flag (with linked facing handled on read/write).
- Acts as an aspect source (IAspectSource): holds an AspectList. It accepts essentia from any side and forwards it to the linked mirror. Its container methods (doesContainerAccept, addToContainer, takeFromContainer, doesContainerContain) work on its own list and the linked end's list. Its link restore and validity checks mirror TileMirror, but use the linked facing as well.
- Its link is restored on the same retry timer as the item mirror.

### ItemHandMirror (hand mirror item, relics package) and GuiHandMirror
- ItemHandMirror (relics package, uncommon rarity, one per stack, max stack 1, no durability, Thaumcraft tab): right-click on an item mirror (block) while the mirror is valid stores linkX, linkY, linkZ, linkDim and dimname in its NBT, plays thaumcraft:jar (volume 1.0, pitch 2.0), and shows the chat line tc.handmirrorlinked. Right-click in the air with a link: if the target tile is no longer a mirror, the NBT is cleared, thaumcraft:zap plays (volume 1.0, pitch 0.8) and the chat line tc.handmirrorerror shows; otherwise the hand-mirror GUI opens (GUI id 16). The item is not stacked and shows the link in its tooltip (dimension name and coordinates).
- GuiHandMirror: a plain container GUI whose background is textures/gui/guihandmirror.png drawn centred at the container size. No foreground text and no mouse-click handler. Its container (ContainerHandMirror) is not read here; slot positions and the GUI size are UNVERIFIED.

### Config
- Config.allowMirrors (bool, default true) and Config.CallowMirrors (bool, default true) gate mirror linking.

### Oddities and bugs (mirrors)
- The essentia mirror is metadata 6, not a separate block; the placement remap clamps meta to 0 or 6 only, so an item placed with meta 1 to 5 becomes meta 0. Recommendation for the port: store the mirror kind as its own block id, not as metadata, and keep item drops linked by NBT.
- Link validity clears the other end only if its chunk is loaded. Recommendation: clear the link on both ends when both are loaded, and keep the stale link on the far end until it loads (so a broken far end does not leave the near end wrongly connected).
- Items transported into the far end are stored in the far end's output list, with no cap on the list size. Recommendation: cap the output list (for example one stack per slot, with the overflow blocked) so transport cannot grow without bound. Unverified cap in the original.
- Instability drains Order vis from the local aspect node, so a mirror with no Order vis nearby cannot cool down. Recommendation: keep the drain, and say so in the mirror tooltip.

## 2. Arcane door, warded blocks, owned tiles, keys, warding stone and fence

### BlockArcaneDoor (two-high door, ItemArcaneDoor places it)
- Two-high door block with a tile (TileOwned: owner name, accessList of prefixed names). Metadata: low 3 bits facing, bit 8 the upper half, bit 16 hinge side (from the upper half, full metadata is computed from both halves). Opens and closes by swapping the facing bits.
- Right-click (server): if the player is the owner, or is in accessList with the prefix "0" or "1" (the player's name), the door toggles (both halves, door sound). Otherwise the chat line "The door refuses to budge." plays the fail sound thaumcraft:doorfail (volume 0.66, pitch 1.0).
- Redstone: onPoweredBlockChange sets the open bit to match the signal (only when it differs) and plays a door sound event (1003). Neighbour update on a wooden device (blockWoodenDevice) with metadata 3 or 2 whose owner or access list matches a user in the door's own list: metadata 3 opens (signal open), metadata 2 closes it. This is the warded-plate and key-reader link.
- Placement: needs solid ground at the block below and both blocks above must be placeable; height limit: cannot be placed at y 255 or above.
- Drops, harvest, explosion and entity-destroy rules: UNVERIFIED in this pass (the methods exist: canHarvestBlock, getDrops-style hooks, canEntityDestroy, onBlockExploded; bodies not read).

### ItemKey (iron and gold)
- Item, stack size 64, has durability 0 (no durability), enchantment glint on (isFull3D false; hasEffect returns true when the stack has NBT). Metadata 0 = iron key (door key), metadata 1 = gold key (wooden device key). Creative tab Thaumcraft. Rarity uncommon. Creative list adds both metas. Names: "key" with ".0" or ".1" suffix.
- Using a blank key (no NBT) on an arcane door (or a wooden device with metadata 2 or 3): if the player is the owner, or (iron only) holds access rights "1"+name, the player gets a new key of the same meta, bound by NBT: "location" (x,y,z of the lower half as text) and "type" (0 for a door, 1 for a wooden device). The original key is consumed (not in creative). Message tc.key1 for door, tc.key2 for device. If the new key does not fit in the inventory it drops at the player.
- Using a bound key on a door or device whose location text matches the key's location and that the player does not own or already has access to: adds the prefixed name (key meta digit + player name) to the door accessList (and to the upper half for doors), messages tc.key3 (plus tc.key4 for gold). The key is not consumed.
- Key sound thaumcraft:key, volume 1.0, pitch 0.9.

### BlockWarded and TileWarded (warded block copies)
- TileWarded stores: owner (int, the owner name hash), block id, block metadata (byte), light level (byte). Saved as "bi" (block id), "md", "ll" (light), "oi" (owner int). Old saves may hold a string owner, which is hashed on load. Default block when missing is stone.
- BlockWarded: the warded copy of a block. It looks like the stored block to its owner, shows nothing to others, and is shown with the connection renderer in TileWardedRenderer (sides connect to neighbours with the same owner). UNVERIFIED in this pass: the exact per-metadata shape and the break/drop rule (270-line class; its methods were not read; the outline and the full method list still need a follow-up read).
- TileWardedRenderer draws a copy of the stored block's icon on each side that is not connected to a neighbour of the same owner. Its icon cache is static (per world coordinate).
- Config.wardedStone (bool, default true) and Config.CwardedStone (default true) toggle warded stone.

### Warding stone (TileWardingStone) and warding stone fence (TileWardingStoneFence)
- Stone: a random phase count from 0 to 99 at first tick. Every 5 ticks (if no redstone power) it pushes living entities in the 1 by 3 by 1 column above it (box grown by 0.1), except players and entities on the ground: horizontal push 0.2 in the direction of the entity's yaw plus 180 degrees, vertical push -0.1 (down). Each 100 ticks it checks the two blocks above (y+1 and y+2): if either is not the ward air (blockAiry, meta 3) and the block is replaceable, it places ward air (blockAiry meta 3, flags 4 and 3 on the set call).
- Redstone: the stone does nothing while powered (gettingPower check).
- Fence: each 100 ticks, if the two blocks below it (y-1 and y-2) are not both cosmetic solid (blockCosmeticSolid meta 3, the warding-stone base variant), it removes itself. So the fence needs a 2-high base of warded solid blocks under it.
- Range: the stone's effect is the 1 by 3 by 1 column above; the ward air fills the two blocks above it. No radius beyond that column in this class (ItemFocusWarding is a separate wand focus, not read).
- Config.regenStructure and related keys are world generation; not in this block's behaviour.

### Oddities and bugs (section 2)
- Door access uses prefix digits "0" and "1" on player names and the key meta digit in the same list; a key of meta 1 writes "1"+name, which grants the same right as a gold key. Recommendation for the port: store access as a typed list (owner, key, admin) and keep the same three rights.
- Key location is a text "x,y,z", which breaks if the door moves. Recommendation: keep the text for compatibility but also check the lower half's position on use.
- Warding stone pushes entities with a fixed vector and no damage; the push ignores entity mass. Recommendation: keep the vector; add a cap per tick.
- The door's wrong-owner message is an untranslated English string ("The door refuses to budge."). Recommendation: use a lang key.

## 3. Hungry chest, magic box, lifter, hole

### BlockChestHungry (hungry chest) and TileChestHungry
- Chest-shaped block with a tile and a 27-slot inventory (chest GUI, opened on right click for any player; the GUI is the chest container as the tile is an IInventory). Facing: placed like a piston base, facing is set from the player's look (the block's 4 horizontal facings).
- Shape: the box is inset 1 pixel (0.0625) on the sides and the top, from 0 to 14 pixels high (outline 0 to 0.875). Its render uses the vanilla chest model (ModelChest) in the tile renderer.
- Redstone: comparator output is the usual container fill level (0 to 15). It does not emit power by itself (the block has no power output on its own).
- Eats items: each item entity that touches the block is inserted into the chest (placeItemStackIntoInventory). If anything was taken (leftovers differ from the entity stack), it plays random.eat (volume 0.25, pitch 1.0 plus small random) and sends a block event (2,2) for the lid animation. Leftover items are given back to the entity; a fully taken stack removes the entity.
- Break: drops every stored stack in pieces of 10 to 30 (random count, the last piece takes the rest), each piece as an item entity with a random small velocity (x and z gaussian 0.05, y gaussian 0.05 plus 0.2 up), keeping the NBT of the stack.
- Collision box: from 1 to 15 pixels on x and z, from 0 to 14 pixels high (the outline). Not opaque, not normal cube.
- Config: none in this class.

### BlockMagicBox (magic box)
- Container block with a tile (TileMagicBox), one creative entry, per-side icon. Break: every stored item is dropped (InventoryUtils.dropItems). Right-click (server side) opens the magic box GUI, id 18, at the block position. Tile body (slot count, what is synced) and item detail: UNVERIFIED in this pass.

### BlockLifter (lifter) and BlockHole (hole)
- BlockLifter: outline read only, methods to be confirmed in a follow-up (height, speed, redstone not yet read). UNVERIFIED.
- BlockHole: UNVERIFIED in this pass (not read).
- Recommendation for both: read the Java in the next pass (BlockLifter and BlockHole) before porting; the port must keep the lifter's rise height and speed and the hole's fall behaviour from the Java, not from this note.

### Oddities and bugs (section 3)
- Hungry chest eats items on contact from any side, including from a hopper, so it acts as an unfiltered sink. Recommendation for the port: keep the sink (it is the design), but cap the sink rate to one item entity per tick so a dropper cannot flood it.
- The break drop loop never drops a stack of more than 30 pieces per call (random 10 to 30), so very large stacks spawn many entities. Recommendation: keep the random piece size; drop each stack as a single entity when its size is 64 or less.

### BlockLifter (lifter) details, from its tile
- Block: iron-type material, hardness 2.5, resistance 15 (per the block's setup), not opaque, not a normal cube. Sides are solid except up and down (the lift column connects sideways only). Redstone connects from the four sides only (side index above 1).
- Column: lifter blocks stacked downward form one lift. The lift's reach is 10 blocks per stacked lifter (the scan counts stacked lifters below until a non-lifter or a powered point is hit; the first lifter alone gives 10).
- Reach above: the tile counts up from the block above, through non-opaque blocks, up to that cap (rangeAbove). Recomputed on placement, break, neighbour change in power state, and every 100 ticks.
- Redstone: if the lifter or the block above it is indirectly powered, the lift stops (no push). The lifter also stops pushing if the power state changed and it has not yet been recomputed.
- Push: for every entity in the 1 by rangeAbove by 1 column above the lifter (item entities, horses and the living/collidable entity type the check accepts), vertical velocity grows by 0.1 per tick up to a cap of 0.35. Fall distance is reset to 0 each tick. While the player holds shift (sneak), a downward velocity is multiplied by 0.9 instead (slows the drop) and the upward push is not applied.
- Particles: a sparkle particle (gold/white, 3 count, -0.3 speed) spawns above the block on a client tick when it is not powered and has room above.
- Config: none in this class.

### BlockHole (hole) and TileHole
- Block: a full 1 by 1 by 1 cube with no pick-block item (getPickBlock returns null, creative list empty), so it can only be made by the portable-hole focus. Never solid on any side (isSideSolid false), no collision box, light level 0.7 (about 11 of 15). Blast resistance 6,000,000 (effectively unbreakable by explosions). Hardness setting is a single unbreakable call in the constructor (exact call meaning UNVERIFIED).
- Metadata 15 uses the second icon ("empty"), all others use the first ("blank").
- Tile fields: countdown (short, starts 0), countdownmax (short, default 120 ticks), count (byte, number of hole steps left), direction (byte 0 to 5, -1 disables spreading), plus the saved old block and old metadata (from the memory base class).
- Spread: when countdown is 0, count is above 1 and direction is not -1, it creates a 3 by 3 ring of holes (minus the centre) on the plane perpendicular to direction, then steps one block along direction and creates the next hole with count minus 1 and the same direction. If the next hole cannot be made, count becomes 0 and spreading stops.
- Lifetime: countdown increments each tick; at countdownmax the block is restored to its old block and metadata (the tile is removed and recreated as the old tile), and a sparkle is shown on the client. Holes made by the spread use countdownmax as their lifetime.
- Client: sparkles surround the hole each tick (surroundwithsparkles).

### Oddities and bugs (section 3, hole)
- Hole spread stops when createHole fails at the first step, leaving a ring of holes with no end cap. Recommendation: keep the ring, and cap the chain length at the tile's count only.
- The unbreakable hardness and the 6,000,000 resistance mean a hole cannot be removed by a player. Recommendation: keep the port unbreakable; holes expire on their own.

## 4. Candles, crystals, nitor, tables

### BlockCandle (candle, 16 colours)
- Metadata 0 to 15 is the colour: the colour is the dye colour from the shared colour table (Utils.colors indexed by metadata). Creative list: all 16 colours.
- Shape: a 0.25 by 0.5 pixel-like pillar, centred: x and z from 0.375 to 0.625 (4 pixels wide), height 0 to 0.5 (8 pixels). No collision box (returns null). Not solid, not opaque, not a normal cube. Render id is ConfigBlocks.blockCandleRI.
- Stability: it is placed only where the block below is solid on top (World.func_147466_a); if the support is lost it breaks (drops itself via the normal break path and is removed). Its placement test uses the same check.
- Light level 0.95 (about 14 of 15). Hardness 0.1, material is the candle material, sound is the cloth step.
- Particles: every random tick on the client a smoke and a flame particle spawn at the centre, 0.7 high.
- Infusion stabiliser: canStabaliseInfusion returns true.

### BlockCrystal (aspect shard clusters) and TileCrystal
- Metadata 0 to 5 are one aspect cluster each (the aspect colour is BlockCustomOreItem.colors[md + 1]); metadata 6 is a random-colour cluster (picks one of the six aspect colours on each draw); metadata 7 is the eldritch crystal (TileEldritchCrystal). Creative list: metadata 0 to 6.
- Attach: clusters hang off one of six faces (TileCrystal.orientation, a short, default 1 = down-attached). Placement and the neighbour update check the attach face is solid (checkIfAttachedToBlock); the block breaks if the attach face is lost.
- Light: 0.5 (about 7 of 15). Hardness 0.7, resistance 1.0. Step sound: a custom "crystal" sound (volume 1.0, pitch 1.0). Not opaque, not a normal cube.
- Particles (client): for metadata 0 to 6, a spark particle spawns with chance 1 in 17 per random tick inside the block's 0.3 to 0.7 cell, coloured by the aspect colour, size 0.8 (metadata 6 picks a random aspect colour).
- Colour for map and particles: metadata 0 to 5 use the aspect colour index md+1; 6 is random; 7 uses the default block colour.
- Drops (getDrops): metadata 0 to 5 gives six shards of that aspect (item shard, meta equal to the aspect index). Metadata 6 gives one shard of each of the six aspects. Metadata 7 gives one shard of meta 6 (eldritch). Metadata above 7 falls back to the default drop.
- Growth: not read in this pass (no growth code found in the block's read range). UNVERIFIED: any timed growth is in the crystal tile or the random tick path, not read.
- Oddities: metadata 6 and the colour of the random cluster are chosen with new Random() each call in the colour lookup, so the map colour changes on every redraw. Recommendation for the port: pick the colour from the metadata or the world position once, not per call.

### Nitor (BlockAiry kinds) and BlockTable kinds
- UNVERIFIED in this pass: BlockAiry and BlockTable were not read. Ward air (blockAiry meta 3) is used by the warding stone (section 2) and is the only BlockAiry kind confirmed so far.

## 5. Cosmetic solid, opaque, stairs, slabs, wood, leaves, plants
- UNVERIFIED in this pass: BlockCosmeticSolid, BlockCosmeticOpaque (warded glass variant has 47 icons, opaque variant has 3 icons), BlockCosmeticStairs and the slab, wood, leaves and plant classes were only outlined (BlockCosmeticOpaque has 25 methods, a per-pass render and a light-opacity method). Metadata-by-metadata words, the warding behaviour of paving stones, the obsidian totem and the amber block are not confirmed. The warding stone fence needs blockCosmeticSolid meta 3 (section 2).

## 6. Arcane furnace, pure and death fluids, buckets
### TileArcaneFurnace (structure, speed, bellows, bonus chance, output side: partial)
- Tile holds 32 inventory slots, stack limit 64 per slot, cook time (furnaceCookTime), max cook time (furnaceMaxCookTime), speedyTime (a boost counter), and facingX and facingZ (set to -5 by default, the structure offsets). Saved NBT: "Items" list with per-slot bytes, "CookTime" short.
- UNVERIFIED in this pass: the structure check, speed per tick, bellows boost, bonus-output chance and the output side (the update method after line 90 was not read). BlockArcaneFurnace and TileArcaneFurnaceNozzle were not read.

### BlockFluidPure, BlockFluidDeath, buckets
- Fluids from ConfigBlocks: fluidPure (luminosity 10, viscosity 1000, rarity rare, not gaseous) and fluidDeath (luminosity 8, viscosity 1500, rarity rare, not gaseous). The block and bucket bodies are UNVERIFIED in this pass (BlockFluidPure and BlockFluidDeath not read).

## Oddities and bugs (slice)
- Mirror linking stores coordinates and dimension id, not a tile identity: moving a mirror breaks the link silently until the retry timer clears it. Recommendation: keep the retry, and clear the far end's link at the same time.
- Warded door access and key rights share one string list with digit prefixes. Recommendation: use typed rights.
- Candle and crystal colour lookups use new Random() in drawing code. Recommendation: fixed colour per metadata.
- Unverified in this pass: items 5 and 6 in full, BlockAiry, BlockTable, BlockLifter's tile range beyond its scan, BlockHole's hardness call, BlockWarded body, ItemHandMirror container slots, TileArcaneFurnace update.
