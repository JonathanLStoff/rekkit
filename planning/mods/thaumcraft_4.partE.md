# Thaumcraft 4 (4.2.3.5) - Part E: alchemy, essentia, infusion, arcane tables

Source: assets/decompiled/Thaumcraft-1.7.10-4.2.3.5 (behaviour only, clean-room). Status: PARTIAL, written in slices; items marked unverified were not read.

## Crucible (TileCrucible, block and tile)

Tile fields: heat (short, 0..200), aspects (AspectList, no fixed cap), maxTags = 100, water tank (FluidTank, water only, capacity 1000 mB), bellows (int, -1 until scanned), counter (long, starts -100).

Heat (server, every tick):
- The block below must be a fire source to add heat: Material fire or lava, or Airy block with meta 1 (ConfigBlocks.blockAiry). Heat rises +1 per tick while below 200, plus 2 per bellows.
- No water in the tank: heat falls by 1 per tick to 0.
- Water present but no fire source: heat falls by 1 per tick.
- Crossing heat 151 (rising) or hitting 149 (falling) forces a tile sync and a block update.
- Client mirror: heat 150 to 151 transition adds one heat on the client so the client matches.

Bellows: scans the 4 horizontal neighbours at the crucible's own level for a Wooden Device with meta 0 (the bellows). Each one adds 1 bellows; heat gain becomes 1 + 2 x bellows per tick.

Boiling and crafting (server):
- Every tick with aspects > 100 total (tagAmount) and counter % 5 == 0: spill() once.
- When counter > 100 and heat > 150 and tags > 0: counter resets to 0. Pick a random aspect slot, drain 2 mB water, remove 1 of that aspect. If it is not primal, add one of its two components (50/50). If it is primal, spill() instead. Then sync the tile and block.
- Clients draw froth and bubbles while water > 0 and heat > 150; extra froth downward when tags > 100.

Spill (chance 1 in 4 per call): if the block above is air, place flux gas or flux goo (50/50). If above is already flux goo or flux gas with meta < 7, raise its meta by 1. Otherwise pick a random cell in a 3x3x3 around the crucible (offsets -1..1) and place flux gas or goo there if air.
spillRemnants (wand shift-right-click): empties water, spills visSize/2 times, clears aspects, plays an event 2 sound and a particle event 5 on the Metal Device block. Wand right click without shift does nothing.

Item dissolving (entity item lands in the crucible, attemptSmelt):
- For each item in the stack: if a Crucible recipe matches the thrower's aspects and the item, and water >= 50 mB: give recipe output (fires the player crafting event for the thrower), remove the recipe's matching aspects, drain 50 mB, eject output, counter = -250 (cooldown).
- Else, if the item has object tags (or bonus tags): add those aspects, counter = -150, bubble sound "thaumcraft:bubble" and a sync. Item is consumed one at a time.
- Else (no tags): the item is bounced up with vertical speed 0.35 and small random sideways speed, plays random.pop, and is left alone.
- Remaining stack is written back to the entity; empty stack removes the entity.
- The output is ejected from y + 0.71 with upward speed 0.1; the first stack has no sideways speed, extra stacks get a tiny random one (0.01 scale). Stack split at each item's max stack size.

Fluid: accepts water only (fill: water only, canFill: water only, canDrain: any, tank info one entry). Drain with a non-matching fluid returns null.

Tag capacity: tags are summed per aspect (getAmount). Above 100 the crucible overflows. Fluid height on render = 0.3 + 0.5 x water fraction, then mixed up toward 1 by tags/100, clamped to 0.9999..1.001.

Wand: onWandRightClick returns 0 (no block action). Wand shift-right-click on air = spillRemnants.

Other: getAspects returns the live list; setAspects does nothing; addToContainer returns 0; takeFromContainer returns false; doesContainerAccept is always true; containerContains is 0. The crucible is NOT a source for essentia pipes, only a holder for the wand/aspect API.

Bugs/oddities (for the port):
- Heat threshold 150 vs 151 is inconsistent (boil logic uses > 150, client heat fix uses 151). Port: use one threshold, keep > 150 for crafting.
- Bellows check reads blocks at its own y-level only; bellows must sit beside the crucible, not above.
- Bubble loop on client (func_145842_c type 2) computes x and y but does not use them; port: drop the dead loop.
- Recipe match requires water >= 50, but the tank drain in the spill cycle is 2 mB; port must keep both numbers.
- Unverified: exact crucible block bounds and its model (see the renderer and block parts of this slice).

## Alchemical furnace (TileAlchemyFurnace, fuel and smelting into essentia)

Slots: 2 items. Slot 0 = input (any item with object or bonus aspect tags), slot 1 = fuel (anything a vanilla furnace burns). Stack limit 64. Vis store: maxVis = 50 (vis = total aspect amount stored). Aspects are stored in an AspectList (no per-aspect cap beyond maxVis).
- Smelt time: smeltTime = visSize(item tags) x 10 x (1 - 0.125 x bellows), recalculated each time it checks. A stack is accepted only when its tag total fits in (50 - vis).
- Burn: a fuel item is consumed when the furnace is idle and the input can smelt. Each fuel item gives its vanilla burn time. If the fuel is ConfigItems.itemResource meta 0 (its display name is unverified), speedBoost = true for that burn. speedBoost only changes the alembic-feeding interval, not cook speed. Spent fuel items return their container item (bucket).
- Cook: while burning and smelting possible, cookTime++ each tick; at cookTime >= smeltTime one input item converts to its aspects (added to the store), cookTime = 0. Cook resets to 0 when not burning or input can't smelt.
- Speed: the item-transfer and alembic loops run every 20 ticks with speedBoost, otherwise every 40 ticks.
- Alembic feeding: looks at the stack of up to 5 tiles above the furnace. While they are alembics: an alembic that has an aspect, has room (amount < maxAmount) and the furnace holds that aspect moves 1 unit from furnace into the alembic. Then a second pass over the same column fills empty alembics (amount 0 or no aspect): from its filter aspect if set (takes 1 from the furnace), else a random aspect the furnace has that was not moved in the first pass. Only one fill per call, then break.
- Sided inventory: bottom (face 0) exposes slot 1 (fuel); top (face 1) exposes no slots; sides (2..5) expose slot 0 (input). Insert into slot 0 from any non-top face when the item has tags; insert into slot 1 from any face except top when it is fuel. Extract from slot 1 only from the bottom and only if the item is a bucket; all other extracts allowed.
- GUI (gui_alchemyfurnace.png, 176 wide, no title beyond the container name): slot 0 (input, aspect-limited) at (80,8); slot 1 (fuel) at (80,48); player inventory 3x9 at x 8+18j, y 84+18i; hotbar at y 142. Gauges, drawn in GUI texture coordinates: flame at (80,26) 16x20 from texture (176,0), height = burn remaining of 20; cook arrow at (106,13) 9x46 from texture (216,0), height = cook progress of 46; vis gauge at (61,12) 8x48 from texture (200,0), height = vis of 48; gauge frame at (60,8) 10x55 from texture (232,0). No text drawn.
- GUI name key: container.alchemyfurnace (custom name allowed).
- Sync: vis, burn time, cook time, speedBoost are saved; stack contents, aspects, customName saved.
- Wand/essentia pipes: not in this class (see alembic and tubes).

Oddities for the port:
- Bucket extract rule is bottom-face only; the port must keep that or fuel buckets leak through the sides.
- smeltTime is recalculated on every canSmelt call (so bellow changes apply mid-cook). Port: recalc when the input changes, keep this behaviour so bellows apply live.
- Unverified: exact rule for hopper extract from slot 0 (not read in this pass).

## Alembic (TileAlembic, single-aspect essentia buffer, stackable)

- Holds one aspect type (aspect) and an amount; maxAmount = 32. Optional aspectFilter (a set aspect the alembic is restricted to). No ticking (canUpdate false): all moves are driven by the furnace or by tubes.
- Stored NBT: aspect (tag), AspectFilter (tag), amount (short), facing (byte, default 2 = north).
- addToContainer(aspect, n): accepts when the alembic is empty, or amount < 32 and the aspect matches. Adds min(n, 32 - amount) and returns the remainder. A mismatched aspect on a non-empty alembic adds nothing.
- takeFromContainer(aspect, n): succeeds only when the aspect matches and amount >= n; at 0 the aspect is cleared.
- Essentia API: getEssentiaType = aspect, getEssentiaAmount = amount. takeEssentia works only on output faces; addEssentia from tubes always returns 0 (alembics never accept from pipes). Suction is zero, minimum suction 0, so it neither pulls nor is pulled.
- Connections: canOutputTo = any face except the facing side and DOWN; canInputFrom = never; isConnectable = same faces as output. The bottom face is never a connection.
- Wand: right-click on a horizontal side (sides 2..5) sets facing to that side, syncs, swings the arm (player swing). Top or bottom clicks do nothing. Wand shift-right-click on air returns null (no action).
- Appearance (getAppearance): aboveFurnace when the block directly below is a Stone Device meta 0 (the alchemical furnace), aboveAlembic when the block below is a Metal Device whose meta equals this block's meta (a stack of alembics). Renders an extended tube (renderExtendedTube true).
- Render: bounding box spans one block beyond the tile on X and Z (1 block margin). Model and arm angles: unverified (see renderer TileAlembicRenderer).

Oddities for the port:
- addToContainer checks `amount < max && aspect==tt || amount == 0`: operator precedence means an empty alembic accepts any aspect. Keep (empty takes anything) but state it.
- takeFromContainer clears aspect when empty before the match test; harmless. Port: keep the clear.
- Alembics never accept pipe input; a valve on an alembic side is one-way output only.

## Jars (warded/void jars, label filter, brace, carrying)

Base jar (TileJar, block BlockJar): 1x1x1 box, no ticking logic of its own; renders with a jar texture (textures/models/jar.png). Brace and carrying handled by the block (BlockJar, 351 lines: not read in this pass, unverified).

Fillable jar (TileJarFillable, "warded jar"; void jar = TileJarFillableVoid):
- Holds one aspect (aspect) up to maxAmount = 64. Optional aspectFilter (label). facing default 2. lid (int) and forgeLiquid (bool) present; their meaning is unverified.
- NBT: Aspect, AspectFilter (tags), Amount (short), facing (byte).
- addToContainer: returns the remainder. Accepts when the jar is empty or amount < 64 and the aspect matches. Adds min(n, 64 - amount).
- takeFromContainer: needs matching aspect and amount >= n; at 0 the aspect clears.
- doesContainerAccept: any aspect if no filter, otherwise only the filter aspect.
- Essentia API: suction type = filter if set else held aspect; minimum suction 64 with filter, else 32; suction amount 64 with filter, else 32, and 0 when full. Connects and transfers only on the UP face (canInputFrom, canOutputTo, isConnectable all UP only). Renders an extended tube upward.
- Ticking (server): every 5 ticks while not full: looks at the tile above (connectable). It must allow output DOWN. Aspect to pull: the filter if set; else the held aspect if non-empty; else the tile's aspect if the tile has amount > 0, its suction is below the jar's, and the jar's suction >= the tile's minimum suction. It pulls 1 unit of that aspect from the tile into the jar, but only when the tile's suction is below the jar's suction.
- Essentia API: addEssentia on UP only returns amount minus what was accepted; takeEssentia on UP only.
- Render: bounding box is the single block.

Oddities for the port:
- Filled jar pulls only 1 essentia per 5 ticks (rate 12/min) from a tube above; keep the rate and the suction gate (jar suction 32 vs 64 filter) as the port rule.
- Void jar: TileJarFillableVoid is an empty subclass in this slice (4 methods, not read in detail): unverified whether it deletes overflow.
- Brace/carrying: unverified.

## Infusion matrix (TileInfusionMatrix)

Read so far: fields and NBT outline. Full structure, craft cycle, instability events: see next section (in progress).

## Infusion matrix (TileInfusionMatrix, 1019 lines; core read: validity, craft start, cycle, instability, finish, surroundings)

Layout (validLocation, checked each start): a Pedestal (TilePedestal) at (x, y-2, z) directly two blocks below the matrix. Infusion Pillars (TileInfusionPillar) at the four diagonal corners at the same height: (x+1,z+1), (x+1,z-1), (x-1,z-1), (x-1,z+1). Pillars are the 4-corner cage; without all four the matrix is inactive.
Pedestal ring (getSurroundings, run at start and on essentia steps): scans a 25x25 horizontal area (offsets -12..12) and depths 1..10 below the matrix; a pedestal counts only within 8 horizontal blocks, and only the topmost pedestal per column. Stabiliser blocks (vanilla block constant skull, which is unverified as to identity, plus any block implementing IInfusionStabiliser with canStabaliseInfusion true) are gathered from the same scan (depth -5..10, i.e. 5 above and 10 below).
Symmetry score: each pedestal in the ring: +2 for being a pedestal, +1 more if it holds an item. If the mirror-position pedestal (through the matrix centre) also exists: -2 (and -1 more if both hold items). Then stabilisers: a stabiliser with a mirrored stabiliser adds +0.1 for the first and -0.2 for its mirror partner (summed, floored to int). symmetry is the stored score; instability starts at symmetry + recipe instability.

Craft start (craftingStart, right-click with wand or using the pedestal input): the matrix reads the pedestal at (x, y-2, z) as the input (slot 0) and the other pedestals' slot 0 items as components.
- Infusion recipe: matched by ThaumcraftCraftingManager.findMatchingInfusionRecipe; recipeType 0. Output is an item, or NBT data with a label (runic augment), instability from the recipe, essentia = recipe aspects copied.
- Else enchantment recipe (findMatchingInfusionEnchantmentRecipe): recipeType 1; output is an enchantment level +1 applied to the input; essentia = recipe aspects scaled by the recipe's essentia modifier (integer truncation per aspect); XP drained from players within 10 blocks (1 XP level per cycle).
- Start sound "thaumcraft:craftstart" (volume 0.5, pitch 1.0). Sets crafting = true.

Craft cycle (craftCycle, called once per countDelay step: exact rate unverified):
1. valid = the pedestal at (x, y-2, z) still holds the input item (matching on damage, wildcard meta 32767 accepted; no NBT-strict match). 
2. Instability event fires when !valid, or when instability > 0 and random(0..499) <= instability. Event table, 21 equal-weight cases (rnd.nextInt(21)):
   - 0,2,10,13 (4/21): eject item from a random pedestal (drop it into the world).
   - 1,11 (2/21): eject, then a flux gas block (meta 7) placed above that pedestal, "random.fizz".
   - 3,8,14 (3/21): lightning zap at one nearby living entity within 10 blocks, damage 4..7.
   - 4,15 (2/21): destroy the pedestal item (lightning-like explosion at that pedestal, sound), pedestal cleared.
   - 5,16 (2/21): harm: one living entity within 10 blocks gets Taint Poison (120 ticks) or Vis Exhaustion (2400 ticks) 50/50.
   - 6,17 (2/21): eject, then a flux goo block (meta 7) placed above that pedestal, "game.neutral.swim".
   - 7 (1/21): eject with gas (type 4): flux gas above pedestal.
   - 9 (1/21): explosion at the matrix, radius 1.5 to 2.5 blocks, no block damage flag (false).
   - 12 (1/21): zap every living entity within 10 blocks.
   - 18 (1/21): harm every living entity within 10 blocks.
   - 19 (1/21): empty a pedestal by removing its item (no drop) and flux goo above it.
   - 20 (1/21): warp: a random player within 10 blocks gets sticky warp (chance 0.25) or temporary warp 1..5.
   Eject types: 0 = drop only; 1 and 3 = goo; 2 and 4 = gas; 5 = explode; 3 also clears the pedestal. The pedestal used is random among up to 50 tries. The pedestal is replaced by a Stone Device meta 11 block (animation) after an event.
   After an event: if the check was invalid, the craft is cancelled (see 3); otherwise the cycle returns after the event.
3. If !valid and no event: instability = 0, crafting = false, essentia cleared, craft-fail sound "thaumcraft:craftfail" (volume 1.0, pitch 0.6). Input stays where it is; no output.
4. Enchantment XP step (recipeType 1, XP > 0): if a player within 10 blocks has at least 1 XP level, remove 1 level, deal 0..1 damage (fall-type damage), set countDelay 20, return. Otherwise, one-third of cycles add a random essentia from the recipe's aspect list to the pending list; instability +1 with chance 1/(50 - 2 x recipe instability), capped at 25.
5. Essentia step: while the recipe essentia list has aspects, each cycle tries to drain 1 unit of a random pending aspect from an essentia source within 12 blocks (EssentiaHandler.drainEssentia, range 12, direction unknown). Success removes the aspect from the pending list and returns. Failure adds instability +1 with chance 1/(100 - 3 x recipe instability), capped at 25.
6. Item step: for each recipe component in order, find a matching pedestal item (no NBT match). First frame sets itemCount = 5 and sends the visual; after 5 more cycles the component is consumed: the pedestal item is replaced by its container item (or emptied) and the component is removed from the list. Each time a component is consumed, a random pending essentia is added (1/(a+1) chance, a = index) and instability +1 with chance 1/(50 - 2 x recipe instability), capped 25.
7. When no components and no essentia remain: crafting finishes (craftingFinish): instability = 0, crafting = false. Output goes to the pedestal at (x, y-2, z): an item replaces slot 0 (synced from infusion); NBT output is added to the input stack under its label; an enchantment adds +1 level to the input's enchantment. The player (recipePlayer, by name) gets the crafting event with the recipe ingredients. Essentia list cleared, and the input pedestal shows a Stone Device meta 12 block (finish animation).

Edge cases for the port:
- Removing the input pedestal item at any point makes the next cycle invalid, so an event always fires and the craft is cancelled (no refund; the ingredients consumed so far are lost).
- Removing a component pedestal's item is allowed; the craft waits at that step (no event, no cancel) until the item is put back, because the item step only returns when no match is found? (Read: a missing component skips the consume and falls to the essentia step; unverified.)
- Instability is capped at 25; symmetry shifts it through the start value.
- Unverified: the exact cycle rate (countDelay), the 5-cycle item animation count, and the behaviour of the matrix tick (lines 184-207, not read).

Oddities for the port:
- Instability event 9 uses a 1.5-2.5 radius explosion while the others are non-destructive; keep the radius, but port must decide block damage (the source passes false: no block damage).
- valid check uses damage 32767 as wildcard, but nothing else in the item comparison ignores NBT; keep that.
- The matrix checks a single pedestal for validity but consumes components from all ring pedestals.

## Essentia tubes (TileTube base; oneway and valve/buffer subclasses)

- Base tube (TileTube): facing (default north), six openSides (all open), one held essentia type and amount, a suction type and value, venting counter, ventColor. Ticks by count: each tick venting decrements; every 2nd count recomputes suction (calculateSuction) and checks venting; every 5th count with suction > 0 equalises with neighbours. Random start offset of count 0..9.
- calculateSuction: looks at the six faces (in order). A neighbour counts when it is an essentia transport and its suction on the facing face is larger than the current suction + 1. Its suction is then set to half of it when restricted, otherwise its value minus 1. Filter and type matching rules are the code at lines 133-174 (read; the matching clauses are intricate, kept unverified in detail).
- Oneway (TileTubeOneway): always runs calculateSuction and equalise in directional mode (flow only out of the facing side). The tube's facing side is the one that outputs.
- Venting (checkVenting, lines 176-201, not read): when the tube has essentia it cannot send, it vents particles (visual only; ventColor set from the essentia).
- Connection: isConnectable / canInputFrom / canOutputTo (lines 249-261, not read in detail). Alembics and jars accept input only from the UP or DOWN faces as defined in their own classes (see above).
- Wand: onWandRightClick (lines 374-416, not read): turns the open sides; rayTrace and addTraceableCuboids define the six arms (box per side, read for shape only).
- Client: renders an extended tube (renderExtendedTube true). Shape and arms: unverified (TileTubeValveRenderer, TileTubeOnewayRenderer, TileTubeBufferRenderer).
- Valve / buffer subclasses: TileTubeValve, TileTubeBuffer present (renderer classes exist); their own behaviour not read.

Oddities for the port:
- Oneway forces directional flow in both suction and equalise, so a oneway tube keeps flow even when its facing side is unconnected: unverified edge case.
- Suction uses the value minus 1 when unrestricted; the port should keep the -1 so a single-tube chain does not oscillate.

## Essentia centrifuge (TileCentrifuge, 2-stage separator)

- Two slots: aspectIn (the essentia being processed) and aspectOut (the single finished essentia). Facing default north (ordinal stored). Rotation: rotation (float), rotationSpeed (float), ticks every tick.
- Ticks (server): when not powered by redstone: when empty (both slots null) it draws every 5th tick: from the block below it takes 1 essentia of a non-primal type from a transport above that allows output UP, when that transport's suction is below the centrifuge's (lower face DOWN) and the centrifuge's suction >= that transport's minimum suction. Sets aspectIn and a process timer of 39 ticks.
- process counts down each tick. When aspectOut is null, aspectIn is set and the timer is 0: processEssentia converts aspectIn into one of its two components (50/50) as aspectOut, aspectIn cleared.
- Output: the finished essentia is offered only as one unit (addToContainer takes 1 if aspectOut is empty; takeFromContainer clears it on matching aspect). The centrifuge is an IEssentiaTransport: its UP and DOWN faces are connectable.
- Redstone: when powered, no drawing or processing. Rotation speed: while aspectIn exists and not powered, speed rises by 2 per tick up to 20; when empty or powered it falls by 0.5 per tick. A pump sound "thaumcraft:pump" plays once per half turn while spinning.
- Render bounding box: one block beyond the tile on each axis (3x3x3). Model: ModelCentrifuge (unverified; not read).

Oddities for the port:
- Output is capped at one essentia, so the centrifuge stalls when the output is full; the process timer only runs when output is empty, so the 39-tick timer is not charged while stalled.
- Component choice is random 50/50, not deterministic.
- The drawn essentia must be non-primal; primal aspects are never centrifuged.

## NOT COVERED in this pass (still needed for slice E)

Not read: crucible block shape and renderer; alchemical furnace advanced (TileAlchemyFurnaceAdvanced and nozzle); arcane furnace; essentia crystalizer (TileEssentiaCrystalizer); essentia reservoir (TileEssentiaReservoir); mirror (TileMirror, BlockMirror); thaumatorium (TileThaumatorium not in tile list read, ContainerThaumatorium, GuiThaumatorium); phials and essentia crystals (BlockCrystal); arcane worktable (TileArcaneWorkbench, ContainerArcaneWorkbench, GuiArcaneWorkbench); research table (ContainerResearchTable, GuiResearchTable); deconstruction table (TileDeconstructionTable, ContainerDeconstructionTable, GuiDeconstructionTable); focal manipulator (TileFocalManipulator, ContainerFocalManipulator, GuiFocalManipulator); arcane bore (TileArcaneBore, TileArcaneBoreBase, ContainerArcaneBore, GuiArcaneBore) including recharge with arcane pedestal; infusion pedestal and pillar item-level shape; enchanting recipe tables; tube valve and buffer details; jar block (BlockJar) brace and carrying; block shapes and item tooltips for every block above.
