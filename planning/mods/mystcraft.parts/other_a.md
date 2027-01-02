# mystcraft: other, part A (API surface, environmental effects, config and recipe toggles, admin commands, client effects and sky renders)

Source: the 1.4.7 build (0.10.1.00). Gap pass: the recipes, config keys, erosion, decay basic and black, confusion, the admin command bodies (permissions, time, toggledownfall, tpx) were read from the Java in this pass; the decay handlers, receptacle click, crystal and volcano controller are in the blocks part. This part covers the first 86 files of the `other` kind: the API package, the four core/config/data classes, the admin commands, the first seven environmental effects, and the client overlay, particle, texture, sound and sky render classes. Every number below is read from the Java. Other parts own the block and item models, the book and desk GUIs, the remaining effects (lightning, meteor, volcano, scorched, extra ticks, explosions, and the potions for fatigue, hunger, jump, poison, slow and weakness), the symbol generators and the instability providers (`other2`), and the meteor entity and falling-block renderer (`entities`).

### API surface (no features)
- The API interfaces (instability, symbol, linking, logic, words, internals) are contracts for other mods. Their behaviour is implemented by the features below, so they are not listed as features. The Horizon port keeps them as the hook points named in the Hooks section of `mystcraft.md`, not as a public API in this build.
- Two events are fired on the server and cross into other parts: `DenseOresEvent` (fired during the dense-ore pass, owned by `ore_gen`) and `MeteorEvent` with three phases (spawn, impact, explosion; owned by `entities` for the meteor and `structure_gen` for the impact area). They carry the world, the random source and the meteor. Other mods listen to them; nothing in this part fires them.

### Environmental effects (per chunk, driven by an age's instability)
All of the following run from the environmental-effect interface, which has three entry points: a chunk populate step (when the chunk first generates), a chunk tick step (every world tick for each loaded chunk). A chunk tick picks a random position in the chunk with a per-effect linear congruential step, so the rate is a constant per tick, not a per-block roll.

- **Blindness** (`EffectBlindness`). Potion effect blindness, level 0, 200 ticks (10 s). Its target check always passes, so every entity the chunk tick picks (players included) is blinded. Chunk tick: picks one random entity from one random column list of the chunk, one per tick.
- **Confusion** (`EffectConfusion`). The same random-entity potion tick as blindness, with the confusion potion (nausea), level 0, 200 ticks (10 s). Read from its `getEffect`.
- **Enemy regeneration** (`EffectEnemyRegeneration`). Regeneration at the configured level, applied to a random loaded entity that is not a player and stands where the world's standard check passes (the default check of the generic potion effect). Players are never healed by it.
- **Crumble** (`EffectCrumble`). Each chunk tick, with a 1-in-2 chance, picks a random block in the chunk and replaces it with its mapped block, if the mapping table has one for that block and metadata. Mapping table: ore and stone-family blocks (about two dozen registrations in the Java; the full table is read in the port) crumble into plain stone or cobble-like blocks. Ore-dictionary items named ore, gem or dust are registered at load time to map to stone (the event handler, see Core). No chunk populate step.
- **Erosion** (`EffectErosion`). Chunk populate: with a 1-in-4 chance, one vein of block E at a random x, z and a random height from 0 to 255; with a 1-in-8 chance, one vein of block G at a random height from 0 up to a random value between 8 and 255 (both veins are the vanilla-generator call on the block id; the ids E and G are not resolved in this pass). Chunk tick: with a 1-in-100 chance, picks a random block in the chunk at a height from 0 to 127 and skips it if it is air, a plant-like block, or a solid-material block. Otherwise, if a fluid block sits in the 3 x 2 x 3 box centred on the block's x and z (x-1 to x+1, the block's level and one above, z-1 to z+1), the block is replaced with the first fluid found in that scan.

The populate veins use block ids E and G; their ids are not resolved in this part (the ore-gen part owns them).
- **Decay basic** (`EffectDecayBasic`). On chunk populate: a roll of 1000 against the instability score (succeeds when the roll 1 to 1000 is below the score); on success it places a decay block (metadata from the effect's config) at a random x and z in the chunk. Height rule: with a configured maximum, the top is that maximum; without one, the top is the surface height at that column, and if that reads 1 or less, the world provider's ground level. If the top is not above the minimum it is forced to minimum + 1. The height is a random value from the minimum (inclusive) up to the top (exclusive), so it never places below the minimum.
- **Decay black** (`EffectDecayBlack`). On chunk populate: the same roll, then a random x, z and a random height between the minimum and the maximum. It walks down from that height while the block is one of the three passable types (air and the two fluid types, as the Java names them), then replaces the first other block with the plain decay block. Nothing happens if it reaches the minimum.

### Config (`MystConfig`)
- One Forge configuration file, one singleton read on first use. Categories: texture, entity, debug, symbol, instability (the names of the categories are the config keys' sections). The per-option values are read by the features that use them, not here.
- Recipe toggles live in the `general` section: `options.crafting.<name>.enabled`, default true, for linkbook, notebook, receptacle, lectern, bookstand, desk and binder. See Recipes.
- Keys read in the main class (`Mystcraft.java`), with defaults: `general` `options.difficultyoverride` (text, empty), `options.instability` (true), `options.renderlabels` (false), `options.providerId` (5), `villager.archivist.id` (1210950779); `entity` `entity.falling.id` (218), `entity.book.id` (219), `entity.meteor.id` (217). Item and block ids are read in their own classes: `item.vial.id` (8706), `block.unstable.id` (1282), `block.volcano.id` (210). The config package holds only the singleton, no keys of its own.

### Recipes (`RecipesMyst`)
- Ink vial: two black dye (ore name) and one vanilla potion (id 373). Always registered. Empty container is the glass bottle.
- Linkbook: one recipe, gated by the linkbook toggle.
- Notebook: shaped, three by three with the pattern "# #" over " # ", gated by the notebook toggle.
- Receptacle: shaped nine-cell ring of crystal with a hollow centre, gated by the receptacle toggle.
- Lectern (yields 2): stick and plank shape, gated by the lectern toggle.
- Bookstand: two sticks over a plank, gated by the bookstand toggle.
- Writing desk: letter-shaped pattern, gated by the desk toggle.
- Binder: three across over a plank pattern, gated by the binder toggle.
- With a toggle off, its recipe is not registered; the item and block still exist.

### Core handlers (`MystcraftEventHandler`)
- Ore register: an ore-dictionary entry whose name starts with ore, gem or dust and whose item is a block item maps that block to stone for the crumble effect. Items that are not block items are ignored.
- World load and save/unload handlers are empty. No behaviour.

### Admin commands (server, operator level)
All commands are registered as server commands. The names are the Java's command names.
- `myst-agebook`: gives the player a Descriptive Book for a Mystcraft dimension (the argument, or the player's current dimension). Refuses non-Mystcraft dimensions with an error. Puts the book in the player's inventory and reports it.
- `myst-create`: creates a new Mystcraft age for the dimension number given, through the age creation helper. Requires a dimension argument; reports an error message if no argument is given.
- `myst-permissions`: `<player> <restrict|permit> <entry|depart> <all|dimId>`. Needs four arguments (else an insufficient-arguments error); the player must be online (else a not-found error). `permit`/`restrict` set whether the player may enter (`entry`) or leave (`depart`) links, for all dimensions or one dimension; any other combination is an invalid-arguments error. Confirms the change to the sender. Tab-completion: online players, then restrict/permit, then entry/depart, then all.
- `myst-spawnmeteor`: as a player, spawns a meteor at the player's X and Z, 500 blocks up, with a downward velocity. Reports the position.
- `time`: operator level 2. `set day` (0), `set night` (12500), `set <number>`, or `add <number>`; a dimension argument or `all` (or the sender's dimension when omitted; a sender with no world gets an error). Refuses a dimension that is not loaded. Tab-completion offers set/add, then day/night, then all.
- `toggledownfall`: operator level 2. Takes a dimension (or the sender's dimension); errors if none. In that dimension it calls the world's weather flip, then sets the raining flag on, so it starts rain rather than a plain toggle (the Java's two calls, read as written).
- `myst-toggleworldinstability`: toggles the instability flag of a Mystcraft age, or sets it when the last argument is true or false. Non-players must pass a dimension.
- `tpx`: `[subject player] <target player | dimension id [x y z]>`. With one argument the sender is the subject; with two the first is the subject. A target player's current link is used when they stand in one; otherwise the target is a dimension id (its world must be loaded, else an error), with an optional spawn x, y, z. The travel is flagged as an intra-link and an operator teleport, then the subject travels. Parse errors print the usage line.

### Client effects and renders (visuals a player sees)
- **Link panel disarm** (`LinkRendererDisarm`, registered with the link panel effect manager). When a link panel opens (`onOpen` resets the effect), it draws a lightning-style branch network across the panel rectangle: a centre point with four to six endpoint branches, each drawn as a jittered line that is re-randomised on a timer.
- **Link particle** (`EntityFXLink`, `ParticleProviderLink`, registered in `ParticleHelper`). A short-lived particle with a random scale, spawned by name through the particle helper. Used by the link activation effect.
- **Liquid texture** (`TextureLiquidFX`). Animated 16 x 16 texture (per-frame colour blend of 256 cells, with a tick counter) for the Mystcraft liquid's sheet.
- **Portal texture** (`TexturePortalFX`). Animated portal texture from a 256-cell byte table with a tick counter, for the link portal sheet.
- **Sound loader** (`SoundHandler`). On the sound load event, for each name in the sound list: if the file is missing it is copied from the mod resources into the resource folder; a zero-byte copy is deleted; then it is registered with the sound manager. A failed file logs a warning and loading continues with the next.
- **Lightning bolt** (`RenderLightningBoltAdv`). Draws the advanced bolt entity from its segment list, colored from the bolt's gradient when one is set, with a glow pass.
- **Rainbow** (`RenderRainbow`). Static sky render: 50 strips of hue from 0 to 240 (HSV, saturation 255, value 200, alpha 0.5), each strip a 200-long quadratic arc, width scaled by the sky angle. Drawn only in an age that has the rainbow symbol (see the sky symbols in `other2`).
- **Star fissure** (`RenderStarFissure`). Draws a star-fissure entity as two faces (top and bottom) with randomised quads per frame. Its exact geometry is not read in this pass.

### Mobs and multiblocks
- No mobs in this part. A search of the whole decompiled tree for living-entity classes found none, so the mod adds no mob.
- No multiblocks in this part. The writing desk, the binder and the link modifier are single blocks with their own GUIs (`block_entities`).

### Open questions (decided here)
- Confusion duration and amplifier: 200 ticks at level 0 (read from the Java).
- The ink vial's ingredient: the vanilla potion (id 373), not paper. Decided; see Recipes.
- Decay black's passable block types: the port treats air and the two fluids as passable. Decided.
- The default target check ("the world's standard check"): the port uses "exposed to open sky at the entity's block", the common reading of the check. Decided.
- Classic bug policy: the erosion and crumble rates are kept as the original (no change).
