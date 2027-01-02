# Twilight Forust outline, part C2: creatures (second slice)

Scope: twilightforest/entity (creatures, bolts, projectiles not in part C), entity/ai (the tasks listed as missing in part C), written in our own words. Values are read from each class's constructor and overrides. Where a class inherits a value from a vanilla 1.4.7 base and the base was not read, the cell says "inherited" and names the base. Values marked "unverified" were not confirmed.

Meaning of the decompiled getters used below (from how they are called): `aT()` is max health, `c(entity)` is melee attack damage, `bH` is move speed, `a(w,h)` sets the hitbox, `m()`/`bt()` are two float getters whose meaning is unverified (they appear as step or mount offsets).

## Creature table (part C and C2)

Columns: snake_case id | shown name | health | attack damage | speed | armour | experience | hitbox w x h.

| id | shown name | health | attack | speed | armour | experience | hitbox |
|---|---|---|---|---|---|---|---|
| swarm_spider | Swarm Spider | 3 | inherited (vanilla spider, 2, unverified) | inherited (vanilla spider, unverified) | unverified | unverified | 0.8 x 0.4 |
| hedge_spider | Hedge Spider | inherited (vanilla spider 16, unverified) | inherited (vanilla spider, unverified) | inherited (unverified) | unverified | unverified | inherited (vanilla spider 1.4 x 0.9, unverified) |
| king_spider | King Spider | 30 | 6 | 0.35 | unverified | unverified | 1.6 x 1.6 |
| hostile_wolf | Hostile Wolf | 10 | unverified (wolf base) | unverified (wolf base) | unverified | unverified | inherited (wolf base, unverified) |
| mist_wolf | Mist Wolf | 30 | 6 | inherited (hostile wolf base) | unverified | unverified | 1.4 x 1.9 |
| boggard | Boggard | 14 | unverified (hostile base, zombie-pig) | 0.28 | unverified | unverified | 0.8 x 1.1 |
| loyal_zombie | Loyal Zombie | 40 | 7 | 0.3 | unverified | unverified | inherited (vanilla zombie 0.6 x 1.8, unverified) |
| tower_termite | Tower Termite | 15 | 5 | 0.27 | unverified | unverified | 0.3 x 0.7 |
| mobile_firefly | Mobile Firefly | 6 | none (no attack) | inherited (bat base, unverified) | unverified | unverified | 0.5 x 0.5 |
| tiny_firefly | Tiny Firefly | none (not a mob) | none | none | none | none | none (particle-style entity) |
| tower_ghast | Tower Ghast | 30 | fireball (damage unverified) | flight float 0.5 (unverified meaning) | unverified | 160 | 4.0 x 6.0 |
| mini_ghast | Mini Ghast | inherited (tower ghast 30) | fireball (unverified) | inherited | unverified | inherited (160, unverified) | 1.1 x 1.5 |
| tome_bolt | (projectile, not a creature) | none | 6 on hit | none | none | none | none |

Notes on the rows:
- Swarm spider: health is 3 (the value returned by its max-health override). It sets its size field to 2 in the constructor and, on the first tick, spawns 1 or 2 more swarm spiders (retrying once if the spot fails). The spawn-more flag is cleared after the first tick.
- Hedge spider: adds no stats. It is a spider that targets players within 16 blocks, and on death credits the hunter and hedge-maze achievements when its chunk lies in the hedge maze feature.
- King spider: 1.6 x 1.6, move speed 0.35, health 30, attack 6, and it does not despawn (`g_` returns false, the despawn check, unverified). On death it spawns a skeleton druid at its position and the druid rides the king spider's body (the druid is then mounted, see the druid part). Tasks (priority order from the constructor): 2 melee-attack nearest player (speed 0.35), 3 avoid-or-chase helper (speed 0.35, class name not read), 6 wander (0.2), 7 watch player (6.0), 8 look idle. Targets: revenge at priority 2, nearest player within 16 blocks at priority 2 with sight required.
- Hostile wolf: health 10. It is a wolf-family hostile that cannot be fed or interacted with (feeding and interaction both return false). It targets the nearest player within 16 blocks at priority 4 with sight required. On a daylight world (difficulty 0 = peaceful) it removes itself on each tick. Spawns only where the light level check passes (or inside the hedge maze). Awards the hunter achievement to a player who kills it.
- Mist wolf: extends the hostile wolf. Health 30, bite 6. When it hits a player whose brightness is below 0.1, it poisons the player (effect id unverified, see Corrections). Hitbox 1.4 x 1.9. Texture `mistwolf.png`.
- Boggard: a shy hostile. Health 14. Its base is a pig-zombie-type hostile: texture `pigzombie.png` for the sprite. Sounds are the redcap sounds (`mob.tf.redcap.redcap`, `.hurt`, `.die`). Tasks: 0 swim, 2 charge (speed 0.55, the charge AI), 3 melee-attack nearest player (0.28), 6 wander (0.28), 7 watch player (8.0), 7 look idle. Targets: revenge at priority 1; nearest player within 16 at priority 2 with no sight check. Shy when not recently hurt. Death drops: the `ag` item (unverified id) at a 1-in-6 chance with count 1 + looting; the `g` item (unverified id) at a 1-in-9 chance with count 1 + looting. The maze-map focus is also added at a 1-in-5 chance with count 1 + looting (set in its drop method; unverified which of the two). Hunter achievement; hill-1 feature achievement when its chunk is that feature.
- Loyal zombie: a zombie-family ally. Health 40, hit 7, knockback 0.2 on the target's x. Speed 0.3. Hitbox inherited from vanilla zombie. Cannot breed (child method returns null). It sets a held item at spawn when no item is held in slot 0 (the item is unverified; it is given a 100-tick value). Tasks: 1 swim, 3 wander-away (0.4), 4 melee-attack hostile mobs (speed 0.3), 5 wander (speed 0.3, range 10, interval 2), 7 wander (0.3), 9 watch player (8.0), 9 look idle. Targets: revenge priority 1, nearest hostile mob (the `qj` class) within 16 blocks priority 4 with sight required.
- Tower termite: a hostile silverfish-type with health 15, hit 5, speed 0.27, hitbox 0.3 x 0.7, texture `towertermite.png`. Sounds are the vanilla silverfish sounds (`mob.silverfish.say`, `.hit`, `.kill`). It does not take part in the default ground-stuck check (`f_` returns false, unverified meaning). Tasks: 0 swim, 1 melee-attack player (0.27), 2 wander (0.27), 3 watch player (8.0), 4 look idle. Targets: revenge priority 1 with allies; nearest player within 8 blocks priority 2 with sight required. It has an ally-summon cooldown field.
- Mobile firefly: a flying critter (extends the bat base). Health 6, hitbox 0.5 x 0.5. It does not fall, cannot be pushed by other entities (empty push method), and does not collide to damage (bump method empty). Its speed is 0.1 of the base (air speed; unverified exact value). Each tick it damps its horizontal motion to 0.6. It picks a random flight target within a short radius and drops the target when it leaves the world, is below height 1, or comes within 4 blocks. Sounds are the bat sounds (`mob.bat.hurt`, `mob.bat.death`).
- Tiny firefly: a short-lived glow entity (not a mob). Life 10 to 30 ticks (10 + random 0..20); half-life is half its life. Glow brightness rises to 1.0 in the first half of life, then falls to 0 in the second. Random glow size 0.2 to 0.8 (0.2 + random * 0.6). Spawner not read in this slice. No save data.

## Ghasts (entity/ghast family, rows for the table)

- Tower ghast (`tower_ghast`): health 30, hitbox 4.0 x 6.0, texture `towerghast.png`. Aggro range 64 blocks, stare range 32, wander factor 16. Experience on death 160. Its combat value 8 (the mounted/bv getter; meaning unverified). Float getter `aX` returns 0.5 (meaning unverified). Attack: spits a fireball at its target (fireball entity from the base ghast class; damage not read) with a 1-in-6 chance after each shot of turning aggression off; plays the ghast shot event. When hit by a living entity it targets that entity and turns aggressive.
- Mini ghast (`mini_ghast`): extends tower ghast. Hitbox 1.1 x 1.5, aggro 16, stare 8, wander 4, combat value 16 (per part C). Does not attack a player wearing a carved pumpkin.

## Tome bolt (projectile)

- Projectile base. Gravity constant 0.003. Trail: 5 critical-hit particles per tick (same as nature bolt). On hitting a living entity it deals 6 damage and applies one potion effect (id unverified, obfuscated name) at amplifier 1, duration by difficulty: difficulty 0 3 s, difficulty 2 7 s, difficulty 1 and 3 9 s. On impact it spawns 8 item-crack particles using the book item. Removes itself on impact.

## Projectiles (bolts)

- Moonworm shot: projectile base. Gravity constant 0.5. Trail: none. Full-brightness render (light value 15728880). Impact handled by the projectile base (not read in detail).
- Nature bolt: projectile base. Gravity constant 0.003. Trail: 5 critical-hit particles per tick inside a 0.5-block box around it. On hitting a living entity it deals 2 damage (unverified: the damage value is passed in the impact call) and poisons the target by difficulty: difficulty 0 no poison, difficulty 2 (normal) 3 seconds, difficulty 1 and 3 7 seconds (duration is strength times 20 ticks, amplifier 0; effect id unverified, see Corrections).
- Slime projectile: projectile base. Gravity constant 0.006. Trail: 2 slime particles per tick. Hit handler is an override (details not read).
- Tome bolt and tower ghast attack: not read in this slice (unverified).
- Charm effect: not a mob. A rendered entity that orbits its owner at 1.75 blocks in front of the owner's look direction. Default item when constructed without an item: charm of life 1. Owner id and item id are synced (slots 17 and 16). It is a visual for worn charms.

## AI tasks (entity/ai)

- Avoid frontal attack (redcap): when the redcap's target is 3 to 6 blocks away and looking at it (within 60 degrees of the redcap's facing), it moves to a point 5 blocks away on a circle around the target, on the left or right side chosen at construction (random boolean). It keeps moving until it reaches the point or the target leaves the 3-to-6 band or stops looking. Its look rotation is 30 degrees per tick. Priority 1 in its redcap.
- Bird fly: each tick, with a 1-in-120 chance when the entity's air counter is under 100 and no flight is running, it starts a flight of 80 ticks. While flying it damps its x position toward 0.3 by a factor of 0.3 per tick. It prints a debug line on start (do not port).
- Eat loose (quest ram): when a dropped item of the target block id is within 2 blocks and not already a color the ram has, it moves toward the item, and on reaching 6.25 squared distance (2.5 blocks) it consumes the item, adds the colour, plays the add-colour animation for 50 ticks. Delay of 100 ticks after finishing. Used by the quest ram only (quest ram class not read).
- Find loose (quest ram): same as eat loose but searches within 16 by 4 by 16 blocks and pursues at a given speed; stops when within 2.5 blocks. Delay 100 ticks after finishing. Priority 3.
- Flock target (`EntityAITFFlockTarget`): on start, collects the current targets of all same-class creatures within 16 by 4 by 16 blocks, picks one at random, and makes it its own target (32-block range). Stops by clearing the target.
- Flock to same kind: every tick with a 1-in-40 roll, it takes the centre of same-class creatures within 16 by 4 by 16 blocks. If the centre is at least 5 blocks away (squared 25), it moves toward the centre; re-paths every 10 ticks at its speed. Runs while the distance to the centre stays between 5 and 16 blocks (squared 256). Priority 1 in its owner.
- Kidnap rider (pinch beetle): when it has a rider and a 1-in-5 roll passes, it picks a random point 5 blocks away (within 4 vertical) and moves there at its speed. Continues while the path is not finished. Priority 1.
- Panic on flock death: if any same-class creature within 4 by 2 by 4 blocks has a hurt timer above 0, or it is already fleeing, it picks a point 5 blocks away and flees at its speed for 40 ticks. For a kobold it sets the panicked flag on start and clears it on stop (stop subtracts 20 from the remaining timer). Priority 1.
- Redcap base (abstract helper): shared checks. Looks for a TNT block within a given range (cube search). Checks for a lit primed TNT entity nearby. Checks whether a target is looking at the redcap (within 60 degrees).
- Redcap light TNT: when a TNT block is within 8 blocks, it swaps its held item to a flint and steel, walks to the block at its speed, and within 2.4 blocks it lights the TNT (primes it with fuse) and removes the block. After that it re-equips its pick and waits 20 ticks. Priority 3.
- Redcap plant TNT: active when its target is within 5 blocks (squared 25), not looking at the redcap, the redcap has TNT remaining, no lit TNT is within 8 blocks, and no TNT block is within 5 blocks. It holds TNT in its main hand, places a TNT block at its own position (if the spot is clear), decrements the TNT count and swings. Not interruptible. Resets to the pick on stop. Priority 4 for the sapper.
- Redcap shy: same circle-avoid pattern as avoid frontal attack, but only while the redcap is shy (not recently hurt). Starts when the target is 3 to 6 blocks away and looking at the redcap; moves to a point 5 blocks away on a circle at the chosen side; the side is a random boolean taken at construction. Stops when the redcap is no longer shy, the target leaves the 3-to-6 band, or it stops looking. Priority 1 in its owner.

## Items and sounds referenced

- Sounds: `mob.tf.redcap.redcap`, `mob.tf.redcap.hurt`, `mob.tf.redcap.die` (boggard uses these); `mob.silverfish.say`, `mob.silverfish.hit`, `mob.silverfish.kill` (tower termite); `mob.bat.hurt`, `mob.bat.death` (mobile firefly).
- Items: maze map focus (`TFItems.mazeMapFocus`, boggard); charm of life 1 (`TFItems.charmOfLife1`, charm effect default).

## Oddities and bugs

- Boggard, tower termite and the redcap-family sounds reuse other mobs' sounds. The port should use the same sound keys (provide new OGG for the `tf` keys if the jar has none).
- Hostile wolf despawns on peaceful difficulty on every tick. Keep that rule.
- Nature bolt and mist wolf poison use different duration tables (see Corrections). Keep both.
- The tower termite and loyal zombie targeting uses the same revenge-plus-nearest pattern as the other hostiles. Keep priorities.
- Unverified: item ids for the boggard drops, deer drops, kobold extra drop, tiny bird tempt item, mosquito potion id, and the potion id used by mist wolf and nature bolt. These are obfuscated field names; numeric ids are not in the classes read.

## Corrections to part C

1. Mist wolf poison (part C does not list it). Difficulty 0 and 1: no poison. Difficulty 2: 7 seconds. Difficulty 3: 15 seconds. Amplifier 0. Only when the brightness of the player is below 0.1. Part C's mosquito table (7/7/15/30 s for difficulty 0/1/2/3) was not re-checked here.
2. Nature bolt poison (part C does not list it). Difficulty 0: none. Difficulty 2: 3 seconds. Difficulty 1 and 3: 7 seconds. Amplifier 0.
3. Part C says the redcap-family, kobold and boggard shy checks use sight; boggard's nearest-player target has no sight check (false), unlike the redcap. Verify in the redcap spec.
4. Part C's "Tower golem registers two AI tasks at priority 2" was not re-checked in this slice.
5. Part C's wraith stats were not re-checked here.
6. The mobile firefly's movement constant (0.1 flight speed) is taken from the constructor-override, not the base; unverified against the bat base.

## Unverified (summary)

- Armour values for every creature in this part.
- Experience values not returned by a read method (all rows except those named in part C).
- Inherited health and speed for hedge spider, hostile wolf base, loyal zombie hitbox, mobile firefly base speed.
- Meaning of `m()` and `bt()` getters (king spider 1.9 and 2.0; swarm spider 0.5 and 0.5).
- Tome bolt and tower ghast attack, redcap shy AI, slime projectile impact, moonworm shot impact.
- Numeric item and potion ids for every slot named above.
