### Lexicon (tome), study and transmute screens, ore lists, pickup, integrations

Source: `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118`. Textures from `assets/agrarian/mods/ThermalFoundation-[1.7.10]1.2.6-118.jar`. Values marked NOT READ were not in the decompiled set or were not reached.

- **Item: the Lexicon** (`cofh\thermalfoundation\item\ItemLexicon.java`). Stack size 1, max damage 1 (not stackable, no durability bar). Creative tab common. Item texture `assets/thermalfoundation/textures/items/tome/Lexicon.png`, 16x16. Two states from NBT boolean `Empowered`: normal and empowered. Creative lists only the normal state. Names: `item.thermalfoundation.tome.lexicon` and `...lexicon.empowered`.
- **Opening a screen** (`func_77659_a`, right-click use). Ignored for fake players. Opens only on the server and only when the sorted ore-name list is non-empty. Normal state opens the Study screen (GUI id 1). Empowered opens the Transmute screen (GUI id 2). Sneak is not checked by the item: sneak only changes the tooltip.
- **Empower toggle**: key binding `KeyBindingEmpower` (CoFHCore). Default key: keyboard code 47 (V), set in CoFHCore's client proxy (`ProxyClient#KEYBINDING_EMPOWER`, label `key.cofh.empower` = "Empower/Quell Item"). It is a toggle, not a hold: the client side checks that the player holds an empowerable item, then the server flips that held item's state and calls `onStateChange` (`KeyBindingEmpower#keyPressServer`). Works with the key on the server side, so no client mod is needed for the toggle. On toggle `onStateChange` plays `ambient.weather.thunder` (volume 0.4, pitch 1.0) when empowered, `random.orb` (0.2, 0.6) when normal.
- **Tooltip** (`func_77624_a`): with shift held, shows one info line (`info.thermalfoundation.tome.lexicon.1`), then a state line (`.2` normal / `.4` empowered) and a press line with the key name and `.3` / `.5`. Without shift, only the "hold shift for details" line.
- **Empowered effects**: while empowered, the item stamps the player's entity data key `cofh.LexiconUpdate` with the world time each tick, both when held (`func_77663_a`) and when worn on the belt (`onWornTick`). Pickup conversion (below) reads that stamp.
- **Bauble**: IBauble, slot type BELT, can equip and unequip always, no equip effects.
- **Item inventory**: `getSizeInventory` returns 3. Storage: the three slots are saved into the stack's own NBT whenever they change (`InventoryContainerItemWrapper#func_70296_d`), so they persist with the item. Close: nothing is dropped. The base container (`ContainerInventoryItem#func_75145_c`, run on each interaction check, not only on close) clears the player's cursor stack if the held lexicon was swapped out while the wrapper is dirty. That loses the cursor item: our rule is to return it to the player instead.
- **Entity**: `hasCustomEntity` and `createEntity` make a secure item (SecurityHelper) invulnerable and never-despawning. Plain lexicons use the default entity.
- **Icon**: registered as `thermalfoundation:` + item sub-path + `Lexicon` title-cased.

- **Screen GUI ids** (`GuiHandler`): TILE_ID 0, LEXICON_STUDY_ID 1, LEXICON_TRANSMUTE_ID 2. Both sides build the container and GUI for ids 1 and 2. Which held stack is passed into the container: the item's own stack (per constructor); reading details NOT READ.

- **Study screen** (`GuiLexiconStudy` + `ContainerLexiconStudy`)
  - Background `thermalfoundation:textures/gui/LexiconStudy.png`, PNG 256x256. Screen size 206 x 204. Title `gui.thermalfoundation.lexicon.study`, drawn centred at y 16 (colour 14531357). Vanilla title and inventory drawing are off. Info tab at offset (12, 10) with two text lines `tab.thermalfoundation.lexicon.study.0` and `.1`.
  - Slot 0 (`SlotLocked`) at (95, 33): shows the selected ore's stack. Cannot be taken from or placed into. Holds no real item.
  - Player inventory: main 3x9 and hotbar are placed at a vertical offset of 84. Horizontal origin 8 (`ContainerBase` default, not overridden here). Main slot at x = 8 + 18 × column, y = 84 + 18 × row; hotbar at y = 84 + 58 = 142, same x grid.
  - Button Prev ore `PrevOre` at (57, 31), 20x20. Button Next ore `NextOre` at (129, 31), 20x20. Both cycle through the stacks of the current ore name (container `prevOre`/`nextOre`), enabled only when there is more than one stack. Tooltips `prevEntry`, `nextEntry`, or `singleEntry` when disabled.
  - Button Set preferred `SetPreferred` at (78, 59), 20x20. Enabled when slot 0 holds a valid ore stack. Tooltip `setPreference`.
  - Button Clear preferred `ClearPreferred` at (108, 59), 20x20. Enabled when the player has a stored preference for the name. Tooltip `clearPreference`.
  - Button sprites on the same sheet: Prev and Set use column u 206, Next and Clear use u 226. Normal row v 0 (prev/next) or v 60 (set/clear), hover +20 px, pressed +40 px.
  - Search box (text field) at (42, 87), size 124x10, placeholder `info.thermalfoundation.lexicon.search` drawn centred at y 88 when empty and unfocused.
  - Ore list (list box) at (22, 104), size 162x84, border ARGB (120,120,120,0), background (0,0,0,48). Lists every ore name from the sorted list (filtered by the search text, case-insensitive). Selecting a name sends its name to the server, which loads the stored preference or the first stack.
  - Vertical slider at (184, 105), width 8, height 82, range = list count minus 8.
  - Closing the screen: returns nothing (the container has no close hook and no item moves). The base close does not drop or return the study's own slots; the only item the screen holds is the lexicon, which stays in the player's hand.
  - Shift-click in this container returns nothing (no transfer).
  - Server actions (packet byte): 0 prev stack, 1 next stack, 2 set preferred, 3 clear preferred, 4 select name (with the name as string). Server answers with synced selection indices.

- **Transmute screen** (`GuiLexiconTransmute` + `ContainerLexiconTransmute`)
  - Background `thermalfoundation:textures/gui/LexiconTransmute.png`, PNG 256x256. Screen size 206 x 204. Title `gui.thermalfoundation.lexicon.transmute` at y 16. Current target name drawn centred at y 88 in white (hidden when no name is set, which is "Unknown"). Info tab offset (12, 10), lines `.transmute.0` and `.1`.
  - Input slot (slot 0, `SlotValidated`) at (59, 61): accepts only items that have an ore-dictionary name.
  - Output slot (slot 1, `SlotRemoveOnly`) at (131, 61): players can take from it but cannot insert.
  - Target display (slot 2, `SlotLocked`) at (95, 33): shows the chosen target stack, cannot be taken or placed into.
  - Player inventory 3x9 at (23, 114), 18 px spacing. Hotbar at (23, 172). The held item's hotbar slot is view-only.
  - Button Prev ore `PrevOre` at (57, 31), 20x20. Button Next ore `NextOre` at (129, 31), 20x20. Enabled when the target ore name has more than one stack (`hasMultipleOres`).
  - Button Prev name `PrevName` at (20, 81), 20x20. Button Next name `NextName` at (166, 81), 20x20. Enabled when the input has more than one ore name (`hasMultipleNames`).
  - Button Transmute `Transmute` at (83, 59), 40x20 (sprite v 60/80/100 at u 206). Enabled when `canTransmute` is true. Tooltip localized.
  - Sprite sheet sprite positions as for the study screen (Prev u 206, Next u 226).
  - Transmute rule (`canTransmute`): slot 0 has a valid ore stack; the target (slot 2) is a valid ore stack; target differs from input in item and metadata; input and target share an ore name (`equivalentOres` is false otherwise, so the target is not offered); slot 1 is empty, or holds the same item as the target and has room.
  - Transmute action (`doTransmute`): the input count moves 1:1 to the target item. If slot 1 is empty, slot 1 gets the target item with the input count and the input empties. If it fits, it merges. If it overflows the max stack, slot 1 fills to max and the rest stays in the input slot.
  - Target choice: after an input is placed, the name list is every ore name of the input. First name and first stack are selected. Changing name or stack cycles the lists; the stack index is kept modulo the new list size when the list changes.
  - Closing: slot 0 (input) is returned to the player's inventory first; if that fails it is dropped at the player. Slot 1 (output) is not returned by this class: the inventory close hooks are empty. Read: the base container does not return it either, so the original loses slot 1's items on close. Decided (classic-bug-policy, items are never lost): slot 1 goes back to the player too, inventory first, then dropped at the player.
  - Shift-click (`func_82846_b`): from the player inventory, moves into the input slot only if it is a valid ore item. From input or output, moves into the player inventory. Other slots are not used.
  - Server actions: 0 prev stack, 1 next stack, 2 prev name, 3 next name, 4 transmute.

- **What may be transmuted** (`LexiconManager`, `cofh\thermalfoundation\util\LexiconManager.java`)
  - Config category `Lexicon` in the Thermal Foundation config: `UseWhiteList` (default true, whitelist mode when true), `GenerateDefaultList` (true), `AlwaysGenerateList` (false), `LogEntries` (false).
  - List file: `config/cofh/thermalfoundation/lexicon-whitelist.cfg` in whitelist mode, `lexicon-blacklist.cfg` in blacklist mode (path under CoFHProps.configDir).
  - Default list (written when missing, or every load if `AlwaysGenerateList`): whitelist gets every ore-dictionary name that counts as a safe ore type, except names containing `blockCloth` or `blockGlass`. Blacklist gets every name that is not a safe ore type, plus names containing `blockCloth` or `blockGlass`. Names are sorted, one per line.
  - File reading: a line with no colon adds a whole ore name to the list (for both modes). Lines with a colon (item:meta) are ignored.
  - Ore prefixes that count as "safe ore type" (`ComparableItemStackSafe.safeOreType`, CoFHCore): a name is safe when it starts with `block`, `ore`, `dust`, `ingot` or `nugget` (case-sensitive). Every other name, such as `log`, is not safe.
  - Runtime blacklist entries (exact item stacks, wildcard meta 32767 is always excluded): added by IMC messages from other mods, keys `AddLexiconBlacklistEntry` and `RemoveLexiconBlacklistEntry`, NBT compound `entry` holding the stack. Not saved to file.
  - Validity of a stack (`validOre`): not in the runtime blacklist, meta not 32767, has an ore name, and (whitelist mode) the name is in the list, or (blacklist mode) the name is not in the list.
  - Ore list for the screens (`sortedNames`): all names passing the list test that have at least one registered ore stack, sorted, built at load complete.

- **Preferred stack per name**: stored in the player's entity data, compound `cofh.Lexicon`, one key per ore name, value = the stack's NBT. Set by Set preferred (stores the stack in slot 0); cleared by Clear preferred (removes the key). Read back only when the stored stack still matches the ore name; otherwise the first stack of the ore list is used. Not per-world; per player (the data lives on the player entity; persistence across death NOT READ).

- **Pickup conversion** (`EventHandlerLexicon`, `cofh\thermalfoundation\util\EventHandlerLexicon.java`, Forge pickup event at HIGHEST priority)
  - Conditions: the picked stack is a valid ore (per `validOre`), and the player's `cofh.LexiconUpdate` stamp is no more than 20 ticks old (empowered lexicon held or worn in the last second).
  - Action: the pickup is denied. The preferred stack for its ore name (or first ore stack) is taken, with the same count.
  - If the inventory takes all of it: the world item is removed, and some achievements are granted for log, log2 and three item types (names NOT READ).
  - If the inventory takes only part, or none: the remainder stays on the ground as the original item with the remaining count.

- **Items left in the screen at close**: transmute input goes back to the player (see Transmute close). Transmute output: not returned (flagged). Study: nothing to return.

- **Integrations**
  - **Tinker's Construct plugin** (`cofh\thermalfoundation\plugins\tconstruct\TConstructPlugin.java`, `initialize`). Sends IMC messages. Smeltery fuel: fluid `pyrotheum`, temperature 4000, burn duration 240. Six materials plus one electrum. Each has `addMaterial`, `addPartCastingMaterial` (fluid `<name>.molten`), and `addMaterialItem` (the ingot, value 2). Config category `Plugins.TConstruct.Material.<Name>` holds `Id`, `Durability`, `MiningSpeed`, `HarvestLevel`, `Attack` (each read from config with the defaults below). Stats not from config are fixed.
    - Silver: id 1023, durability 80, mining 1200, harvest 2, attack 3, handle 1.3, bow speed 4.2, draw 40, mass 2.5, fragility 0.7, style AQUA, colour -2494741.
    - Lead: id 1022, durability 250, mining 900, harvest 1, attack 2, handle 1.1, stonebound 1, bow speed 2.2, draw 30, mass 6.0, fragility 0.9, style DARK_PURPLE, colour -9207641.
    - Nickel: id 1021, durability 750, mining 1100, harvest 2, attack 2, handle 1.35, reinforced 1, bow speed 4.6, draw 50, mass 3.0, fragility 0.6, style YELLOW, colour -34.
    - Platinum: id 1024, durability 1050, mining 1400, harvest 4, attack 5, handle 1.5, reinforced 2, bow speed 5.7, draw 60, mass 5.4, fragility 0.4, style AQUA, colour -9444883.
    - Invar: id 1020, durability 450, mining 700, harvest 2, attack 2, handle 1.4, reinforced 1, bow speed 4.7, draw 47, mass 3.0, fragility 0.7, style GRAY, colour -2301474.
    - Electrum: id 1025. Config `Durability`, `MiningSpeed`, `HarvestLevel`, `Attack` are read but then overwritten with fixed 90, 1700, 1 and 2. So config values are ignored for electrum (durability 90, mining 1700, harvest 1, attack 2). Handle 1.4, reinforced 1, stonebound 1, bow speed 3.7, draw 37, mass 5.0, fragility 0.7, style YELLOW, colour -1121963.
    - Mods: `mods/tconstruct`.
  - **Thaumcraft plugin** (`ThaumcraftPlugin`): sends aspects for dusts, ingots, nuggets (no lexicon code). Mods: `mods/thaumrust_4`. Lexicon: no effect.
  - **Minefactory Reloaded plugin** (`MFRPlugin`): straw recipes with flags per fluid (redstone, glowstone, ender, pyrotheum, cryotheum, aerotheum, petrotheum, coal) and ender range 16384. Lexicon: none. Mods: minefactory_reloaded (not made). Detail of recipes NOT READ.
  - **EE3 plugin** (`EE3Plugin`): pre-assigned energy values (copper 128, tin 192, nickel 1024, lead 512, silver 512, platinum 16384, mithril ingot 16384, blizz rod 1536) and three recipes: signalum dust ×4 from 3 copper dust, 1 silver dust and 1000 redstone fluid; lumium dust ×4 from 3 tin dust, 1 silver dust and 1000 glowstone fluid; enderium dust ×4 from 2 tin dust, 1 silver dust, 1 platinum dust and 1000 ender fluid. Lexicon: none. Mods: `mods/equivalent_rust_2`.
  - **IMC handler** (`IMCHandler`): the lexicon blacklist entries above. Any mod may send them; no mod in our list is known to send them (NOT READ for other mods).
