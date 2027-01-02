Thaumcraft 3, part other3: what the other parts left. Research progress and who knows what, the book's texts, aspects worked out from recipes, the network messages, chunk regeneration, sounds, the recipes of blocks and of other mods' metals. The mod has no key bindings (only the space bar on the deferred carpet), no commands, no achievements (`Config#initAchievements` is empty).

### Research notes progress

`ResearchManager`, `ResearchNoteData`. A note holds the research key, its aspects, a progress count per aspect and 64 "failed" counts per aspect id. Total progress is the sum of the counts over the sum of the research's amounts; an aspect's is its count over its amount. A note whose aspects no longer match the research is rebuilt, keeping the counts of the aspects still there.
- Matching (table without notes): of the researches that are not stub, alternate, lost or finished and whose requirements are met, the one sharing the most of the five offered aspects; the first on a tie, none at 0.
- Lost research: notes without data (crafted from nine knowledge fragments) become, at the first press, a random research flagged lost, not finished, requirements met. When there is none, the slot turns into 7 to 9 knowledge fragments.
- Table press: each offered aspect the research does not have adds round((2 + random(loss chance)) / 10) to its failed count, up to 100. Each aspect it has gets 1 + amount / 2 tries (whole division), each at the success chance, times 0.9 after every success; a success adds 1, never above the research's amount.
- Experimental (crucible): per aspect one try, success when random(100) <= chance; +1, and the chance becomes chance x 0.9, rounded down.
- A new note in the pack needs scribing tools with uses left (one use) and one paper; a note for the same research already in the pack is used instead.

### Who knows which research

`ResearchManager:358-468`, `PacketHandler:681-710`. Kept per player and through death. At login the 18 auto-unlocked entries are added and the whole list goes to that player only; finishing one sends its key, which also queues the popup.
- An unknown key counts as finished. The requirements are all parents and all hidden parents.
- Finishing one already known does nothing. The achievement check that switched research off (`foundIMP`) is left out.

### Crucible crafting with the wand

`ThaumcraftCraftingManager:138-224`, `ResearchManager#isCrucibleCreationSuccessful`. Of the recipes that match the crucible, the one with the most different aspects; the first on a tie. It repeats while it matches: the output count and the vis cost (5 each) grow with every round.
- Research finished: always succeeds. Requirements missing: nothing is made. Otherwise it is an experiment: find or make notes for it ("Your discover something, but you can't record your findings!" when that fails), progress them at base_exp_chance (33) + the square root of output count x 8, rounded down. On progress: "You've learned something new!", and the item is made with a chance equal to the notes' total progress; at 100% the notes become a Discovery. Without progress no item.
- Whatever happens, the aspects of the recipe are used and the rest spills.

### Aspects worked out from recipes

`ThaumcraftCraftingManager:386-1028`. An item: its own entry, else its any-damage entry, else from recipes; the result is remembered. Items already being looked at give nothing, and the search stops at 100 items. The kinds are tried in this order; the first that gives something wins:
1. Crucible: Magic round(cost / 10), and each aspect / output count, whole division.
2. Arcane: ingredients, plus Magic round(cost / 10 / output count). Of several recipes the one with the largest sum of ingredient aspects, the last on a tie.
3. Infusion: the same, plus the recipe's own aspects, round(amount / output count). The kind that tests NBT gives nothing.
4. Crafting: the ingredients only; the recipe with the smallest sum above 0. For a tag the first item with aspects.
- An ingredient aspect counts as amount x number / output count; at 0.5 or less it is dropped, else max(round(0.8 x that), 1). Aspects the ingredient's container item (bucket) also has are left out. Smelting is not used.
- The filled jar adds its essentia. A potion adds Water 1, Destruction 2 when it is thrown, and per effect Magic 2 x level and 3 x level of: speed Motion, slowness Trap, haste Tool, mining fatigue Trap, strength Weapon, healing Heal, harming Death, jump boost Flight, nausea Eldritch, regeneration Heal, resistance Armor, water breathing Wind, invisibility Vision, blindness Dark, night vision Vision, hunger Death, weakness Death, poison Poison; fire resistance Armor 1 x level and Fire 2 x level.
- The list keeps five aspects (Aspects of items).

**Corrected from the Java (2026-12-27, second round):** Joined by the larger amount of each aspect (ObjectTags#merge), not added (ThaumcraftCraftingManager:407-598).

### Bonus aspects of gear

`ThaumcraftCraftingManager#getBonusTags`, added for one stack in the crucible, the research table and the hover display. Armour: Armor its points + 1. Sword: Weapon damage x 2 - 4. Bow: Weapon 6, Flight 2. Tools: Tool (harvest level + 1) x 2. Two other damageable tools (`vi`, `uo`: take shears and hoes, unconfirmed) Tool 1, 2, 4 or 8 up to wood, stone or gold, iron, and above.
- Each enchantment, at 2 x level: respiration Wind, aqua affinity Water, bane of arthropods Insect, efficiency Tool, feather falling Flight, fire aspect Fire, flame Fire, fortune Valuable, infinity Craft, knockback Wind, looting Valuable, power Weapon, protection Armor, punch Wind, sharpness Weapon, silk touch Exchange, smite Destruction, unbreaking Rock, Charging Exchange, Frugal Control, Haste Motion, Potency Power, Wand Fortune Valuable. At 1 x level each: blast protection Armor and Destruction, fire protection Armor and Fire, projectile protection Armor and Flight, thorns Weapon and Plant, Repair Craft and Tool. Then Magic 2 x the sum of all levels. Books count their stored enchantments.

**Corrected from the Java (2026-12-27):** Merged, the larger amount kept, not added: Sharpness V on an iron sword gives Weapon 10, not 18. Potions too (ThaumcraftCraftingManager:417-598).

### Aspect icon

`UtilsFX#drawTag`: 16x16 on screen from a 32x32 cell of `ss_tags_1.png` (`ss_tags_2.png` for the grey form, at most 0.8 opaque), column id % 8, row id / 8, tinted with the aspect's colour. Optional backing 18x18, colour 0xAA000000. An amount above 1 in half-size white text with a black outline at the bottom right; a bonus above 0 at the top left over a sparkle from `particles.png` (row 3, 32 frames, one a tick).

### Network messages

`PacketHandler`, channels TC (from the server) and TCF (from the client). Packets 0-12 and 14-16 are block entity state: the engine's block entity sync does that. Of our own:

| Original | Message | To |
|---|---|---|
| 13 | bore dig (be1-bore-dig) | within 96 blocks |
| 20, 21, 22 | node, transfer, deletion (o2-aura-sync) | Aura node sync and drawing |
| 41 | wisp zap: source and target | within 64 blocks |
| 60 | block sparkle: position, colour (0 wand structures, 3 trade wand) | within 64 blocks |
| 61 | block bubbles: position, colour, on the four sides (Axe of the Stream) | within 64 blocks |
| 100, 101 | research finished (popup); all finished | that player |
| 110 | server config | that player at login |
| 30, 40 | space bar, carpet mount | deferred with the carpet |

Server config: allow_cheat_sheet, allow_warded_stone, the four table chances and base_exp_chance. The client uses these while connected and its own again afterwards.

### Chunk regeneration

`EventHandler:176-191`, `WorldTicker:44-70`. Every saved chunk is marked with regen_key. A loaded chunk without the current mark is queued when any of the six World_Regeneration switches is on; 10 chunks a dimension a tick are worked off with the chunk's own world generation seed, running only the steps whose switch is on, then marked. Changing regen_key does old chunks again.
- `ThaumcraftWorldGenerator:126-222`. Trees switch: silverwood, greatwood, cinderpearl; the others: structures, aura, cinnabar, amber, infused stone. In the Nether only the aura step.
- The engine places a feature in a loaded chunk: `level.place_feature` (configured, one position) or `level.place_placed_feature`, server only, with the 3x3 chunks around it loaded. The second refuses a `minecraft:biome` filter and rolls with the level's random, so the first is used, at positions rolled from the chunk's seed.

**Corrected from the Java (2026-12-27):** Decided: a chunk that is queued keeps its old mark until its steps are done. The original marks every chunk it saves, so one saved while queued is skipped (EventHandler:96-100).

### Sounds

`EventHandler#loadingSounds`: 53 ogg files in `thaumcraft/sound/`, 26 sounds; numbered files are picked at random: spill, bubble (4), golemwood (3), golemstone (3), golemiron (3), golemironshoot, jar (4), key, doorfail, page (2), learn, brain (4), crystal, wispdead, wisplive (3), wand (3), wandfail, rumble, ice (3), shock (2), fireloop, zap (2), dw, swing (2), wind (2), tool (2).

### Warded objects destroy ender pearls

`EventHandler#entitySpawns`: an ender pearl that appears within 5 blocks each way of an owned block vanishes; its thrower reads, in dark purple italics, "The magic of a nearby warded object destroys the ender pearl." `EventHandler#playerInteract`: using anything on an iron guardian owned by someone else is refused with "You are not my Master!".

### Research texts and pages

`research.xml`: 85 projects (one per entry), each with a name, popup text, long text and pages, 213 in all, of kind text, crucible, crafting, arcanecrafting, infusioncrafting or compoundcrafting; a recipe page names a recipe key. `ResearchList.craftingRecipesForResearch` maps that key to a recipe, or for compounds to a structure: size x, y, z, vis cost, and its blocks.
- Structures: THAUMONOMICON (wand over a bookshelf, 25 vis), CRUCIBLE (wand over a cauldron, 25), ACTABLE (wand over a table, 0), RESTABLE (scribing tools over two tables, 0), INFBENCH (2x1x2 arcane stone, 25), INFERNALFURNACE (3x3x3, 100), NODEMAGNET (3x3x3, 300): `Config:836-961`.
- Alternatives that change on the page: MARKERBLOCK, WARDEDSTONE (any colour), TABLE.
- Other mods could add research files (`registerResearchXML`); not ported.

### Recipes of blocks

`Config:805-823, 828, 842-853, 909-1021, 1045-1060, 1093-1281, 1562-1581, 1683-1706`. The item tickets write only recipes that make items. Blocks: 20 crafting (16 markers, amber block, amber bricks, obsidian tile, table), 39 arcane (17 candle, arcane stone, 2 arcane wood, 16 warded stone, warded glass, jar, bore base), 18 infusion (crystal core, hungry chest, levitator, ear, mirror, arcane door, pressure plate, brain jar, 6 clusters, capacitor, alembic, bellows, bore).

All recipes in the Java (`Config:609-613, 800-1841`), blocks and items: 41 crafting (20 blocks, 21 items; two of these are iron ingot to nuggets and back, which vanilla has, so 39 to port), 46 arcane (39, 7), 78 infusion (18, 60), 11 crucible (nitor is a block), 5 smelting (cinnabar, amber, silverwood and greatwood log to charcoal, iron and gold cluster). For each of copper, tin, silver and lead another mod has: 1 smelting and 2 crafting more. The flying carpet and the Rod of the Nine Hells have no recipe.

### Smelting bonus and other mods' metals

`ThaumcraftApi#addSmeltingBonus`, `Config#initModCompatibility`. Extra output of the infernal furnace, by the smelted result: gold ingot gold nugget, iron ingot iron nugget, quicksilver a drop, cooked chicken, beef and pork their nugget; copper, tin, silver and lead ingots their nugget. Dusts of iron, gold, copper, tin, silver and lead as input give none.
- When another mod has the ingot, the copper, tin, silver and lead clusters smelt to 2 of it with 1 xp, and the metal counts as found (its transmutation research and crucible recipe exist). Copper is vanilla now, so always found. The nugget and cluster of a metal that is not found are not in the creative tab (`ItemNugget:20-44`). Ingots to nuggets and back is left to the mod that owns the metal.
- RedPower flax is a crop golems harvest at growth 4.

### Not ported from the other3 files

`SaveManager`, `NodeIdStorage` and the aura backup files: attachments. `PlayerInfo`, `PlayerManager`: the carpet's space bar. `TCVec3`, `TCVec3Pool`, `Utils#copyFile`: the engine's own. `foundIMP` and its popup. The GraviGun and PortalGun messages: those mods are not ported; they could lift warded stone, arcane doors, warded glass and pressure plates.
