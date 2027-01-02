# Thaumcraft 4.2.3.5 behaviour spec, part C2: wand facts left open by part C

Vanilla names in backticks are the exact 1.7.10 names (from the public 1.7.10 name table). Where words beside a name disagree with it, the name in backticks wins.

Sources: thaumcraft\common\tiles\TileNode, EntityUtils, WandManager, TileWandPedestal, TileMagicWorkbenchCharger, ArcaneWandRecipe, ArcaneSceptreRecipe, WandTriggerRegistry, ConfigRecipes. Clean-room: behaviour in our own words.

## 1. Drawing vis from an aura node with a wand

Node side (TileNode, the wand-use hooks; the node is the target of a held right click):

- Start: a right click on a node calls the wand's use with an effectively unlimited use duration (Integer.MAX_VALUE ticks), and records the node position as the wand's object in use. Nothing is drawn yet.
- Aim check, every tick while held: the player's ray is cast 5.0 blocks from the eye (the server uses the player's block reach distance when it is a server player, so the port should use the engine reach, default 5). Only block hits count. If the ray no longer hits the same block coordinates as the node, the player's use is cancelled (stop using). Liquids are not stopped at (the ray is cast with liquids as the flag given by the caller, true).
- Cadence: the draw runs only on ticks where the use counter is a multiple of 5 (every 5 ticks, 12 draws per second). Other ticks only update the client-side beam colour.
- Which aspect: a random aspect is picked from the node's current contents (not the base) that the wand still has room for (the wand's aspects-with-room filter). An aspect is eligible only if the node holds more than the minimum (0 normally, 1 when preserving).
- Amount per draw: base 1. +1 if research NODETAPPER1 is complete for the player. +1 more if NODETAPPER2 is complete (so 1, 2 or 3). The amount is then capped at what the node holds of that aspect. If preserving and the cap equals the node's whole amount, it is reduced by one more.
- Preserve mode: active only when research NODEPRESERVE is complete, the player is NOT sneaking, the wand's rod is not "wood" and the cap is not "iron". In preserve mode the node always keeps at least 1 of each aspect it is drained of.
- Transfer: the wand takes what it can (its own room for that aspect). Only the amount actually accepted is removed from the node (server side). The node removes exactly (amount - leftover) from its contents.
- Node contents vs base size: a wand draw lowers only the node's current contents. It does NOT change the node's base size (aspectsBase). Base size changes only in the node's own tick logic, see below.
- Beam: on success the node records the draw colour (the aspect colour), the drain entity (the player) and the ray hit. On failure all three are cleared. The client lerps its displayed colour toward the target colour each tick (about 1/5 of the way per tick, weighted 4/5 toward the aspect colour), so the beam colour fades in. Visual beam geometry is not in TileNode; unverified where the line is drawn (likely the node renderer, not confirmed).
- Sound: none in TileNode's wand path. Unverified whether the wand item plays a sound.
- Stop: when use stops, the node clears the drain entity and ray hit (the beam ends). The node's contents are not refunded.

Node base size loss (TileNode.handleRecharge, server side):

- Every 1200 ticks (the node's count), each aspect whose current contents are 0 loses 1 from its base size. Then with a 1 in 20 chance (or when its base reaches 0 or less) the aspect is removed from the node entirely.
- Base size is also lowered by a node-to-node discharge (handleDischarge): when this node takes one unit of an aspect from a neighbouring node, the neighbour's base for that aspect drops by 1 with a 1 in 3 chance, and this node's base rises by 1 with a 1 in (1 + base/1.5 for bright/hungry, base otherwise) chance.
- Regeneration interval (handleRecharge): 600 ticks by default; bright 400, pale 900, fading 0 (no refill). Lock level 1 doubles it, lock level 2 multiplies by 20. Catch-up after unload: the node refills one unit per (interval*75 ms) elapsed, capped by its base visSize.
- Nothing in the wand path changes base size. A node the player drains to 0 keeps its base and refills at the regeneration rate.

Reach and item-use edge: ray reach default 5.0 blocks (the server uses the player's block reach distance). Unverified whether modded reach changes it.

## 2. Wand triggers

Registration: all eight triggers are registered in thaumcraft\common\config\ConfigRecipes (initializeCompoundRecipes), each as (manager = the shared wand manager, event number, block, meta, modid key). The registry (api WandTriggerRegistry) stores them per modid; a lookup matches (block, exact meta) or (block, any meta, stored as -1). Trigger "Thaumcraft_2" is a second modid key, used only by event 7. Event number is the switch in WandManager.performTrigger. Every trigger is fired by a wand right click on the block; the block lookup is by Block object, so the block names below are the vanilla field names from the Java (vanilla name not resolved; confirm in the port by the recipe that uses the same block).

| event | clicked block (meta) | research needed | structure search | vis cost (each aspect, consume-all) | result |
|---|---|---|---|---|---|
| 0 | bookshelf (0) | none | the clicked block only | none | block removed, Thaumonomicon item dropped at block; fails if the wand already has a focus |
| 1 | cauldron (any) | none | the clicked block only | none | block becomes metal device meta 0 (Crucible); sound "thaumcraft:wand" |
| 2 | obsidian, nether_brick, iron_bars (any) | INFERNALFURNACE | 3x3x3 box, origin scanned x-2..x, y-2..y, z-2..z | FIRE 50, EARTH 50 | Arcane furnace built (replaceArcaneFurnace) |
| 3 | stone device meta 2 | INFUSION | 3x3x3, origin scanned x-2..x, y-2..y, z-2..z | 25 each of FIRE, EARTH, ORDER, AIR, ENTROPY, WATER | Infusion altar (replaceInfusionAltar); pedestal needed (see layers) |
| 4 | glass glass (any) | NODEJAR | origin scanned x-2..x, y-3..y, z-2..z | 70 each of the six primals | Node jar (replaceNodeJar) |
| 5 | metal device meta 9 | THAUMATORIUM | vertical: block above is metal meta 9 and below is metal meta 0 (else one block lower: below is meta 9 and below that is meta 0) | FIRE 15, ORDER 30, WATER 30 | metal meta 10 at the base, meta 11 above; facing = clicked side; sparkle packets radius 32; sound |
| 6 | eldritch block meta 0 | OCULUS | eldritch altar with 4 eyes, not open, a DARK node directly above, maze check passes | 100 each of the six primals | altar opens; node above replaced by eldritch portal block; sound |
| 7 | metal device meta 9 (modid Thaumcraft_2) | ADVALCHEMYFURNACE | 3x3x3 around the click: a stone device meta 0 centre, then 2 layers of metal device pieces (meta 1, 9, 3) and stone pieces | unverified (not read) | advanced alchemical furnace (builder not read) |

Infusion altar layers (fitInfusionAltar, world y offsets from the origin, top first): top layer centre = stone device meta 2; middle layer (y+1) = cosmetic solid meta 6 at the four corners, centre and rest air; bottom layer (y) = cosmetic solid meta 7 at the four corners, centre = pedestal tile, rest air. Each non-blueprint cell must be air (the pedestal centre is a tile check).

Node jar layers (fitNodeJar, top first): top (y+2) 3x3 of wooden slabs (any slab in the wood slab ore dictionary); the three layers below are glass (y+1, y, y-1), but the centre of layer y must hold a node tile (INode, not a jar-node). Only the glass cells are checked for glass; the wood cells accept any slabWood block of any meta.

Arcane furnace (fitArcaneFurnace, not read): only its 3x3x3 origin scan and cost are known from the trigger.

Thaumonomicon (event 0): no research check, no vis, and it fails when the wand already holds a focus. Crucible (event 1): no research, no vis.

Changing the blocks used by a trigger is a port decision; keep the same event numbers, block, meta and modid keys so the registry matches.

Unverified: exact vanilla names for bookshelf, cauldron, obsidian, nether_brick, iron_bars, glass (only inferred from recipes); consumeAllVisCrafting's last boolean (not read, assumed "notify"); event 7 cost and layers; the pedestal check of the infusion altar treats TilePedestal as a tile instance only; whether a failed trigger falls through to normal item use (not read).

## 3. Wand pedestal and magic workbench charger

TileWandPedestal (a single-slot tile, slot 0):

- Slot rule: accepts only a wand (ItemWandCasting) or a vis amulet (ItemAmuletVis); the slot must be empty to insert (insert and set both check this). Side access follows the same rule.
- Node scan: every 100 ticks, if the cached list is empty or a recalc was flagged, the pedestal rescans a cube of 8 blocks each way (17x17x17 around itself) and caches every tile that is an aura node (INode). Jar nodes are skipped at drain time.
- Cadence: one vis unit moves every 5 ticks (counter multiple of 5) while a wand or amulet is present and nodes are cached. Max rate: 1 unit per 5 ticks, i.e. 12 units per second.
- Wand "min" (how much a node must keep): 1 by default; 0 when the wand cap is "iron" or the rod is "wood" (then the node may be emptied).
- Pass 1: scan the nodes in cache order; for each node, the first aspect (in the wand's aspects-with-room order) that the node holds above min is drained by 1 into the wand. The first hit ends the tick (break).
- Pass 2 (only when the pedestal has the stone device meta 8 directly above it; the "hasThingy" block): if pass 1 finds nothing, the pedestal takes a compound aspect from a node, reduces it to primals (ResearchManager reduce-to-primals), and puts 1 unit of a primal the wand has room for into the wand, removing 1 of the compound from the node (min as above). The compound is removed one unit at a time.
- Amulet (ItemAmuletVis): same two passes, but min is always 1 (never 0). Passes are the same otherwise.
- Client-side visual state: the drain source (node coordinates and aspect colour) is recorded so the beam can be drawn; the server sets a "draining" flag and "somethingChanged"; every 20 ticks while something changed it notifies neighbour blocks of a change (the tile is not resent by that call). Beam geometry is in TileWandPedestalRenderer (not read; unverified).
- If nothing could be drained, a recalc flag is set, so the node list is rebuilt on the next 100-tick pass.
- No research gate, no vis cost on the pedestal itself, no range beyond the 8-block cube.

TileMagicWorkbenchCharger (a vis relay, get range 8 from TileVisRelay, not a source):

- Position: the charger must sit directly on top of a magic workbench (the block one below it, y-1, must be TileMagicWorkbench). The wand or amulet is read from the workbench's slot 10 (wand slot).
- Cadence: every tick (server side only, no counter).
- Rate: for each aspect the wand has room for: drain = min(5, max vis - current vis of that aspect) per tick. Up to 5 units per aspect per tick, the vis taken from the vis network through the relay's parent (consumeVis of TileVisNode; returns what the network could supply). Units supplied are added to the wand with a real-add (addRealVis). The charger only consumes what the network can give.
- Range: the relay's network range is 8 (TileVisRelay.getRange), so the charger's link range is 8 blocks. The charger is not a vis source (isSource false).
- No research gate; no vis cost of its own; no item consumed.
- Renderer: TileMagicWorkbenchChargerRenderer draws vis_relay model (texture from the Thaumcraft models folder); beam geometry not read (unverified).

Unverified: exact beam rendering for both tiles; whether the pedestal's compound pass also needs the stone device meta 8 block to be a stone device (yes, checked: blockStoneDevice meta 8, one block above the pedestal).

## 4. Wand, staff and sceptre assembling

Wand (ArcaneWandRecipe, arcane crafting table, 3x3 grid):

- Grid: cap A at top-right (row 0, column 2), cap B at bottom-left (row 2, column 0), rod at centre (row 1, column 1). The other six cells must be empty. Cap A and cap B must be the same item (same item, same meta unless the cap's meta is wildcard, and matching NBT if present).
- Research: the matches check requires the research of the cap (WandCap research key) and of the rod (WandRod research key). No research on the wand itself.
- Exclusion: a wood rod with an iron cap is refused (the result is empty; the recipe still "matches" but produces nothing).
- Result: one wand (ItemWandCasting) with cap and rod set; its item damage (meta) equals cap craft cost times rod craft cost. No sceptre flag.
- Vis cost (getAspects): each of the six primals (air, earth, fire, water, order, entropy) gets cap craft cost times rod craft cost. Total is six times that value. Cost is zero-skipped when a cap or rod is unknown (returns an empty list). The wood/iron exclusion is not applied to the cost list.

Sceptre (ArcaneSceptreRecipe, same 3x3 table, research "SCEPTRE" required for the whole recipe):

- Grid: cap at middle-left (row 1, column 0), cap at bottom-middle (row 2, column 1), cap at top-right (row 0, column 2) — all three caps the same item; rod at centre (row 1, column 1); focus-slot at bottom-left (row 2, column 0) must be the resource item meta 15 (the sceptre's focus resource). Cells (0,0), (0,1), (1,2), (2,2) must be empty.
- Research: SCEPTRE for the recipe, plus the cap and rod research keys (checked in match).
- No wood/iron exclusion in this recipe.
- Result: wand item with cap and rod set, meta = (int)(cap craft cost * rod craft cost * 1.5), and the NBT flag "sceptre" = 1.
- Vis cost (getAspects): each primal gets (int)(cap cost * rod cost * 1.5). Total six times that value.

Staff: no separate recipe in these two classes. A staff is a wand whose rod tag ends with "_staff" (see part C section 1.4); it is assembled with the wand grid, so the staff rod is simply the rod input of ArcaneWandRecipe.

Name composition (ItemWandCasting.func_77653_i): the lang key "item.Wand.name" is used as the template, with three placeholders. %CAP takes "item.Wand.<cap tag>.cap". %ROD takes "item.Wand.<rod tag>.rod", where the rod tag has any "_staff" suffix stripped first. %OBJ takes "item.Wand.staff.obj" when the rod tag contains "_staff", else "item.Wand.sceptre.obj" when the sceptre flag is set, else "item.Wand.wand.obj".

Creative item: the sceptre listed in the creative tab is a fixed build (cap thaumium, rod silverwood, meta 128, sceptre flag, and every primal filled to max). Part C section 2.2 covers the other creative wands.

Unverified: whether the matrix check ignores item NBT on the rod (checkItemEquals uses NBT equality only when the target has NBT); the sceptre's focus resource item name (meta 15 of ConfigItems.itemResource, not decoded to a name here).

## 5. Remaining focus data

Vis costs (base lists, from the focus classes):

- Excavation (ItemFocusExcavation): base EARTH 15. isVisCostPerTick is true, so the cost is drawn each tick while in use. A second list (FIRE 2, ORDER 2) and a six-primal list (1 each, from getVisCost) exist; the condition that picks each is unverified (not read).
- Trade (ItemFocusTrade): base ENTROPY 5, EARTH 5, ORDER 5. getVisCost returns six primals at 1 each in one branch; the choice between the two is unverified.
- Warding (ItemFocusWarding): base EARTH 25, ORDER 25, WATER 10.
- Portable hole (ItemFocusPortableHole): base ENTROPY 10, AIR 10.
- Nightshade (ItemFocusPech, the Pech focus with the nightshade upgrade): base EARTH 10, ENTROPY 10, WATER 10. With the nightshade upgrade the cost is a larger list "costAll" (not read in full; unverified). The nightshade upgrade itself is worth LIFE 1, POISON 1, MAGIC 1 (its upgrade aspect value).
- Primal focus (ItemFocusPrimal): random cost on each call: each of the six primals (water, air, earth, fire, order, entropy) = 50 + 50 times a random 0..4, so 50 to 250 per primal, re-rolled each time getVisCost runs. The seeker upgrade is worth SENSES 1, MIND 1.

Architect shapes (IArchitect foci: Trade and Warding; Excavation is not an IArchitect and takes its area from the wand's area settings):

- Shared area: the box size comes from the wand's area settings (WandManager getAreaX/Y/Z). The architect upgrade must be on the focus for the box to be used in Warding (otherwise the box is zero, only the clicked block). Trade uses the wand's area directly, with no upgrade check in the read code.
- Trade: a flood fill from the clicked block. It collects connected blocks of the same block id and meta (the stored picked block in the focus), walking the face given by the click side, and stops at the box limits on each axis. The box is swapped for the Z-facing sides (side 2 or 3) so the sizes follow the face. Shown axes: the editor axis overlay (showAxis) draws the axis per side and dimension.
- Warding: a flood fill from the clicked block over empty or solid neighbours within the same box rule (sizes swapped for sides 2 and 3), via checkNeighbours. Each block in the list becomes the warded block (ConfigBlocks warded block), keeping its original block id, meta and light level, and records the placing player's name hash as owner. Warding is then re-used by a second pass: a warded tile is only changed or removed by its owner (the hash compare); other players' warded tiles are skipped in the removal branch. Full rule set: unverified beyond the owner compare.

Portable hole (createHole): the clicked block is converted to a hole tile that stores the original block id, meta and max count. Refused when the block already has a tile entity, is on the portable-hole blacklist, is bedrock, is a hole block, is air, is unbreakable (hardness -1), or is a block that cannot be a hole. The block is removed (air placed), the hole block is placed, its tile is set up with side, count and max; then a sparkle effect with colour 4194368 (radius 1). The focus's onFocusRightClick (lines 83-154) chooses the side and count (not read).

Oddities and bugs:

- The architect box for Warding is zero without the architect upgrade (only the clicked block is warded). Recommendation: keep it, but say so in the focus tooltip.
- Primal focus cost is re-rolled on each call, so the displayed cost changes. Recommendation: keep it random or fix one roll per use; the port should pick one and document it in the ticket.
- Trade cost choice between two lists is unverified; check before port.
- Unverified: costAll for nightshade, excavation cost branch, trade six-primal branch, portable hole right-click side/count, warding owner rules beyond the owner compare, exact area defaults.

