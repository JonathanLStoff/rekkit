# mystcraft: other_b1 (symbol modifiers, age data, explosions, environment effects)

Source: the 1.4.7 build (0.10.1.00). Read from the Java: every modifier's registration body, the age data's fields and NBT keys, the explosion driver (ray march, entity blast, effect loop), the explosion effect classes, the environment effect classes, the colour averaging helper, the modifier `dangling` use in the age controller, and the potion constructors. Still not read: the age NBT read/write bodies, the block-stack helper (pushBlock), the Minecraft potion table itself (not in the decompile), and the base world-explosion routine that the random blast calls.

Shared rule for the value modifiers below: a modifier pops the value that earlier symbols left under its key (`popModifier`), and sets its own value to the mean of its own default and that previous value, `(default + prev) / 2`. A value that was never set stays at the default. Order is the order of the symbols in the age; each modifier affects only the symbols after it.

## Symbol modifiers (one table)

Keys: `wavelength` = length of the sky cycle, `phase` = time of day, `angle` = compass angle, `color`, `gradient`, `sunset`. Wrap rules are applied before the mean; the final wrap is applied after it.

| Symbol (display name) | Identifier | Key | Default | Rule before the mean | Final wrap | Effect on the next symbol |
|---|---|---|---|---|---|---|
| Zero Length | ModZero | wavelength | 0.0 | none | none | sky cycle length pulled toward 0 |
| Half Length | ModHalf | wavelength | 0.5 | none | none | cycle length pulled toward 0.5 |
| Full Length | ModFull | wavelength | 1.0 | none | none | cycle length pulled toward 1.0 |
| Double Length | ModDouble | wavelength | 2.0 | none | none | cycle length pulled toward 2.0 |
| Noon | ModNoon | phase | 0.5 | none | none | time of day pulled toward noon |
| End | ModEnd | phase | 0.0 | if prev >= 0.5, value += 1 | value >= 1 then -1 | time of day pulled toward 0 (wraps) |
| Rising | ModRising | phase | 0.25 | if prev >= 0.75, value += 1 | value >= 1 then -1 | time of day pulled toward sunrise |
| Setting | ModSetting | phase | 0.75 | if prev < 0.25, value += 1 | none | time of day pulled toward sunset (no wrap) |
| North | ModNorth | angle | 0 | if prev >= 180, value += 360 | value >= 360 then -360 | compass angle pulled toward north (wraps) |
| East | ModEast | angle | 90 | if prev >= 270, value += 360 | value >= 360 then -360 | pulled toward east (wraps) |
| South | ModSouth | angle | 180 | none | none | pulled toward south |
| West | ModWest | angle | 270 | if prev < 90, value += 360 | none | pulled toward west (no wrap; the value can exceed 360) |
| Clear Modifiers | ModClear | all | none | clears every pending modifier | n/a | drops everything the symbols before it set |
| No Seas | NoSea | sea block | air | pushes an air block descriptor | n/a | sea fill becomes air (pushBlock body not read; air is the pushed value) |
| Block material (one per block) | ModMat_ + block | block descriptor | the block | pushes the block descriptor | n/a | the next block-using symbol uses this block |
| Colour (one per colour: name, r, g, b) | Mod + colour name | color | the colour | colour rule below | n/a | tints the next colour symbol |
| Gradient | ModGradient | gradient, wavelength | empty gradient, factor 1.0 | pushes the pending colour into the gradient with length factor * 12000 ticks | n/a | builds a timed colour gradient |
| Sunset Color | ColorHorizon | sunset | empty | if the gradient is empty, pushes the pending colour; appends the gradient to the sunset gradient | n/a | sets the horizon and sunset colour |

Colour rule (read from the colour helper):
- If the pending value under `color` is a colour, each channel becomes `(pending + colour's channel) / 2`, for red, green and blue separately. The pending colour object is changed in place and stored again.
- Otherwise (no pending colour, or the pending value is not a colour) the result is the colour's own r, g, b.
- So a colour modifier is a pairwise mean with its own colour, not a mean over all colours seen.

Notes on the table:
- The wrap cases (North, East, End, Rising) add a full turn to the previous value when it lies on the far side of the default, so that averaging goes the short way round. West and Setting do the same test in the other direction; they do not wrap afterwards.
- Each modifier value carries a `dangling` count (default 50). It is an instability cost, not an expiry. Full rule under "Dangling count" below.

## Dangling count (resolved)

- A modifier's `dangling` value (default 50) is added to the age's instability in two places:
  1. Each time a key that already holds a modifier is set again, the old modifier's `dangling` is added to instability (before the new one is stored).
  2. When the age finishes generating, the `dangling` of every modifier still pending (not popped) is added to instability. After that the pending modifiers move to the age's global modifiers and their values stay for the whole age.
- A leftover modifier therefore costs its `dangling` (50 by default) instability once, at generation end, and keeps its value for the age. Nothing expires it.
- Popping a value is not read to change instability; the coder should treat a pop as costing nothing.
- Block pushes also adjust `dangling` (by the block's own dangling amount, add on push and subtract on pop); the amount per block is not read. Default if needed: 0 per block.

## Age data (what an age stores)

Read from the age data class: the fields and the string keys its NBT uses. The NBT read and write bodies were not opened, so the key order and value types are not stated.

- Identity: age name, seed (long), spawn point (x, y, z), visited flag, world time (long).
- Instability: base instability (short), instability enabled (boolean).
- Content lists: pages, symbols (each symbol with its instability value), effects (one entry per environment effect, counted).
- Keys seen as strings: AgeName, AgeType, BaseIns, Biome, BiomeCount, Caves, DataCompound, Decay, Effect, Effects, EffectsCount, Instability, InstabilityEnabled, Lakes, NormalStars, Pages, Ravines, Seed, SpawnX, SpawnY, SpawnZ, Symbol, SymbolCount, Symbols, Version, Villages, Visited, WeatherNorm, WorldTime.
- The age data is stored in the world's saved data, one record per age id.

## Explosion effects

Effects are registered by an id byte and run in registration order for each blast. Ids 0 to 3 are kept so saved ages keep working.

- id 0, Basic: client only. Spawns an "explode" puff and a "smoke" particle per block, direction away from the centre. No block change.
- id 1, Break blocks and drop: on the server, for each block in the blast set, the block drops its items (with the 0.3 chance argument), the block is set to air where the world allows it, then the block's break hook runs.
- id 2, Break blocks, no drop: same as id 1 without the drops.
- id 3, Fire: on the server, where the spot is air and the block below is a solid block, with a 1 in 3 chance, fire is placed.

Blast driver (read; this is the "ExplosionAdvanced" routine, with radius `explosionSize` = R):

Step 1, block set (ray march), done once per blast before anything else:
- Use a 16 x 16 x 16 grid of cells centred on the blast point. Rays go from the centre through every cell on the outer shell of that grid (cells where one index is 0 or 15): 16^3 - 14^3 = 1352 rays.
- Direction of a ray: the cell's position mapped to -1..1 on each axis, then normalised to length 1.
- Each ray starts with strength = R * (0.7 + 0.6 * random value in [0, 1)).
- While strength > 0: look at the block at the ray's current point (floored coordinates).
  - If the block is not air: strength -= (block's explosion resistance + 0.3) * 0.3.
  - If strength is still > 0: add that point to the blast set.
  - Move the point 0.3 along the ray; strength -= 0.225.
- The blast set is the set of unique points collected. Duplicates count once.

Step 2, entities (done before any block changes):
- Damage radius D = 2 * R. Look at entities in the box of points within D + 1 of the centre on each axis.
- For each entity: ratio = distance from the centre to the entity's position / D. If ratio > 1, skip.
- Direction = normalised vector from the centre to the entity (y uses the entity's position plus its height offset; the offset method was not read, default is half its height).
- Exposure = how much of the entity is visible from the centre, 0 to 1 (vanilla line-of-sight fraction; the helper was not read, default is the same as vanilla).
- impact = (1 - ratio) * exposure.
- Damage = int((impact^2 + impact) / 2 * 8 * D + 1), with the explosion damage type.
- Knockback: add direction * impact to the entity's velocity. Players also get this knockback value sent to their client.

Step 3, effects (after step 2):
- Play the explosion sound at the centre (volume 4.0, pitch (1 + (rand - rand) * 0.2) * 0.7) and the huge-explosion particle.
- For each point in the blast set, in set order: run every registered effect (ids above) on that point, in registration order.

Random blast (the environment explosion, see below) is a normal world explosion of power 3.0 with fire and block damage on. It is not the ray march above; its rules are the standard world explosion rules, which were not read.

## Environment effects (timed, per loaded chunk)

Each effect runs once per chunk tick. Column rule used by lightning, meteors and random blasts: take the effect's LCG value: state = state * 3 + 1013904223 (32-bit), then value = state >> 2 (the state's starting value is not read; default 0); x = chunk x * 16 + (value & 15), z = chunk z * 16 + ((value >> 8) & 15).

- Random blast (rate 1 in 1000 per chunk tick): column as above; y = (value >> 16 & 255) + 1, so y is a random height from 1 to 256, not the top of the column. A world explosion of power 3.0 at that point, fire on, block damage on, no source entity.
- Meteor (rate 1 in 100000 per chunk tick): column as above, height 500. Spawns a meteor with x velocity = gaussian * 0.25, y velocity = random in [0, 1) * -2 - 2 (so -2 to -4), z velocity = gaussian * 0.25.
- Lightning: if it is raining and thundering, rate 1 in 5000 per chunk tick; otherwise, and when the storm roll fails, rate 1 in 100000. The strike is at the top surface height of the column. If the age has a colour gradient with at least one colour, the bolt colour is the gradient colour at the world's current time; otherwise the default colour.
- Extra ticks: per storage section that has blocks, three random blocks per tick get their random-tick hook, filtered by an optional block id and metadata.
- Scorched (chunk flag set): with a 1 in 10 chance per tick, pick a random section; if it has entities, pick one at random. If the block at that entity's feet can see the sky, the entity is set on fire for 4 * level seconds (level = the symbol's level).
- Potion effects (all share one driver: when the chunk flag is set, pick a random section, then a random entity in it; if the entity is a living entity and the target test passes, it gets the potion with the duration and amplifier below; the potion replaces any same potion effect):
  - Target test: the block at the entity's feet (floored x, y, z) can see the sky (top-sky flag). Mining fatigue has no test: any living entity.

| Effect class | Potion (vanilla name) | Stored amplifier (the value passed in) | Duration (ticks) | Target |
|---|---|---|---|---|
| Weakness | weakness | symbol level - 1 | 200 | sky-visible |
| Poison | poison | symbol level - 1 | 200 | sky-visible |
| Slow | slowness | symbol level | 200 | sky-visible |
| Fatigue | mining fatigue | symbol level + 1 | 200 | any living entity |
| Hunger | hunger | symbol level + 1 | 50 | sky-visible |
| Jump | jump boost | 2 | 200 | sky-visible |

Potion numeric ids (by the 1.4.7 numeric table, not read from the decompile, which has no potion class): weakness 18, poison 19, slowness 2, mining fatigue 4, hunger 17, jump boost 8. The coder must check each one against the game's potion table before use.

Stored amplifier is 0-based: amplifier 0 is potion level I. A symbol level of 1 with weakness gives amplifier 0 (level I).

## Safety caps (ours; not in the original)

The original has no caps on these per-chunk rolls. With many loaded chunks a random blast alone can fire several times a second, each one a full ray march plus block changes. These caps are ours and apply per world:

- Random blasts: at most one per 20 ticks per world. A roll that hits while the cap is active is discarded, not queued.
- Lightning strikes: at most one per 20 ticks per world. A discarded roll is simply lost.
- Meteors: at most 2 meteor entities alive per world. A roll over the cap is discarded.
- Scorched and potion effects: no cap (each touches one entity and creates nothing).

The per-chunk rates above are unchanged; the caps only drop rolls that would exceed them.

## Decisions

- The value modifiers keep the original averaging and wrap rules exactly, including West and Setting not wrapping afterwards (the original's values can exceed 360 or 1 there). This is an accuracy choice, not a bug fix.
- Explosion id numbers 0 to 3 are kept, so saved ages keep working.
- Dangling: resolved as above (instability cost, no expiry). Leftover modifiers keep their value for the age.
- Potion mapping uses the vanilla potion for each class; numeric ids as listed above; the coder checks them against the game's table.
- Safety caps on random blasts, lightning and meteors are ours, per world, as listed above.

## Open questions

- Whether the chunk flag used by scorched and potion effects is the top-sky flag or another chunk state. Default: the flag is read as-is; the coder should treat it as "chunk is loaded and has its sky state set".
- The block-stack helper (pushBlock): default is a stack push of the block descriptor, as the table shows.
- The Minecraft potion table: numeric ids above come from the 1.4.7 table, not from the decompile; check in-game before shipping.
- The base world explosion used by random blasts: standard rules assumed.
