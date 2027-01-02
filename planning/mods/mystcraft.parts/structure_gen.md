# Mystcraft: structure generation (part: structure_gen)

Version: 0.10.1.00 (single archive, decompiled folder `assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00/`). Newer and older versions are merged by the map pass.

### Small library (scattered feature)
Class: `world/gen/structure/ComponentScatteredFeatureSmallLibrary` (its build method is about 725 lines of block placements; the block ids used are the vanilla planks, stone brick, bookshelf, cobblestone, stairs and a few trim blocks), start `StructureScatteredFeatureStartMyst`, placed by `MapGenScatteredFeatureMyst`.
A 10x10x10 walled room, floor built at ground level (the average of the surface under its footprint, minimum with the world sea level). Footprint is rotated one of four ways at random. Walls and floors use wood planks, stone brick and cobblestone-style blocks; the interior holds bookshelf-style shelving.
Treasure (read in the build method, checked line by line):
- One chest at local (4, 1, 2) gets a treasure roll: the `mystcraftTreasure` table (see its section below) rolls between 4 and 8 items into it.
- Five lectern spots at fixed local positions: (6,2,2), (8,2,4), (8,2,5), (8,2,6), (6,2,8). Each lectern is placed only if its spot is inside the piece's box. Each placed lectern rolls a 60% chance (one float below 0.6); on success it rolls one item from the same table and rerolls until the lectern accepts it, so it always holds a Mystcraft page or book. The lectern faces from its spot toward the paired second spot.
Spawn spacing: a grid cell of 32 chunks-blocks, with a 8-block minimum gap between features, one per cell.
Key numbers: size 10 x 10 x 10, base y 64 (before ground snapping), `distance` config key sets the maximum spacing (range 9 to 32 default).

### Archivist house (village house)
Class: `world/gen/structure/ComponentVillageArchivistHouse`, registered as a village building by `villager/VillageCreationHandlerArchivistHouse`. Piece weight 20 (the weight is the first number of the village piece entry).
Per village, the most houses is a random number rolled when the village is created, between `i` and `i+1` where `i` is the village tier argument the village passes in (the tier source was not read in this part; so one or two houses, per the random roll, not strictly one).
A 9 x 12 x 7 house, two floors worth of stair-step roof, a plank-and-stone-brick shell, a writing desk (two desk halves, facing from the placement) and two lecterns with `mystcraftTreasure` books. The house levels itself to the average ground under its footprint, and gives up if the footprint is in water.

### Villager trades (archivist)
Class: `villager/VillagerArchivist`. Trades are added to the archivist profession's list each time a villager of that profession gets its trades, in this order:
1. One trade per registered age symbol whose rarity is above zero (added at startup, one provider per symbol; each sells that symbol's page). The provider's exact price was not read in this part.
2. Buy 1 emerald, sell 1 blank page.
3. Two chance-based trades for the paper item and the book item (80% chance each, through the vanilla villager helper; the helper was not read in this part).
4. Four enchanted-book trades. Each picks an enchantment uniformly from the full enchantment list, then a level L uniformly from that enchantment's minimum to maximum level (both ends included). The trade takes 1 plain book plus P emeralds and gives one enchanted book with that enchantment at level L. P = 2 + n + 3L, where n is a uniform integer from 0 to 4 + 10L (both ends included). So P is 5 to 19 for level 1, 8 to 32 for level 2, 11 to 45 for level 3.

### Village symbol
Class: `generation/symbols/symbol_Villages`. Age symbol that turns on village generation through the same archivist-house handler. Instability: 100 when the age already has more than three symbols, 0 otherwise.

### Caves and ravines (chunk generators)
Classes: `world/gen/MapGenCavesMyst` (226 lines) and `world/gen/MapGenRavineMyst` (200 lines), both on the shared `MapGenAdvanced` base (search radius 8 chunks, per-chunk seed from world seed and chunk coords).
- Caves: each chunk rolls a 1-in-15 chance of a cave system of up to 40 tunnels, with a rarer large cave node (1-in-4 of tunnels) that branches. Tunnels carve only stone, dirt and gravel and their own block (the age's filler block and meta). The carve never removes water or lava. Their floor is at most 128 blocks.
- Ravines: each chunk rolls a 1-in-50 chance; the ravine is a long curving cut, its width profile sampled from a 128-segment table, carving stone, dirt and grass down to the water line. A ravine that finds water in its footprint is skipped. Below y 10 the carved space is filled with one fluid block (the original's lava block), above it with the age's filler block.
- Both take the age's filler block id and metadata; the port reads them from the age's terrain settings.

### Mystcraft treasure table (`mystcraftTreasure`)
Used by the small library (chest and lecterns) and the archivist house (lecterns). Registered at startup with a roll count of 4 to 8 per fill. Entries (weight in brackets; each entry is one roll pick by weight):
- Plain book, 1 to 8 items [50].
- Plain paper, 1 to 32 items [50].
- Notebook with 3 to 8 random age-symbol pages inside [100]. Pages are drawn one at a time from the age-symbol list by the weighted selector (the selector was not read; assumed to use each symbol's weight).
- Notebook with 6 to 16 random age-symbol pages inside [40].
- One page per registered age symbol whose rarity is above zero: 1 page of that symbol, weight max(1, int(rarity x 100)). The rarity defaults to 1.0, so the weight is 100 unless the symbol sets its own.
A separate sub-table, `mystcraftTreasure` wrapped as one entry of weight 10, is also added to the dungeon chest, both desert and jungle pyramid chests, and the stronghold library chest. Those chests are not part of this part's structures; they only carry the wrapper.
Port rule: every book and page is the mod's own item, so the table lists only items the mod registers; the plain book and paper are the vanilla items the original uses.

### Decisions
- The lectern reroll loop in the original retries until a valid item comes; the table always has valid Mystcraft pages and books, so the port keeps the loop but caps it at 20 rerolls and then leaves the lectern empty (decided: avoids an endless loop, classic-bug-policy 16 spirit; not a listed quirk).
- The archivist house count per village follows the original's random roll, not a strict one-per-village rule.
