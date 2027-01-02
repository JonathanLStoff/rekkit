Thaumcraft 3, part other2: the aura engine, flux events, drawing nodes, the enchantments, the config file, chest loot and the data tables of `Config`. Most of this part's 50 files were already covered: tile models by the block renderer tickets, golem goals by the entities part, block registration by the blocks parts, `InventoryHandMirror` by the hand mirror tickets, the step sounds and the creative tab icon (Wand of the Apprentice) by the content tickets.

### Aura node engine

`AuraManager`, `AuraWorldTicker#tickEnd`, `AuraCalculationThread#updateNode`, `AuraUpdateThread#run`, `AuraDeleteThread#run`.

- A node: key, exact position, dimension, level, base level, type (normal, pure, dark, unstable), lock, flux per aspect. Level and base never drop below 0; each flux aspect is held to 100.
- **Rate:** the ticker handles 1/20 of a dimension's nodes per tick, so each node in a loaded chunk updates once per 20 ticks. Port: spread by key, server level tick, no threads.
- **Neighbours:** two nodes are neighbours when they are within max(base A, base B) / 4 blocks. The list is remade when a node moves.
- **Influence:** a node serves a position when it is within base / 4 blocks and its chunk is loaded.
- **Drawing vis** (`decreaseClosestAura`): nearest node first, then the next, all or nothing: the total must be found or nothing is taken. Amount 0 is always granted. `doit` false only tests.
- **Giving vis** (`increaseLowestAuraWithLimit`): to the lowest-level serving node still under base x limit. `increaseLowestAura`: the same without a limit.
- **Nearest node for the magnet** (`getClosestAuraWithinRange`): unlocked, loaded, within the range.
- **Exchange per update, for each loaded neighbour:** when level < base and level < the neighbour's level, with chance 1 - level / neighbour level: 1 vis moves in, and random flux 1 is tried.
- **Pull:** when 0.25 < squared distance < (level A + level B) / 2, each unlocked node moves toward the other by offset / squared distance x other level / sum of levels; 1 in 25 adds 1 Motion flux.
- **Merge:** when squared distance <= 0.3 and no pull applied: the higher base survives (ties: the neighbour), gains 75% of the other's level and 33% of its base, moves to the midpoint, takes all its flux, plus Exchange flux of 10% and random flux of 30% of a base; the other is deleted.
- **Overfull:** level > base: with chance 1 - base / level, random flux 1.
- **Not ported:** `Config.foundIMP` (drains 5 vis per update and changes research when a certain other mod's achievement is present).

**Corrected from the Java (2026-12-27):** Two ranges: drawing vis uses base / 4, while getAurasWithin (crystal capacitor, infused stones) uses the full base level.

### Aura regeneration

Deliberate change (planning/classic-bug-policy.md, section 15). The Java has no regeneration of its own: a node rises only from a neighbour or from a crystal cluster (`TileCrystal`, up to 110% of base). So the fallback rate applies: +1 vis per node per 1200 ticks while its chunk is loaded, up to its base level, from 0 as well, as one constant `AURA_REGEN_TICKS`. It never lowers a node above base.

### Aura storage

One attachment per level: the next key and every node by key, with a chunk index rebuilt on load and kept on moves. The original stored nodes in chunk data and a file with timed backups (`backup_interval`, `backup_files`); those two options have no use here and are left out. `remove_aura_nodes` true clears the nodes at the next start and is set back to false.

### Flux on nodes

`AuraManager#addFluxToClosest, #addRandomFlux, #removeRandomFlux`, `AuraCalculationThread#checkFlux`.

- Spilled aspects go to the nearest node that serves the position; with none, they are lost.
- **Random flux n:** n tries, each 1 in 5; then evenly the biome's aspect, one from the weighted list of 20 (`addRandomFlux`), or Flux.
- **By type, per update:** pure 1 in 20 tries to remove 1 (1 in 5, the first aspect only); dark 1 in (5 + average flux) adds 1 Evil or Death; unstable 1 in (1 + average flux) tries random flux 1.
- Aspects whose element is 999 are dropped from a node when a change is applied.

### Flux events

`AuraCalculationThread#checkFlux`, `AuraManager#spawnMinorFluxEvent` and the methods it calls. Per update, for each aspect a roll of 2500: under 10 with 10 or more: minor; 10-14 with 25 or more: moderate; 15-19 with 50 or more: major. The first hit ends the check. At most one event runs per tick. Success removes 10, 25 or 50 of the aspect.

- **Minor:** 1 in 3 a wisp of that aspect at the node; otherwise by aspect: Power, Destruction: lightning on a creature under open sky; Death: Angry Zombie; Evil: witch; Fire: Firebat; Crop, Plant, Wood: bone meal on the surface; Pure: only the flux goes; others below. No entry: nothing.
- **Effects** (up to 3 creatures within base / 4, 100-299 ticks, level I): Poison, Insect: poison; Dark, Void: blindness; Armor: resistance; Motion: speed; Flight: jump boost; Tool: haste; Rock: mining fatigue; Cold: slowness; Sound, Knowledge, Fungus: nausea. Players read "The air around you suddenly becomes suffused with strange energies." (dark green, italic).
- **Moderate:** Pure: only the flux goes; Weather: 1 in 10, when not raining, rain and "It begins to rain as flux disrupts the weather"; Death: Giant Angry Zombie 5 above the surface and "A nearby node spews forth something foul." to players within 64.
- **Major:** Pure; Weather, Power: when not raining, a thunderstorm and "The sky tears with thunder as flux disrupts the weather." (blue, italic).
- Zombies and Firebats from flux have Strength I for 32000 ticks. Spawns are off by up to base / 12 (growth: base / 8).
- **Java bug not kept:** a node with a base under 12 (8 for growth) makes the random offset fail, and that event blocks the queue for good. Clamp the offset range to at least 1, and take every event off the queue whatever its outcome.

### Aura node sync and drawing

`AuraManager#sendNodePacket, #sendNodeTransferFXPacket`, `RenderEventHandler#renderAuraNodes`.

- A node is sent to players within max(32, base / 4) blocks after any change and every 200 ticks (10 seconds in the Java); a deletion is sent at once; a transfer sends its two ends to players within the distance + 32.
- Drawn only with the Goggles of Revealing worn, for at most 10 nodes within 64 blocks, through no depth writes, added to the picture. Sizes scale with level / 1000. Layers: `aura_1`, `aura_2`, `aura_3` turning at 500, -400 and 300 ticks a turn and pulsing; then `aura_1` again at -200 (normal) or `pure`, `vortex` (blended normally) or `chaos` at -90; `aura_lock` on top when locked. The shown position trails the real one by 1/50 a frame.
- `RenderEventHandler#renderGogglesHUD` is never called: `GUITicker` has its own. `#blockHighlight` and `#drawTagOnJar` are the goggles' block read-out, in the items part.

### Enchantment definitions

`Config#initialize:456-480` and the six classes; the second constructor argument is the weight. Every max cost is 61 + 10 per further level.

| Id (name) | Weight | Levels | Min cost | Goes on | Not with |
|---|---|---|---|---|---|
| potency (Potency) | 4 | 3 | 10 + 11 | charged wands | |
| frugal (Frugal) | 5 | 3 | 5 + 11 | charged wands | Charging |
| charging (Charging) | 2 | 1 | 20 | charged wands | Frugal |
| wandfortune (Treasure) | 3 | 3 | 15 + 9 | Equal Trade, Excavation | |
| haste (Haste) | 3 | 3 | 15 + 9 | boots | |
| repair (Repair) | 2 | 2 | 20 + 10 | vis-repairable gear, not wands | Unbreaking |

All six come from the enchanting table and on books. The Rod of the Nine Hells is deferred. **Haste** (`EventHandler:243-249`): walking speed +0.015 per level (base 0.1), not while flying: a `movement_speed` attribute effect in the enchantment's file. Its air speed part (+0.0099 per level) has no attribute. What the others do is in the wand, bore and Repair tickets.

### Config file

`Config#initialize:386-455`. General: node_rarity 23, special_node_rarity 75, display_aspects false, allow_cheat_sheet false, allow_warded_stone true, golem_chest_interact true, portablehole_blacklist (iron door). World_Regeneration: regen_key DEFAULT; aura_nodes, remove_aura_nodes, structures, cinnibar_ore, amber_ore, infused_stone, trees all false. Research: base_exp_chance 33, base_safe_chance 15, base_safe_loss 25, base_thorough_chance 55, base_thorough_loss 75. Monster_Spawning: spawn_angry_zombies, spawn_fire_bats true. Block, item, entity and enchantment ids have no use here. The hole always refuses, besides the option: flux goo, infernal furnace, infusion altar blocks, arcane wood, bed, wooden and iron doors (`CommonProxy#registerBlocks`).

### Chest loot tables

`Config#initLoot`. Thaumium ingot and amber (common), knowledge fragment (uncommon), thaumium sword, pickaxe, axe and hoe (rare):

| Chest | Common | Uncommon | Rare |
|---|---|---|---|
| dungeon | 1-3, weight 20 | 1-2, 15 | 1, 5 |
| jungle temple, desert pyramid | 1-3, 5 | 1-2, 4 | 1, 1 |
| mineshaft, stronghold corridor, crossing, library | 1-3, 4 | 1-2, 3 | 1, 1 |

Also: library, knowledge fragment 3-6, weight 20; village blacksmith, thaumium ingot 1-3, weight 10.

### Object aspect tables

`Config#initModCompatibility` (2822-3086) gives aspects to ore dictionary names and other mods' items, and sets the found-metal flags the research entries use. `Config#initTags` (1843-2097) gives them to vanilla and own objects; that table, the aspect list and the rules of an entry are in part other ("Aspects of items"); how an object without an entry gets aspects from its recipe is `ThaumcraftCraftingManager` (part other3).

### Research entry table

`Config#initResearch` (2158-2780): about 85 entries, each with key, aspects, map column and row, icon, and parents, siblings, hidden, stub or auto-unlock marks. Texts are in `research.xml`. Metals that no installed mod has are left out (`foundCopper`, `foundTin`, ...). The Flying Carpet and Rod of the Nine Hells entries are deferred.

**Corrected from the Java (2026-12-27):** None of the 85 projects in research.xml is the Flying Carpet's or the Rod of the Nine Hells': port all 85.

### Teleporter

`BETeleporter`: a teleporter that builds no portal and moves nothing, used by `WorldTicker` when an item or player crosses dimensions. Nothing to port of its own.
