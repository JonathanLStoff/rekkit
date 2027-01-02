The api, client and particle classes. Entity models and renderers are written up under entities, the wizard's under structure_gen, block entity models and screens under block_entities, the biome API under biome_gen. The Flying Carpet and the Rod of the Nine Hells are deferred.

### Aspect lists
`EnumTag`, `ObjectTags`. 48 aspects and UNKNOWN (id 63); each constant holds its id, player-facing name ("Aura", "Motus", "Vacuos"), meaning ("Air, Wind, Breath"), element, aggressive flag and colour, so the names are in `EnumTag:8-56`, not set elsewhere.
- `add` sums; `merge` keeps the larger; `reduceAmount` fails and changes nothing if there is too little; a result of 0 removes the aspect.
- `remove` with some but too little changes nothing; with none it stores a negative amount, which a later `add` works off. The complex tables below rely on it.
- Shown sorted by name.

### Aspects of items
`ThaumcraftApi#registerObjectTag`, `#registerComplexObjectTag`, `#exists`, `ThaumcraftApiHelper#cullTags`, `Config#initTags:1843-2097`.
- An entry is for one item and damage, or for any damage (-1). `exists` tries the exact entry, then the any-damage one.
- An entry keeps at most 5 aspects: while there are more, the smallest goes. Ties fall in hash order; the port drops the lowest id.
- A plain entry is the list as given. A complex entry adds the listed aspects to those worked out from the item's recipes (`ThaumcraftCraftingManager#generateTags`, another part). If an entry exists already, the original merges the old amounts into themselves, so a new aspect arrives with 0: treat 0 as absent.
- Tables: vanilla items 1844-2022, enchantable potions 2023-2034 (every potion as the water bottle), own items 2036-2096. Essentia phial: 8 of its aspect. Wisp Essence: 4 of its aspect, 1 Spirit, 1 Flux.
- Item ids in the tables are obfuscated 1.4.7 names: confirm each. Items newer than 1.4.7 have no entry and get aspects from recipes only.

### Arcane and infusion recipe matching
`ShapedArcaneCraftingRecipes`, `ShapelessArcaneCraftingRecipes`, `ShapedInfusionCraftingRecipes`, `ShapelessInfusionCraftingRecipes`, `ShapelessInfusionCraftingWithNBTRecipes`.
- Every recipe has a research key and a vis cost; infusion adds aspects. With a key, it matches only for a player who finished that research; an empty key needs none.
- Shaped: at any offset in the 3x3 grid, also mirrored; every other cell empty. Shapeless: each filled cell uses up one ingredient, none left over.
- An ingredient matches on item, and on damage unless it is -1. If it carries NBT, each of those tags must be equal on the input; other tags on the input do not matter. Stack size is not looked at.
- The NBT kind: each input must carry one tag equal to any in the recipe's list.
- `getCraftingRecipeKey` finds the research by the output (damageable outputs by item only), "" if none.
- One research key can point at a recipe for the book (`craftingRecipesForResearch`).

### Crucible recipe matching
`RecipeCrucible`. Research key, own key (the same unless given), output, aspects, vis cost. Matches when the crucible holds at least each amount; crafting takes exactly those and leaves the rest. Choosing between several matches is `ThaumcraftCraftingManager#getCrucibleOutput`, another part.

### Research entries
`ResearchItem`, `ResearchList`, `ResearchPlayer`. Key; name, long text and popup text from `research.xml` by key (empty if missing); aspects with amounts; column and row on the map; an icon, either an item or an index. Links: parents, hidden parents, siblings. Flags: special, stub, alternate, hidden, lost, auto-unlock.
- The map's bounds grow with each entry. The main aspect is the one with the largest amount, the first on a tie; an unknown key gives 0 or "".
- `ResearchPlayer` holds the finished keys by player. The 85 entries are `Config#initResearch`, another part.

**Corrected from the Java (2026-12-27):** When aspects tie for the main one, the port takes the first listed (the original's order is not fixed).

### Known aura nodes on the client
`AuraManagerClient`. For each node sent: position, dimension, level, base level, key, flux; the level and flux before the last update; a drawn position that moves 1/50 of the way to the real one each tick. All cleared on leaving a world or changing dimension. The goggles and the Thaumometer read it.

### Goggles HUD
`GUITicker#renderGogglesHUD`. With the Goggles worn, no screen open: the closest node of this dimension, at the bottom left.
- "A: level/base" at (18, height - 28), white. "F: " at (18, height - 18): None (888888), Minimal above 0 (8888AA), Moderate above 50 (AA8888), High above 150 (FF8888), Dangerous above 500 (FF1111).
- From `particles.png`: frame 10x56 from (240, 0) at (5, height - 61); inside it the level gauge, 8 wide from (224, 48 - h) at (6, height - 9 - h), h = level / (2 x base) x 48, a store that fills upward. The original does not cap h; cap it at 48.
- At (6, height - 37) an 8x8 arrow: from (208, 0) when the level rose, (216, 0) when it fell. While flux rises, a 16x16 bubble from row 32, 14 frames of 50 ms, moves down the gauge 2 pixels each 50 ms, over 1.25 s.
- In the world, for up to 10 nodes with flux, each tick with chance flux/1000 a type 5 bolt goes from the drawn node to a point within 5 blocks.

### Wand HUD
`GUITicker#renderCastingWandHud`, `#renderWandTradeHud`. No screen open.
- Casting wand in hand with vis: at (width/2 + 10, height - 28.5 - s), s 6 in creative, 20 in survival, 29 under water. An 80x8 bar from `particles.png`: the full part from (0, 248), the rest from row 240; a store, grows rightward. Over it at half size "N vis", and "-N%" for the discount when above 0.
- Wand of Equal Trade with a block picked: above its hotbar slot, that block's icon at (width/2 - 88 + 20 x slot, height - 50 - s) over a 32x32 glow of 32 frames from (0, 96), s 0 in creative and 20 otherwise.
- The Rod of the Nine Hells' charge row (`#renderWandHellrodHud`): deferred.

### Aspects shown in screens
`GUITicker#guiTicker`. In any container screen, holding Shift shows the aspects of the item under the cursor, sorted by name, right of the cursor, 18 pixels apart, with bonus aspects counted (`ThaumcraftCraftingManager#getBonusTags`). With `display_aspects` on they show without Shift, and Shift hides them.

### Thaumometer in the hand
`HandheldItemRenderer#renderItem`, `#renderThaumometer`. First person only: held up in both hands like a map, drawn at double size, and tilted by the view's pitch as a map is. The base is layer 0 and still; the needle layer turns by the angle to the nearest known node and tips by its height, both 1/33 of the way each frame, bobbing by up to 0.03. With no node both angles go back to 0. In third person it is a flat item.

### Research notes in the hand
`HandheldItemRenderer#renderResearchNotes`. First person, held like a map: `parchment.png`, 142 square around a 128 area.
- Title at (10, 10), colour 685E4A, shrunk to 110 wide; in the enchanting-table font below 20% progress.
- The aspects, four to a row, 30 by 13 apart from (15, 28): shown once any progress is made on one, or all from 50% in total. The icon is the unknown one below 30% of that aspect, then its own in its colour; from a third, "N%" beside it.
- Below them the long text, at 0.63, wrapped at 180; in the enchanting-table font below 50%.

### Particles
`ClientProxy:311-595`, `client/fx`. Drawn at full brightness and adding light unless noted. Counts: 0 on minimal, x1 on decreased, x2 on all. Wisps, arcs and bubbles are not made beyond 50 blocks (25 on fast graphics).
- Sparkle: `particles.png`, 8 to a row from cell 16; 8 colour types (5 is near black and blends normally); shrinks away; slows by 0.908 a tick.
- Wisp: `p_large.png`; lives 36 to 51 ticks; grows then shrinks, or only shrinks. The arc kind goes from one point to another over a curve.
- Bubble: `particles.png` cell 16 of 16 a row, popping through the next cells in its last ticks; froth and falling froth kinds.
- Burst: `burst.png`, 32 frames, 31 ticks. Smoke spiral (world light, normal blend): cells 5 to 8, two turns around a sphere, 20 to 29 ticks, not below its lowest y. Block runes: one of cells 160 to 175 flat on one of four sides, fading in and out over 3 x the given time.
- Bore digging: block crumbs and, one in ten, a sparkle, flying into the bore (`FXBoreParticles`, `FXBoreSparkle`).
- Beams (`FXBeam*`) and bolts (`FXLightningBolt*`) belong to the wand and bore tickets, as does scorch fire (`FXScorch`).
- `WRMat4`, `WRVector3`, `QuadHelper`: vector helpers, not ported.

### Animated sprites
`ClientProxy:220-225`. Real frames: flux goo (`at_fluxgoo.png`, world#15, delay 1), Thaumometer needle (`at_thaumometer.png`, core#210, delay 1), candle (`at_candle.png`, core#67, delay 2). Computed each tick and to be baked into frames: a potion-like liquid (core#177), infused stone (world#22), lava (world#18).

### Flux goo has no source
Nothing found in the 1.4.7 jar places the first Flux Goo. The only writes of the block by name are in `EntityFallingFluxGoo:73`, `:106`, and only `BlockFluxGoo:153` makes that entity. In survival it does not appear; it stays a creative block.

### Not ported from the api
`ItemApi`, the reflection wrappers in `ThaumcraftApi` and `ThaumcraftApiHelper`, and `registerResearchXML` are for other Java mods. `TCFontRenderer` is a font renderer: use the game's own.
