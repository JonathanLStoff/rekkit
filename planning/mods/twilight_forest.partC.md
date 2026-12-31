# Twilight Forust outline, part C: creatures (partial)

Scope: twilightforest/entity/* minus bosses, their parts and projectiles, plus entity/ai/* and TFCreatures. Written in our own words. Coverage is partial (see "Missing" at the end). Health and speed values come from base classes that were not read, so health is "unverified" unless stated. The move-speed field used by the AI tasks is given as "speed" (it is the value passed into the chase and wander tasks).

## Registry (TFCreatures)

- `registerTFCreature(class, name, id, bgEgg, fgEgg)`: when the creature-compatibility option is on, also registers a global id. Always registers a mod entity with tracking range 80, update interval 3, velocity sent = true. Stores a spawn egg with the two colours.
- `registerTFCreature(class, name, id)`: same without an egg.
- Spawner name: the base name when compatibility is on, otherwise `TwilightForest.<name>`.
- Lookup by id: constructs the class with the world argument; unknown id prints a skip message and returns null.
- Egg colours and numeric ids per mob are not in TFCreatures; they are in the mod's main class (unverified here).

## Common behaviours

- Passive birds (bird base): no fall damage. Flap animation: while airborne `flapIntensity` climbs 1.2 per tick to a max of 1; on ground it falls 0.3 per tick to 0. `flapSpeed` decays by 0.9 per tick, is reset to 1 while airborne, and `flapLength` grows by `flapSpeed * 2` per tick. Horizontal drift is damped by 0.6 while falling on the ground. Default drop is one feather.
- Hunter achievement: the passive mobs (bighorn, squirrel, bunny, deer, boar, tiny bird, raven, penguin, kobold-family, wraith, redcap, tower golem, etc.) award the "Twilight Hunter" achievement to a player whose ranged or melee source kills them.
- Hostile mobs that use the shared "shy" flag (redcap, kobold) report shy only when not recently hurt (hurt timer 0).
- Hostile target setup (redcap, kobold, minotaur, slime beetle, fire beetle, pinch beetle, mosquito swarm, tower golem, skeleton druid, death tome): revenge target at priority 1; nearest player within 16 blocks at priority 2 (the 16-block sight check is `true`, meaning it needs line of sight).

## Passive / neutral animals

### Bighorn (EntityTFBighorn)
- Hitbox 0.9 wide x 1.3 tall. Texture `bighorn.png`.
- Fleece colour: on spawn, 50% a fixed colour 12, otherwise a random colour 0-14 (wool colour index).
- Breeding: child takes the fleece colour of one parent chosen at random. Adult body is a sheep-like base (health, speed unverified).
- Kill credit: hunter achievement.

### Bird base (EntityTFBird, abstract)
- Used by tiny bird, raven, penguin. Never takes fall damage. Flap state as above.

### Tiny bird (EntityTFTinyBird)
- Hitbox 0.3 x 0.7. Step height 2.0. Texture by type.
- Four types, picked at spawn by a random number 0-3: 0 brown, 1 blue, 2 red, 3 gold. Stored in a synced data slot (id 16, a byte), saved as `BirdType`.
- Sounds: chirp on idle `mob.tf.tinybird.chirp`; hurt and death `mob.tf.tinybird.hurt`.
- XP 1 (the value returned by the xp method is 1).
- Drop: feather.
- Pathing: penalty 200 on a 'fire/lava'-type floor, 15 on the second type, 9 on the third, else the default light-based penalty. Use the same path cost table as the other birds.
- Behaviours (priority order, from the task list): 0 swim, 1 wander-with-flee/look (EntityAI with 0.38), 2 tempt by an item (speed 0.18, the item is the one id returned by a seed-type lookup; unverified which), 3 flee from player (speed 0.23, range 2.0 and 0.4), 5 wander (speed 0.25), 6 watch player range 6.0, 7 look idle.
- Fly-to-target: uses the bird flight task (not read).

### Raven (EntityTFRaven)
- Extends bird base. Hitbox 0.3 x 0.7. Step 1.0. XP 10.
- Sounds: call `mob.tf.raven.caw` on idle; squawk `mob.tf.raven.squawk` on hurt and death.
- Drop: a feather item (the TF feather).
- Uses a custom look helper (`EntityTFRavenLookHelper`) that is ticked each update.
- Tasks: 0 swim, 1 wander/flee (0.38), 2 tempt (0.18, item as tiny bird), 5 wander (0.25), 6 watch player (6.0), 7 look idle. No flee-from-player task.
- Pathing penalties identical to tiny bird.

### Penguin (EntityTFPenguin)
- Extends bird base. XP 10. No idle sound (returns null), so it is silent.
- Tasks: 0 swim, 1 flee/wander (0.38), 2 panic-type task (0.25), 3 tempt with item id `up.aU` (the fish-class item; unverified name, speed 0.25), 4 breed (0.28), 5 wander (0.25), 6 watch player (6.0), 7 follow other penguins within 5.0 blocks at speed 0.02 (flocking), 8 look idle.
- Breeding: creates a new penguin (no baby size or colour).
- Breed food: item `up.aU` (same as tempt item). Not a rideable mount.

### Squirrel (EntityTFSquirrel)
- Hitbox 0.3 x 0.7. Step 1.0. Texture `squirrel2.png`. XP 1.
- No idle/hurt sound in the code (sound methods are `none`/default); unverified which sounds it uses.
- Tasks: 0 swim, 1 breed (0.38), 2 tempt with item `up.S` (speed 0.18), 3 flee player (0.23, range 2.0, 0.4), 5 wander (0.25), 6 wander (0.38), 7 watch player (6.0), 8 look idle.
- Fall damage: none. Pathing: penalty 12 on the cell under water-like material, 15 on the second material, 10 on the third, else light-based.
- Drop: none recorded (nothing in the class; default drop table unverified).

### Bunny (EntityTFBunny)
- Hitbox 0.3 x 0.7. Step 1.0. XP 1. Synced variant id (slot 16), saved as `BunnyType`.
- Variant chosen at spawn: random 0-3. Textures: 0 and 1 dutch, 2 white, 3 brown.
- No sounds in the code (default).
- Tasks: 0 swim, 1 flee-like (0.38), 2 tempt with item `up.S` (0.18), 3 flee player (0.23, 2.0, 0.4), 5 wander (0.25), 6 wander (0.38), 7 watch player (6.0), 8 look idle.
- Pathing: -1 on water and lava (impassable), 10 on the third material, else light-based.

### Deer (EntityTFDeer)
- Hitbox 0.7 x 2.3. Texture `wilddeer.png`. No idle or hurt sound (sound methods null); no step sound.
- Interaction: if the player holds item `up.aw` (a feed item, unverified name) the deer does not run its normal interaction.
- Breeding: child is a new deer (no baby size). Breed food: same item as interaction (unverified).
- Drops on death:
  - A first loop of `nextInt(3) + nextInt(1 + looting)` of item `up.aF` (unverified: likely bones or leather; flagged).
  - A second loop of `nextInt(3) + 1 + nextInt(1 + looting)` of venison: cooked venison (`TFItems.venisonCooked`) if the deer was on fire at death, otherwise raw venison (`TFItems.venisonRaw`).
- Hunter achievement on player kill.

### Boar (EntityTFBoar)
- Hitbox 0.9 x 0.9. Texture `wildboar.png`. Based on the pig base (health and speed unverified). Breeding creates a new boar. Hunter achievement.

### Penguin, bird and bunny pathing (summary)
- Birds and bunny pathing uses the water/lava costs above; squirrel uses the same three-cost pattern with 12, 15, 10.

## Hostile mobs

### Wraith (EntityTFWraith)
- Texture `ghost-crown.png`. Moves through the air (no gravity path; uses waypoints). Move speed field 0.5 (the largest of the set).
- Attack strength 5 (per-hit damage field). XP 20. Not fire-immune (returns false from the fire-immunity check).
- Waypoint movement:
  - Picks a new random waypoint within 16 blocks on each axis when it is closer than 1 block or further than 60 blocks away.
  - Every 2 to 6 ticks (random 2 + 0..4) it nudges velocity 0.1 toward the waypoint if the path is clear; if not, resets the waypoint to its own position and drops the target.
- Targeting: when it has no target (or the aggro cooldown has run out), it searches for a player; a found player sets `aggroCooldown = 20`. While aggro > 0 it attacks the target: melee if it can reach, else a blocked-entity attack.
- Daylight behaviour: an extra check on each update (if the world is in daylight and the entity sits in a block of a certain light, a random chance to burn; unverified which block).
- Drop and sound: not read.

### Redcap (EntityTFRedcap)
- Texture `redcap.png`. Hitbox 0.9 x 1.4. Move speed 0.28. XP 20. Attack reach field `bp` set to 0.2 for both arm slots (hand drop chance is 0.2 for the main hand and off hand).
- Held items: main hand iron pickaxe (`up.g`), off hand flint and steel (`up.i`) is an item stack in slot 1; the TNT stack `amq.ap` is used for the sapper. Held items are fixed per variant.
- Sounds: idle `mob.tf.redcap.redcap`, hurt `mob.tf.redcap.hurt`, death `mob.tf.redcap.die`.
- Drop: item `up.m` (coal class, unverified) at normal drop rate.
- Tasks: 0 swim, 1 ranged-avoid of player (speed 0.28, 2.0, 0.5), 2 shy (flee/avoid the player; the redcap is shy when not hurt recently), 3 light TNT (prime a TNT block near the player), 5 attack nearest player (speed 0.28, no sight requirement false), 6 wander (0.28), 7 watch player (8.0), 7 look idle.
- Data saved: `TNTLeft` (int). TNT remaining is 0 for the base redcap.

### Redcap sapper (EntityTFRedcapSapper)
- Extends redcap. XP 30. Starts with 3 TNT (`setTntLeft(3)`).
- Gear: ironwood boots in the feet slot, ironwood pickaxe in the main hand (overrides the base iron pickaxe).
- Armour value: base armour + 2, capped at 20.
- Extra task at priority 4: plant TNT (places TNT blocks and lights them; uses the TNT count).
- Sound and hitbox inherited from redcap.

### Kobold (EntityTFKobold)
- Texture `kobold.png`. Hitbox 0.8 x 1.1. Move speed 0.28. XP 13. Shy flag like redcap.
- Sounds: idle `mob.tf.kobold.kobold`, hurt `mob.tf.kobold.hurt`, death `mob.tf.kobold.die`.
- Drop: a stick-class item (`up.T`, unverified name) at normal rate.
- Extra drop: 50% chance (nextInt(2) == 0) of item `up.bq` (unverified: likely a bottle or dye) with count `1 + looting`.
- Panic: a synced byte (slot 17). When panicked it sets the byte to 127 and emits 2 "splash" particles per tick at its body position; cleared by setting 0.
- Tasks: 0 swim, 1 panic when its flock dies (speed 0.38), 2 melee-like flee (0.28), 3 attack nearest player (0.28), 4 flock to same kind (0.28), 6 wander (0.28), 7 watch player (8.0), 7 look idle.
- Targeting: revenge (priority 1, 16-block range via `og(this, true)`), nearest player within 16 blocks (priority 2).

### Minotaur (EntityTFMinotaur)
- Texture `minotaur.png`. Move speed 0.25. XP 30. Held item: `up.J` in the hand (unverified name, probably a bow-class item).
- Sounds: idle `mob.cow.say`, hurt and death `mob.cow.hurt`, step `mob.cow.step` at volume 0.15.
- Drops: `nextInt(2) + nextInt(1 + looting)` of `TFItems.meefRaw` (raw meef); if burning at death, cooked steak (`TFItems.meefSteak`) instead.
- Charge state: synced byte (slot 17), 127 while charging. Charging: while charging the hit target is pushed up by 0.4 blocks and the "iron golem throw" sound plays at volume 1.0 pitch 1.0. Charging also raises the body's head-rotation field by 0.6 per tick.
- Charge AI (priority 2, speed 0.55): targets the attack target when 4 to 8 blocks away (squared distance 16 to 64), the minotaur is on the ground, and a charge point 2.1 blocks from the target exists with a clear line of sight. Then windup = 15 + random(30) ticks; then charges along the point. Chance to start is 1 in 1 (every eligible tick).
- Tasks: 0 swim, 2 charge (0.55), 3 melee attack (0.25), 6 wander (0.25), 7 watch player (8.0), 7 look idle.

### Maze slime (EntityTFMazeSlime)
- Slime subclass. Texture `mazeslime.png`. Spawn size: 2 or 4 (`1 << (1 + random(2))`).
- Sets the attack damage field to size + 3 on resize.
- Max health: 2 times size squared (`aT`).
- Sound volume scale: 0.1 times size.
- Death: drops the charm of keeping level 1 (`TFItems.charmOfKeeping1`), count 1.
- Death-split children: a new maze slime of the same class (inherits size rules).
- Particle: on hit, uses the tile-crack particle for the mazestone block (`TFBlocks.mazestone`, meta 1).
- Spawn rule: needs a block-light level below a random threshold of 32, a sky/ambient level not above random(8), no other entity or solid cover, and it spawns only in darkness (checked in the spawn method). Spawns when the world is in a dark state (day level check is `s > 0`).

### Slime beetle (EntityTFSlimeBeetle)
- Texture `slimebeetle.png`. Hitbox 0.9 x 1.75. Move speed 0.23. XP 25. Step height 0.25 (field returned by the step method).
- Sounds: idle none, hurt `mob.spider.say`, death `mob.spider.death`, step `mob.spider.step` volume 0.15.
- Contact damage method returns 4 (2 hearts).
- Ranged attack: magic attack AI with id SLIME (4), cooldown 30 ticks, speed 0.23. Projectile: slime projectile (its class is not read).
- Tasks: 0 swim, 2 melee (0.23, 2.0, 0.4), 3 magic attack (0.23, id 4, 30 ticks), 6 wander (0.23), 7 watch player (8.0), 8 look idle.
- Hunter achievement on player kill.

### Magic attack AI (EntityAITFMagicAttack, shared)
- Ids: NATURE 1, TOME 2, LICH 3, SLIME 4. Each id spawns a different projectile (nature bolt, tome bolt, lich bolt, slime projectile).
- Starts when the host has a target and a random roll passes the chance (default 1.0; the chance is a float, rolled 0-1 and must be at or below the chance).
- Keeps running while the target exists or the path is not finished.
- Each update: if the target is within 100 blocks and the host has seen it for 20 ticks, the host stops moving; otherwise it moves toward the target at the given speed.
- The attack timer is `time` ticks (the value given: 30 for slime beetle, 60 for the death tome in the death tome line, 30 for others). Projectile fire rate follows the timer; exact firing code not read.

### Fire beetle (EntityTFFireBeetle)
- Texture `firebeetle.png`. Hitbox 1.1 x 0.75. Move speed 0.23. XP 25. Synced flag slot 17 for breathing.
- Constants: BREATH_DURATION 10 ticks, BREATH_DAMAGE 2 (half-hearts? per tick hit, unverified).
- Sounds: hurt `mob.spider.say`, death `mob.spider.death`, step `mob.spider.step` volume 0.15.
- Drop: item `up.M` (unverified; probably a fire-class item), normal rate.
- Breath AI (priority 2, speed 0.23, range 5.0 blocks, max time 30 ticks, chance 0.1 per check):
  - Start: target within 5 blocks, can see it, roll below 0.1. Sets breathing on the beetle.
  - Aims at the target each tick.
  - After more than 5 ticks of breathing (`maxDuration - durationLeft > 5`), each tick calls the breath attack on the head-look target.
  - Stops after the duration runs out, or the target dies or leaves range.
- Tasks: 0 swim, 2 breath (above), 3 melee (0.23), 6 wander (0.23), plus targeting.

### Pinch beetle (EntityTFPinchBeetle)
- Texture `pinchbeetle.png`. Hitbox 1.2 x 1.1 at rest; becomes 1.9 x 2.0 while it has a rider (carrying a captured player).
- Move speed 0.23. XP 40. Armour value base + 2, capped at 20.
- Sounds: hurt `mob.spider.say`, death `mob.spider.death`, step `mob.spider.step` at 0.15.
- Tasks: 0 swim, 1 kidnap rider (speed 0.4; grabs the player), 2 charge (speed 0.4, same charge AI as minotaur), 4 melee (0.23), 6 wander (0.23), 7 watch player (8.0), plus targeting.
- Kidnap and carrying: details in the kidnap AI, not read (unverified).

### Tower golem (EntityTFTowerGolem)
- Texture `towergolem.png`. Hitbox 1.6 x 2.8. Move speed 0.25. XP 40. Armour base + 2, cap 20. Holds its arm up while attacking (attack timer 10 ticks).
- Attack: sends an animation byte 4 to clients, then the melee; on hit pushes the target up 0.4 blocks; plays `mob.irongolem.throw` at 1.0, 1.0.
- Sounds: idle none, hurt `mob.irongolem.hit`, death (unverified).
- Tasks: 2 melee (0.25), 6 wander (0.16), 7 watch player (6.0), 8 look idle; targeting: revenge and nearest player (16).

### Tower ghast (EntityTFTowerGhast, carminite ghastguard)
- Texture `towerghast.png`; eye states: `towerghast_openeyes.png` (aggro 1) and `towerghast_fire.png` (aggro 2). Hitbox 4.0 x 6.0. XP 30. Fly-style.
- Aggro range 64 blocks, stare range 32 blocks, wander factor 16 blocks.
- Death exp: 160 (the death XP value).
- Health and damage not in this class (base ghast values, unverified).
- Each tick: when its light level is above 0.5, it adds 2 to a counter (`bB`); spawns "reddust" particles half the time at random points in its box.
- Attack and fire-ring behaviour: not read (unverified).

### Mini ghast (EntityTFMiniGhast)
- Extends tower ghast. Hitbox 1.1 x 1.5. Texture `towerghast.png`. Aggro range 16, stare range 8, wander factor 4. Mounted-attack value 16 (`bv` = 16 versus 8 for tower ghast).
- Attack-check override: a player wearing the carved pumpkin (head armour block id `amq.bd`) is not attacked. Within 3.5 blocks and in line of sight it attacks. Otherwise it checks the look angle from the player toward the ghast; the look-angle check decides the attack.

### Skeleton druid (EntityTFSkeletonDruid)
- Undead creature type. Texture `skeletondruid.png`. Move speed 0.25. XP 20. Held item: a bow (`up.R`).
- Sounds: idle `mob.skeleton.say`, hurt `mob.skeleton.hurt`, death `mob.skeleton.death`, step `mob.skeleton.step` at 0.15.
- Drops (with looting L):
  - `nextInt(3 + L)` of torchberries (`TFItems.torchberries`).
  - `nextInt(3 + L)` of item `up.aX` (unverified; probably bone or arrow).
- Ranged attack: nature bolt via the ranged-bolt AI, priority 4, speed 0.25, cooldown 60 ticks, range 10.0 blocks.
- Tasks: 1 swim, 2 flee (task `nz`), 3 melee-avoid (0.25), 4 ranged nature bolt (0.25, 60, 10.0), 5 wander (0.25), 6 watch player (8.0), 6 look idle.

### Mosquito swarm (EntityTFMosquitoSwarm)
- Texture `mosquitoswarm.png`. Hitbox 0.7 x 1.9. Step 2.1. Move speed 0.23. XP 12.
- Sound: idle `mob.tf.mosquito.mosquito`.
- On a successful hit against a living target: poisons it (potion id `ll.s.H`, unverified name) at amplifier 0 for:
  - 7 seconds on easy and normal difficulty (difficulty 1 and 0),
  - 15 seconds on difficulty 2,
  - 30 seconds on difficulty 3.
- Tasks: 0 swim, 3 melee (0.23), 6 wander (0.23), plus revenge and nearest-player targeting.

### Death tome (EntityTFDeathTome)
- Texture `/item/book.png` (the book sprite). Move speed 0.25. XP 30. Flying-style; floats and does not fall.
- Magic attack AI: id TOME (2), cooldown 60 ticks, speed 0.25.
- Particles: an "enchantmenttable" particle, one per tick, around its box, drifting upward at 0.5.
- Drop on death: one enchanted book (`up.aK`) with a 50% chance (nextInt(2) == 0), with a fixed 1.0 chance factor (the drop method passes 1.0).
- Damage: doubles the damage when the source is a special "fire-like" type (`k()` check, unverified which damage type); otherwise normal.
- Tome bolt is its projectile (class not read).

### Tower broodling (EntityTFTowerBroodling)
- Subclass of swarm spider. Texture `towerbroodling.png`. Size field `bd` = 3. XP 7. Damage roll: 4 when it is off the ground and a random 50% passes, else 2.
- Splits: `spawnAnother` creates a new broodling (with spawn-more set to false) at 0.9 blocks east/west and north/south of itself, at a random yaw, and only if the spot is free. If the spot is blocked, the new one is removed.

## Items and sounds referenced

- Sound events used: `mob.tf.tinybird.chirp`, `mob.tf.tinybird.hurt`, `mob.tf.raven.caw`, `mob.tf.raven.squawk`, `mob.tf.redcap.redcap`, `mob.tf.redcap.hurt`, `mob.tf.redcap.die`, `mob.tf.kobold.kobold`, `mob.tf.kobold.hurt`, `mob.tf.kobold.die`, `mob.tf.mosquito.mosquito`, `mob.cow.say`, `mob.cow.hurt`, `mob.cow.step`, `mob.spider.say`, `mob.spider.death`, `mob.spider.step`, `mob.irongolem.throw`, `mob.irongolem.hit`, `mob.skeleton.say`, `mob.skeleton.hurt`, `mob.skeleton.death`, `mob.skeleton.step`. The "tf" sounds must be provided as new OGG assets (sound files not checked; unverified which exist in the jar).
- Named items used: TFItems `venisonCooked`, `venisonRaw`, `meefRaw`, `meefSteak`, `charmOfKeeping1`, `torchberries`, `ironwoodPick`, `ironwoodBoots`, `feather`; TFBlocks `mazestone`.

## Oddities and bugs

- Several item and potion ids are only given as obfuscated slot names in the Java (for example the deer's first drop, the kobold's extra drop, the tiny bird's tempt item, the mosquito's potion). They are marked unverified above and must be read from the item and potion tables before the port.
- Health, base damage and armour for most creatures come from base classes not read here (passive animal, hostile base, bird base, ghast base). Marked unverified.
- The bird base sets a fixed pathing cost table that is shared by tiny bird, raven and penguin; the port should keep one shared table.
- Tower golem registers two AI tasks at priority 2 (charge-free melee and a targeting task); keep the same priority to preserve order.
- The wraith's daylight burn check is not fully read. Recommend: wraiths take no burn damage unless the light check is confirmed.
- Mosquito poison durations scale with difficulty; keep the 7 / 15 / 30 second table.

## Missing (not read, turn budget)

- Entities not read: swarm spider, hedge spider, king spider, hostile wolf, mist wolf, boggard, loyal zombie, tower termite, tiny firefly, mobile firefly, moonworm shot, charm effect, slime projectile, nature bolt, tome bolt, tower broodling base (swarm spider), emitter spark, twilight wand bolt, raven look helper, redcap-family AI details.
- AI not read: avoid frontal attack, bird fly, eat loose, find loose, flock target, flock to same kind (only its call read), panic on flock death (its call read), kidnap rider, redcap base, redcap shy, redcap light TNT, redcap plant TNT, magic attack projectile firing code, fire breath projectile details, charge attack tail.
- Egg colours and numeric ids (in the mod main class, not read).
- Health, base armour and drop tables for the passive base class.
- Spawn tables and biome lists for every creature (not read).
- Breeding food for the tiny bird, raven, squirrel, bunny (same as tempt items above; ids unverified).
