# Values that win over the merged registry

Slice tf-values. Source: the Twilight Forust 1.4.7 decompiled classes (names from the 1.4.7 field map) and the lead spec sections 3, 5 and 8. Where a value is not read from the source it is marked "unverified". "inherited" means the value comes from the vanilla 1.4.7 base class, with the vanilla number in brackets where known.

Field reading used: the health number is the value returned by the max-health method of each class (checked against the spec for boggard 14, tower termite 15, lich 100, minoshroom 120, quest ram 7). Hitboxes are the size calls in each constructor.

## Job 1: creatures and bosses (section 5)

Columns: id | health (max) | experience | speed | hitbox (w x h) | notes. "unverified" means not read in this slice.

| id | health | experience | speed | hitbox | notes |
|---|---|---|---|---|---|
| bighorn | unverified (sheep 8, inherited) | unverified | inherited | 0.9 x 1.3 | |
| tiny_bird | 1 | unverified | unverified (spec 0.18 / 0.23) | 0.3 x 0.7 | health from max-health method |
| raven | 10 | unverified | unverified (spec 0.25) | 0.3 x 0.7 | |
| penguin | 10 | unverified | unverified | unverified | |
| squirrel | 1 | unverified | unverified (spec 0.38) | 0.3 x 0.7 | |
| bunny | 1 | unverified | unverified (spec 0.25 / 0.38) | 0.3 x 0.7 | |
| deer | unverified (cow 10, inherited) | unverified | unverified | 0.7 x 2.3 | |
| boar | unverified (pig 10, inherited) | unverified | unverified | 0.9 x 0.9 | |
| wraith | 20 | unverified | 0.5 | unverified | |
| redcap | 20 | unverified | 0.28 | 0.9 x 1.4 | |
| redcap_sapper | 30 | unverified | unverified | unverified | |
| kobold | 13 | unverified | 0.28 | 0.8 x 1.1 | |
| minotaur | 30 | unverified | 0.25 | unverified | |
| maze_slime | unverified | unverified | slime base | slime size based | |
| slime_beetle | 25 | unverified | 0.23 | 0.9 x 1.75 | |
| fire_beetle | 25 | unverified | 0.23 | 1.1 x 0.75 | |
| pinch_beetle | 40 | unverified | 0.23 | 1.2 x 1.1 (1.9 x 2.0 carrying) | charge speed unverified |
| tower_golem | 40 | unverified | 0.25 | 1.6 x 2.8 | |
| skeleton_druid | 20 | unverified | 0.25 | unverified | |
| mosquito_swarm | 12 | unverified | 0.23 | 0.7 x 1.9 | |
| death_tome | 30 | unverified | unverified | unverified | |
| towerwood_borer | 15 | unverified | 0.27 | 0.3 x 0.7 | spec said 0.27; the box is the same as the tower termite class |
| tower_broodling | 7 | unverified | inherited (swarm spider) | inherited (0.8 x 0.4) | spec said 7 |
| swarm_spider | 3 | unverified | inherited | 0.8 x 0.4 | |
| hedge_spider | inherited (spider 16) | unverified | inherited | inherited | |
| king_spider | 30 | unverified | 0.35 | 1.6 x 1.6 | |
| hostile_wolf | 10 | unverified | inherited | inherited | spec said inherited wild wolf 8; source gives 10: conflict, source wins |
| mist_wolf | 30 | unverified | inherited | 1.4 x 1.9 | |
| boggard | 14 | unverified | 0.28 | 0.8 x 1.1 | |
| loyal_zombie | 40 | unverified | 0.3 | unverified | |
| mobile_firefly | 6 | unverified | unverified | 0.5 x 0.5 | |
| naga (body) | unverified (spec 120 / 200 / 250) | unverified | 0.6 at start | 1.75 x 3.0 | the naga hitbox was open in the spec; source gives this |
| naga_segment | 250 | 1000 (pool field) | unverified | 1.75 x 1.95 | 250 is the max-health value; the 1000 field is the segment pool. Spec said pool 1000 and health 1000-pool: unverified which is health |
| twilight_lich | 100 | unverified | unverified | 1.1 x 2.5 | |
| lich_minion | unverified | unverified | zombie base | zombie base | |
| hydra (part) | 1000 for hydra parts | unverified | unverified | 16 x 12 (size call in hydra class, unverified as the box) | spec health 360 for the main hydra is not confirmed by this slice |
| tower_boss | 30 | unverified | flight | 16 x 24 | |
| tower_ghast | 30 | unverified | flight | 4.0 x 6.0 | |
| mini_ghast | inherited from tower ghast (30) | unverified | flight | 1.1 x 1.5 | extends the tower ghast class |
| minoshroom | 120 | unverified | unverified | 1.49 x 2.9 | |
| quest_ram | 7 | unverified | unverified | 1.25 x 2.9 | |

Notes on section 5 values that this slice reads and that differ from the spec:
- Hostile wolf: source max health 10, spec said inherited 8. Source wins.
- Naga segment: max health 250, not the 1000 the spec gives as the segment pool.

Not read in this slice (all "unverified"): melee attack damage, armour, experience for most rows, drops and chances, water or sunlight behaviour, and fire immunity. Special attacks by reference: tower ghast shoots a vanilla-style large fireball at a target in range 10 after its aggro build-up; mini ghast shares that class and its firing direction is set in its own class.

## Job 2: plant metadata (block "plant", metas 0 to 15)

Read from the plant block class: light table, grass-tint table, drop switch, shear, stand rule, random tick.

Light table by meta (0 to 15): 0 to 8 = 0, meta 9 = 3, meta 10 = 8, meta 11 = 5, meta 12 = 0, meta 13 = 8, meta 14 = 0, meta 15 = 0.
Grass tint table: metas 8 and 11 tinted; all others untinted.
Texture: sprite index is 16 plus the meta.
Stand rule: meta 13 and 14 need a root strand or roots below (a root strand under meta 14, or roots meta 0 under). Meta 15 needs a twilight log on one of its six faces. All other metas need grass, dirt or farmland below.
Drop: meta 13 drops one torchberries item and nothing else (no self item). Meta 14 drops nothing. All other metas drop themselves with the meta, count 1.
Shears: every meta can be sheared; the shear gives the block itself with its meta and clears the block.
Random tick: if the world light at the block is below the light table value, the block breaks.
Collision: meta 15 uses a 1/16 inset box; all other metas have no collision.

Names per meta: unverified (the class gives only numbers and sprite indices; names in the spec were not confirmed). Light, where it can stand, drop and shears: as above for each meta. Growth: none in this class. Effect: none.

## Job 3: ghast trap and carminite reactor (block tower device, metas 10 to 13)

- The tower device class has texture entries for metas 10 to 13 only. It has no behaviour for them: no state machine, no timer, no radius, no pull, no spawn, no sound, no particle, no charge rule.
- The creative tab list excludes metas 10 to 13.
- No other class in the source has a ghast trap or carminite reactor block behaviour (the words appear in the mob, item and render classes only).
- Conclusion: the ghast trap (metas 10, 11) and the carminite reactor (metas 12, 13) have no behaviour in the source. Their states, timers, radii and charge needs are unverified and cannot be copied from the source. Do not invent them: the port needs a decision recorded in the ticket (inert block with texture only, or a behaviour defined by the port team).
- Mini ghast and tower ghast fireball damage: unverified. The tower ghast spawns a standard large fireball at a target within 10 blocks, after the aggro build-up (spec: 20 ticks). The damage value of that fireball is not read in this slice.

## Job 4: biome spawn lists

Spawn entries are (class, weight, minimum group, maximum group). The base list (inherited by the forest biome classes that extend it; which biome classes extend it is unverified):

- Bighorn: weight 12, group 4 to 4
- Boar: weight 10, group 4 to 4
- Deer: weight 15, group 4 to 5
- Tiny bird: weight 15, group 4 to 8
- Squirrel: weight 10, group 2 to 4
- Bunny: weight 10, group 4 to 5
- Raven: weight 10, group 1 to 2
- Mobile firefly (ambient list): weight 10, group 8 to 8
- One further animal entry of the base list is an unnamed class: unverified; one more is a sheep-class entry (weight 5, group 4 to 4), unverified which class.

Dark forest (monster list):
- Entry with an unnamed class: weight 1, group 1 to 4
- Entry with an unnamed class: weight 5, group 1 to 4 (two entries)
- Mist wolf: weight 10, group 1 to 4
- Skeleton druid: weight 10, group 1 to 4
- King spider: weight 10, group 1 to 4
- Kobold: weight 10, group 4 to 8

Swamp (monster list):
- Mosquito swarm: weight 10, group 1 to 1
- Unnamed class: weight 10, group 4 to 4
- Unnamed class: weight 10, group 4 to 4

Glacier (animal list): penguin weight 10, group 4 to 4.

Twilight lake (list name unverified): unnamed class weight 10, group 4 to 4.

Underground, hill and structure lists: not read in this slice. Mazes, hills and towers spawn lists: unverified.

## Verification status

- Read and verified in source: hitboxes listed above, speeds listed above, max health listed above, plant light and tint tables, plant drop and shear rules, tower device meta behaviour (absence), biome weights listed above.
- Unverified: melee attack, armour, experience (most rows), drops and chances, water and sunlight, fire immunity, special attack numbers, fireball damage, plant names, ghast trap and reactor behaviour (none exists in the source), underground and structure spawn lists.
