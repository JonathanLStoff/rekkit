# Thaumcraft 4.2.3.5 - behaviour spec, part A3 (research note puzzle, research entries, warp, object aspects)

## 1. Research note puzzle (common/lib/research/ResearchManager, lib/utils/HexUtils, tiles/TileResearchTable, items/ItemResearchNotes, container/ContainerResearchTable, client gui/GuiResearchTable, playerdata/PacketAspectCombinationToServer)

### 1.1 Grid size
- The research item's complexity is clamped to 1..3 when the item is built (ResearchItem constructors). Virtual-only entries have complexity 0.
- Hex radius = 1 + min(3, complexity), so radius 2, 3 or 4 for complexity 1, 2, 3.
- Grid = the centre hex plus all rings up to radius (1 + 3r(r+1) hexes: 19, 37, 61).
- Hex coordinates are axial (q, r). The six neighbour offsets are (+1,0), (+1,-1), (0,-1), (-1,0), (-1,+1), (0,+1), in that order (index 0..5).

### 1.2 Start hexes (the aspects the note asks for)
- The outer ring of the radius is walked into a list of 6*radius hexes, starting at the hex reached by stepping radius times in direction 4 from the centre, then going round the six sides.
- The note's tags (AspectList of the research) are placed on that ring at even spacing: spacing = ringSize / tagCount (float); tag i goes to ring index round(i * spacing). The random start offset is drawn but never used, so placement is deterministic for a given radius and tag count (unverified whether that is intended).
- Each start hex is stored with type 1 and the aspect, in the order the tags are listed.
- The primary aspect (highest amount in the research tags; first one wins a tie) sets the note colour.

### 1.3 Blank hexes (only complexity 2 and 3)
- Complexity 1: no blanks; all grid hexes stay, all non-start hexes are type 0 (empty, no aspect).
- Complexity c > 1: c*2 blanks are removed (4 for complexity 2, 6 for complexity 3).
- Each try picks a random remaining hex. It is only removed if it is type 0 and, for every adjacent start hex (type 1) still on the grid, that start hex still has at least 2 grid neighbours (counting the candidate itself). Otherwise the try is discarded and another is drawn.
- Removed hexes disappear from the saved grid entirely; only the remaining hexes are saved.
- Risk: the loop has no attempt cap; with a dense ring it may spin for a long time (unverified how often).

### 1.4 Saved note data (item NBT on the research note stack)
- key (research key), color (primary aspect colour, int), complete (bool, false at creation), copies (int, starts 0), hexgrid (list). Each hexgrid entry: hexq, hexr (byte), type (byte: 0 empty, 1 start, 2 placed by the player), aspect (aspect tag, only when set).
- Meta 0..63 = an unfinished note; meta 64 or more = a finished "discovery" (the item name and rarity change to epic). The note item has max stack size 1 (its item setting); the duplicate step (1.11) raises the slot count past that anyway (quirk).

### 1.5 Links between hexes
- Two neighbouring hexes are linked when both aspects are known to the player (discovered) and one aspect is a compound whose first or second component is the other aspect. Primals never link upward. Compounds link to their own components only (aspect A linked to B when A.components contains B, either way round).

### 1.6 Completion check (runs on the server after every placement)
- Collect all start hexes (type 1). Pick the first one from the hex map; flood through linked neighbours with type 1 or 2 (type 0 never joins). Every start hex reached by the flood is removed from the "still to reach" list.
- Complete only if every start hex was reached from the first one. Then every hex that is not a start hex and was not reached by the flood is deleted (leftover placed hexes that do not help are removed), the note is set complete, and its meta becomes 64. A block event is sent to the table (its exact effect is unverified).
- A hex placed from the player's aspects that is not linked to the flood therefore is dropped on completion, not kept.

### 1.7 Ink and paper
- Ink: any item implementing the scribe-tools interface (IScribeTools) in table slot 0. Every placement, removal and duplicate uses one point of ink: the tool's damage goes up by 1 (it must be below its max damage). A tool at full damage blocks placement.
- Paper/note: slot 1 takes only a research note (meta below 64, i.e. not yet complete). Stack limit in the table is 64.
- Making a note from nothing (ResearchManager.createResearchNoteForPlayer): the player must have a scribe tool with damage left, and an empty writing book in the inventory (the item id Items.writable_book, a vanilla book and quill). One ink point and one book are used. The new note goes to the player's inventory or drops at their feet. Blank notes come from findHiddenResearch (below).
- Random note found in the world (ItemResearchNotes use): meta 42 or 24 (the two "unknown" note metas) picks a hidden research at random. If none is valid, the note is erased into 7 to 9 of item-resource meta 9 (knowledge fragments; see section 2). The new note's grid is generated with createNote.

### 1.8 Placing an aspect (TileResearchTable.placeAspect, server)
- Blocked when slot 0 has no ink point left or slot 1 is not a note with meta below 64.
- Placing an aspect on hex (q,r) sets type 2 with that aspect. Cost in the player's aspect pool (their discovered-aspect stock):
  - RESEARCHER2 research owned and a 10% roll: free (orb sound).
  - Otherwise, if the pool for that aspect is above 0: pool -1.
  - Otherwise: the table's bonus aspect of that type is used up (bonusAspects.remove 1) and the hex is still placed. Table bonus aspects are used before the pool is charged only when the pool is empty.
- Removing an aspect (aspect = null): the hex becomes type 0 with no aspect, regardless of its previous type (a start hex can be removed this way; unverified whether the GUI blocks it).
  - If the hex had an aspect and the player owns RESEARCHER1 (25% roll) or RESEARCHER2 (50% roll): that aspect's pool +1 (orb sound). Otherwise the aspect is lost.
- Each placement or removal then re-saves the note, uses one ink point, and re-runs the completion check.

### 1.9 Combining two aspects (client GUI to PacketAspectCombinationToServer, server)
- Client: the table GUI has two selection slots. Clicking the combine button (32x16 area) sends both chosen aspects. A right-click on a compound (RESEARCHER2 only, not primal) sends its two components when the player has at least 1 pool or a table bonus of each.
- Server: each input aspect is charged 1 pool point. If the pool is 0 and the table has a bonus of that aspect, the table bonus is used up instead. If neither applies, nothing happens (the packet is rejected silently).
- The result is found by the component pair (ResearchManager.getCombinationResult: the compound whose two components match, either order). When a compound exists, it is discovered by ScanManager.checkAndSyncAspectKnowledge(player, compound, 1) (the amount and how the pool is set are unverified). No ink is used.

### 1.10 Table bonus aspects (TileResearchTable.recalculateBonus)
- Runs every 601 server ticks (the counter is saved as nextRecalc). Each pass can add bonus aspects; the bonus stack is saved as a list of tags (one entry per aspect, amount restored as 1).
- Sky/air part: ENTROPY +1 with 1/20 chance when it is night, the block above the table has light below 4 and cannot see the sky. AIR +1 with 1/20 chance at height above 50% of world height, another 1/20 above 66%, and another 1/20 above 75%. These three AIR and the ENTROPY add are not capped (they merge on top of earlier ones). Unverified whether the bonus stack is clamped elsewhere.
- Nearby blocks: a cube of +/-8 around the table, skipping y outside the world. Each matching block gives one aspect (capped at 1 at a time, only when the aspect's bonus is below 1). Each successful roll ends the whole pass (the code returns). Table, by block:
  - custom ore meta 1: AIR, 1/20. Crystal meta 0: AIR, 1/10.
  - Crystal meta 1: FIRE, 1/10. Fire/lava (the hot-material branch): FIRE, 1/20.
  - Ground (dirt-type material): EARTH, 1/20. Custom ore meta 4: EARTH, 1/20. Crystal meta 3: EARTH, 1/10.
  - Water: WATER, 1/15. Custom ore meta 3: WATER, 1/20. Crystal meta 2: WATER, 1/10.
  - Plant-type materials, and any other non-fluid non-plant block: ORDER, 1/20 (the branch that is not hit by the rules above; the exact material set is unverified).
  - Custom ore meta 5: ORDER, 1/20. Crystal meta 4: ORDER, 1/10.
  - Custom ore meta 6: ENTROPY, 1/20. Crystal meta 5: ENTROPY, 1/10.
  - Vanilla bookshelf (name by id, unverified): a random aspect from the whole aspect list, 1/300. Jar meta 1: a random aspect, 1/200.

### 1.11 Copying a finished note (duplicate, client button 5 to TileResearchTable.duplicate)
- Needs: slot 1 a complete note (meta 64); the player carries a scribe tool, a vanilla writable book (Items.writable_book) and a vanilla dye at meta 0 (Items.dye, meta 0 = ink sac).
- Cost: for each aspect in the research tags, pool -= (tag amount + note copies). Every aspect must already have enough pool, otherwise nothing happens.
- Then the ink and book/second item are consumed, the note's copies go up 1, and the stack count grows by 1 (a second finished note in the slot).

### 1.12 Using a note
- Right-click (ItemResearchNotes.onItemRightClick, server): a complete note not yet known gives the research if its parents are known (doesPlayerHaveRequisites). The stack loses 1. Each sibling of that research that is not known and has its parents known is also given.
- If the parents are not known: a chat message (tc.researcherror), nothing consumed.
- A note that is not complete is not used by right-click (except meta 42/24 random notes, section 1.7).

### 1.13 Saved data
- Per player (see section 2.8): completed research keys, aspect pool, scanned objects/entities/phenomena, shielding charge, warp (permanent, temporary, sticky, counter).
- Per note: item NBT only (section 1.4). Nothing saved on the table except its two slots, nextRecalc and the bonus aspect list.

## 2. Research entries, unlocking and saved progress (api/research/ResearchItem, ResearchCategories, lib/research/ResearchManager, client gui/GuiResearchBrowser, playerdata/PacketPlayerCompleteToServer, item/ItemResearchNotes)

### 2.1 Entry fields
- key (text key), category (category key), tags (AspectList, the aspect cost; may be empty), displayColumn and displayRow (grid position, 24 px cells in the browser), complexity (1..3, clamped at construction), icon (item or resource), parents (all must be known), parentsHidden (same rule, but the link is drawn as hidden), siblings (granted together with the entry), pages, triggers (item stacks, entity names, aspects, used for scanning and clues).
- ResearchCategories.addResearch refuses a second entry on the same column and row (logged as FATAL, the entry is dropped), except virtual entries, which may overlap.

### 2.2 Flags (ResearchItem setters; all default false)
- special: a flag only, with no code in this pass that reads it (unverified).
- secondary: bought with aspect points, not a note, when the difficulty allows (2.4).
- round: a display flag (drawn as a round node; the browser reads it, exact drawing unverified).
- stub: excluded from random finds (findMatchingResearch) and from the "valid research" pool.
- virtual: no icon; nodes with this flag are never drawn or linked; created by the constructor with no icon by default, so the entry exists only as a parent or a reference. Never offered as a clue.
- concealed: shown only once the player can unlock it (all parents known). Before that it is not drawn.
- hidden: not drawn until the "@key" marker is known (the "@" marker is written by scanning or a clue, see 2.5); also never picked by the normal aspect-match finder.
- lost: never drawn unless the "@key" marker is known; excluded from clue and random finds.
- auto unlock: given to every player at login (loading their save) with no cost. Stored save skips these (not written to the list).

### 2.3 When a node is visible in the browser (client, GuiResearchBrowser.genResearchBackground and the node loop)
- A known node is always drawn (grey). A node that is virtual is not drawn at all.
- An unknown node is drawn unless: it is lost and not marked "@key"; or it is hidden and not marked "@key"; or it is concealed and cannot be unlocked yet.
- Lines between a node and its parent: grey if the node is known; green if the parent is known; blue if neither is known but both are visible.
- A node with warp above 0 gets a forbidden marker drawn on its icon.

### 2.4 Buying a node (client click, then PacketPlayerCompleteToServer; the server checks everything again)
- The browser only sends the request when all parents are known (canUnlockResearch, parent and parentsHidden) and the node is not already known.
- Config difficulty (Config.researchDifficulty, default 0; -1 means everything is paid with aspect points):
  - Secondary node, and difficulty is -1, or difficulty is 0 and the node is marked secondary: the browser sends type 0. The server then takes each tag amount from the player's aspect pool (pool may go negative only if the server did not check; the client does check the pool first, so it is normally not reached) and completes the node.
  - All other nodes: the browser sends type 1 only if the player carries a scribe tool and a writable book and has no note for this node yet. The server then creates a blank note for the node (createResearchNoteForPlayer). The note costs one ink point and one writable book. The player must then draw the node on the table (section 1) to finish it, or use the completed note (section 1.12).
- On every completion the server gives sibling nodes too (if the sibling's parents are known and it is not known), and plays the learn sound. A player missing the parents gets the researcherror chat message.
- Completing a node with warp above 0 adds warp (section 3): half of it as permanent warp, the other half (rounded down) as sticky warp, unless config "wuss" is on, which removes the warp. Warp of 1 goes all to permanent warp.

### 2.5 Unlocking by scanning and clues (ResearchManager, ItemResearchNotes)
- findHiddenResearch: one random hidden entry that has triggers and whose parents are known, chosen from a seed of world time / 50 (the same pick for the whole 50-second window, not per call). Used by the random note (section 1.7).
- findMatchingResearch: one random entry whose tags include the aspect, whose parents are known, and that is not secondary (secondary is skipped when difficulty is -1, or when difficulty is 0), not hidden, lost, auto unlock, virtual or stub. Used by scanning to give a hint.
- createClue: a hidden or lost entry with triggers, not known and not "@" marked, is chosen at random among those matching the item or the entity or aspects given; the chosen key is completed as "@key" (marker, not a full unlock) and a packet tells the client.
- The "@key" marker means: shown on the browser, can be drawn, and counts as a visible node (not as known research). The marker is removed when the real key is completed.

### 2.6 Knowledge fragments and erased notes
- Erasing an unknown random note (section 1.7) drops 7 to 9 of item resource meta 9 (the knowledge fragment item). The fragment is an item only in this pass (its use is in another part; unverified).

### 2.7 Aspect pool
- Each discovered aspect has a pool number per player (PlayerKnowledge). The pool is spent by placing (1.8), combining (1.9), duplicating (1.11) and buying secondary nodes (2.4). The pool is refilled when a clue or scan discovers an aspect (checkAndSyncAspectKnowledge) and when a player first loads: each primal (aspect with no components) gets 15 to 19 points on a fresh save (random per aspect).

### 2.8 Saved per player (the .thaum file, with a backup .thaumbak copied before each save)
- THAUMCRAFT.RESEARCH: list of completed keys (the "@" markers too). Auto-unlock keys are not written.
- THAUMCRAFT.ASPECTS: list of {key, amount} (the aspect pool, short amount).
- THAUMCRAFT.SCAN.OBJECTS, .ENTITIES, .PHENOMENA: lists of scanned keys.
- Thaumcraft.shielding: runic shield charge (int), only if set.
- Thaumcraft.eldritch (permanent warp), .eldritch.temp (temporary), .eldritch.sticky, .eldritch.counter (int each). Missing counter is set to 0.
- Loading: if the file is missing or empty, the backup is tried; if both fail, the player gets the fresh-start aspect grant. Legacy saves (old format) halve the permanent warp into sticky warp when no sticky key exists.
- The save runs when the player logs out or the world saves; scheduleSave is a no-op in this build (the save is only done by the save event; unverified whether that is complete).

### 2.9 Commands
- Only one command class was found here (CommandThaumcraft, 16 methods). Its subcommands were not read in this pass (unverified).

## 3. Warp (lib/WarpEvents, EventHandlerEntity, Thaumcraft, PlayerKnowledge, EventHandlerRunic.getFinalWarp)

### 3.1 Three kinds of warp (PlayerKnowledge, per player)
- Permanent warp: the "warp" value. Only grows from research and events; never decays.
- Sticky warp: the "warpSticky" value. Grows from research (half of a research's warp), decays only by one step at a time through the event roll (3.4). Counts for the event threshold.
- Temporary warp: the "warpTemp" value. Set by potions or items; decays by 1 on every event check (3.3); cannot go below 0 when removed.
- Total warp (getWarpTotal) = permanent + sticky + temporary. The eldritch counter is set to the total after every add (addWarpToPlayer and addStickyWarpToPlayer).
- The threshold numbers (checked on the actual warp, perm + sticky, not temporary): above 10 gives the BATHSALTS research as "@" marker; above 25 gives ELDRITCHMINOR (grants 10 random pool points); above 50 gives ELDRITCHMAJOR (grants 20). These are granted once each.

### 3.2 Sources (values from code paths read here)
- Research: completing a research with warp W (ThaumcraftApi.getWarp of the key): W > 1 gives W - W/2 as permanent and W/2 as sticky; W = 1 gives 1 as permanent. Nothing when "wuss" is on.
- Gear: each equipped item that the runic handler rates (EventHandlerRunic.getFinalWarp) adds to the total used for the check: the held item, the four armour slots and the four bauble slots. Gear warp is not stored; it only raises the number used for the roll (3.4). Gear warp is counted in the roll total but not in the threshold.
- Items and recipes: an item's warp (ThaumcraftApi.addWarpToItem) and a research's warp (addWarpToResearch) are the per-key value used above; the exact numbers per item are in other parts of this spec.
- Eldritch potions and the commands can add warp too (commands and per-source numbers are not read in this pass; unverified).

### 3.3 Decay and timing (server, per player)
- The check runs every 2000 ticks (100 seconds) for each player that is alive and is not wearing the warp-ward potion, when "wuss" is off. Survival time before the first check is 2000 ticks; the counter is not saved between ticks.
- Every check ends by taking 1 point off temporary warp (not below 0 for the removal path), and syncs the client.
- Death gaze is a separate timer: every 10 ticks while the death-gaze potion is on. It marks visible living entities in a range of min(8 + 3*level, 24) blocks with the gaze effect for 80 ticks and sets them to attack the player.

### 3.4 The roll (WarpEvents.checkWarpEvent)
- total = permanent + sticky + temporary + gear warp (3.2).
- Roll r = random 0..99. The event happens only when the warp counter is above 0, total is above 0, and r <= sqrt(counter). Chance: sqrt(counter)%, so counter 100 gives 10%, 400 gives 20%, 2500 gives 50%.
- When it fires: total = min(100, (2*total + counter) / 3). The counter falls by max(5, 2*sqrt(counter)). Then eff = random 0..(total-1). A Fortress helmet with its mask set to 0 lowers eff by 2 to 5.
- Effects by eff (eff 0 does nothing):
  - 1 to 4: grant 1 random primal pool point (grantResearch with 1 max; amount = 1 + random(times)). Message warp.text.3.
  - 5 to 8: nothing.
  - 9 to 12: message only (warp.text.11).
  - 13 to 16: visual exhaustion potion for 5000 ticks, level min(3, total/15). Message warp.text.1.
  - 17 to 20: thaumarhia potion for min(32000, 10*total) ticks. Message warp.text.15.
  - 21 to 24: un-hunger potion for 5000 ticks, level min(3, total/15); curable with a rotten flesh (vanilla item) or a zombie brain. Message warp.text.2.
  - 25 to 28: message only (warp.text.12).
  - 29 to 32: a mist with 1 guardian (spawnMist with guardian count 1).
  - 33 to 36: blindness potion for min(32000, 10*total) ticks.
  - 37 to 40: sun-scorned potion for 5000 ticks, level min(3, total/15). Message warp.text.5.
  - 41 to 44: vanilla weakness for 1200 ticks, level min(3, total/15). Message warp.text.9.
  - 45 to 48: infinite visual exhaustion for 6000 ticks, level min(3, total/15), not shown as particles. Message warp.text.1.
  - 49 to 52: vanilla slowness for min(40*total, 6000) ticks. Message warp.text.10.
  - 53 to 56: death-gaze potion for 6000 ticks, level min(3, total/15). Message warp.text.4.
  - 57 to 60: 1 to min(50, total) mind spiders, hostile, placed 7 to 24 blocks away. Message warp.text.7.
  - 61 to 64: message only (warp.text.13).
  - 65 to 68: a mist with total/30 guardians (capped at 8).
  - 69 to 72: vanilla blindness for min(32000, 5*total) ticks.
  - 76: if sticky warp is above 0, sticky -1 (sync sent). Message warp.text.14. Nothing else.
  - 73 to 75 and 77 to 80: un-hunger for 6000 ticks, level min(3, total/15), curable as above. Message warp.text.2.
  - 81 to 84: grant random primal points, count from 1 to max(1, total/10). Message warp.text.3.
  - 85 to 88: nothing.
  - 89 to 92: mind spiders that attack the player (real spiders).
  - 93 and above: a mist with total/15 guardians.
- Each event that fires also sends a misc effect packet (short 0). The message keys are warp.text.1 to warp.text.15 in the language file.
- The counter then lowers; a counter of 0 stops events until research or the eldritch add restores it (counter = total after each add).

### 3.5 Soap, salts and wards
- Warp ward potion: the check is skipped entirely while the player has it (3.3). Bath salts research (BATHSALTS) is granted when the actual warp passes 10; it is the in-game cure item unlock (its exact recipe is in the research spec, not read here).
- Soap, salts and wards that lower warp by value were not read in this pass (unverified); the only warp reduction found here is the sticky-warp -1 at eff 76 (3.4) and the temp decay (3.3).

### 3.6 Saved data
- See section 2.8: permanent, sticky, temporary and counter, plus the eldritch research keys.

## 4. Object aspects by rule (crafting/ThaumcraftCraftingManager, ThaumcraftApi, ThaumcraftApiHelper, InternalMethodHandler)

### 4.1 Lookup order (ThaumcraftCraftingManager.getObjectTags, lines 224-332)
- 1) A tag registered for the exact item and meta. 2) A tag registered for a meta range that contains the meta. 3) The wildcard (meta 32767) tag. 4) If the meta is the wildcard, metas 0 to 15 are tried in order. 5) Otherwise the tags are derived from recipes (4.4).
- Every result is capped at 64 per aspect (capAspects).
- Extra for a wand: MAGIC += (rod craft cost + cap craft cost) / 2 and TOOL += (rod + cap) / 3 (integer division).
- Extra for a potion item (vanilla potion, base WATER 1): splash flag gives ENTROPY 2; then for each effect with level L (L counted from 0), MAGIC += 2*(L+1), and one more aspect per effect:
  - darkness-type (blindness, vanilla field id 0x...) DARKNESS 3*(L+1); the eldritch-type effect ELDRITCH 3*(L+1); the strength-type effect WEAPON 3*(L+1); slowness-type TRAP 3*(L+1); haste-type TOOL 3*(L+1); fire-resistance-type FIRE 2*(L+1) and ARMOR (L+1); wither/instant-damage-type DEATH 3*(L+1); instant-health-type HEAL 3*(L+1); the regeneration-type HEAL 3*(L+1); a second death-type DEATH 3*(L+1); night-vision-type SENSES 3*(L+1); jump-boost-type FLIGHT 3*(L+1); the speed-type MOTION 3*(L+1); the nausea-type SENSES 3*(L+1); poison-type POISON 3*(L+1); resistance-type ARMOR 3*(L+1); water-breathing-type AIR 3*(L+1); the last death-type DEATH 3*(L+1).
  - Effect names above are by the field each entry reads; the in-game names are not confirmed (unverified for the exact vanilla name of each slot).

### 4.2 Bonus tags from the item itself (ThaumcraftCraftingManager.getBonusTags, lines 348-486)
- Essentia containers (IEssentiaContainerItem) add their aspects first; zero-amount entries are removed.
- Source tags are added on top, then the item-type bonuses:
  - Armour: ARMOR += the item's damage reduction points.
  - Sword: WEAPON += (sword damage + 1), truncated to int, when that is above 0.
  - Bow: WEAPON += 3 and FLIGHT += 1.
  - Pickaxe: MINE += (harvest level + 1) of its tool material (matched by material name).
  - Other tools: TOOL += (harvest level + 1) of its material.
  - Shears and hoes: HARVEST = 1 if max durability is at or below wood, 2 at or below stone or gold, 3 at or below iron, else 4.
- Enchantments on the stack (enchanted book uses its own list): each enchant adds its level to one aspect (table of about 35 enchant ids; examples: water-type WATER, beast-type BEAST, armour-type ARMOR (5 ids), tool-type TOOL (2 ids), flight FLIGHT, fire FIRE (2 ids), greed GREED (3 ids), craft CRAFT, air AIR (3 ids), weapon WEAPON (4 ids), exchange EXCHANGE, entropy ENTROPY, earth EARTH, haste (config id) MOTION, repair (config id) TOOL). The sum of all enchant levels adds MAGIC.
- The final set is culled by ThaumcraftApiHelper.cullTags (lines 23-76, not read: exact cull rule unverified).

### 4.3 Averaging, rounding, caps and depth (generateTags, lines 488-515; generateTagsFromRecipes not read)
- Derived tags are cached: the result is registered for that item and meta, so each item is derived once.
- Recursion guard: a history list of (item, meta) pairs; if an item is already on the list the answer is null (no tags), which stops loops.
- Depth limit: when the history holds 100 or more entries, the answer is null.
- Every derived result is capped at 64 per aspect.
- Averaging and rounding of ingredient tags (generateTagsFromRecipes, crucible recipes at lines 517-666) were not read in this pass: unverified.

### 4.4 Recipe averaging
- Unverified in this pass; see 4.3.

## Oddities and bugs (this part)
- Table bonus scan returns after the first successful roll (1.10), so a table with many matching blocks gives at most one bonus per 601-tick pass, and the altitude AIR and ENTROPY adds are not capped while the block rolls are capped at 1 each. Port: keep the one-roll-per-pass rule and cap all bonuses at 1 per aspect, or document the change.
- Removing a start hex (1.8) sets it to type 0 with no aspect, so the note can become impossible to complete. Port: refuse removal of type 1 hexes.
- Blank-hex removal (1.3) loops until it finds valid hexes, with no cap. Port: cap attempts and fall back to no blanks.
- Start-hex spacing (1.2) draws a random start but does not use it. Port: use it or drop it (deterministic is acceptable and documented here).
- Duplicate (1.11) raises the slot count past the note's max stack of 1. Port: keep one note per slot, or make the duplicate a new stack.
- Warp check skips the warp-ward potion and the wuss config (3.3), so gear warp only adds to the roll, never to the threshold.
- The eldritch counter is reset to the total at every warp add (2.8, 3.1). Port: keep the same rule.
- Unverified: the exact text of the warp.text keys, the potion ids mapped to vanilla names (3.4 and 4.1), the commands (2.9), soap/salts/wards (3.5), what "special" does (2.2), and generateTagsFromRecipes (4.3).

## Unclear (not confirmed in this pass)
- Commands (CommandThaumcraft), knowledge fragment use, the "special" and "round" flags' drawing, the exact cull rule, recipe averaging and rounding, which saves run at world save, the bath-salts item.
