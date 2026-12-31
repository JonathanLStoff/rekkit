# Thaumcraft 4 (4.2.3.5) - Part P: device gaps (transducer, stabilizers, relays)

Scope: behaviour written in our own words for devices the earlier parts left open. Numbers come from the decompiled tick and check code read in this pass; anything not read is marked "not read". No original names are used here on purpose.

## 1. Node transducer and energised node

What it is: a block that sits on top of a plain node. It turns that node into an energised node (a vis source) and turns it back again. It is stone device meta 11 (recipe in part D, fire, air, entropy 32 each).

Layout (checked by the transducer tick and by the airy block's neighbour rule):
- transducer at height Y, the node at Y-1 (airy block, meta 0 while plain, meta 5 while energised), a stabilizer at Y-2 (any of the two stabilizer blocks, meta 9 or 10).
- The transducer needs a stabilizer at Y-2 to start energising and to stay valid; the stabilizer's lock kind does not matter here.

Energising (plain node to energised node):
- Starts when the transducer receives redstone power (indirect power counts), the node below is a plain node (airy meta 0), and the stabilizer is present.
- Progress counter climbs by 1 per tick while the transducer is powered, capped at 1000 (50 seconds of continuous power).
- Each server tick while climbing, one random primal unit is taken out of the node's current pool (no pool, no cost). Up to 1000 units in total. Units are not refunded.
- At 1000 the node at Y-1 becomes an energised node (airy meta 5). It takes the node's type, modifier and its base aura list (copied). The energised node then sets up its vis base (see below).
- Right after that the transducer goes to the "reverting" state with the counter at 1000. Redstone held on it does nothing more.
- If the redstone is removed before 1000, the counter falls by 1 per unpowered tick and the pool stays drained (no return). The state stays "energising" with count 0 and resumes when power returns.

Reverting (energised node back to plain node):
- Holding power keeps the counter at 1000. Without power the counter falls 1 per tick.
- When the counter reaches 50 or below, the energised node at Y-1 becomes a plain node (airy meta 0) with its type, modifier and base aura copied, and the node's current pool is emptied. Time: 950 unpowered ticks (about 47.5 seconds) from full.
- Cost to revert: none in items or pool; the pool is emptied, so the plain node starts with no current aspects and refills under its own rules.

Energised node output (per server tick):
- Each tick its vis is reset to a copy of its vis base. So it gives at most its vis base per tick and never stockpiles. Vis base per primal aspect is set up from the base aura as follows: amounts are scaled by the modifier (bright x1.2, pale x0.8, fading x0.5, each truncated), then the square root (truncated) is taken, and amounts below 1 are dropped. An unstable node adds a random -2..+2 to each amount.
- Unstable energised node: 1 in 500 chance per tick to clear the vis base; the empty base is rebuilt at once from the base aura. So an unstable energised node reshuffles about every 500 ticks.
- Range 8 blocks, and it is a source (vis networks start from it).

Failure rules:
- The node-slot block (airy, meta 5) explodes on any neighbour update unless the block below it is an unpowered stabilizer and the block above it is the transducer. So removing the stabilizer, or powering it with redstone, destroys the energised node at the next neighbour update. The node is lost (the explosion function is the airy explosion, not read in detail).
- After such a loss the transducer is left in the "reverting" state with the counter above 50, and the revert step finds no energised node. It does not clear by itself. The state changes only when the transducer's state check runs again. When and what calls that check is not read.
- Removing the transducer itself: not read (block break handling not read).
- Removing the stabilizer during energising (before 1000): energising still completes at 1000, because the completion step does not check the stabilizer. Then the new energised node explodes at its next neighbour update, as above.

Not read: break handling for the transducer, the exact trigger of the state re-check, the explosion routine, and the transducer's own inventory or item cost (none seen).

## 2. Node stabilizer and advanced node stabilizer

What they are: two stone device blocks, meta 9 (basic) and meta 10 (advanced). Both use the same tile logic. They are the "lock" a node looks for and the support the transducer and the energised node need.

Stabilizer tile (what it does on its own):
- Only a visual counter, 0 to 37. It climbs by 1 per client tick while the block above is an airy block of meta 0 or 5 and the stabilizer is not powered. Otherwise it falls by 1 per tick. The counter has no server effect.
- The tile remembers a lock value: 1 for meta 9, 2 for meta 10. Nodes do not read this tile's value; they read the block meta below them (see below). The world path that sets the tile's value from the block is not read.

Lock as the node sees it (block meta under the node, no redstone on it):
- Meta 9 gives lock 1, meta 10 gives lock 2. Powered stabilizers give no lock. Rechecked on the node's count being 1 or less, or on every 50th count.
- Lock change resets the node's regeneration (from the previous pass).

Effects on regeneration (points a node gets back):
- Lock 1: the regeneration figure is doubled, so the node refills at half speed (the refill interval is the figure times 75 ms, so a bigger figure is slower).
- Lock 2: the figure is multiplied by 20, so the node refills at one twentieth of normal speed.
- Fading nodes lose their "fading" mark: a fading node with a lock gets its fading changed to pale at 1 in 12500 divided by lock per 100-tick check (lock 1: 1 in 12500; lock 2: 1 in 6250). Without a lock there is no such change.

Effects on the pull between nodes (node-to-node transfer):
- A lock-1 node does not push out to a neighbour.
- Any node with lock above 0 is skipped as a partner when a neighbour node is looked at, so nothing is pulled into it or out of it by a neighbour. A lock-2 node still pushes out, a lock-1 node does not.
- Drain by a wand is unaffected (from part F 1.6).

Effects on node growth and type (unstable nodes):
- Unstable with no lock (lock 0): every 100 ticks, 50 percent chance to shed one random primal orb (an item orb of one unit, into the world) from the node's pool.
- Unstable with a lock: no orbs. Instead 1 in (10000 divided by lock) chance per 100-tick check to turn the node into a normal node. Lock 1: 1 in 10000; lock 2: 1 in 5000.
- Stabilizers therefore keep unstable nodes unstable longer, and the advanced stabilizer halves the wait of the basic one, while removing the orb leak.

Rules for the port: keep the meta 9 and 10 lock values, the regeneration doubling (1) and the twenty-fold (2), the no-discharge rule for lock 1, the skip rule for any locked partner, the 1-in-10000 and 1-in-12500 chances as divided by lock, and the 37-point visual counter (client only).

Not read: how the world stabilizer tile gets its lock value from its block (creation path), and whether the stabilizer's redstone check also affects the energised node beyond the explode rule in section 1.

## 3. Vis relays

What it is: a machine block (metal device meta 14) that carries vis over distance without being a source. It has a range of 8 blocks, a colour, and a link to a parent node.

Range and source:
- Range 8 blocks. It is not a source (it does not start a network), so it joins one as a child.
- The energised node is also range 8 but is a source; see section 1.

Parent choice:
- A relay that is not a source and has no valid parent looks for one on each 40-tick cycle (and right after any refresh). The search itself, which picks the parent node in range, is not read (its body is unread).
- When a node in the network loses sight of a child (a line-of-sight check), it marks itself and its children for refresh and drops its parent. Then the parent search runs again.
- Drains use a list built per position: for each source in the dimension, the closest in-range node among that source and its descendants is added (one per source, in source order). Each node in the list gives vis in order until the request is met.

How a machine draws vis (the network side):
- A drain takes the requested amount from the first node in the list that has it, then the next, until the amount is met. Each successful take shows a beam coloured by the primal index.
- The node list is cached per machine position and rebuilt when it is missing.

Colour attunement:
- The relay has a colour byte: -1 means unset, 0 to 5 are the six colours (yellow, red, green, orange, pale, grey, in the order of part F2).
- Right-click with the wand (on the server) steps the colour up by one, and after grey returns to unset. Each change first removes the relay from its network (the node is removed and must re-join) and triggers a refresh.
- Machines do not check colour in the drain path. Any role the colour plays beyond that (the amulet path in part I2 is not confirmed against this) is not read.

Player proximity (used by the amulet path, part I2):
- Every 20 ticks, players within 5 blocks of the relay are recorded to the nearest relay.

Breakage: removing a relay removes it from its network; its children are refreshed and find a new parent if one is in range. Not read: the block-break handler itself.

Not read: the parent search body, the line-of-sight check body (only its existence is read), and the wand's removal routine.

## 4. Focal manipulator

What it does: upgrades a focus item by one rank. It is a tile with one slot that takes only focus items.

Job start:
- Needs an idle machine (no job running), a focus in the slot, and a chosen upgrade on offer for the focus's next rank.
- The next rank is 1 plus the upgrades the focus already has. A focus with 5 upgrades has no rank left and is refused.
- Each rank shows a row of upgrade icons (16 by 16, at x = 48 + 16 * index, y = 104). Clicking an icon selects it; clicking again clears it. The cost preview shows at once.
- Start is the progress bar at (48, 88), 96 by 8. It is refused when the player has too little XP, the chosen upgrade is not on the rank's list, the focus refuses it, or a job is already running.

Cost:
- Vis: each primal aspect of the upgrade's type gets 200 times 2 to the power (rank - 1). The set is reduced to primal aspects and the total is the job's vis. Rank 1 is 200 per type aspect; rank 5 is 3200 per type aspect before reduction.
- XP: rank times 8 levels, taken once at start. Creative players pay no XP.
- The XP figure is drawn at (125, 64): red when the player is short, grey otherwise.

Time and running:
- Every 5 ticks it draws up to 100 vis per aspect from the vis network at its position (largest aspect first). No vis from the wand or the player.
- Time is about 5 ticks per 100 vis of the largest aspect (a 1000-unit aspect takes about 50 ticks). Not read: whether the aspects are drawn strictly in parallel beyond this rule.
- The progress bar fills by aspect colour (96 by 8, colour at 0.9 alpha). A particle stream shows while a job runs (about one particle per tick; colour formula not read).
- Sounds: a start sound at 0.25 volume; a finish sound at full volume; a fail sound at 0.33 volume.

Finish: when the vis left reaches zero and the focus is still in the slot, the focus gains the upgrade at the chosen type and rank. The job then clears (no running job, rank back to idle).

Cancelled job: if the focus is removed or changed, or its vis is lost, the job stops with the fail sound. Vis already drawn is lost. The XP paid is not refunded. A job cancelled by a focus swap does not give the focus its upgrade.

Upgrade choice: the GUI offers only the upgrades valid for the focus's next rank. Not read: the upgrade list table itself (per focus type).

Port rules: keep the 200 times 2^(rank-1) base, the rank times 8 XP cost, the 5-tick, 100-unit draw step, and no refund. Recommendation (from the source read): work out the next rank into a local and store it only when the start succeeds, so a refused start does not leave the rank changed.

Not read: the GUI's pixel window size and the upgrade list table.

## 5. Thaumatorium with mnemonic matrix

What it does: crafts a recipe from a catalyst item plus a stored set of essentia, then pushes the output into the inventory in front of it.

Layout: a base block with a top block directly above it. The top only passes every vis and essentia call to the base. The top has no slots of its own.

Heat: the block two below the base must be a fire or lava material, or the airy block of one kind. Checked at start and every 40 ticks. Without heat nothing runs.

Upgrades (mnemonic matrix): each mnemonic matrix (metal device meta 12) placed on one of the four side faces, at the base's height or one above, and facing the base, adds 2 to the queue size. Maximum 17 recipes (base 1 plus 8 matrices times 2). Checked every 40 ticks; the queue is trimmed from the end when the limit drops. The facing side and the bottom do not count.

Recipes held: the queue holds the crafts the player has queued by clicking them in the list. A craft is listed when the player has its research and the catalyst matches the input, or when it is already queued. Clicking a queued craft removes it. The click does not check the limit, so the queue can briefly exceed it until the next upgrade check. Total recipe count: not read (the crucible recipe table).

Essentia intake and suction:
- Fills from the neighbour blocks at the base's height and one above, on the three sides that are not the facing side (not the bottom).
- One unit per 5 ticks. A neighbour gives a unit only if it has the needed aspect, its suction on that side is below this block's suction, and its minimum suction is at or below this block's suction.
- The block accepts only up to the recipe's requirement minus what it already holds.
- Suction: while an aspect is missing, the base pulls that aspect; with no input item it pulls nothing. Exact suction number: not read.

Crafting time: one essentia unit per 5 ticks while heated and not powered. A craft takes its total essentia times 5 ticks, plus any wait for output space. Redstone power at the block stops all work.

Work cycle (every 5 ticks, server): with heat, no redstone, a non-empty queue and an input item, it picks the first queued craft whose catalyst matches the input. If essentia is missing it pulls the first missing aspect (sorted order). When all essentia is present it completes the craft: it needs one input item and the matching essentia, clears the essentia, gives the player credit for the craft, and puts the output into the inventory in front. If that inventory is full it waits. Output that does not fit is dropped in front of the facing side with a small forward push. Sound: a fizz at 0.25 volume.

Output side: the facing side, at the base's height. Items go into an inventory there; if none, the output is dropped in front.

Slots and GUI: input slot 0 at (48, 16), one item. Player main inventory at x = 8 + 18 * col, y = 84 + 18 * row; hotbar at y = 142. The queued crafts show as clickable rows with their aspect costs. Not read: the GUI's exact pixel layout beyond these.

Venting: when a craft completes, the base sends a vent event and the client shows white particles in front for 7 ticks.

Drops: breaking drops the base item (the meta 9 quirk from part J1). Not read: the top block's side rules and its meta 9 setup; the base's saved key names.

Port rules: keep 1 plus 2 per matrix (max 17), 40-tick heat and upgrade checks, the 5-tick, 1-unit fill step, and the 5-tick craft step. Output goes to the facing side only.

## 6. Arcane bore

What it does: digs a line of blocks ahead of it, one target at a time, and sends the drops to an inventory in front of its base. It has two blocks: a head (the digging arm) on top of a base.

Layout and turning: the head sits on the base. A wand right-click on the base sets the base's output side to the clicked face (0.3 volume sound). A wand right-click on the head sets the head's facing (0.5 volume). The base's default output side is side 2.

Fuel: vis only. The head draws up to 100 entropy per tick from the vis network at its position and adds one fifth of what it drew to a speed buffer, capped at 20. If the buffer is below 20 and the base can get one entropy essentia from a neighbour, the buffer gets +20. No power from the wand, the player or the GUI.

Buffer use: each dig costs 1 from the buffer. A target choice made while the buffer is below 1 is 4 times slower. With vis or essentia it runs at full speed; with no fuel it runs at a quarter speed.

Base essentia side: accepts entropy suction 128 on every side except its output side. It never gives or stores essentia.

Redstone: digs only while receiving power at the head or at the block under it. Unpowered, it does nothing and does not move.

Area: the sweep is a spiral around the dig line, up to radius 2 plus the focus's enlarge level. GUI width = 1 + (enlarge + 2) * 2. Digs go up to 64 blocks deep along the facing line; the first block that can be harvested with hardness 0 or more is the target. Blocks with hardness below 0 stop the search (unbreakable).

Speed: the focus's potency level plus the pickaxe's efficiency level (call it S).
- Count before a break = max(10 - S, hardness * 2 - S * 2), times 4 when the buffer is empty.
- Pause between targets = 10 + the same figure, times 4 when the buffer is empty. With no target the pause is 20 ticks.
- Arm: turns to the target in about six steps per move; a rumble sound about every 1.2 to 1.3 seconds while moving.

Fortune and silk touch: fortune is the focus's treasure level or the pickaxe's fortune level, whichever is higher. Silk touch comes from the pickaxe or the focus's silk upgrade; it gives the block itself with fortune 0.
Dowsing (native clusters): from the elemental pickaxe or the focus's dowsing upgrade. Outside silk touch, the drop is swapped for a special mining result with chance 0.2 + fortune * 0.075.

Each dig: a crack marker shows, the block becomes air, and its loot is dropped (items on top of the target are collected too). One durability point of the pickaxe per dig; the pickaxe breaks at 0.

Lamps: an arcane lamp next to the base makes each dig also try to clear one dark tunnel cell at a random offset along the line, only where light is below 15.

Output: drops go into the inventory one step in front of the base along its output side. What does not fit drops as an item beside the base, pushed a little forward. Nothing is stored in the bore.

Pickaxe repair: a pickaxe in the pickaxe slot with the repair enchantment (level capped at 2) is checked every 40 ticks. The cost per aspect is the item's primal cost times the square root of twice the amount, times the level. Vis is drawn every 5 ticks until covered; then one durability is restored. Not read: the exact item veto.

Slots and GUI: focus slot at (26, 18), accepts excavation focus items only. Pickaxe slot at (74, 18), pickaxes only; a warning icon shows at that slot when the pickaxe is one use from breaking. Player main inventory at x = 8 + 18 * col, y = 59 / 77 / 95; hotbar at y = 117. Window 176 by 141. Side text at the top right: "Width", "Speed", "Other properties", and lines for native clusters, fortune and silk touch.

Port rules: keep the 100-entropy draw, 1-in-5 buffer rule, cap 20, the four-times slow rule, the count and pause formulas, the redstone gate, the 64-block search depth, and one durability per dig. 
Not read: the exact spiral step count and the dark tunnel cell test details beyond the light test.

## 7. Remaining devices

### 7a. Deconstruction table

What it does: takes one item that has aspect tags and turns it into a single point of one primal aspect, which goes to the player's research pool. No item comes back.

Recipe: arcane craft, cost 20 entropy. It is the table block at its own meta value, made from a plain table, a thaumometer and two vanilla items (the vanilla item names are not read).

Holds: one item slot. It takes only items that have object or bonus tags. The stored aspect is one slot of data; saved with the item and the name.

Work cycle (server, every tick):
- With an item and no stored aspect, a 40-tick timer counts down, one per tick. It pauses at 0 if the item or state changes, and resets when the condition fails.
- At 0, one item is used up (the whole stack if it is one).
- The item's tags are reduced to primal aspects. Chance of success is the total vis divided by 80 (80 or more always succeeds). On success one random primal aspect is chosen and stored. On failure the item is still used up and nothing is stored.
- While an aspect is stored the machine does nothing: no item is used.

Claiming: a click on the stored aspect's tag adds 1 point of that aspect to the player's research pool and clears the store. Only accepted while an aspect is stored.

Sides: one slot on all six sides. Items with tags can be inserted from any side; any side can extract.

Screen: input slot at (64, 16), tags only. Player inventory at x = 8 + 18 * col, y = 84 / 102 / 120; hotbar at y = 142. A progress bar 9 by 46 at (93, 15) filled from the bottom (height = timer * 46 / 40). The stored aspect's tag at (64, 48), 16 by 16, with a tooltip. Shift-click moves items between the input slot and the player, as in the usual pattern. No text labels.

Breaking: the table drops its one item; the stored aspect is lost. Breaking is a normal table break; not read: any special drop code beyond that.

Port rules: keep the 40-tick timer, the visSize / 80 chance, one stored aspect that blocks new work, and the claim to the research pool.


### 7b. Node in a jar and brain in a jar

Brain in a jar: a jar (jar block meta 1) that eats experience. Each tick it takes the value of any experience orb inside its own block into its stored XP, up to its maximum (maximum not read). While it has room it pulls nearby orbs toward it (pull range not read). A short "eat" sound plays on each take. On the client it turns the brain model toward the nearest orb within 6 blocks and plays a sound at random intervals. Its output and its cost are not read here.

Node in a jar: a jar (jar block meta 2) that holds a node as an item (preset 40 each of air, fire, water and earth, a normal node). The jar's cost, quality loss and drop rules are not in the read jar tile. Not read: its tick, its drop rules and its node preservation rule.

Port rules: keep the brain's 1-block pull and the orb-to-XP take; keep the node jar's preset as read in part B2. Everything else in 7b is not read.

### 7c. Essentia crystallizer and reservoir

Crystallizer: a tube-type block that turns vis into one crystal of one aspect.
- Input: takes essentia only from its facing side; it gives nothing back, so a full crystallizer blocks its input tube.
- Holds one aspect (or none) and a progress counter 0 to 200.
- With no redstone power, every 5 ticks: with no aspect it fills from the reservoir side (fill body not read) and resets progress to 0. With an aspect, progress rises by 1 plus twice the earth vis drawn that step. The draw is min(20, max(1, (200 - progress) / 2)) earth vis from the network, so progress is quickest when low.
- Redstone power stops progress and the spin; the spin speeds up while working and slows when idle or powered.
- At progress 200: one crystal item (1 unit of the stored aspect) is placed in the inventory on the opposite side from its facing side. If none fits, it drops as an item. The aspect clears, progress resets, and a fizz plays at 0.25 volume.
- Display: a colour that follows the stored aspect, eased over several ticks. A vent particle burst runs for a few ticks after a finish.

Reservoir: not read in this pass. The text in part E2 section 5b on progress and earth vis matches the crystallizer's rule above, so it is treated as unverified for the reservoir. Breakage and the reservoir's own fill rule are not read.

Port rules for the crystallizer: keep the 200 threshold, the 5-tick step, the 1 plus 2x progress with the min/max earth draw, the facing-side input only, the one-crystal eject to the opposite side, and the redstone stop.


### 7d. Advanced alchemical furnace

Frame: a 3 by 3 by 3 block of the frame kind around the furnace core (the builder that places it is not read; its layer mix is in part C2 row 7).

Forming and breaking: the core and the frame are one machine. When its "destroy" flag is set, the furnace turns every other furnace block in the 3 by 3 by 2 area around it into the plain base form, and the core into the plain base form, then stops. What sets the flag is not read.

Holds: a vis store (the aspects list, cap 500 total), and three gauges of 0 to 500 (heat, entropy power, water power).

Heat: every 5 ticks it draws up to 50 fire vis from the network into heat, only while heat is at or below 500. Entropy and water work the same way into their gauges (up to 50 each step). A visible update is sent when heat crosses a multiple of 50.

Accepting an item (process): accepted only when no item is in progress and the item's vis total (object tags plus bonus tags) is aa, with heat >= 2 * aa, entropy >= aa and water >= aa. It then spends 2 * aa heat, aa entropy and aa water, adds the item's aspects to the store, and starts a delay of 5 + (1 - heat / 500) * 100 ticks (so it is quicker when heat is high). The delay counts down by 1 per tick.

Item check (canSmelt): the item must have tags, and its vis plus what is stored must stay at or below 500.

Speed: each item takes its delay, from about 5 ticks at full heat to about 105 ticks at zero heat. Not read: the nozzle's full rules beyond its suction interface (the nozzle is a separate block that links to the furnace and exposes the store).

Port rules: keep 500 caps, the 50-per-5-ticks draws, the 2x heat cost and 1x entropy and water cost, the 5 + (1 - heat/500) * 100 delay, and the destroy rule.

### 7e. Arcane spa and flux scrubber

Arcane spa: a stone device (meta 12). It holds a 5000 millibucket fluid tank, one item slot (bath salts only), and a mix flag (default on).
- Every 40 ticks, on the server, when a world check at its position passes (the check is not read) and with ingredients present, it looks at the block one above.
- Ingredients: with mix on, the tank needs at least 1000 of pure water and the slot needs bath salts. With mix off, the tank needs a placeable fluid of at least 1000 and the slot is not used.
- Action: if the block above is the pure-water block at meta 0, it looks for a valid spot within 2 blocks (in the top layer) and places the pure-water block there, using one set of ingredients. If not, it uses the block above directly when that spot is valid.
- Valid spot: the spot test (replaceable block, adjacency when required, fluid match) is not read in full.
- Screen: not read beyond the tank and salt slot being present. Fluid drain rules: not read.

Flux scrubber: a machine that pulls flux out of the world and turns it into essentia.
- Power: it draws up to 10 air vis per tick into a power store while the store is below 5.
- Scan: at 5 or more power, each tick it checks up to 16 positions from a shuffled list covering a 33 by 33 by 33 cube around it. A position counts only if it is inside a sphere of radius 16 and holds flux-type material.
- Clear: on a hit it spends 5 power, reduces that block's metadata by 1 (or removes the block when at 0), sends a sparkle to players within 32 blocks, and adds 1 charge. Only one hit per check.
- Essentia: every 4 charges spent, a random 1 in 4 roll adds 1 essentia, capped at 4 stored. Essentia can be taken from it (takeEssentia gives up to the stored amount); it accepts no essentia from outside (add returns 0).
- Faces: the facing is stored. Which faces accept or give essentia, and the aspect type reported per face, are not read.

Port rules: keep the 40-tick spa check and the 1000-water and salt requirement, the 33-cube and radius-16 scan with one hit per tick, the 5-power and 4-charge costs, and the 4-essentia cap.

