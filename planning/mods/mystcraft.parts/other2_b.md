# Mystcraft: instability, linking, ages (world), chunks, sky and weather (part other2_b)

Behaviour outline for the age dimension, its generated terrain, its sky and weather, the instability system that adds environmental hazards as an age grows unstable, and linking (moving players and entities between worlds). Written from the behaviour of the original, not its code. Numbers are the original's.

## Instability

An age has an instability score. Score = the age's own instability (sum of symbol and gap penalties, see Ages) + the age's base instability, scaled by the world difficulty: difficulty 0 x0.25, difficulty 1 x0.5, difficulty 2 x1.0 (default when no difficulty is set), difficulty 3 x1.75.

Each hazard is an instability provider with: a stabilization cost (score it removes per level), a minimum trigger score (no minimum = from 0), a maximum trigger score (none of the originals set one, so every hazard stays eligible once the score is high enough), a maximum level, and a weight of 1 (every provider weighs 1; none sets its own rarity).

Adding effects: while score > stabilization total, pick a random eligible provider (weight 1). Eligible = score >= its minimum. A pick is skipped and removed from the pool when its cost / 4 is greater than the deficit (score - stabilization total). A pick at its max level is removed from the pool. Otherwise add one level: stabilization total += cost, and the age records the effect's name. Effects are re-applied to the world each time levels change.

Removing effects: when score falls below stabilization total, remove the most expensive active provider first (one level) while the overflow still covers its cost, record the change, rebuild the effects. Dropping the score never adds effects.

Instability is off by default for a new age (disabled flag false). A world-wide toggle and the age's own toggle both must be on. Turning it on or off rebuilds the controller.

### Effect table

Cost = stabilization points per level. Trigger = minimum score. Weight 1 for all. Max = maximum levels (none = unlimited). Rate: the per-tick rate of each effect is set by that effect's own part; the effect bodies are not in this part's list (see Open questions).

| Effect (identifier) | Trigger (min score) | Weight | What it does (player-visible) | Cost per level | Max level |
|---|---|---|---|---|---|
| blindness | 375 | 1 | Blinds players near the age's active area | 250 | 1 |
| confusion | 300 | 1 | Confuses players (screen wobble) | 75 | 1 |
| crumble | 500 | 1 | Blocks crumble (breaks away) | 250 | 20 |
| decay_black | 700 | 1 | Black decay: spreads a corrupting block change, see Decay | 500 | unlimited |
| decay_blue | 400 | 1 | Blue decay: pulses, spreads, and grows harder to convert with distance | 300 | unlimited |
| decay_purple | 400 | 1 | Purple decay: pulses and spreads, conversion difficulty scales with the block | 300 | unlimited |
| decay_red | 400 | 1 | Red decay: pulses and spreads with a conversion difficulty | 300 | unlimited |
| decay_white | 1000 | 1 | White decay: spreads and speeds up ticking of blocks around it; hurts on contact | 750 | unlimited |
| enemy_regeneration | none (from 0) | 1 | Hostile mobs regenerate health | 75 | 10 |
| erosion | 300 | 1 | Erosion: blocks wear away on their own | 100 | 2 |
| explosion | 300 | 1 | Random small explosions | 50 | 20 |
| fatigue | none (from 0) | 1 | Players tire faster (mining fatigue) | 125 | 8 |
| hunger | 150 | 1 | Players lose food faster | 150 | 8 |
| lightning | none (from 0) | 1 | Lightning strikes | 75 | 20 |
| meteors | 525 | 1 | Meteor impacts | 375 | unlimited |
| poison | 150 | 1 | Poison on players | 150 | 10 |
| scorched | 225 | 1 | Burns the ground and the player | 150 | 2 |
| slow | none (from 0) | 1 | Slowness on players | 75 | 9 |
| volcano | 375 | 1 | Volcanic eruptions | 225 | 3 |
| weakness | none (from 0) | 1 | Weakness on players | 75 | 10 |

Not in the original's provider set: a green decay constant exists (cost 300, minimum 400) with no provider. The port does not add a green decay provider (see Open questions).

Symbol instability adjustments (fixed in the original, used when the age is built): accelerated time +250, dense ores +600 (kept as the original, see classic-bug-policy 16), charged lightning -25, meteors -125, explosion -25, scorched -75.

## Ages

An age is a world dimension keyed by its dimension id. Its data is created the first time the id is used: name "Age <id>", seed = the host world's seed + a value drawn from a random generator seeded with the id, no spawn point yet, instability 0, instability disabled, not visited, not updated. The save folder is "DIM_MYST<id>".

Age books: a book made for an age carries the dimension id, the age's name as display name, and the flag "Generate Platform" set to true. Linking to a book's age uses that id.

Building an age from its symbols (done when the age is first loaded, and again whenever its symbols change):
- Each stored symbol is looked up; unknown symbols are logged and skipped (the port skips them the same way, see Open questions).
- Biomes: if fewer biomes than the minimum count are forced, a random biome symbol is added with an instability penalty of 25 each. Biomes beyond the maximum count are dropped and add 100 instability each.
- Suns: if the age has no sun, one sun is added (second with a 1-in-8 chance, third with another 1-in-8) with a penalty of 25 for the missing sun. Sun count is 1 to 3.
- Moons: if none, 1 moon plus up to 4 extra (chances 1-in-3, 1-in-3, 1-in-8, 1-in-8), penalty 25 for the missing moon set.
- Starfield: if none, one is added (no penalty).
- Terrain, lighting and weather controllers are created if the symbols did not supply them. Leftover modifiers add their dangling instability.
- The age is marked visited.

The symbol random generator is seeded from the age seed; the biome selection generator uses the age seed + 1.

Spawn point: first read on the server. The search takes the first biome that the biome chunk manager finds near the origin within 256 blocks (seeded from the age seed). If none, try random points within +-64 blocks for up to 1000 tries until a point is valid (not a plant or bedrock-like surface block; the platform rules below). Then the spawn is set at sea level and lifted until the column is air. The client sets a placeholder (0,0,0) until the server sends the real spawn.

Saved data (per age, in the world save): name, seed, instability score, instability enabled flag, spawn point, page list, symbol list (name + its instability), active effects list, visited, updated, world time, needs-resend flag, and the weather storage (named "weather"). The save uses the same data on load.

Time: the age keeps its own world time. Each tick adds 1. When every player is asleep the time skips to the next sunrise: the smallest sunrise wait among the age's suns, or the next 24000-tick day boundary when no sun gives one.

Age data resend: changed data (weather toggles, resets) is re-sent to every player in the age every 20 ticks until sent.

## Chunk generation

Chunk generation is deterministic per chunk: the random generator is seeded from the chunk x and z (x * 341873128712 + z * 132897987541). Steps:
1. Terrain: the age's terrain controller fills the blocks and metadata of the 16x16x128 column (any height the controller sets).
2. Biomes: the chunk's biomes are read from the chunk manager and the biome replacement rules apply (surface and subsurface blocks per biome; rules are in the biome part).
3. Terrain modifiers: the age's modifiers change the column.
4. Scattered features: small library and archivist house structures are placed by the scattered-feature generator (see the structure_gen part for the structures themselves).
5. Block light is set to 0 for the whole column; the chunk is then built.

Populate (decoration), run once per chunk after neighbours exist:
- Random generator seeded from the age seed, mixed with the chunk position so the result is the same every time.
- The biome decorates the chunk; scattered features; the age's populate functions (ore, tree, plant, crystal and so on, see other parts).
- Snow and ice are placed on top of the column where the temperature allows.
- Spawn platform: if the spawn point is in this chunk, a platform block sits under the spawn point, placed before and after populating.

Creature lists: the biome's creature list for a kind is passed through the age's creature affecters. Terrain feature lookup (for locating structures) is answered by the age's controller.

Chunk existence: the provider reports every chunk as present, so the engine never asks it to unload or regenerate a chunk. Endless chunk-load loops are fixed in the port (classic-bug-policy 16).

## Sky, light and weather

- Celestial angle comes from the age's controller (the day curve) with its own time-to-sunrise rule.
- Light: a brightness table is built once from the controller (scaled lighting value).
- Sky colour: the controller's sky colour provider if any; else a blue from the biome temperature (warm biomes shift the hue), darkened by the celestial angle at night.
- Rain and storm: rain desaturates the sky colour to 0.75 of its tint and storm to 0.2 more; the same rules apply to fog colour and cloud colour.
- Fog colour: the controller's provider, else a fade from night blue to day white.
- Clouds: rendered with the controller's cloud colour and cloud height; the cloud layer renderer is off (no cloud render).
- Horizon: the controller's horizon height, and the void and horizon render flags. The sky renderer draws starfields, sky doodads (suns, moons, decorations) from the controller.
- Sky-flash: the lightning flash (a short bright sky) fades from 1 to 0 over 0.45 of the flash.
- Dimension facts: fixed height value 64 (as the original), coordinate scale 1.0, not a surface world, no cloud renderer.

Weather: the age's weather controller owns rain and storm strength. Each tick the strengths are updated (previous value kept for interpolation). Toggling precipitation or clearing weather marks the age for resend and clears the controller. Lightning is not spawned by the weather tick itself (lightning comes from the instability effect), and the chunk-ambiance tick runs in its place.

Freezing: water freezes when the biome's temperature at the height is at most 0.15 and the light level is below 10. Snow falls on the same rule.

## Linking

Linking moves a player or entity from one world to another (or to another place in the same world) using link options carried on a book.

Link options (carried by the book's NBT): dimension id, display name, spawn point (x, y, z), spawn yaw, flags, and string properties. Flags used here: Generate Platform (default true on age books), Intra Linking (allow linking to the same dimension), Disarm (mobs and link books do not go through), Maintain Momentum (keep horizontal velocity, rotated by spawn yaw), Op-TP (skip permission checks).

Permission checks (all listeners must agree; any refusal stops the link):
- Op-TP: always permitted.
- Non-players: permitted.
- Players: the player may leave their current dimension (depart list, default allowed) and enter the target (entry list; restricted entries block; permitted list, if set, must contain the dimension).
- Basic checks: the entity must be alive, in a world and not riding. Linking to the same dimension is refused unless Intra Linking is set.
- Permission lists are saved in the world under "mystcraft-linking-permissions" per player name: permit-entry, restrict-entry, permit-depart, restrict-depart, each a set of dimension ids.

Teleport steps:
1. Riding entity: dismount, teleport the rider first, then re-mount it on arrival.
2. Start events: particles and a sound at the source (effects listener), the start hook of every listener.
3. Players: a dimension-change packet; if the target is an age, its age data is sent; the player's potion effects are re-applied after arrival; experience and food sync.
4. Non-players: removed from the old world and recreated in the new world from their saved data (new entity identity in the target).
5. Position: spawn point x+0.5, z+0.5, y+2; the spawn chunk is forced loaded; the spawn is lifted one block at a time until the entity's box no longer collides with world geometry.
6. Momentum: without Maintain Momentum, velocity is zeroed. With it, horizontal velocity is rotated by -(travel direction) and then by the spawn yaw. Every link adds 0.2 upward velocity.
7. End events: end hook of every listener, then the entity is re-mounted if needed.

## Open questions

- Difficulty multiplier: decided to keep the original's four factors (0.25, 0.5, 1.0, 1.75), as classic-bug-policy 16 keeps instability as the original.
- Green decay: a stabilization constant with no provider. Decided: not registered (no effect ships in the original's list).
- Unknown symbols in an age: the original logs and continues with undefined results. Decided: log and skip the symbol (the cleanest playable default).
- Effect bodies (rates, radii, per-tick chances) for every effect in the table are in the instability effects part, not this one. This part fixes their trigger, cost, weight and max level only.
- Disarm: exact entity class set (mobs and link books) is taken from the entity classes in the linking listener; the entity part confirms the class names.
- The biome replacement rules and the populate functions are read in the chunk generator part and the biome part, not here.
- Fog, cloud and sky-doodad exact colours and curves belong to the sky part of the controller; this part fixes only the sequencing and the rain/storm tints.
