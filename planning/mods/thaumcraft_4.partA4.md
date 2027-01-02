# Thaumcraft 4 part A4: rules left open by the other parts

Source: Thaumcraft 1.7.10 4.2.3.5 decompile (DIR assets/decompiled/Thaumcraft-1.7.10-4.2.3.5). Behaviour written in our own words.

## 1. Aspect generation from recipes (ThaumcraftCraftingManager)

Entry point: generateTags(item, meta, history). Result is an AspectList (aspect -> amount).

- Order of checks in generateTagsFromRecipes: (a) crucible recipe, (b) arcane recipe, (c) infusion recipe, (d) crafting recipes. The first kind that returns a non-null list wins; later kinds are not tried.
- Known tags first: if the item/meta already has a registered object tag (ThaumcraftApi.exists), that stored list is returned as is. Meta 32767 (wildcard) is used when the item has no sub-types or no metadata sensitivity.
- Recursion guard: a history list of (item, meta) pairs. An item already in history returns null (treated as "no tags" for that branch). History is also capped: when history size reaches 100 the call returns null.
- Result is capped: capAspects(list, 64) limits every aspect to at most 64, then the result is registered as the object tag for that item/meta.
- Crucible recipe: output = catalyst's tags (full amounts, catalyst taken as first ItemStack if it is a list) plus, for each recipe aspect, floor(sqrt(amount) / outputStackSize). Zero or negative entries are removed.
- Infusion recipe: ingredients = recipe input plus each component, each counted as 1. Output = getAspectsFromIngredients(...) plus, for each recipe aspect, floor(sqrt(amount) / outputStackSize). Zero entries removed.
- Crafting recipes (vanilla CraftingManager list, all shaped, shapeless, ore-shaped, ore-shapeless): loop every recipe whose output matches the item and meta (wildcard 0 matches all). For each recipe build an ingredient list of single items (count forced to 1). Any ingredient that is an EE transmutation item makes that recipe skipped entirely. For ore-dictionary slots, the first stack in the list that has a non-empty tag list is used. Shaped recipes are read only up to 3x3; shapeless up to 9 entries.
- Choosing among several crafting recipes: the recipe whose resulting visSize (sum of all aspect amounts) is smallest and greater than 0 wins. Ties keep the earlier recipe in the list. Recipes with no tags are skipped.
- Ingredients to output (getAspectsFromIngredients): sum each ingredient's tags into a mid list. Container rule: if the ingredient has a container item (getContainerItem), the container's tags are subtracted from the output (reduce) instead of added. After the sum, mid amounts are multiplied by 0.75 (a loss factor, float, then truncated to int) and divided by the output stack size (integer division cast). Entries that end up <= 0 are removed.
- Vis and essentia costs (crafting cost of recipes) do not feed in directly in this manager. Costs are read by the GUI and the infusion/arcane matrices, which use the same aspect lists; this file never reads a stack's energy.
- Unverified: the exact body of getObjectTags (lines 224-332, base tags from registered object tags and the item's own tags) and getBonusTags (lines 348-486, bonus aspects from item class and ore dictionary). Not read in this slice; a follow-up should read them before the port copies these.

Rules for the port:
- Keep the four-kind order, the first-non-null rule, the 0.75 loss factor, the sqrt-based crucible and infusion shares, the cap of 64, and the 100-entry recursion limit.
- Remove zero and negative entries after each step.
- Pick the smallest non-empty crafting result by total amount.


## 2. Infusion enchanting (InfusionEnchantmentRecipe, TileInfusionMatrix)

Recipe fields: research gate, target enchantment, base instability, base aspects (per recipe, not per level), component stacks, and recipeXP.
- Base XP per recipe: max(1, minimum enchantability at level 1 of the enchantment / 3), set in the constructor.
- Registration: ThaumcraftApi.addInfusionEnchantmentRecipe(research, enchant, instability, aspects, components). Research key is "INFUSIONENCHANTMENT" for the shipped set. Base instability in the shipped set is 1 to 4 (e.g. repair 4, haste 3). Base aspects use Magic, Craft, Order, Travel, Flight and similar; amounts are 4 to 10 per aspect. Components are a mix of an item such as iron ingot, feather, or a gem plus one resource stack (ConfigItems resource meta 14, the "Primal" style catalyst).

Matches (matches):
- Research must be complete for the player if the research key is set; otherwise no match.
- The enchantment must be applicable to the central item and the item must be enchantable.
- Max level: if the central item already has this enchantment at or above the vanilla max level, no match.
- Conflicts: any other enchantment on the central item must be compatible both ways (canApplyTogether in both directions), else no match.
- Components are matched one-for-one against the infusion ingredients (fuzzy match; wildcard meta 32767 accepts any meta); any leftover ingredient means no match.

Cost values used by TileInfusionMatrix when the recipe is chosen:
- Instability = (sum of all enchantment levels on the input item, integer divided by 2) + recipe base instability. Stored as the matrix instability at start (symmetry + that value).
- XP = base XP * (1 + level of this enchantment on the input item). So each existing level of the same enchant adds one more base XP.
- Essentia per aspect: essmod = level of this enchant on the input + 0.1 * (sum of levels of the other enchants). Each aspect amount becomes base + int(base * essmod). Note the amount is added onto the base (not replaced), so the total is base * (1 + essmod) truncated per aspect. The essmod rises by one full unit per level of the same enchant, so a level-2 input costs about double the base aspects per aspect.
- Level growth summary: per level of the same enchant, instability grows by about 1/2 per level (integer division on the total of levels, plus the base), XP grows by one base step, essentia grows by one full base per level. Other enchants add only 0.1 of a base to essentia and a half level to instability.

Rules for the port:
- Keep the integer division by 2 on the total level sum, the 0.1 factor for other enchants, and the additive (base + int(base * mod)) essentia rule.
- Keep the instability, XP, and essentia values frozen when the craft starts (the matrix stores them).
- Unverified: the exact vanilla max-level value used in matches (it is the vanilla getMaxLevel of the enchantment; port must read the target engine's enchant table).


## 3. CommandThaumcraft (every sub-command)

Root names: /thaumcraft, /thaum, /tc. Any unknown or short input prints "Invalid arguments" and a hint to use help. Only the sub-commands below exist.

- help: prints the usage lines (research, aspect, warp).
- research list: prints the key of every research entry in every category (no arguments).
- research <player> all: completes every research entry in every category for the player (skips ones already done), then resyncs.
- research <player> reset: clears the player's completed-research list, then completes only the entries marked auto-unlock. Resyncs.
- research <player> <key>: if the key exists, completes it plus, recursively, its parents, hidden parents, and siblings (skipping any already complete). Unknown key prints "Research does not exist."
- aspect <player> <aspect|all> <amount>: amount is parsed with a minimum of 1 (no maximum). "all" adds that amount to every aspect in the registry. A named aspect is looked up by tag key first, then by display name (case-insensitive). Adds to the player's aspect pool. Unknown aspect prints "Aspect does not exist."
- warp <player> set <amount> [PERM|TEMP]: amount minimum 0 (no maximum). Sets the permanent value with PERM, the temporary value with TEMP, and otherwise the sticky value (the blank-type default). Sends the warp sync packet; no warp message packet.
- warp <player> add <amount> [PERM|TEMP]: amount is clamped to -100..100. Adds to the permanent, temporary, or sticky value. Sends the sync and a warp message packet (the message shows the change).
- Argument count: research needs exactly 3 words; aspect needs exactly 4; warp needs at least 4 with set or add as the third word. A fifth word is the type (PERM/TEMP/anything else = sticky).
- Notes for the port: the "type" word is case-insensitive; any word other than PERM or TEMP means sticky (no error). The aspect pool is per player and is saved after each change.

## 4. Warp: bath salts, sanity soap, purifying fluid, warp ward, sanity checker

Unverified until read in this part (the item list is in the other Thaumcraft parts). Read in the next pass.

## 5. Knowledge fragment, research flags, primal charm, alumentum, nitor, balanced shard, tallow, quicksilver

Unverified: not read in this pass.

## 6. Primal staff rod

Unverified: not read in this pass.

## 7. Mana beans, pods, saplings, shimmerleaf, cinderpearl, vishroom, ethereal bloom

Unverified: not read in this pass.

## 8. Node in a jar and TileNodeConverter

Unverified: not read in this pass.

## 4. Warp: bath salts, sanity soap, purifying fluid, warp ward, sanity checker

- Bath salts: plain item (not food, no warp code in the item class). Use time 200 ticks; the item's own code does nothing else (sound "roots" and bubble particles on the client). Warp effect is not in the item class: unverified where the warp reduction lives. Crucible recipe: 1 Primal catalyst resource (meta 14) plus output; aspects Mind 6, Aura 6, Order 6, Heal 6. Research key BATHSALTS.
- Sanity soap: same 200-tick use (block action); after 195 ticks the player's use-stop method is called and bubble/roots sounds play on the client. Crucible recipe: cosmetic solid block meta 5 as catalyst; aspects Mind 16, Eldritch 16, Order 16, Heal 16. Research key SANESOAP. Warp reduction is not in the item class: unverified.
- Purifying fluid (BlockFluidPure): when a player walks into a source block of the fluid, and the player does not already have the warp ward effect, the block is removed and the player gets the warp ward effect. Duration = min(32000, 200000 / div), where div = floor(sqrt(permanent warp)), minimum 1 (so 0 warp gives 200000 capped to 32000 ticks). Amplifier 0.
- Warp ward potion (PotionWarpWard): no per-tick effect in its own class (the effect method is empty; not a self-ticking debuff). It is a status flag. What it blocks (warp gain) is not in the potion class: unverified.
- Sanity checker item: a plain item, damage 0 (not damageable), creative tab TC, uncommon rarity, one creative entry, no warp behaviour in its own class (only the tooltip and creative list). Its use is unverified.

Rules for the port: fluid duration formula and the sqrt scaling as above; soap and bath salts as timed uses with no warp change until the warp-gain path is read.


## 5. Research flags, knowledge fragment, charm, alumentum, nitor, shard, tallow, quicksilver

- ResearchItem flags (api/research/ResearchItem):
  - special: a boolean set by setSpecial(); read by isSpecial(). Marks a research entry as special. Its visual use (GUI) is unverified here.
  - round: a boolean set by setRound(); read by isRound(). Its visual use (round GUI node frame) is unverified here (no caller found by find).
  - auto-unlock: setAutoUnlock() / isAutoUnlock(). These are the entries that resetResearch re-grants (see section 3).
- ItemResource (one item, 19 metas, the "resource" item). Meta to name from the icon table: 0 alumentum, 1 nitor, 2 thaumium ingot, 3 quicksilver, 4 tallow, 5 brain (not in creative list), 6 amber, 7 cloth, 8 filter, 9 knowledge fragment, 10 mirror glass, 11 taint slime, 12 taint tendril, 13 label (two-pass render, overlay texture label_over, colour from its aspect), 14 dust, 15 charm (primal charm, name from the icon), 16 void ingot, 17 void seed, 18 coin.
  - Creative list: metas 0 to 18 except 5.
  - Stack size 64, not damageable, has a name per meta (translation key prefix plus the meta number).
  - Meta 13 is the only one that renders a second pass tinted by its first aspect; it is the one that takes an aspect list.
  - Recipe catalyst used by the infusion and enchantment recipes (section 2) is meta 14 (dust). Its real English name and the Primal name are unverified here.
- Balanced shard: item field itemShard (ItemShard class) in ConfigItems. Its use with the metal device is in BlockMetalDevice (a shard is held in hand while using the block). Its crafting and stats are unverified here.
- Tallow (meta 4), quicksilver (meta 3), nitor (meta 1), alumentum (meta 0): only the icon table is read here. Their recipe and use lines are unverified.
- Knowledge fragment (meta 9): icon only read here. Its use (research unlock, or the cost in knowledge) is unverified.
- Primal charm (meta 15): icon only read here. Its use is unverified.

Rules for the port: keep the 19-meta layout, the creative skip of meta 5, the stack size 64, and the flag names special, round, auto-unlock as research-item booleans.


## 6. Primal staff rod (api/wands/StaffRod, ConfigItems)

- StaffRod extends WandRod. Constructor: tag + "_staff" as the id, capacity, rod item stack, craft cost, optional update hook, texture wand_rod_<tag>.png (models folder). Has a runes flag (hasRunes / setRunes, default false).
- Staff rods are registered in ConfigItems with a vis capacity and a craft cost (the cost is the vis cost to craft the wand; the capacity is the wand's max vis for this rod):
  - greatwood: capacity 125, craft cost 8, no update hook (item meta 50).
  - obsidian: 175, cost 14, primal hook Earth (meta 51). Blaze: 175, 14, Fire (meta 56). Ice: 175, 14, Water (meta 53). Quartz: 175, 14, Order (meta 54). Bone: 175, 14, Entropy (meta 57). Reed: 175, 14, Air (meta 55).
  - silverwood: capacity 250, craft cost 24, no hook (meta 52).
- Refill hook (WandRodPrimalOnUpdate, run every tick as the wand's update):
  - With a single aspect (the obsidian, blaze, ice, quartz, bone, reed rods): every 200 ticks (player tick count mod 200 = 0), if the wand's vis in that aspect is below one tenth of max vis, add 1 vis of that aspect (no drain of the player).
  - With no single aspect (a list of primals; the wand rod classes that use the list form): every 50 ticks, collect each primal whose vis is below one tenth of max, and add 1 of one randomly chosen entry from that list.
  - So the rod trickles +1 vis every 10 seconds (single aspect), which only refills up to one tenth of max vis, not full.
- Unverified: the exact max vis value (getMaxVis) of the wand, the drain rate of the wand, and whether the staff rod's runes flag changes the cost. The rune flag is set only by the cap/rod code (not read here).

Rules for the port: keep capacities 125, 175, 250; craft costs 8, 14, 24; the 200-tick and 50-tick refill intervals; the one-tenth refill ceiling; and the +1 per tick-interval amount.

## 7. Mana beans, pods, saplings, shimmerleaf, cinderpearl, vishroom, ethereal bloom

- Mana bean (ItemManaBean, food item): stack 64, not damageable, creative tab TC, one creative entry (meta 0). Eat time 10 ticks; food value 1 and saturation 0.5, always edible. Effect on eat (server side only): picks one random potion from the whole potion registry; if it is an instant potion it is applied at level 3 with 2 as the amplifier, otherwise a 160 to 239 tick effect at level 0. Then with 25 percent chance, one point of the bean's first aspect goes into the player's aspect pool (discovery pool, saved).
- Mana bean tooltip: lists each aspect and amount sorted, or "unknown" for aspects the player has not discovered. Colour comes from the first aspect.
- Mana pod (BlockManaPod): non-solid, non-opaque, no full cube render (render id 1). Model box depends on meta 0 to 7 (growth stage): the box is 0.25 to 0.75 wide in x and z, and the top is at 1.0; the bottom drops as the stage rises (stage 0 uses the widest band, stage 7 the narrowest). The hardness divides by (8 - meta), so a more grown pod breaks faster. Growth random-tick (the function at line 110 onward) and the drop table: unverified (not read).
- Saplings, shimmerleaf, cinderpearl, vishroom, ethereal bloom: only the class names were located (TileEtherealBloom: 2 methods, a 53-line tile; its renderer exists). Growth, effects and drops: unverified (not read in this pass).


## 8. Node converter (TileNodeConverter) and node in a jar

- Converter (TileNodeConverter) sits on top of a node. Its state: count (starts -1, reset to 0 on first check) and status 0 idle, 1 converting to energized, 2 converting back.
- Stabilizer: the converter needs a stabilizer block under the node (hasStabilizer), in the Airy block meta 5 position below the converter.
- To start energizing (status 1): the converter must be powered by redstone (indirectly powered), the block under it must be the airy block meta 0 (the node's own space), and the stabilizer must be present. Then status = 1 (no timer reset).
- To start de-energizing (status 2): the airy block below must be meta 5 (the node position). Then status = 2 and count = 1000.
- Failure: if status is 2 and count is above 50 but the stabilizer or the airy block check fails, the airy block below is exploded (BlockAiry.explodify), status = 0 and count = 50. The node is lost in that case.
- Status 1 timer: each tick the count runs up; at count >= 1000 the node below (TileNode) is replaced by an energized node (airy block meta 5 at that spot). Its node type, modifier and base aspects are copied (aspects are copied as a list copy), then the energized node is set up. Then status returns to 0 by checkStatus.
- Status 2 timer: when count <= 50 the energized node below is replaced by a plain node (airy meta 0), copying its modifier, type and aura base aspects.
- Client sends a block-update notification on the converter tile at each conversion.
- Node in a jar: the jar's cost, quality loss and drop rules are NOT in the converter class (TileNodeJar has no match in the outline). Unverified: read the jar tile in the next pass.
- Rules for the port: keep the 1000-tick and 50-tick thresholds, the stabilizer requirement, the redstone trigger, the explode-on-failure rule, and the copy of type, modifier, and aspect lists.

