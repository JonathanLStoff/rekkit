# Not Enough Items - Technical Specification & Recreation Guide

Outline written by spec-writer (map mode, worker nei-spec). Java line numbers are from `assets/decompiled/NotEnoughItems` (114 files, the "NotEnoughItems" client build from DW20's coremods jar). Obfuscated Minecraft names (`up`, `ur`, `avf`, `sr`, `qx`, `yc`) are kept as the original writes them; the port uses Horizon's API instead.

## 1. Overview & Version Target

- **What it is**: a client-side recipe viewer and inventory manager: an item panel beside every inventory screen, recipe and usage views (`/` keys), cheat mode, utility buttons (delete, game mode, time, rain, heal, magnet, save states), and a server permission file that says who may use which utility.
- **Versions in our packs** (`make fleet-context`):
  - Tekkit Classic 1.2.5: server build `assets/tekkit/mods/NotEnoughItems-Bukkit 1.2.2.3r3.zip` (Bukkit plugin side; not decompiled here, the client Java is the same codebase).
  - Direwolf20 1.4.7: client `assets/direwolf20/coremods/NotEnoughItems.jar` (decompiled to `assets/decompiled/NotEnoughItems`, 114 classes).
  - Newest wins; the features below come from the Direwolf20 build (1.2.2.x line). Tekkit-only features are noted where found.
- **Author**: ChickenBones (`codechicken.nei`, `NEIModContainer.java:38`); credits "Alexandria - Original Idea" (`NEIModContainer.java:41`); forum topic `http://www.minecraftforum.net/topic/909223-` (`:40`).
- **Licence**: not stated in the decompiled source or the archive. Needs a person to check before any code is ported beyond the behaviour (see Open questions).
- **Mod id in the port**: `not_enough_items` (`mods/not_enough_items`, namespace `not_enough_items:`); the Forge id is `NotEnoughItems`.
- **Port shape**: no blocks; one client-side interface mod. Its items are the item-panel's own helpers only (mob spawner item, see section 7). Everything else is client UI, key bindings, config and permission-gated server requests.

## 2. Systems (one line each: class)

- Item panel and paging: `codechicken.nei.ItemPanel` (`ItemPanel.java:12`), `ItemPanelStack` (`ItemPanelStack.java:6`), `ItemPanelSlot` (inner, `ItemPanel.java:281`).
- Item list, load thread, search thread: `ItemList` (`ItemList.java:10`), `ItemList.ThreadLoadItems` (`:81`), `ItemList.ThreadMatchSearch` (`:172`).
- Search box: `SearchField` (`SearchField.java:5`), `TextField` (`TextField.java:6`), `Widget` (`Widget.java:6`).
- Subsets (`@tag` search, dropdown tree): `SubSetRangeTag` (`SubSetRangeTag.java:10`, 716 lines), `DropDownFile` (`DropDownFile.java:11`), `DropDownWidget` (`DropDownWidget.java:11`), `ItemRange` (`ItemRange.java:6`), `MultiItemRange` (`MultiItemRange.java:7`).
- Hidden and banned items: `ItemVisibilityHash` (`ItemVisibilityHash.java:8`), `ItemHash` (`ItemHash.java:3`), `ItemInfo` (`api/ItemInfo.java:27`), `BannedBlocks` via `NEIServerConfig` (`NEIServerConfig.java:23`).
- Config: client `NEIClientConfig` (`NEIClientConfig.java:30`), server `NEIServerConfig` (`NEIServerConfig.java:21`), settings screens `GuiNEIOptions` (`GuiNEIOptions.java:3`), `GuiNEISettings` (`GuiNEISettings.java:7`), `GuiNEIControls` (`GuiNEIControls.java:9`), `GuiNEIBlockIDs` (`GuiNEIBlockIDs.java:3`), `GuiOptionButton` (`GuiOptionButton.java:5`), `GuiNEIButton` (`GuiNEIButton.java:6`).
- Recipe and usage GUIs: `GuiRecipe` (`recipe/GuiRecipe.java:18`), `GuiCraftingRecipe` (`recipe/GuiCraftingRecipe.java:7`), `GuiUsageRecipe` (`recipe/GuiUsageRecipe.java:7`), `ContainerRecipe` (`recipe/ContainerRecipe.java:5`), `RecipeInfo` (`recipe/RecipeInfo.java:9`).
- Recipe handlers: `TemplateRecipeHandler` (`recipe/TemplateRecipeHandler.java:24`), `ShapedRecipeHandler` (`:10`), `ShapelessRecipeHandler` (`:12`), `FurnaceRecipeHandler` (`:15`), `FuelRecipeHandler` (`:11`), `BrewingRecipeHandler` (`:16`), `FireworkRecipeHandler` (`:12`); overlays `DefaultOverlayHandler` (`:14`), `BrewingOverlayHandler` (`:5`); input `RecipeItemInputHandler` (`:7`); interfaces `IRecipeHandler` (`:10`), `ICraftingHandler`, `IUsageHandler`, `IOverlayHandler`.
- Layout of the overlay on every inventory: `LayoutManager` (`LayoutManager.java:19`), styles `LayoutStyle` (`api/LayoutStyle.java:6`), `LayoutStyleDefault` (`:6`), `LayoutStyleMinecraft` (`:5`), `LayoutStyleTMIOld` (`:5`).
- Inventory hooks: `GuiContainerManager` (`forge/GuiContainerManager.java:11`) and the `IContainer*Handler` interfaces (`forge/`), `NEIController` (`NEIController.java:13`), `NEIInventoryHandler` (`:5`), `NEIDummySlotHandler` (`:7`), `NEIChestGuiHandler` (`:8`), `NEICreativeGuiHandler` (`:5`), `INEIGuiHandler` (`api/INEIGuiHandler.java:6`), `INEIGuiAdapter` (`api/INEIGuiAdapter.java:6`), `GuiInfo` (`api/GuiInfo.java:9`).
- Cheat mode and item actions: `NEIClientUtils` (`NEIClientUtils.java:22`), `InterActionMap` (`InterActionMap.java:3`), `FastTransferManger` (`FastTransferManger.java:9`), `InfiniteStackSizeHandler` (`:5`), `InfiniteToolHandler` (`:5`).
- Server side of cheats: `NEIServerUtils` (`NEIServerUtils.java:10`), `NEISPH` (`NEISPH.java:16`), `ServerHandler` (`ServerHandler.java:14`), `PlayerSave` (`PlayerSave.java:10`).
- Client packets and ticks: `NEICPH` (`NEICPH.java:13`), `ClientHandler` (`ClientHandler.java:18`), `ServerHandler` (`:14`).
- Save states: `SaveLoadButton` (`SaveLoadButton.java:6`), `Button` (`Button.java:7`), `Button2ActiveState` (`:3`).
- Enchantment screen: `GuiEnchantmentModifier` (`GuiEnchantmentModifier.java:5`), `ContainerEnchantmentModifier` (`ContainerEnchantmentModifier.java:7`), `EnchantmentInputHandler` (`EnchantmentInputHandler.java:5`).
- Creative inventory replacement: `GuiExtendedCreativeInv` (`GuiExtendedCreativeInv.java:9`), `ExtendedCreativeInv` (`:5`), `ContainerCreativeInv` (`:3`).
- Mob spawner item and renderer: `ItemMobSpawner` (`ItemMobSpawner.java:10`), `SpawnerRenderer` (`SpawnerRenderer.java:9`).
- World overlay: `WorldOverlayRenderer` (`WorldOverlayRenderer.java:9`), `HUDAugmenter` (`HUDAugmenter.java:9`), `api/DefaultOverlayRenderer` (`:8`).
- Metadata, mod container and load hooks: `NEIModContainer` (`asm/NEIModContainer.java:21`), `NEICorePlugin` (`asm/NEICorePlugin.java:11`), `NEITransformer` (`asm/NEITransformer.java:25`), `weakDependancy_Forge` (`recipe/weakDependancy_Forge.java:13`), `NEICompatibility` (`NEICompatibility.java:5`), `Packager` (`packager/Packager.java:7`).
- Public API for other mods: `api/API` (`API.java:22`), `IConfigureNEI` (`api/IConfigureNEI.java:3`), `IRecipeOverlayRenderer`, `IStackPositioner` (`OffsetPositioner.java:6`), `PositionedStack` (`PositionedStack.java:7`), `TaggedInventoryArea` (`api/TaggedInventoryArea.java:5`), `ItemInfo` (`api/ItemInfo.java:27`).
- Installer helper that is not ported: `TMIUninstaller` (`TMIUninstaller.java:24`), a Swing window for removing TMI; skipped (see section 9).
- Unused or leftover: `UnusedBlock` (`UnusedBlock.java:6`), `Image` (`Image.java:3`), `Label` (`Label.java:5`), `Button2ActiveState`, `ItemQuantityField` (`ItemQuantityField.java:3`), `SlotBlockArmor` (`SlotBlockArmor.java:5`), `InventoryCraftingDummy` (`InventoryCraftingDummy.java:5`).

## 3. Item panel, paging and the item list

The panel is a `Widget` that sits beside each inventory screen (`LayoutManager` places it). Items are drawn in 18-pixel cells.

- **Layout** (`ItemPanel.resize`, `ItemPanel.java:25-33`): `columns = width / 18`, `rows = height / 18`, `itemsPerPage = rows * columns`, `numPages = ceil(visible / itemsPerPage)`, margins are the leftover pixels split in half. Page count and page index are recomputed on every resize.
- **Paging** (`ItemPanel.setPage`, `:259-265`): wraps around: `page = (i + numPages) % numPages`; with no items the page is 0. Mouse wheel over the panel scrolls one page (`onMouseWheel`, `:209-216`); keys `next` and `prev` scroll by one (`handleKeyPress`, `:219-229`, key codes from `NEIClientConfig.getKeyBinding`, defaults in section 6).
- **Drawing** (`ItemPanel.draw`, `:36-60`): draws only the current page's slice of `visibleitems`; the hovered cell gets a translucent highlight (`drawRect(... -296397483)`, `:45`).
- **Hover and tooltip** (`getSlotMouseOver`, `:237-248`; `handleTooltip`, `:251-253`).
- **Click rules** (`ItemPanel.handleClick`, `:88-127`):
  - while holding an item on the cursor: if `DELETE` is permitted, right-click deletes (`decreaseSlotStack(-999)`), left-click deletes the whole held stack (`deleteHeldItem`); otherwise the held item is dropped (`dropHeldItem`, `:101`).
  - middle-click (`button == 2`) picks up a copy of the hovered stack (`copyStack`, amount from `NEIClientConfig.getItemQuantity()`, 0 = full stack, `:111-116`).
  - left-press remembers the slot (`mouseDownSlot`), finished in `mouseUp` (`:186-206`).
- **Release rules** (`mouseUp`, `:190-202`): if the current window is a `GuiRecipe` or the `ITEM` action is not permitted, left opens the recipe view (`GuiCraftingRecipe.openRecipeGui("item", item)`) and right opens the usage view (`GuiUsageRecipe.openRecipeGui`), `:190-199`. Otherwise the stack is cheated into the player's hand/slot (`NEIClientUtils.cheatItem(item, button, -1)`, `:202`).
- **Dragging** (`mouseDragged`, `:72-85`; `handleDraggedClick`, `:129-178`): a drag starts after the mouse moved or after 500 ms. The dragged copy is dropped on a slot of the current GUI (any handler in `GuiInfo.guiHandlers` may take it first, `:137-145`); onto a normal slot the total is `min(contents + add, min(slot max, stack max))`, the slot is set with `NEIClientUtils.setSlotContents(..., true)` and `NEICPH.sendSpawnItem(copy, false, false)` is sent (`:162-163`), but only when `ITEM` is permitted, else the drag is cancelled (`:170-171`). Dropping outside the GUI cancels (`:173-175`). Left drag adds the whole drag stack, right drag adds 1 (`:155`).
- **Hidden items**: `ItemList.ThreadMatchSearch` (`ItemList.java:186-196`) shows an item only when `!vishash.isItemHidden(id, damage)` (line 192; damage for damageable items, the item id otherwise) and `NEIClientConfig.canGetItem(new ItemHash(item))` (`:193`, `NEIClientConfig.java:731`) and the search matches it. `ItemInfo.isHidden(item id)` skips the whole item in the load thread (`ItemList.java:103`).
- **Item list load** (`ItemList.ThreadLoadItems.run`, `ItemList.java:81-170`): walks the item registry `up.e` (`:96`); per item `item.a(itemID, null, sublist)` gives the creative sub-items (`:105`); damage ranges come from `ItemInfo.getItemDamageVariants` (`:106`) and are turned into ranges with `NEIClientUtils.concatIntegersToRanges` (`:121`); NBT variants from `ItemInfo.getItemCompounds` are added only when `NEIClientConfig.isActionPermissable("nbt")` (`:129`); damage-0 is skipped when NBT variants exist (`:127`, `:151`); duplicates are dropped by `name@iconIndex` (`:139-150`). Each item is also put into the subset tree (`DropDownFile.addItemIfInRange`, `:114`, `:135`, `:153`).
- **Search box** (`SearchField`, `SearchField.java:5-40`): drawn gradient when `options.searchinventories` is on, plain otherwise (`:13-21`). A double click within 500 ms on the box toggles `options.searchinventories` (`:24-34`). Each text change stores the expression with `NEIClientConfig.setSearchExpression` and re-runs the search (`onTextChange`, `:36-40`; `ItemList.updateSearch`, `ItemList.java:47-53`, which starts the thread or flags `research`).
- **Search rules** (`ItemList.getSearchMatcher`, `ItemList.java:17-37`):
  - text starting with `@` (and longer than 1 char) is a subset: `DropDownFile.dropDownInstance.getTag(name)` (`:21-22`), an item matches when its id is in the tag's range (`ItemMatcher.matches`, `:72-78`).
  - otherwise: `.` is removed, `?` becomes `.` (any one char), `*` becomes `.+?` (any run), the text is lower-cased and compiled as a regular expression (`:24-27`); a bad pattern matches everything (`PatternSyntaxException` gives an empty pattern, `:31-32`).
  - the match runs against `GuiContainerManager.concatenatedDisplayName(item, true)` lower-cased, with `find()` (not whole-word) (`:77`).
  - an empty search matches every item (`:76`).
- **Threads**: load and search each run on their own thread (`ItemList.loadItems` `:55-61`; `updateSearch` `:47-53`); a request while busy sets `reload` or `research` and the loop restarts (`ThreadLoadItems` `:97-100`, `ThreadMatchSearch` `:187-190`). The port can do the same work on the frame or a worker thread; the rules above are what matters.

Port hook (section 3): the panel's page rule and `visibleitems` list in `mods/not_enough_items`; the search and `@tag` rules in one `fn matches(item, expr)`; mouse rules are per-slot click handlers from Horizon's inventory-screen hook (`horizon: hook name not yet checked`).

Features from this section (each gets an attribute in the outline):
- item panel: pages, cells of 18 px, wheel and `next`/`prev` keys to page, `setPage` wrap.
- search: plain text, `?` and `*`, `@subset`, `options.searchinventories` highlight and double-click toggle.
- hidden: `vishash` per item-damage, `canGetItem`, `ItemInfo.isHidden`, banned blocks per player.
- drag stack: left/right/middle clicks, drop into a slot, drop outside cancels, delete on right click while holding.

## 4. Recipe and usage views

- **Open a view** (`GuiCraftingRecipe.openRecipeGui(outputId, results)`, `recipe/GuiCraftingRecipe.java:26-49`; `GuiUsageRecipe` the same for usage): asks every registered handler `getRecipeHandler(outputId, results)`, keeps the ones with `numRecipes() > 0`, and opens a `GuiCraftingRecipe` over the current screen (remembered as `prevGui`). Nothing is opened when no handler has a recipe. Handlers register once per class (`registerRecipeHandler`, `:16-24`). `outputId` is `"item"` for item panel and click-through, or a handler id such as `"crafting"`, `"smelting"`, `"fuel"`, `"brewing"`.
- **Keys** (defaults in section 6): `recipe` (R) and `usage` (U) show the recipes or uses of the hovered stack or the slot under the cursor (`TemplateRecipeHandler.RecipeTransferRectHandler.lastKeyTyped`, `TemplateRecipeHandler.java:384-391`); `back` (Backspace) returns to the previous recipe screen (`GuiRecipe.java:84-87`); Escape (code 1) returns to the first GUI (`:66-68`); the inventory key closes it (`:81-83`).
- **Click-through**: left-click in a rectangle of a known GUI opens the recipe, right-click the usage (`TemplateRecipeHandler.java:395-403`). The rectangles are set per handler and offset from the GUI corner by (5, 11) (`TemplateRecipeHandler.transferRect(gui, rects, 5, 11, usage)`, `:405-407`): crafting table `(84,23,24,18)` (`ShapedRecipeHandler.java:13`, `ShapelessRecipeHandler.java:17`); furnace fuel `(50,23,18,18)` and smelting `(74,23,24,18)` (`FurnaceRecipeHandler.java:26-27`); brewing stand `(58,3,14,30)`, `(92,3,14,30)`, `(68,23,28,18)` (`BrewingRecipeHandler.java:22-24`). A tooltip is shown over a rectangle when nothing else is (`:441-443`).
- **The page** (`GuiRecipe`, `recipe/GuiRecipe.java:18-306`): background `/codechicken/nei/recipebg.png` drawn at the centre (`:270-276`); recipe name at the top (y 5) and `Page n/m` at the bottom (y = height - 16) (`:248-257`); each recipe takes 65 px down the page (`:263`, `:283`), `recipiesPerPage()` recipes per page. Buttons (`A_`, `:40-62`): 0 `<` and 1 `>` change handler type (hidden when one handler, `:56-59`), 2 `<` and 3 `>` page (shown only when `numRecipes > recipiesPerPage`, `refreshPage` `:211-216`), 4 and 5 `?` overlay the first and second recipe (`:48-49`, enabled by `hasOverlay`, `:218-222`).
- **Slots**: `refreshSlots` (`:225-245`) puts each recipe's ingredient, other and result `PositionedStack`s into the container at the handler's position for that recipe (`getRecipePosition`, `:301-303`).
- **Handlers** (each is a `TemplateRecipeHandler` unless said):
  - Shaped crafting, `ShapedRecipeHandler.java:10`, name "Shaped Crafting" (`:23`): the game's crafting recipes (`wn.a().b()`, `:29`, `:48`), shaped ones (`wq`) and Forge shaped ones (`weakDependancy_Forge`); lookup by result (`loadCraftingRecipes(ur)`, `:47`) and by ingredient for usage (`:65`).
  - Shapeless crafting, `ShapelessRecipeHandler.java:12`, "Shapeless Crafting" (`:27`); 3x3 grid order `stackorder` (`:13`).
  - Smelting, `FurnaceRecipeHandler.java:15`, "Smelting" (`:37`): reads the furnace recipe map by reflection (`ReflectionManager.getField`, `:47-50`), one `SmeltingPair` per entry (`:58-60`). Fuel items come from `findFuels` at class load (`:19-22`).
  - Fuel, `FuelRecipeHandler.java:11`, extends smelting, "Fuel" (`:20`): the list of burnable items (`mfurnace`, `:23-40`).
  - Brewing, `BrewingRecipeHandler.java:16`, "Brewing" (`:34`): the static sets `ingredientIDs` and `apotions` (`:17-18`), overlay `BrewingOverlayHandler` (`:5`), GUI `avn` (`:29`).
  - Firework, `FireworkRecipeHandler.java:12`, extends shapeless: three tips (`:13-15`): dyes add colours, recolouring adds fade colours, several charges from one rocket; `loadAllFireworks` (`:25`).
- **Overlay (fills the crafting grid)**: `DefaultOverlayHandler.overlayRecipe(gui, ingredients, shift)` (`recipe/DefaultOverlayHandler.java:27-39`) permutes the ingredients (`getPermutationIngredients`), counts the player's stacks (`findInventoryQuantities`), assigns stacks to ingredients (`assignIngredients`), sets the grid slots (`assignIngredSlots`), works out how many crafts fit (`calculateRecipeQuantity`) and moves the stacks by slot clicks (`moveIngredients`, `:41-`, `FastTransferManger.clickSlot`). Default origin offset (5, 11) (`:23-25`). With shift held the quantity is the maximum (`GuiRecipe.overlayRecipe`, `:194-209`). A handler with no overlay falls back to a renderer that draws the layout (`LayoutManager.overlayRenderer`, `:199-203`).
- **Port hook**: a slot-click handler on the crafting/furnace/brewing screens, and the recipe lists read from the port's recipe registry (`horizon: see section 8`). The overlay moves stacks with one click per stack, the same as the player, so it works on the server's own inventory code.

Features from this section:
- recipe view (R) and usage view (U), type and page buttons, `Page n/m`.
- click-through from crafting, furnace and brewing slots (left = recipe, right = usage).
- the six handlers above, each with its name and rectangles.
- the overlay ("?") that fills the crafting grid, with shift for the maximum.

## 5. Cheat mode, utility buttons and permissions

- **Mode** (`options.cheatmode`, default **2 = Cheat**; `NEIClientConfig.java:72-76`): 0 Recipe (nothing acts on items), 1 Utility (only the actions in `options.utility actions`, default `delete, magnet`), 2 Cheat (all). Cycling is 0 -> 1 -> 2 -> 0 (`cycleCheatMode`, `:370-373`, max 3). `options.lockmode` (default -1, none) forces a mode and stops the cycle (`checkCheatMode`, `:375-379`).
- **Gate** (`isActionPermissable`, `NEIClientConfig.java:671-713`): nothing is allowed when NEI is disabled (`options.enable`, default true) or hidden (`options.hidden`, default false) (`:676`). Then the mode (`isActionPermissableInMode`, `:692-713`). Then the server:
  - with a server counterpart (a server that answered the NEI check, `NEICPH.handleSMPCheck` `:85-111`): only the actions the server granted to this player (packet 10, section 6).
  - without one: `TIME`, `CREATIVE`, `RAIN`, `ITEM`, `HEAL` are allowed; `DELETE`, `MAGNET`, `ENCHANT` need the server (`InterActionMap.java:4-11`, `requiresSMPCounterpart`, `NEIClientConfig.java:687`). `HEAL` alone also needs `command.heal` not to be `"null"` (`:684-685`).
  - `nbt` (item variants with NBT in the panel) needs the server counterpart (`:678-679`).
- **Item actions** (`NEIClientUtils.cheatItem`, `NEIClientUtils.java:105-132`, needs `ITEM`):
  - shift + left: an infinite stack from the first `ItemInfo.infiniteHandlers` that takes the item (stack-size or tool handler, `InfiniteStackSizeHandler`, `InfiniteToolHandler`), else the full stack (`:107-118`);
  - right: one item (`:119-120`);
  - otherwise: `options`' item quantity, `NEIClientConfig.getItemQuantity` (0 = a full stack, set by the quantity field), else the full stack (`:124-129`).
  - Giving goes through `giveStack` (`NEIClientUtils.java:142-188`): with a server counterpart it sends packet 1 (`NEICPH.sendSpawnItem`, section 6); without one it runs `command.give` (`/give {0} {1} {2} {3}`). The give path was read at the method level only (see Not read yet).
- **Delete**: left-click on a held stack deletes it (`ItemPanel.handleClick`, `ItemPanel.java:93-99`); right-click deletes one (`decreaseSlotStack(-999)`). Helpers `deleteHeldItem`, `dropHeldItem` (drop when `DELETE` is not allowed, `:101`), `deleteSlotStack`, `decreaseSlotStack`, `deleteEverything` (`NEIClientUtils.java:50-77`). "Delete everything" sends packet 4 (`NEICPH.sendDeleteAllItems`, `:129-132`), which empties the player's container (`NEIServerUtils.deleteAllItems`, `NEIServerUtils.java:56-62`).
- **Utility buttons** (each has a server packet and a command fallback):
  - **Game mode / creative**: `cycleCreativeMode` (`NEIClientUtils.java:266-273`): packet 13 with a server, else `command.creative` (`/gamemode {0} {1}`, `{0}` = mode ^ 1, `{1}` = player).
  - **Time**: `setHourForward(hour)` (`:283-291`): the next day at `hour` (`day + 24000 + hour * 1000`), packet 7 with the hour byte, else `command.time` (`/time set {0}`). Server side `NEIServerUtils.setHourForward` (`:64-71`) sets the world time and says "Day n. h:00" to all.
  - **Rain**: `toggleRaining` (`:311-317`): packet 9, else `command.rain` (`/toggledownfall`). Server side `toggleRaining` (`NEIServerUtils.java:15-30`) sets the world's rain and thunder and says "Rain turned on/off".
  - **Heal**: packet 8 (`NEICPH.sendHeal`, `:172-175`); server `healPlayer` (`NEIServerUtils.java:32-36`) sets health to 20 and food to 20, saturation 1.0. Without a server it only shows when `command.heal` is not `"null"` (default `"null"`, so no button).
  - **Magnet**: packet 6 toggles the server's per-player magnet mode (`NEIClientUtils.toggleMagnetMode`, `:327-331`); the server answers with packet 6 (`sendMagnetModeTo`).
  - **Save states** (`SaveLoadButton`, `SaveLoadButton.java:6`; `NEIClientConfig.saveState/loadState`, `:491-557`, 7 slots, `statesSaved[7]` `:32`): load sends delete-all, then each non-empty slot as packet 5, then the end marker packet 11 (`NEICPH.sendStateLoad`, `:134-146`). Save and clear are client-side (`NEI.dat`, `NEIClientConfig.java:42`).
  - **Enchantment window**: packet 21 opens it (`NEICPH.sendOpenEnchantmentWindow`, `:182-185`); packet 22 changes one enchantment (id byte, level byte, add flag, `:187-193`). Key `enchant` (X) opens it on the client (section 6).
  - **Creative inventory**: packet 23 (open flag) and packet 14 (scroll by steps), `processCreativeInv` and `cycleCreativeInv` on the server (`NEISPH.java:80-82`, `:68-70`).
- **Server permissions** (`NEIServerConfig`, file `config/NEIServer.cfg`, `:24`): `authenticatePacket` (`NEIServerConfig.java:223-261`) checks each packet before the server acts:
  - packet 1 (give) `item`; packet 4 (delete all) `delete`; packet 6 `magnet`; packet 7 `time`; packet 8 `heal`; packet 9 `rain`; packets 14, 21, 22, 23 `creative`.
  - packets 2, 3, 5, 10, 11, 12, 13, 15 and unknown ones are allowed for any player (`:225-253`). Packet 5 (set a slot) and packet 15 (mob spawner) are not gated: see Hazards.
  - a list entry is a player name, `ALL` (everyone), `OP` (operators and the owner), `NONE` or `CONSOLE` (`isPlayerInList`, `:109-126`); the list is read from `permissions.<feature>`.
  - defaults (`initDefaults`, `:65-85`): `time`, `rain`, `heal`, `magnet`, `creative`, `enchant`, `save-state`, `item`, `delete` = `OP`; `notify-item` = `CONSOLE, OP`; banned blocks default `NONE` (`:84`, keyed by the block id 0 in the obfuscated name, see section 9).
  - the client is told what it may do at login (packet 10 request, answered by `sendPermissableActionsTo`, `NEISPH.java:223-243`, with the action ordinals; then `sendBannedBlocksTo` (`:245-263`), `sendDisabledPropertiesTo`, magnet and creative mode (`:211-221`)).

Features from this section:
- cheat mode (3 values, default Cheat), lock mode, utility list, mode gate, server counterpart check.
- item cheat: full stack, one, quantity, infinite stack and infinite tool (shift).
- delete: held stack, one, whole container (packet 4), drop when not allowed.
- utility buttons: game mode, time, rain, heal, magnet, save states (7 slots), enchant window, creative inventory; each with its packet and its command fallback.
- server permission list per feature, default OP, with the packet gates above.

## 6. Key bindings, config options, network packets

**Key bindings** (`NEIClientConfig.setDefaultKeyBindings`, `NEIClientConfig.java:232-242`; codes are LWJGL key codes):

| name | label | default | code |
|---|---|---|---|
| `recipe` | Recipe | R | 19 |
| `usage` | Usage | U | 22 |
| `back` | Previous Recipe | Backspace | 14 |
| `enchant` | Enchantment | X | 45 |
| `prev` | Prev Page | Page Up | 201 |
| `next` | Next Page | Page Down | 209 |
| `hide` | Hide\Show | O | 24 |
| `chunkoverlay` | Chunk Overlay | F9 | 67 |
| `moboverlay` | Mob Spawn Overlay | F7 | 65 |

**Config** (`config/NEI.cfg`, `NEIClientConfig.java:43`; defaults in `setDefaults`, `:54-150`; "Deleting any element will restore it to its default value"):
- `options.enable` true (`:64`); `options.hidden` false (`:71`); `options.cheatmode` 2 Cheat (`:72`); `options.lockmode` -1 (`:84-87`); `options.utility actions` `delete, magnet` (`:88`); `options.layout style` 0 (`:102`); `options.edge-align buttons` false (`:114`); `options.show ids` 1 Auto (0 Hidden, 2 Shown) (`:115`); `options.searchinventories` false (`:127`); `options.inworld tooltips` false (`:128`).
- `command.creative` `/gamemode {0} {1}` (`:135`); `command.give` `/give {0} {1} {2} {3}` (`:136-139`); `command.time` `/time set {0}` (`:140`); `command.rain` `/toggledownfall` (`:141`); `command.heal` `null` (`:142-145`, no heal without a server).
- Labels: "NEI Enabled/Disabled", "Recipe/Utility/Cheat Mode", "ItemID's: Hidden/Auto/Shown", "Highlight tips shown/hidden" (`:65-134`).
- Per-world settings: `saves/NEI.dat` (global, `NEIClientConfig.java:42`); a local world or a server (`remote/<ip>`) gets its own section (`loadWorld`, `:244-306`).
- Server file `config/NEIServer.cfg` (`NEIServerConfig.java:24`), defaults in section 5.

**Packets** (channel `NEI`, protocol 4, `InterActionMap.java:14`; a protocol mismatch prints "NEI version mismatch", `NEICPH.java:85-89`):

Client to server (`NEISPH.handlePacket`, `NEISPH.java:19-87`; gate in section 5):
| id | what | sent by | gate |
|---|---|---|---|
| 1 | give a stack: infinite flag, spawn flag, name lines, stack, amount | `NEICPH.sendSpawnItem` `:113-127` | `item` |
| 4 | delete all items | `sendDeleteAllItems` `:129` | `delete` |
| 5 | set one slot (container flag, short slot, stack) | `sendSetSlot` `:148` | none |
| 6 | toggle magnet | `sendToggleMagnetMode` `:161` | `magnet` |
| 7 | set hour (byte) | `sendSetTime` `:166` | `time` |
| 8 | heal | `sendHeal` `:172` | `heal` |
| 9 | toggle rain | `sendToggleRain` `:177` | `rain` |
| 10 | request login info (permissions, banned blocks, disabled properties, magnet, creative) | `sendRequestLoginInfo` `:156` | none |
| 11 | end of save-state load | `sendStateLoad` `:144` | none |
| 12 | set a property disabled (id byte, flag) | `sendSetPropertyDisabled` `:195` | none |
| 13 | cycle creative mode | `sendCycleCreativeMode` `:202` | none (see Hazards) |
| 14 | creative scroll (int steps) | `sendCreativeScroll` `:213` | `creative` |
| 15 | set a mob spawner's mob (coord, name) | `sendMobSpawnerID` `:219` | none |
| 21 | open the enchantment window | `sendOpenEnchantmentWindow` `:182` | `creative` (see Hazards) |
| 22 | modify an enchantment (id, level, add) | `sendModifyEnchantment` `:187` | `creative` (see Hazards) |
| 23 | creative inventory open flag | `sendCreativeInv` `:207` | `creative` |
| 25 | dummy slot set (short slot, stack) | `sendDummySlotSet` `:226` | none |

Server to client (`NEICPH.handlePacket`, `NEICPH.java:16-51`):
| id | what | handler |
|---|---|---|
| 1 | server check: protocol byte, world name; then the client loads its per-world config and asks for login info (packet 10) | `handleSMPCheck` `:85-111` |
| 6 | magnet mode on/off | `NEIClientConfig.setMagnetMode` |
| 7 | creative mode (byte) | `NEIClientConfig.setCreativeMode` |
| 10 | permitted action ordinals | `handlePermissableActions` `:76-83` |
| 11 | banned blocks (count, then id and damage shorts) and a layout refresh | `handleBannedBlocks` `:62-74` |
| 12 | disabled properties (count, then id bytes) | `handleDisabledProperties` `:53-60` |
| 13 | add a magnetic item (entity id) | `ClientHandler.addSMPMagneticItem` |
| 21 | open the enchantment screen (byte) | `ClientUtils.openSMPGui` |
| 23 | open or close the creative inventory | `GuiExtendedCreativeInv` / back to the game |

Server packet ids not used here (2, 3, 16 to 20, 24) are dropped by the switch (`NEISPH.java:22-33`).

## 7. Other tools in the source

- **Mob spawn overlay** (key `moboverlay`, F7): `WorldOverlayRenderer.renderMobSpawnOverlay` (`WorldOverlayRenderer.java:20-60`), drawn on the world after the tiles: a 33 x 33 column search around the player, red lines on the top of each tile where a monster can spawn (a spawn check `yp.a(...)`, `:40`) and the block light is below 8 (`chunk.a(yo.b, ...) < 8`), and the space above is empty (`:47`).
- **Chunk borders** (key `chunkoverlay`, F9): `WorldOverlayRenderer.renderChunkBounds` (`:14-16` call; body not read).
- **Mob spawner item**: `ItemMobSpawner` (`ItemMobSpawner.java:10-45`): an item for the spawner block (its id is the block id minus 256, `:20`); placing it sets the spawner's mob to the name for the item's damage (`IDtoNameMap`, `:33`), sets it on the client and sends packet 15 (`:35-36`). `SpawnerRenderer` (`SpawnerRenderer.java:9`, `IItemRenderer`) draws the mob in the item (not read).
- **Enchantment screen**: `GuiEnchantmentModifier` (`GuiEnchantmentModifier.java:5-74`), `ContainerEnchantmentModifier` (`:7-320`, 23 methods; validation `validateEnchantments`, `NEIClientConfig.java:763-769`), `EnchantmentInputHandler` (`EnchantmentInputHandler.java:5`). Opened by packet 21 or the `enchant` key; changes go through packet 22. Body not read beyond the outline.
- **Creative inventory**: `GuiExtendedCreativeInv` (`GuiExtendedCreativeInv.java:9-44`) with `ExtendedCreativeInv` and `ContainerCreativeInv`: the creative screen with the item panel's full list, opened by packet 23 with the server's permission (and by the creative mode cycle).
- **Potion screen**: no class in the source; the brewing handler (section 4) is the potion view.
- **HUD**: `HUDAugmenter` (`HUDAugmenter.java:9-90`) draws the NEI overlay text; not read.
- **Infinite items**: `InfiniteStackSizeHandler` and `InfiniteToolHandler` (section 5).
- **Installer and Forge plumbing**: `TMIUninstaller` (Swing window, not ported), `asm/NEICorePlugin`, `asm/NEITransformer`, `asm/NEIModContainer` (the Forge mod container; its metadata is the mod's author and description, `NEIModContainer.java:33-60`), `packager/Packager` (the version annotation). Not ported: the port uses Horizon hooks.
- **Public API**: `api/API` (`API.java:22-157`, 25 methods: `addKeyBind`, `addSetting`, subset and handler registration) and `api/IConfigureNEI`, `api/INEIGuiHandler`, `api/IRecipeOverlayRenderer`, `api/IStackPositioner`, `api/ItemInfo`, `api/TaggedInventoryArea`. Other mods call these; the port needs an equivalent only if another queued mod calls NEI.

## 8. Complete registry, recipes, hazards, hooks

**Registry**: 0 blocks, 0 items, 0 recipes of its own. The mob spawner item (section 7) is the vanilla spawner block's item, not a new registration. Screens: 9 classes (`GuiRecipe`, `GuiCraftingRecipe`, `GuiUsageRecipe`, `GuiEnchantmentModifier`, `GuiExtendedCreativeInv`, `GuiNEIOptions`, `GuiNEISettings`, `GuiNEIControls`, `GuiNEIBlockIDs`). Panel and overlay widgets: `ItemPanel`, `SearchField`, `Button`, `SaveLoadButton`, `DropDownWidget`, `ItemQuantityField` and the layout styles (`LayoutStyleDefault`, `LayoutStyleMinecraft`, `LayoutStyleTMIOld`).

**Recipes**: none of its own. It reads the game's crafting, furnace and brewing lists (sections 4 and 5).

**Hazards** (for the port):
- Packet 5 (set slot) and packet 12 (property disabled) are not gated (`NEIServerConfig.authenticatePacket`, `:240-242`): a client could write any slot. The port must gate them, or check that the slot is the player's own.
- Packets 21 and 22 (enchantment) are gated by `creative`, not `enchant` (`NEIServerConfig.java:257-259`): the `enchant` permission in the config is ignored for them. Decide which the port uses; the default is the same (OP).
- Packet 13 (cycle creative) and packet 15 (mob spawner) have no gate (`:229-230`).
- Packet 1 (give) builds an item from the client's name lines and stack (`handleGiveItem`, `NEISPH.java:164-181`); the server checks only the `item` permission.
- Thread safety: the item list and the visible list are replaced from two threads (`ItemList.java:81-203`) with static fields and no lock; the port should build the list on one thread and swap it.
- `NEISPH` case 1 falls through into the default `break` (`NEISPH.java:22-33`): harmless, but do not copy it.
- Forge and ASM plumbing (`asm/`) and the obfuscated Minecraft names (`up`, `ur`, `avf`, `sr`, `wn`) mean the code can't be ported line for line; use the behaviour.
- The mob-spawner id uses `amq.av.cm - 256` (`ItemMobSpawner.java:20`): the spawner block's id is in the obfuscated name; find the port's spawner id before copying.

**Hooks** (the port's engine side):
- Horizon docs, targeted search (`horizon/docs/modding`): HUD drawing (`how-to/client/hud-drawing.md`, for the panel and overlay text) and the menu slots capability (`concepts/capabilities/menu-slots.md`, for slot reads and writes; it refuses the creative inventory screen). Client overlays and camera overlays (`how-to/client/client-effects.md`) are the only other found hooks. **Key bindings and config storage: not found** in the docs; write "horizon: not found" for them and file a follow-up.
- Needed API (to confirm once Horizon's names are read): inventory-screen draw and click hooks; a per-screen overlay (the item panel beside every inventory); a key-binding registry with the defaults in section 6; a config file per client and per server; world time, weather and health writes (server); custom packets on channel `NEI`; a recipe list read by output and by input; world-tick overlays for the mob spawn and chunk borders.

## 9. Not ported

- `TMIUninstaller` (the installer window), `asm/*` (Forge class transformers), `packager/Packager` (version annotation; the port's version comes from `make version-sync`).
- The Bukkit side of the Tekkit build (`NotEnoughItems-Bukkit`): the server rules in section 5 are the port's; its command fallbacks are the `command.*` entries.
- The vanilla names in the obfuscated code: the port uses `minecraft:` ids.

## 10. Second pass: layout, client handler, enchantment screen, server utilities

Key codes (section 6): the Java uses the numbers only as LWJGL keyIDs, from the config (`LayoutManager.lastKeyTyped:136`, `ClientHandler.toggleMobOverlay:151`, `toggleChunkOverlay:163`, `Keyboard.isKeyDown`). No `Keyboard.KEY_*` name appears, so the names are **not confirmed**. From memory of LWJGL 2: 19 R, 22 U, 14 Back, 45 X, 201 PgUp, 209 PgDn, 24 O, 67 F9, 65 F7. Check them against the LWJGL 2 jar before the port uses the numbers, or write the port's keys by name.

**LayoutManager** (`LayoutManager.java`, 785 lines, 38 methods): the one input, tooltip, draw and object handler for every inventory (`load`, `:46-55`). Styles 0 `LayoutStyleMinecraft` and 1 `LayoutStyleTMIOld` (`:47-48`).
- `onPreDraw` (`:58-69`): on a container screen with NEI shown and enabled, centres the panel; on a two-button screen (`avs`) puts button 0 at the panel's left edge and button 1 at its right edge minus 20 px.
- `layout(gui)` (`:251-272`): visibility starts from NEI hidden (all off); the search section goes when the screen height minus the panel height is 40 or less (`:257-259`); the widgets go when the panel's left margin (`gui.n - 4`) is under 76 (`:261-263`); then each `INEIGuiHandler.modifyVisiblity` runs, `translateDependancies`, the style's `layout`, and `updateWidgetVisiblities` (body not read).
- Mouse: `mouseClicked` (`:79-96`): NEI hidden takes nothing; NEI off takes only the Options button; otherwise each control widget gets `onGuiClick`, then `handleClick` (or `handleClickExt` outside it), and the first to return true consumes the press. `onMouseUp` (`:145-158`) and `onMouseDragged` (`:161-174`) reach every widget; an exception reports it and turns NEI off (`setEnabled(false)`).
- Keys: `keyTyped` (`:114-128`): the focused input takes the key first, else each widget's `handleKeyPress` in turn. `lastKeyTyped` (`:135-142`): the key whose id equals the `hide` binding toggles `options.hidden`.
- `objectUnderMouse` (`:99-111`) and `getStackUnderMouse` (`:177-190`): a widget under the pointer claims the mouse and returns its item.
- `renderObjects` (`:193-209`): layout, then the style's background, then the draw widgets.
- `init` (`:274-520`), the controls in order: `ItemPanel`, `DropDownWidget`, `SearchField("search")`; Button "Options" (left click opens `GuiNEISettings` as an overlay, `:278-288`); "Prev" (scroll -1) and "Next" (scroll +1) (`:289-310`); Label "(0/0)"; "+" and "-" change the item quantity by 1, shift 10, ctrl 64, floor 0 (`:312-345`); `ItemQuantityField("quantity")`; seven `SaveLoadButton`s save or load state by index (name kept in the `statename` compound, label minus its first 5 characters, `:347-371`); seven "x" buttons clear a state (`:372-382`).
- Delete button (`:385-426`): with a held stack, shift deletes it and every stack of its type, right click removes -999 (`decreaseSlotStack`), left deletes it; with nothing held, shift deletes everything, else toggles `NEIController.deleteMode`. Tip "DELETE ALL ..." under shift.
- Creative (`Button2ActiveState`, `:427-442`): left click cycles creative mode (`NEIClientUtils.cycleCreativeMode`).
- Rain (`:443-460`), Magnet (`:461-476`), four time buttons for dawn, noon, dusk, midnight at hours 0, 6, 12, 18 (`:478-498`), Heal "Heal the player" (`:500-515`). Delete, Creative, Rain and Magnet get state bit 4 at the end (`:516-519`).
- `handleDisabledButtonPress` (`:530-538`) and `setPropertyDisabled` (`:540-557`) check the server's disabled list before a press runs (bodies not read beyond the signature).

**ClientHandler** (`ClientHandler.java`, 214 lines, the tick handler):
- `load` (`:104-119`): runs the TMI uninstaller (not ported), registers the packet channel `NEI` for ids 0 to 255 with `NEICPH` (`:116`), registers the tick handler, and sets the localisation `entity.SnowMan.name` to "Snow Golem" (`:118`). The port must keep that name; it is a vanilla-name override.
- `tickStart` (`:121-148`): on a world change runs `onWorldChange`; each client tick runs `NEIController.updateUnlimitedItems`, `processCreativeCycling`, the chunk and mob overlay toggles and the magnet (`:128-132`). On the title screen (`bey`) the first tick runs the "ID dump.dump on load" option (`:187-191`).
- Mob overlay (`moboverlay`): each new press flips `mobSpawnOverlay` between 0 and 1 (`:150-160`). Chunk overlay (`chunkoverlay`): each new press cycles `chunkOverlay` 0, 1, 2 (`:162-172`). Both poll `Keyboard.isKeyDown` every tick and act on the press edge.
- Magnet (`updateMagnetMode`, `:36-102`): with magnet on, items within 16 blocks sideways and 8 blocks vertically move toward the player, speed caps 0.5 (x, z and y), pull 0.05 sideways and 0.07 up or down; only items that fit the inventory (`canItemFitInInventory`), and only once their pickup delay is 0 (`item.b <= 0`). An item under 0.2 blocks and nearly still is picked up (`item.x()`). A remote world feeds `SMPmagneticItems` from packet 13.
- `onWorldChange` (`:174-185`): clears the server-counterpart flag, the magnet list and the chunk overlay; turns NEI internally off; on a remote server loads the config section `remote/<ip>` with `:` replaced by `~`.
- Tick types: CLIENT, CLIENTGUI, RENDER (`:199-201`); RENDER calls `HUDAugmenter.renderOverlay` (`:193-197`, `HUDAugmenter` not read).

**GuiEnchantmentModifier** (`GuiEnchantmentModifier.java:5-74`, a `avf` screen built on `ContainerEnchantmentModifier`):
- Labels "Enchant" at (12, 6) and "Level" at (19, 20), colour 4210752 (`:13-17`). Background `/gui/enchant.png` at the panel origin; the level number is drawn at x 33 minus half its width, y 34, colour -10461088 (`:20-32`).
- Buttons (`A_`, `:35-40`), with cx and cy the screen's half-width and half-height: "<" id 0 at (cx-78, cy-52) 12 by 12; ">" id 1 at (cx-44, cy-52) 12 by 12; "Locked" or "Unlocked" id 2 at (cx-80, cy-15) 50 by 12.
- Level starts at 5 (`:9` of the container) and changes by one per press; "<" is disabled at level 1 and ">" at level 10 (`:54-58`), so the range is 1 to 10.
- Button 2 toggles `NEIClientConfig.toggleEnchantmentValidation()`, rebuilds the list and renames itself (`:47-51`).
- Clicks (`:61-67`): the container's `clickButton`, then `clickScrollBar`, then the stock handler. Release goes to the container's `mouseUp`.

**ContainerEnchantmentModifier** (`ContainerEnchantmentModifier.java:7-320`, 23 methods):
- Fields: `relx` 60, `rely` 14, `cwidth` 101, `height` 57, `slotheight` 19 (`:14-18`).
- `clickButton` (`:110-124`): a press with x in [60, 161) and y in [14, 71] (panel-relative) toggles the enchantment on that row (`toggleSlotEnchantment`, body not read); a press on an empty row or outside returns false.
- `updateEnchantmentOptions` (`:184-221`): the rows are the game's enchantment table `xc.b`, kept when the item's type accepts the enchantment (`e.A.a(item)`) or validation is off. State 2 if the tool has it (its level is shown), 1 if it conflicts with the tool's enchantments (validation on), 0 otherwise. With validation on, an item of enchantability 0 shows no rows (`:194-195`).
- The screen is opened by packet 21 and changed by packet 22 (section 6). `addEnchantment` and `removeEnchantment` (`:143-172`) and the drawing (`drawSlots`, `drawScrollBar`) are not read.

**NEIServerUtils** from line 130 to 400 (the class is 400 lines; lines 1 to 129 not in this pass):
- `getSlotForStack(container, first, last, item)` (`:136-155`; the inventory version `:157-175`): first a slot holding the same type with room (below its max and below the item's max stack), then the first empty slot; -1 if none.
- `sendNotice(text, permission, colour)` (`:181-191`): writes to the server log if the `CONSOLE` feature is allowed, then chat to each player with the permission; `§` codes are stripped for the log.
- `areStacksSameType` (`:193-195`): same item id and same damage. `areStacksSameTypeCrafting` (`:197-201`): damage -1 on either side is a wildcard; also true when `stack1.b().n()` (that item flag not read).
- `compareStacks` (`:203-213`): item id, then size, then damage. `areStacksIdentical` is compare = 0 (`:215-217`).
- `givePlayerItem(player, stack, infinite, name, doGive)` (`:219-268`): the name words are joined with spaces; no item gives "No such item." (`:220-221`); infinite adds the stack to the player's inventory object (`:240`); otherwise it fills slots 0 to 35 in steps of the item's max stack until the amount is given. The notice is "Giving <player> infinite <item>" or "Giving <player> N of <item>" under permission `notify-item` (`:260-264`), then `player.bL.b()` sends the container (`:266`).
- `copyStack` (`:270-281`). Magnet: `isMagnetMode` and `toggleMagnetMode` (`:283-291`) store the flag in `PlayerSave` and send packet 6.
- Creative: `getCreativeMode` (`:293-299`) returns 2 when the creative-inventory flag is set, else 1 in creative and 0 in survival. `toggleCreativeMode` (`:301-306`) sets mode to (mode + 1) % 3, sets survival (`yl.b`) for 0 and creative (`yl.c`) for 1 and 2, stores the flag and sends packet 7.
- `cycleCreativeInv(player, steps)` (`:308-352`): the creative inventory is a strip of 10 rows of 9 slots: rows 0 to 5 are the saved `creativeInv` (54 slots in `PlayerSave`), rows 6 to 8 the main inventory, row 9 the hotbar. A step rotates the strip by `steps` rows (mod 10) and writes it back to the inventory and `PlayerSave` (dirty). This is the server side of packet 14.
- Enchantments: `getEnchantments` (`:354-369`) reads the NBT list pairs `id` and `lvl` (shorts); `stackHasEnchantment` (`:371-379`); `getEnchantmentLevel` (`:381-389`, -1 if absent); `doesEnchantmentConflict(list, e)` (`:391-399`) checks `e` against each existing id with `xc.b[id]`.

## 11. Engine side: what Horizon can give the port

Read from the doc comments of the hook files in `horizon/crates/horizon-mod-vocab/src/hooks` (nothing else in horizon/). "none" means no hook fits.

**Corrected by the orchestrator (2026-12-25): the table below read only the hook files. The rest of what a client mod can do is in `horizon/crates/horizon-mod-vocab/src/host/` (`screens.rs`, `client_input.rs`, `payloads.rs`), and it overrides every "none" here:**

- Own key bindings: `Registrar::register_key_mapping`, read with `is_down`, `consume_click`, `key_mapping_matches` (also inside a screen). In use: `mods/equivalent_rust_2/hooks/src/glue/charged.rs:275`.
- Client to server messages: `payload_handlers()` to register, `send_payload_to_server` / `queue_payload_to_server` to send. In use: `charged.rs:281`.
- An own screen from a key or a button: `mod_screen_open`, `mod_screen_open_over_menu`, `mod_screen_close`.
- The item under the mouse in any screen: `screen_hovered_item`, `screen_hovered_stack`; room taken beside a screen: `screen_exclusion`; the pointer: `cursor`; settings page: `open_mod_settings`; config files: `horizon/docs/modding/src/how-to/mod-settings.md`.
- Still open: a search box inside a vanilla screen (typed characters come through `screen_char_typed_pre`; the box and its focus are ours to draw), the creative screen's slots, a settings file per world.

| feature | hook file | limit |
|---|---|---|
| Draw over every inventory (item panel, overlay text) | `screen_render_post` | After the screen and its tooltips, on the window only; `&self`, so it reads and draws, never changes the screen. Draws with `native_fill`, `native_sprite`, `native_text`, over `screen.rect` or the whole window. Never while playing with no screen open; a server dialog or modal prompt does not fire it. |
| Buttons on a vanilla or title screen (NEI's own buttons on inventories) | `screen_widgets` | Buttons only, drawn in the game's button art, rectangles with a non-finite or non-positive size are ignored. A left click on one comes back to the owner through `screen_widget_click`. |
| Draw a block's own screen | `screen_draw` | Block screens only (scope `block_entity`); does not apply to inventories or the item panel. |
| Draw a mod's blockless screen | `menu_screen_draw` (with `menu_screen_click`) | Only for a menu type the mod registered, not vanilla inventories. |
| Mouse press over a screen, before the screen acts | `screen_mouse_button_pressed_pre` | Cancel stops the press (no slot, button, drag, hotbar key). Fires on the window only, on game or title screens; not on connect or loading screens nor on server dialogs. Buttons are 0 left, 1 right, 2 middle, 3 back, 4 forward. |
| Mouse release over a screen | `screen_mouse_button_released_pre` | Cancel only when the press was cancelled too; a release the screen took ends its drag or scroll. |
| Drag with a held button | `screen_mouse_dragged_pre` | Cancel keeps the cursor but skips the screen's drag handlers. Synthetic movement only on book and sign editors. |
| Wheel over a screen | `screen_mouse_scrolled_pre` | Cancel stops the screen's own scrolling (lists, bundles, sliders); no hotbar change. |
| Press after the screen handled it | `screen_input_post` | Read-only follow-up, not a veto. |
| Click on a mod's own button | `screen_widget_click` | Returns true to consume a left click on a button the mod added with `screen_widgets`. |
| Key press over a screen | `screen_key_pressed_pre` | Cancel stops focus moves, Escape, inventory and hotbar keys, and typing by the key. Fires for presses and repeats, after the window's own shortcuts; not on connect, loading or server dialogs. Key names are vanilla's (`key.keyboard.r`). |
| Controller or keyboard action on a screen | `screen_action_pre` | Cancel skips the screen's built-in movement, activation and paging; no action reaches prompts or loading. |
| Key in play, with no screen open | `key_mapping_pre` | Only mapped gameplay keys (`key.jump`, `key.attack`...); cancel drops a press for every mapping. A mod's own key is not a gameplay mapping, so this does not see one. |
| Any key, read only | `input_key` | After handling, including repeats and shortcuts; `key` is vanilla's name. Not cancellable. This is the only way to see a key the mod owns without a registry, and only with a fixed key. |
| Typed characters on a screen | `screen_char_typed_pre` | Cancel swallows that one character. `field` is a copy of the focused vanilla text box and is `None` with no box focused, or for boxes with their own validators (options, game rules, book and sign editors). A mod's own text field is not a vanilla box: it can take characters only with `field` None and cancel every one, and must do its own caret and focus. Partial. |
| Open a mod's own screen from the client | `screen_opening` | Answers `ModScreen` to replace a screen the game is about to open, or `Cancel`. It cannot open a screen by itself from a key press. A blockless menu screen (`menu_screen_draw`) opened by the server through `native_open_menu` (`menu_clicked` doc) is the other way. Partial. |
| Read recipes on the client | `recipes_received` | Gives the server's recipes of the types the mod asks for (`native_recipes`, `native_recipes_of_type` helpers, named in the doc) after a join and after `/reload`; with no types it returns to the window's own. Server copies only when the server sends them (`native_datapack_sync`). |
| Register a key binding | none | No registry hook in the directory; the key hooks above only listen to vanilla's mappings and keys. Partial via `input_key` with fixed keys. |
| Client config file | `mod_configs` | Pushes the file text to `config/` (kind Client, Common or Server) only when the file is missing; reads and writes only in the Config phase; a file already registered is skipped. No per-world save hook found in this pass. |
| Client to server mod message, receive side | `serverbound_packet` | Sees each play packet a player's client sends, custom payloads with channel and bytes; Cancel drops it. A payload on a registered channel goes to its handler. |
| Client to server mod message, send side | none in the hook files | `client_packet_send` and `serverbound_packet` only observe and cancel. No hook sends a payload; the send call is not in the hook directory and was not read. |
| Set the crafting grid of a mod menu (NEI's "+" transfer) | `menu_transfer` | Server side; only for a mod menu type whose part answers, moves one set of ingredients into its grid, or returns None for the game's own transfer. Dry run moves nothing. |
| React to a mod menu's grid changes | `menu_slot_changed`, `menu_clicked` | Server side, inside the click's transaction; a write that cannot apply rolls back the whole click. |
| Supply a crafting result with no recipe | `prepare_item_craft` | Result only; it does not set the grid. |
| Set any slot of the player's own inventory | menu-slots capability (`horizon/docs/modding/concepts/capabilities/menu-slots.md`, from section 8) | Slot reads and writes; refuses the creative inventory screen. Not read beyond that note. Partial. |
| Creative inventory screen | none | The menu-slots capability refuses it; no hook opens or draws it. |

**Features that cannot be built with the engine as it is (checked against the host functions above):**
- The creative inventory screen and its cycling (packets 14, 23): no hook, and the menu-slots capability refuses the creative screen.
- Uncertain: a settings file per world (`saves/NEI.dat`, `remote/<ip>` sections); one config file with a section per world does the same.

Everything else (the draw and click overlay, the screen's buttons, the enchant screen as a mod menu, the recipe reads from the server, the server packet checks, the config file) fits a hook above with the limit shown.

## 12. Third pass

Read in this pass: `LayoutStyleMinecraft`, `LayoutStyleDefault:6-64`, `LayoutManager` (`updateWidgetVisiblities`, `getStateTip`, `getTimeTip`, `init:274-300`, the rain and time buttons), `NEIClientConfig` (`setDefaults`, `loadWorld`, `loadConfig`, `saveConfig`, `saveState`, `loadState`), `NEIController` (all), `FastTransferManger:9-200`, `NEIClientUtils` (`cheatItem`, `giveStack`), `SubSetRangeTag` (`click`, `draw`), `DropDownFile` (`draw`, `click`, head), `GuiNEISettings`, `GuiNEIOptions`, `ServerHandler`, `PlayerSave`, `WorldOverlayRenderer`, `TemplateRecipeHandler` (drawing), `ShapedRecipeHandler` and `FurnaceRecipeHandler` (slot layout).

### Layout geometry (`LayoutStyleMinecraft.java`, `LayoutStyleDefault.java`, `LayoutManager.java`)

- Icons (`LayoutStyleMinecraft.init:15-25`), all 12 by 12: delete (144, 12); creative (132, 12) with `icon2` (156, 12); rain (120, 12); magnet (180, 24); time buttons dawn, noon, dusk, midnight at (132, 24), (120, 24), (144, 24), (156, 24); heal (168, 24). The sheet's texture name is not in these lines.
- Button grid (`layoutButton:34-50`): offset (6, 3), or (0, 0) with `options.edge-align buttons`. A button with state bit 4 goes in a top row at x = offset + 20n, y = offset y. Others go in a grid four wide at x = offset + 20 * (n % 4), y = offset y + 18 * (1 + n / 4). Height 17, width from `setOwnWidth`.
- Bit 4 is set on delete, creative, rain and magnet (`LayoutStyleDefault:51,58`; `LayoutManager:516-519`), so those four are the top row. Time buttons and heal take the grid.
- Panel and pager (`LayoutStyleDefault.layout:8-38`): Prev at y 2, height 16, width `containerLeft / 3`, x = (containerWidth + windowWidth) / 2 + 2. Next at x = windowWidth - Prev.width - 2. Page label at x = containerLeft * 3 / 2 + containerWidth + 1, y = Prev.y + 5, text "(0/0)" or "(page/pages)" with a 1-based page. Item panel at x = (containerWidth + windowWidth) / 2 + 3, y = 18, width = windowWidth - 3 - x, height = windowHeight - 15 - y, plus 15 when the `item` action is not permitted (`:30-36`).
- Quantity row (`:39-46`): less and more are 16 by 16 at y = windowHeight - 18; less at x = Prev.x; more at x = windowWidth - 18; the quantity field fills the gap (x = less.x + 18, width = more.x - quantity.x - 2, height 16).
- Options button (`:47-50`): x 0 (6 when NEI is off), y = windowHeight - 22 (28 when off), 80 by 22.
- Delete state (`:51-56`): 4, plus 1 while `NEIController.deleteMode`, plus 2 when the screen does not allow delete mode. Rain state (`:58-63`): 4, plus 1 while it rains, plus 2 when the `rain` property is disabled.
- Tooltips: `getStateTip(name, state)` (`LayoutManager:522-524`) gives "Enable <name>" when `state & 3` is 2, else "Turn <name> ON" (0) or "Turn <name> OFF" (1). Rain uses it with "Rain" (`:457-458`). `getTimeTip(zone, next, state)` (`:526-528`) gives "Enable <zone>-<next>" when `state & 3` is 2, else "Set time to <zone>"; each time button passes its own zone and the next one, `(zone + 1) % 4` (`:494-496`).
- Visibility (`updateWidgetVisiblities:593-652`): Options whenever NEI shows. With the panel: panel, Prev, Next, page label, and when `item` is permitted also more, less and quantity. Search: drop-down and search field. State buttons (7) need `item` and `showStateButtons`; each saved state also gets its delete button (`:615-621`). Utility buttons: four time buttons need `TIME`, rain `RAIN`, heal `HEAL`, magnet `MAGNET`, creative `CREATIVE`, delete `DELETE` (`:624-649`).

### Config (`NEIClientConfig.java`)

Defaults, in `setDefaults:54-150` (each is written to `config/NEI.cfg` by the `saveConfig` at `:149`):
- `options.enable` true (`:64`); `options.hidden` false (`:71`); `options.cheatmode` 2 (`:72`, labels `:73-83`); `options.lockmode` -1 (`:84-87`); `options.utility actions` "delete, magnet" (`:88`); `options.layout style` 0 (`:102-113`); `options.edge-align buttons` false (`:114`); `options.show ids` 1 (`:115-126`, "ItemID's: Hidden/Auto/Shown"); `options.searchinventories` false (`:127`); `options.inworld tooltips` false (`:128-134`).
- `command.creative` "/gamemode {0} {1}" (`:135`); `command.give` "/give {0} {1} {2} {3}" (`:136-139`); `command.time` "/time set {0}" (`:140`); `command.rain` "/toggledownfall" (`:141`); `command.heal` "null" (`:142-145`).
- Key bindings: `setDefaultKeyBindings` (section 6). Block ID settings: `addBlockIDSettings`, not read.

Per world (`loadWorld:244-306`):
- The world's files are `saves/NEI/<world>/NEI.cfg` (`:249-254`) and `saves/NEI/<world>/NEI.dat` (`:255`). A server gets `remote/<ip>` (section 10).
- The world config gets `options.searchinventories` false (`:277`), removes the tag `saved` (`:278`), and sets false defaults for `magnetmode`, `creativeinv` and `disabled-<property>` for every `AllowedPropertyMap` name (`:279-284`; `setDefaultBoolean` not read).
- The world data has `search` "" (`:286-288`), `quantity` 0 (`:290-292`), and the creative inventory of 54 slots from `creativeitems` (`:294-301`). The search field and quantity text are set from these (`:304-305`).
- Before that, the first call runs `loadConfig:569-602` once: `loadSavedConfig`, then `ItemVisibilityHash`, `ItemInfo.load`, `GuiInfo.load`, `RecipeInfo.load`, `LayoutManager.load`, `NEIController.load`, `weakDependancy_Forge.load` when Forge is present. Then every class named `NEI*Config` that implements `IConfigureNEI` is found and its `loadConfig` runs (`:583-600`). Any NEI plug-in config is loaded this way.
- `saveConfig:604-618` writes `saveCompound` to `saveFile`.

Saved states (`saveState:525-557`, `loadState:491-523`):
- Seven compounds `save<n>` in `saveCompound`. The areas are the player's inventory (`:529`) and every `INEIGuiHandler`'s inventory areas (`:531-536`).
- Save stores each non-empty slot as `{Slot: byte, item}` under the area's tag, marks the state saved, and writes (`:538-556`).
- Load does nothing unless the state is saved (`:492`). For each area the save has (`:506`), it clears every slot of the area, then restores the saved slots that belong to it, reading `Slot` as an unsigned byte (`:507-519`).

### NEIController (`NEIController.java:13-199`)

- `load()` (`:22-24`) registers the controller as a slot-click handler. `load(avf)` (`:26-36`) runs for each screen: it makes a `FastTransferManger`, resets `deleteMode`, and registers the screen as an NEI handler when it implements the interface.
- `handleSlotClick` (`:44-103`), first match wins:
  1. Delete mode on a slot: shift-left deletes every item of that type, right-click takes one off (`decreaseSlotStack`), left deletes the slot (`:49-61`).
  2. Right-click on an output-type slot (`sq`) repeats the click 64 times (`:62-67`).
  3. Shift with a held stack on a slot that accepts it: the click, then `performMassTransfer`, unless the slot class is in `ItemInfo.fastTransferExemptions` (`:68-75`).
  4. Control with an item on the slot, and `item` permitted: `cheatItem(stack, button, 1)` (`:77-80`).
  5. Shift-left outside the window (-999): `throwAll` (`:82-85`).
  6. The game key `mc.y.K.d` held on a slot: shift-left moves the stack out and back with `throwAll`; any other click drops the stack with the button and puts it back (`:87-98`). The key's name is not in the read code.
- `afterSlotClick` (`:106-137`): remembers where a picked-up stack came from. With `item` and a server counterpart it hands infinite stacks to their handler on pick-up and on placement, and sets the server's slot to match.
- `updateUnlimitedItems` (`:139-166`), each tick with `item` and a server: infinite handlers refill the inventory, then any slot that changed is put back and resent with `setSlotContents`.
- `mouseScrolled` (`:168-182`): wheel up over a slot moves it to the other zone (`transferItem`), wheel down pulls from it (`retrieveItem`).
- `processCreativeCycling` (`:184-198`): with the creative inventory mode and Control held, a hotbar selection that wraps between 0 and 8 sends packet 14 (creative scroll, one step) and keeps the selection on its old slot.

### Fast transfer (`FastTransferManger.java:9-200`)

- Zones (`generateSlotMap:13-30`, `findConnectedSlots:32-45`): for a stack, every slot that accepts it starts a zone. Slots whose centres are within 18 px in x and in y join the zone. Each zone is sorted by position (`SlotPositionComparator`).
- `performMassTransfer:64-84`: with the cursor empty or holding the same type, it fills the destination zone, then clicks each source slot of that type until the destination refuses.
- `findShiftClickDestinationSlot:86-120`: simulates a shift-click on a copy of the container, restores it, and returns the first slot whose stack grew or was new. `restoreContainer` (`:132-138`) sends -999 afterwards to resync.
- `transferItem:140-150`: moves one item (`moveOneItem:161-165`: click source, right-click destination, click source back) when the source slot accepts its own stack, else the whole set (`moveOutputSet:152-159`).
- `retrieveItem:167-195`: pulls from the destination's own zone first, then from the zone of the shift destination, then from the others.

### Give and cheat (`NEIClientUtils.java:105-188`)

- `cheatItem:105-132` (needs `item`): mode -1 with left and shift gives an infinite stack from the first infinite handler that takes the item (`:107-118`). Right-click gives one (`:119-120`). Mode 1 with a stack below its max tops it up to max (`:121-122`). Otherwise the quantity setting, where 0 means a full stack (`:124-129`).
- `giveStack:142-188`: with a server counterpart and the item not infinite and not fitting the inventory, it fills the open GUI's slots through the `getItemSpawnSlot` handlers in steps of the max stack, then sends packet 1 with only the amount that fitted (`:146-175`). Otherwise packet 1 carries the whole stack (`:177`). Without a server, `command.give` runs once per max-stack chunk (`:179-187`).

### Sub-set drop-down (`SubSetRangeTag.java`, `DropDownFile.java`)

- The file is `config/NEISubset.cfg` (`DropDownFile:29`). Its comment gives the format (`:31-34`): `Parent.Name=[item],[item-item],[id::damage]`, with example `Blocks.Nether = [87-89],[112-115]`.
- Each row is 18 px (`slotheight`, `SubSetRangeTag:30`). Child subsets are named rows. Item ranges come after them as item icons.
- Drawing (`SubSetRangeTag.draw:382-459`, `DropDownFile.draw:266-302`): a 5 px scroll bar on the left when it scrolls. Child rows show the name centred. Plain mode uses black (-16777216), or -12578808 under the pointer. Textured mode uses the button texture, index 0 or 1, and text colour -2039584 for state 2 or -6250336. A state-1 row is tinted 0.65 grey (`:399-408`).
- Item rows (`:420-456`): 16 px icon at x = row x + slotwidth / 2 - 8, y + 1. Background green (-16764928) when visible, red (-13631488) when hidden (`vishash.isItemHidden`), or texture 1 or 0. A hovered icon sets the drop-down's hover item (`:440-442`).
- Clicks (`SubSetRangeTag.click:240-290`, `DropDownFile.click:161-206`): clicks outside the tag go to the children first. A left click on the 5 px scroll bar jumps by a page or starts a drag. Elsewhere in the row column, the row is clicked (`slotClicked`, body not read). A second left click on the same row within 500 ms is a double click.
- Difference: the drop-down's scroll test is `mousex <= x + bar` (`DropDownFile:177`), the sub-set's is `<` (`SubSetRangeTag:260`). The sub-set also sets `LayoutManager.dropDown.canChangeMouseOver = false` when the thumb is grabbed (`:273`); the drop-down does not (`DropDownFile:186-190`).

### Settings screens (`GuiNEISettings.java:7-131`, `GuiNEIOptions.java:3-49`)

- Option grid (`GuiNEISettings.A_:18-28`): one `GuiOptionButton` per option in registration order, two columns at x = width / 2 - 155 + (i % 2) * 160, y = height / 6 + 24 * (i / 2). Registration in `setDefaults`: 0 `options.enable` (`:65`), 1 `options.cheatmode` (`:73`), 2 `options.layout style` (`:103`), 3 `options.show ids` (`:116`), 4 `options.inworld tooltips` (`:129`). Options flagged global-only are skipped in world mode. No `setGlobalOnly` call is in the read code. Other mods can add options.
- Id 202, "NEI Global Options" or "NEI World Options", 100 by 20 at (width / 2 - 50, height / 6 - 30) (`:25`). It flips `global` and reopens the screen (`:57-65`).
- Id 201, "Controls", at (width / 2 - 100, height / 6 + 145) (`:26`). `GuiNEIOptions.A_` adds "Done" (id 200) at (width / 2 - 100, height / 6 + 168) (`GuiNEIOptions:11`), then `addBackButton` adds id 201 again at the same place, labelled by `getBackButtonName` = "Controls" (`GuiNEIOptions:18-20`, `GuiNEISettings:47-48`). **Surprise:** two buttons share id 201 at the same spot.
- Option clicks (`GuiNEISettings.actionPerformed:57-78`): in world mode a left click on an option with no override copies the global value into the world (`copyWorldSetting`); a right click on a world-specific option removes the override (`removeWorldSetting`); a left click on an overridden option runs `onClick` for the world. In global mode a left click runs `onClick` (the cycle or the toggle); a right click does nothing. Labels refresh after every click (`updateButtonNames:31-44`).
- `NEIOption.onClick` (`:113-115`) toggles a boolean by default. Done (200) and Escape return to the parent screen and refresh it (`GuiNEIOptions:26-43`).

### Server: magnet and per-player save (`ServerHandler.java:14-147`, `PlayerSave.java:10-119`)

- Ticks (`ServerHandler.tickStart:24-44`): on a world tick, advance the disabled-property timers and stop rain while the dimension's `rain` property is disabled (`:54-59`). On world load, load `NEIServerConfig`. On each player tick: magnet, then the op check, then `save.save()`.
- Login loads the player's save; logout unloads it; login, dimension change and respawn send the "has server side" packet (`:131-146`). The op check resends it when op status changes (`:46-52`).
- Magnet (`updateMagneticPlayer:61-118`): when the player's magnet flag is on and the player's field `L` is false (name not in the outline), items in a box 16 blocks wide, 8 high, around the player (`D.b(16, 8, 16)`, `:70`) are pulled. Only items with pick-up delay `b <= 0` that fit the inventory count. The first sight of an item sends packet 13 to the client (`sendAddMagneticItemTo`, `:71-74`). Sideways pull is 0.05 per tick and vertical is 0.07; each velocity component is capped at 0.5 per tick (`:65-67`, `:95-109`). Within 1.0 block sideways the item is picked up (`item.c_(player)`, `:82-84`). These are the same numbers as the client magnet in section 10.
- `PlayerSave`: a file `<username>.dat` in the save directory (`:22`). Fields: `magnetmode` and `creativeinv` booleans, and `creativeitems`, a list of up to 54 stacks keyed by a `Slot` byte (`:50-58`, `:96-110`). `wasOp` is taken at construction (`:21`). Setters mark the save dirty (`:69-77`). `save()` writes only when dirty; the creative inventory is rewritten only when its own flag is set (`:79-94`).

### Overlays (`WorldOverlayRenderer.java:9-162`)

- Hook `onWorldRenderLast:10-18`: translates to world coordinates, then draws chunk bounds, then the mob spawn overlay. Lines are 1.5 wide, drawn as GL lines, with blending on and lighting and texturing off.
- Mob spawn overlay (`moboverlay`, F7 by default; `renderMobSpawnOverlay:20-63`): x and z from -16 to +16 blocks around the player. y runs from player y - 16 to + 16, with the centre clamped to [16, height - 16] (`:30-36`). A block is marked when the spawn check `yp.a(me.a, world, x, y, z)` passes, its light `chunk.a(yo.b, x & 15, y, z & 15)` is under 8 (`:40`), and the 0.6 by 1.8 box above it is clear of blocks and entities (`:41-47`). A marked block gets a red X on its floor, colour (1, 0, 0, 1) at y + 0.001 (`:28`, `:48-51`). The names `me.a`, `yo.b` and `yp.a` are not read.
- Chunk bounds (`chunkoverlay`, F9 by default; `renderChunkBounds:65-161`): for chunks at offsets -4 to +4 in x and z (9 by 9), the corner edges run upward over a 128-block column centred on the player's y, clamped to [0, height] (`:74-91`). Colour (0.9, 0, 0, alpha) with alpha = 1.5 ^ -(cx^2 + cz^2) (`:93-94`). Each chunk draws only the edges on its outer corners (`:95-113`).
- Mode 2 (`chunkOverlay == 2`, `:115-151`) adds a green (0, 0.9, 0, 0.4) block grid in the player's own chunk: a 32-block column, with a square at each block level and vertical lines every block.

### Recipe slot positions (`TemplateRecipeHandler.java`, `ShapedRecipeHandler.java`, `FurnaceRecipeHandler.java`)

- Background (`TemplateRecipeHandler.drawBackground:138-142`): texture region (5, 11), 166 by 65, drawn at (0, 0) of the recipe view. `drawForeground:145-150` turns lighting off and calls `drawExtras`.
- Progress bars (`drawProgressBar:69-93`): direction 0 fills left to right, 1 top to bottom, 2 right to left, 3 bottom to top. Directions 4 to 7 use the same fills with the completion reversed. The fill is completion times the bar length. The tick form uses `cycleticks % ticks` (`:69-70`).
- Shaped crafting: the transfer rect is (84, 23, 24, 18) for "crafting" (`ShapedRecipeHandler:12-14`). The result sits at (119, 24) (`:111`, `:117`). Ingredients sit in a grid at x = 25 + 18 * col, y = 6 + 18 * row, max size 1 (`:126-127`). Ingredients cycle every 20 ticks (`:151-153`).
- Furnace: transfer rects are fuel (50, 23, 18, 18) and smelting (74, 23, 24, 18) (`FurnaceRecipeHandler:25-28`). The smelting input sits at (51, 6), the result at (111, 24), and the fuel at (51, 42) (`:239`, `:250-251`). The flame is a 14 by 14 bar at (51, 25) from texture (176, 0), direction 7, over 48 ticks (`:162`). The arrow is 24 by 16 at (74, 23) from (176, 14), direction 0, over 48 ticks (`:163`). The fuel shown cycles through `afuels` every 48 ticks (`SmeltingPair.getOtherStack:278-280`). The texture name comes from `getGuiTexture`, not read.
- Not read: shapeless layout, `isRecipe2x2`, fuel rows, brewing.

### Corrections to earlier sections

- Section 5 says shift-left gives an infinite stack. In the read code that branch needs `mode == -1` (`cheatItem:107`). The only caller read, `NEIController:78`, passes mode 1, which is Control-click here, and it tops up to max (`:121-122`). Right-click gives one. Shift-left has no caller in the read code.
- Section 5 says the give path was read only at method level. It is read now (see Give and cheat).
- Section 10 lists `LayoutManager.init` and `layout` as second-pass reads. `updateWidgetVisiblities`, `getStateTip` and `getTimeTip` are read now (Layout geometry).
- Section 10 says the magnet numbers are the client's. The server side (`ServerHandler:65-67`) uses the same numbers and is the authority on remote servers.


## Open questions

- Licence of the mod (section 1): not in the source or the archive; a person must check it before the port takes more than behaviour.
- Tekkit's Bukkit build (`NotEnoughItems-Bukkit 1.2.2.3r3`) may differ from the client Java read here; compare its command and permission code when a Tekkit part is written.
- The Forge version annotation (`Packager`) was not read; the exact version number is missing from section 1.
- Which permission the port uses for packets 21 and 22 (`enchant` or `creative`, section 8).
- Key codes in section 6 are from memory of LWJGL 2; the Java gives only numbers. Confirm against the LWJGL 2 jar (section 10).
- Horizon has no key-binding registry and no client send call for custom payloads in the hook directory (section 11). The port needs either a hook or a horizon follow-up: `horizon: key binding registry`, `horizon: client custom payload send`.
- The creative inventory screen has no hook and the menu-slots capability refuses it (section 11): a `horizon:` follow-up if the port needs the creative screen.

## Not read yet

Still unread, outline or name only:
- `LayoutManager` bodies: `mouseScrolled`, `handleDisabledButtonPress`, `setPropertyDisabled`, `guiTick`, `handleTooltip*`, `refresh`, `load(avf)`, `LayoutManager.timeZones` names; `LayoutStyleTMIOld`; `LayoutStyleDefault.layout` after line 64.
- `NEIClientConfig`: `loadSavedConfig`, `saveLocalConfig`, `setDefaultBoolean`, `addBlockIDSettings`, and the `saveFile` path (`:42`).
- `FastTransferManger:201-300` (`clickSlot`, `throwAll`, `fillZoneWithHeldItem`, the body of `retrieveItemFromZone`, `SlotPositionComparator`).
- `NEIClientUtils` lines 1 to 104, 133 to 141 and 189 onward (`deleteItemsOfType`, `decreaseSlotStack`, `deleteSlotStack`, `setSlotContents`, `sendCommand`); `InfiniteStackSizeHandler`, `InfiniteToolHandler`; the callers of `cheatItem` with mode -1 (none in the read code).
- `NEIServerConfig.forPlayer` and `loadPlayer` (where the player files live), `isPlayerInList` tail, `NEISPH.setInventorySlot`, `NEISPH.handleMobSpawnerID`, `NEISPH.handlePropertyChange`, `NEISPH.processCreativeInv`; the player field `L` (`ServerHandler:62`).
- `SubSetRangeTag` bodies `slotClicked`, `updateState`, `isItemInRange`, `getColourFromState`, `drawScrollBar`, `recalcSize`, `position`, `save`; `DropDownFile` bodies `updateMouseOver`, `slotClicked`, `position`, `recalcSize`; `DropDownWidget` bodies except the constructor; `ItemRange`, `MultiItemRange`, `ItemVisibilityHash`, `ItemHash`, `ItemInfo`.
- `GuiNEIControls`, `GuiNEIBlockIDs`, `GuiOptionButton` (size), `GuiNEIButton`, `Button`, `TextField`, `Widget`.
- `ContainerEnchantmentModifier`: `toggleSlotEnchantment`, `addEnchantment`, `removeEnchantment`, `drawSlots`, `drawScrollBar`, `processScrollMouse`; `EnchantmentInputHandler`.
- `GuiExtendedCreativeInv`, `ExtendedCreativeInv`, `ContainerCreativeInv`, `ItemMobSpawner` (rest), `SpawnerRenderer`, `HUDAugmenter`.
- `NEIInventoryHandler`, `NEIDummySlotHandler`, `NEIChestGuiHandler`, `NEICreativeGuiHandler`, `InfiniteStackSizeHandler`, `InfiniteToolHandler`.
- Recipe handlers: `ShapelessRecipeHandler` layout (`stackorder`, `loadCraftingRecipes`), `ShapedRecipeHandler.isRecipe2x2`, `FuelRecipeHandler` fuel rows, `BrewingRecipeHandler` drawing and `drawExtras`, `FireworkRecipeHandler` (rest), `TemplateRecipeHandler` (`transferRect`, `keyTyped`, `mouseClicked`, `RecipeTransferRectHandler`, `getOverlayRenderer`), `weakDependancy_Forge`, `ContainerRecipe`, `RecipeInfo`, `IRecipeHandler` contract.
- `API` (25 methods), `ItemInfo` (16 methods), `NEICompatibility`, `Packager` (version).
- Engine hooks named but not read: `render_level_stage`, `register_hud_elements`, `screen_init_pre`, `container_click`, `player_inventory_ops`, `client_click_input`, `menu_button`, `menu_screen`; the menu-slots capability beyond its note in section 8.
- `AllowedPropertyMap`, `EnchantmentHash`, `ItemQuantityField`, `Label`, `Image`, `UnusedBlock`, `SlotBlockArmor`, `InventoryCraftingDummy`, `OffsetPositioner`, `PositionedStack`, `TaggedInventoryArea`, `LayoutStyleTMIOld`.
- `TMIUninstaller`, `asm/*`, `avf`-based base classes (`avf` is the GUI base, 29 methods, `avf.java:12-518`).
- Obfuscated names: `up`, `ur`, `avf`, `sr`, `qx`, `yc`, `me`, `yo`, `yp`, `wq`, `wp`, `rq` are kept as written; map them when porting.
