# forestry slice goods: backpacks, crates, food

Sources: NEW = `assets/decompiled/forestry_1.7.10-4.2.16.64` (wins). Numbers from the Java as read (`java_outline show`). Vanilla names resolved with `target/fleet/mcp/fields.csv`. Modern ids: the port maps 1.7.10 names; the ones given here are the modern equivalents where the name changed (brick_block to bricks, stonebrick to stone_bricks, hardened_clay to terracotta, stained_hardened_clay to any terracotta colour, sign to oak_sign, dye meta 0 to ink_sac, redstone_lamp, melon_block to melon, lapis is lapis_lazuli). "not found" = not in the Java read.

Backpack and crate inventories are stacks, not blocks: no block entities, no multiblocks in this slice.

### goods: Backpack definitions and tiers
`storage/items/ItemRegistryStorage.java:14-69` registers `crate` (line 15) and 14 backpack items (lines 16-29, built 31-68): `apiaristBackpack`, `lepidopteristBackpack` (`ItemBackpackNaturalist`, type APIARIST), then miner, digger, forester, hunter, adventurer, builder, each `Backpack` and `BackpackT2`.
`PluginStorage.setupAPI` 85-118 creates the definitions (`BackpackDefinition(name, primary)`, secondary not found). Apiarist (`BackpackDefinitionApiarist`, colour 12882493) only when the APICULTURE module is on; lepidopterist (`BackpackDefinitionLepidopterist`, 10050353) only when LEPIDOPTEROLOGY is on.
Tier slots (`ItemBackpack.getSlotsForType` 231-241): APIARIST 125, T2 45, T1 (default) 15. `getBackpackSize` 164-166.

| item id | name (en) | definition | primary colour | type | slots |
|---|---|---|---|---|---|
| apiarist_bag | Apiarist's Backpack | apiarist, naturalist | 12882493 | APIARIST | 125 |
| lepidopterist_bag | Lepidopterist's Backpack | lepidopterist, naturalist | 10050353 | APIARIST | 125 |
| miner_bag / miner_bag_t2 | Miner's Backpack / Miner's Woven Backpack | miner | 3545213 | T1 / T2 | 15 / 45 |
| digger_bag / digger_bag_t2 | Digger's Backpack / Digger's Woven Backpack | digger | 3554501 | T1 / T2 | 15 / 45 |
| forester_bag / forester_bag_t2 | Forester's Backpack / Forester's Woven Backpack | forester | 3437607 | T1 / T2 | 15 / 45 |
| hunter_bag / hunter_bag_t2 | Hunter's Backpack / Hunter's Woven Backpack | hunter | 4268565 | T1 / T2 | 15 / 45 |
| adventurer_bag / adventurer_bag_t2 | Adventurer's Backpack / Adventurer's Woven Backpack | adventurer | 8370370 | T1 / T2 | 15 / 45 |
| builder_bag / builder_bag_t2 | Builder's Backpack / Builder's Woven Backpack | builder | 14498362 | T1 / T2 | 15 / 45 |

- T1 and T2 of one backpack share one definition, so accepts are identical; only the slot count and GUI differ.
- Colours: the port's render passes use the definition colours (see modes). Dyeing: not found (no dye recipe or dye handler in the Java read); the colour is fixed by the definition.
- Max stack size: `ItemBackpack` sets none in its constructor (42-45); `ItemRegistryStorage` 31-68 not read. Open question: confirm 1 (a pack that stacks would duplicate its contents).
- `BackpackDefinition` (`storage/BackpackDefinition.java:17-218`) keeps: name, primary and secondary colour, and the sets `validItemStacks` (strings "mod:name" or "mod:name:meta"), `validOreIds`, `validItemClasses`, `validBlockClasses`. `isValidItem` 145-195: exact stack (meta 32767 = any meta), then ore id (any of the item's oredict ids), then item class, then block class. A match is cached into `validItemStacks`.

### goods: Backpack accept lists
Defaults from `PluginStorage.setDefaultsForConfig` 179-334 and the list fields from `setupAPI`; the lists are config defaults (the port keeps them in the mod config, and a config change replaces a list). Modern ids below; "meta 32767" = any meta.
- **Naturalists** (`BackpackDefinitionApiarist.isValidItem` 203-205 = `BeeManager.beeRoot.isMember(stack)`; lepidopterist 214-216 = `ButterflyManager.butterflyRoot.isMember(stack)`). Any bee (apiary item) or any butterfly. Needs the bee and butterfly species roots from the bees slice. The apiary stump and candle blocks are accepted by the builder (below).
- **Miner** (`minerItems`, 6 stacks, lines 220-225): obsidian, coal_ore, coal (item), bronze pickaxe, kit pickaxe, broken bronze pickaxe (PluginCore items). Plus oredict patterns `(ore|dust|gem|ingot|nugget|crushed|cluster|denseore)[A-Z].*` and oredict names from the runtime list. The runtime `minerItems` list from config: not read beyond these six.
- **Digger** (10 stacks, lines 231-240): dirt (meta 32767: dirt, coarse dirt, podzol), gravel, flint, netherrack, sandstone (meta 0), clay_ball, soul_sand, bronze shovel, kit shovel, broken bronze shovel. Oredict names: cobblestone, stone, sand; pattern `(stone)[A-Z].*` except stoneRod.
- **Forester** (13 stacks, lines 246-258): red_mushroom, brown_mushroom, red_flower, yellow_flower, cactus, tallgrass (meta 32767), vine, pumpkin, melon_block, golden_apple, nether_wart, pumpkin_seeds, melon_seeds. Oredict names: logWood, stickWood, woodStick, saplingTree; pattern `(crop|seed|tree)[A-Z].*`.
- **Hunter** (37 stacks, lines 263-299): feather, gunpowder, blaze_powder, blaze_rod, bone, string, rotten_flesh, ghast_tear, gold_nugget, arrow, porkchop, cooked_porkchop, beef, cooked_beef, chicken, cooked_chicken, leather, egg, ender_pearl, spider_eye, fermented_spider_eye, slime_ball, dye meta 0 (ink_sac), hay_block, wool (meta 32767), ender_eye, magma_cream, speckled_melon, fish, cooked_fish, lead, fishing_rod, name_tag, saddle, diamond_horse_armor, golden_horse_armor, iron_horse_armor. No oredict list.
- **Adventurer**: `adventurerItems` from config (not read); no oredict list, no fixed stacks in the Java read. OLD had none.
- **Builder** (22 stacks, lines 305-326): torch, redstone_torch, redstone_lamp, stone_bricks (meta 32767), sandstone meta 1 (chiseled), sandstone meta 2 (smooth), bricks, clay, terracotta (meta 32767), stained terracotta (meta 32767), packed_ice, nether_bricks, crafting_table, furnace, lever, dispenser, dropper, ladder, iron_bars, quartz_block (meta 32767), oak_sign (item sign), item_frame. Plus the apiary candle and stump (meta 32767, `PluginApiculture.blocks`, only when apiculture is on). Oredict names: stone, plankWood, stairWood, slabWood, fenceWood, glass, blockGlass, paneGlass; pattern `(block|paneGlass|slabWood|stainedClay|stainedGlass)[A-Z].*` except blockHopper.
- Accept checks run per stack in the list order of `isValidItem` (exact, then oredict, then class, then block class). The `c:` tag equivalents: the port matches a tag where the oredict name has one (ingot, nugget, dust, gem as `c:` tags).
- **Never accepted**: no backpack item is in any list or class set, so a backpack never goes into a backpack by list. The port also rejects `ItemBackpack` explicitly in both the pickup and the chest paths (a guard, not a quirk change).

### goods: Backpack screens and slots
Single backpacks, `gui/ContainerBackpack.java:9-41`. `Size` enum: DEFAULT (3 rows, 5 columns, startX 44, startY 19) = 15 slots; T2 (5 rows, 9 columns, startX 8, startY 8) = 45 slots.
- Pack slot `slot = col + row*columns`, at (startX + col*18, startY + row*18), each a `SlotFilteredInventory` (accept = `canSlotAccept` = `isValidItem`).
- Player inventory at (8, 11 + startY + rows*18): DEFAULT (8, 84); T2 (8, 109).
- GUI: `GuiBackpack` texture `textures/gui/backpack.png` (default size; not found in the Java read). `GuiBackpackT2` texture `textures/gui/backpackT2.png`, size 176 x 192.
- Naturalist paged: `ContainerNaturalistBackpack` (`gui/ContainerNaturalistBackpack.java:11-21`) puts the player inventory at (18, 120) and adds the pages by `ContainerNaturalistInventory.addInventory` (`core/gui/ContainerNaturalistInventory.java:19-32`), see the next system.

### goods: Naturalist backpack pages
125 slots = 5 pages of 25. `ItemBackpackNaturalist` (`items/ItemBackpackNaturalist.java:13-38`) opens `GuiNaturalistInventory` (texture `textures/gui/apiaristinventory.png`, size 196 x 202, `maxPages` 5) with `ContainerNaturalistBackpack`; both getGui and getContainer use `ItemInventoryBackpackPaged(player, 125, stack, this)`.
- Slot index for page p, column x, row y: `y + p*25 + x*5` (x 0-4, y 0-4).
- Visible page (the selected one) at (100 + y*18, 21 + x*18), a 5 x 5 grid from x 100 to 172 and y 21 to 93. Hidden pages at (-10000, -10000).
- Page buttons (`GuiNaturalistInventory` 73-78): left at (99, 7), right at (180, 7), relative to the GUI corner. Header "gui.page" + " n/5" at y 10, centred over 98 px from x 95.
- Left sends `PacketGuiSelectRequest(page-1)` when page > 0; right sends page+1 when page < 4. Server: `ContainerNaturalistBackpack.handleSelectionRequest` calls `ItemInventoryBackpackPaged.flipPage`, which reopens the GUI at that page (`GuiHandler.openGui`).
- Hover over a bee or butterfly slot shows its species info (the GUI's breeding and species text and mutation icons, 16 x 16 icons at 196/212/228 columns). Rendering only; the species data is the bees slice.

### goods: Backpack modes, icons and tooltips
The mode is the backpack's damage (meta): `ItemBackpack.getMode` 243-252: 0 NORMAL, 1 LOCKED, 2 RECEIVE, 3 or more RESUPPLY. Enum `BackpackMode` ordinal order NORMAL, LOCKED, RECEIVE, RESUPPLY.
- Switch: `switchMode` 107-116, on sneak + right-click in air (`func_77659_a` 61-71, server only; plain right-click opens the GUI, `openGui`). `next = ordinal + 1`; if the resupply config is off and next is RESUPPLY, next + 1; then `next mod 4`; meta = next. So with resupply off, RECEIVE goes to NORMAL.
- Icons: three layers. Layer 0 cloth, `backpacks/<tier>.cloth`, primary colour; layer 1 outline, `backpacks/<tier>.outline`, secondary colour; layer 2 mode icon: NORMAL `backpacks/neutral`, LOCKED `backpacks/locked`, RECEIVE `backpacks/receive`, RESUPPLY `backpacks/resupply`. Tier textures use "t1" or "t2" (APIARIST uses t1). Pass colours: pass 0 primary, pass 1 secondary, else white (`func_82790_a` 208-214). Three render passes (`getRenderPasses` 204-206 returns 3).
- Tooltip (`func_77624_a` 168-180): LOCKED adds "storage.backpack.mode.locked", RECEIVE "storage.backpack.mode.receiving", RESUPPLY "storage.backpack.mode.resupply"; NORMAL adds nothing. Every backpack adds "gui.slots" with %USED (occupied count, `ItemInventory.getOccupiedSlotCount`) and %SIZE (slots).
- Name: `definition.getName(stack)` (42-53, not read; the English names are in the table above).

### goods: Backpack pickup and stowing
`PickupHandlerStorage.onItemPickup` 14-43 (`IPickupHandler`). Skipped when the player's open container is `ContainerBackpack` or `ContainerNaturalistBackpack` (a backpack open is never stowed into, so it cannot move while open).
Order: (1) `topOffPlayerInventory` 45-63: fills the player's partly filled stacks of the same item first, in slot order (first stack that takes all wins). (2) Each player inventory slot holding an `ItemBackpack` whose definition accepts the item gets `tryStowing` until the stack is empty. Returns true when all is taken.
- `tryStowing` 85-105: a LOCKED pack (meta 1) returns the stack unchanged. Otherwise post `BackpackStowEvent` (cancelable hook; cancel returns the stack). If the event empties the stack, it returns null. Else `InventoryUtil.moveItemStack` into the pack's `ItemInventoryBackpack`; the stack keeps the remainder and returns null.
- Modes NORMAL, RECEIVE and RESUPPLY accept pickups (only LOCKED refuses).

### goods: Backpack use on inventory blocks
`ItemBackpack.onItemUseFirst` 77-83: on the server only; sneak + use on a block calls `evaluateTileHit` 123-142; without sneak it returns false (normal use).
- `getInventoryHit` 118-121 (not read): the IInventory at the hit block. None: returns false (the use goes on).
- The inventory has no slots (`getSizeInventory` <= 0): returns true (use consumed, nothing moved).
- RECEIVE: `tryChestReceive` 154-162: for each chest slot holding a stack the pack accepts (`definition.isValidItem`), `moveItemStack` into the pack; the chest slot keeps the remainder.
- Any other mode (NORMAL, LOCKED, RESUPPLY): `tryChestTransfer` 144-152: every pack stack moves into the chest (`moveItemStack`), the pack slot keeps the remainder. LOCKED does not stop this push (only pickup checks LOCKED); kept as is (no loss).

### goods: Backpack resupply
`ResupplyHandler.resupply` 31-57, called once per world tick per player (phase END, from the server tick handler), only when `Config.enableBackpackResupply`. It acts only when the player's open container is `ContainerPlayer`.
For each backpack in the player's main inventory in RESUPPLY mode:
1. The meta (counter) rises by 1 each tick, from 3, until 40 (37 ticks). Switching the mode replaces the meta, which restarts the count.
2. At 40 it acts every tick: post `BackpackResupplyEvent` (cancelable; cancel skips the tick). Then each pack slot holding a stack gives one item to one partly filled matching stack in the player's inventory (`topOffPlayerInventory` 59-73, same rule as pickup). The counter is never reset at 40.
Quirk kept: counter stays 40 and the action runs every tick while the pack has items to give.

### goods: Crates
`core/items/ItemCrated.java:15-62` (`extends ItemForestry`, creative tab forestry). Constructor `(contained stack or null, usesOreDict)`.
- Name: `item.for.crate.name` ("Crate") when empty; else `item.crated.grammar` with the contained stack's display name ("Crated %s").
- Texture: `crate` when empty, `crate-filled` when a contained stack exists.
- Use (`func_77659_a` 32-45, server only): when contained is null or the stack is 0, nothing. Else the crate stack loses 1, and a copy of the contained stack (meta kept) with stack size 9 drops at the player's position with a 40-tick pickup delay. Crate is one item, so one right-click unpacks one crate by hand.
- Stack size: `ItemForestry` sets none; vanilla default 64. Crates stack, the content does not change.
- Registry: `CrateRegistry.registerCrate(stack|item|block, uid[, oreDict])` 14-55. Oredict crates use the oredict name (tin, copper, bronze ingots).
- The base `crate` item (`ItemCrated(null, false)`) has no content and does nothing on use.

### goods: Crate recipes and contents
Crate count: 80 items = `crate` plus 79 crated items. Sources (NEW):
- PluginCore 100-154: 52 (Forestry: peat, apatite, fertilizer, mulch, phosphor, ash, tin, copper, bronze, humus, bog earth; vanilla: wheat, cookie, redstone, lapis_lazuli (dye meta 4), reeds (sugar_cane), clay_ball, glowstone_dust, apple, nether_wart, charcoal (coal meta 1), coal (meta 0), wheat_seeds, potato, carrot, oak_log, spruce_log, birch_log, jungle_log (log meta 0-3), acacia_log, dark_oak_log (log2 meta 0-1), cobblestone, dirt, podzol (dirt meta 2), stone, bricks, cactus, sand, red_sand (sand meta 1), obsidian, netherrack, soul_sand, sandstone, nether_bricks, mycelium, gravel, oak_sapling, spruce_sapling, birch_sapling, jungle_sapling, acacia_sapling, dark_oak_sapling (sapling meta 0-5)).
- PluginApiculture 344-366: 20 (beeswax, pollen, crystalline pollen, propolis, honeydew, royal jelly, refractory wax, and 13 honeycombs: honey, cocoa, simmering, stringy, frozen, dripping, silky, parched, mysterious, powdery, wheaten, mossy, mellow). Needs the bees slice for the items.
- PluginArboriculture 160-169: 7 fruits (cherry, walnut, chestnut, lemon, plum, papaya, dates).
- Out: PluginIC2 (6) and PluginNatura (36) compat crates: other mods, not in this slice (feature `compat_crates`).

Crate content per item: the contained stack is the registered stack above (meta as listed). The crated item id is `crated_<name>`; the crate of the pair is the same ItemCrated class.
Recipes (carpenter, per registered crate, `PluginStorage.createCrateRecipes` 372-389; `addCrating` 391-395, `addUncrating` 397-400):
- Pack: 9 of the uncrated item in a "###" x3 grid plus the empty crate (`items.crate`) makes 1 crate. Water 100 mB, 5 ticks.
- Unpack: 1 crate makes 9 of the item (meta kept). No fluid, 5 ticks.
- Wood to crates (FACTORY module on): " # ","# #"," # " with logWood gives 24 crates; water 1000 mB, 20 ticks.

### goods: Honeyed slice, honey pot, ambrosia and meads
`food/items/ItemRegistryFood.java:9-20`, ids honeyed_slice, honey_pot, ambrosia, beverage (ItemBeverage, meta 0-2), infuser.
- Honeyed slice: `ItemForestryFood(8, 0.6)`: eaten (default action), hunger 8, saturation modifier 0.6 (vanilla gives 2 x 8 x 0.6 = 9.6 saturation points). No effect. No container.
- Honey pot: `ItemForestryFood(2, 0.2)` set as drink (`EnumAction.drink`): hunger 2, saturation modifier 0.2. No effect, no container given back.
- Ambrosia: `ItemAmbrosia` 7-17 extends `ItemForestryFood(8, 0.6)`, drink, always edible; `hasEffect` true (glint). On every eat: regeneration (`Potion.regeneration`) for 40 ticks, amplifier 0, chance 1.0. No container.
- Mead short (beverage meta 0): hunger 1, saturation 0.2, drink, 32 ticks, always edible.
- Mead curative (meta 1): hunger 1, saturation 0.2, drink, 32 ticks, always edible.
- Mead (meta 2): hunger 10, saturation 0.1, drink, 32 ticks, always edible.
- Effects live in the stack's NBT only (`BeverageEffect.loadEffects`). The base stack gets weakAlcoholic on a template that is discarded; creative and `get()` stacks have none. So a beverage is effect-less until the infuser writes effects.
- `ItemBeverage.onFoodEaten` (`func_77654_b` 34-56): reads the effects list first; takes 1 beverage (stack size - 1); gives a glass bottle (`minecraft:glass_bottle`); then on the server only runs each effect's `doEffect(world, player)`.
- **Bug, fixed in the port**: the Java puts the bottle with `addItemStackToInventory`, and when that works it writes the bottle into the held slot (`setInventorySlotContents(currentItem, container)`). With two or more meads held, the rest of the held stack is overwritten and a second bottle is created (loss of mead, duplicate bottle). Port rule: decrement the held stack; if it is now empty, the bottle takes the held slot; else add the bottle to the inventory, and drop it when there is no room. Never overwrite the held slot with a non-empty stack.

Beverage effects (`food/BeverageEffect.java:13-89`, `BeverageEffectDrunk` 8-25, `BeverageEffectAntidote` 7-31):
- weakAlcoholic (id 10, chance 0.2): confusion for 500 ticks, level 0; rolled on each drink against chance 0.2.
- weakAntidote (id 20, chance 0.5): removes poison when the roll is below 0.5. Level "II".
- strongAntidote (id 21, chance 1.0): removes poison on every drink. Level "III".
- Effects run on the server only.

### goods: Infuser and beverage effects
`food/items/ItemInfuser` (ItemWithGui) opens `GuiInfuser` (`food/gui/GuiInfuser.java:8-39`, texture `textures/gui/infuser.png`, size 176 x 185) over `ContainerInfuser` (`food/gui/ContainerInfuser.java:9-19`) and `ItemInventoryInfuser` (`food/inventory/ItemInventoryInfuser.java:9-77`, 6 slots).
Slots: player inventory at (8, 103). Slot 0 input, `SlotFiltered`, accepts only a beverage (`PluginFood.items.beverage`), at (152, 12). Slot 1 output, `SlotOutput`, at (152, 72). Slots 2-5 ingredients, `SlotFiltered` (accept: `infuserManager.isIngredient`, i.e. pollen clusters), at (12, 12), (12, 32), (12, 52), (12, 72).
- GUI text (`GuiInfuser` 18-31): for each ingredient slot l = 2 to 5, text at (startX + 32, startY + 16 + (l - 2)*20) = `ingredientManager.getDescription(stack)`, or "(No effect)" when null; colour "gui.screen". startX = (width - 176)/2, startY = (height - 185)/2. No gauge, no progress bar.
- Infusing runs on click (`onSlotClick`, a GUI click, not a tick): input slot 0 is a beverage, output slot 1 is empty, and `infuserManager.hasMixtures(ingredients 2-5)`. Then `getSeasoned(input, ingredients)` (the base beverage's effects plus the effect of every matching mixture; output meta = the heaviest matching mixture's meta, 1 = curative mead). If not null: `getRequired(ingredients)` gives the templates; for each template, a "ghost" copy counts down the removals: scan ingredient slots 2-5, a match is meta >= 0 with `isItemEqual`, or meta < 0 with the same item; remove 1 from the slot and reduce the ghost by the removed count, until the ghost is 0 or the slots end. Then remove 1 from input slot 0, and set output slot 1 to the seasoned beverage.
- Mixtures (`PluginFood.preInit` 34-49): normal pollen cluster (meta 0) to strongAntidote, output meta 1 (Strong Curative); crystalline pollen cluster to weakAntidote, output meta 1 (Weak Curative).
- Recipe: "X", "#", "X" with '#' iron ingot and 'X' bronze ingot (`c:ingots/iron`, `c:ingots/bronze`), output 1 infuser.
- No timer: the infusion is instant on click.
- `InfuserMixture.matches` (not read): the ingredient match rule beyond the meta and item test above.

### goods: Goods bug fixes
- Beverage held-slot overwrite (food system above): fixed.
- Backpack moved while open: the open backpack is never a pickup target and resupply runs only with ContainerPlayer open; kept.
- Backpack into backpack: no list holds backpacks; the port adds the explicit guard (accept list rule above).
- LOCKED push out of a chest: quirk, no items lost; kept.
- Resupply counter kept at 40: quirk, no items lost; kept.
- Infuser: the output slot takes the seasoned beverage only when empty; no loss found.

### goods: Not read
`ItemBackpack` 25 methods beyond those above (`getRenderPasses` value 3 read; `func_77623_v` returns true, its 1.7.10 name not mapped); `BackpackDefinition.getName` 42-53; `InventoryUtil.moveItemStack`; `getInventoryHit` 118-121; `ItemInventory` persistence (saving the contents in the stack NBT; not read); `ResupplyHandler` topOffPlayerInventory body detail (read in the map); `InfuserMixture.matches`; `ItemInventory.getOccupiedSlotCount`; `GuiForestry` default size; `ContainerItemInventory` click path for `onSlotClick`; `PluginStorage` adventurer config list; lang strings for the tooltip keys.
