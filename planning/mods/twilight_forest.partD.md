# Twilight Forust outline, part D: bosses, minions, projectiles, spawners

Scope: naga, naga segment, lich, lich minion, lich bolt, lich bomb, twilight wand bolt, hydra (body, heads, necks, mortar), tower boss (ur-ghast), minoshroom, quest ram, and the naga, lich and hydra spawner tile entities. Behaviour is written in our own words. "Unverified" marks anything not confirmed in the classes read.

## Shared rules for all bosses

- Boss health bar: each boss syncs its health to the client every tick, so a boss bar can read it. Whether the bar is drawn by the base class or by the mod is unverified.
- Achievements: a player who lands the killing hit gets the "twilight hunter" achievement, plus the boss's own achievement (naga, lich). Minion death by a player gives the hunter achievement only.
- Difficulty: 0 peaceful, 1 easy, 2 normal, 3 hard.
- Bosses despawn when the world is peaceful.

---

## 1. Naga

- id: `twilight_naga`. Shown name: "Naga" (unverified wording).
- Hitbox: head 1.75 x 3.0 blocks. Each body segment 1.75 x 1.95.
- Health by difficulty: easy 120, normal 200, hard 250. Armour: none extra.
- Experience: base value (unverified).
- Immunities: knockback from hits is disabled (the naga is never pushed back by a hit); it is not flagged as in liquid when in water or lava; it is never despawned while its home area is valid. Fall damage and burn immunities: unverified.
- Speed: base movement 0.6, reduced by segment count (see below).

### Segments
- Maximum 12 segments. Each segment has 1/10 of max health: 12 HP on easy, 20 on normal, 25 on hard.
- Segment count = floor(health / segment HP) + 2 when health is above 0; clamped to 0..12. Recomputed after each hit and each heal.
- Adding segments spawns body parts behind the head; removing segments makes the extra ones self-destruct (death counter, then explosion particles).
- Movement speed of the whole body = 0.6 - (segments / 12) * 0.2. Each segment runs 1.25x that speed.
- Segment attacks: touching a living entity that is not a naga does 2 damage (animals take 6, unverified); the segment also sets the head's attack cooldown to 10 ticks.
- Segment damage: all blocked for fire, cactus, suffocation and similar environmental sources. Any other hit on a segment is passed to the head at 2/3 of the damage (rounded), and the segment flashes for 10 ticks.
- Segments are despawned if the head is gone or the world is peaceful. Each segment has no own health pool.

### Health regeneration
- A counter resets on every hit taken. After 600 ticks with no damage it heals 1 HP every 20 ticks and resyncs the segment count.

### Head state machine (ordered)
The head runs one of three long behaviours, chosen in this order each tick:

1. Target acquisition: if there is no target, it looks for a player within the home area (see leash). Target is dropped if the target leaves the home area, is dead, or is more than 80 blocks away.
2. Path choice (checked each tick when no path is active):
   a. No target: wander randomly.
   b. Intimidate timer above 0: stop, count it down. When it reaches 0, flip the orbit direction, then either crumble (if target is above the head) or charge.
   c. Crumble timer above 0: stop, count down 20 to 39 ticks. Each tick, break blocks below the target: pick a random spot within 2 blocks and then within 3 blocks of the target's column; only blocks below the target's feet are broken. When the timer hits 0, charge.
   d. Charge count above 0: count down 4 charge steps. Each step targets a point 14 blocks behind the target at fast speed (40 path speed). When the last step finishes, start the orbit.
   e. Orbit count above 0: count down. Radius alternates 12 and 14 blocks; radius is 16 for the second and third last steps; the very last step uses a 0.1 rotation. When the count ends, start the intimidate.
3. Attack: when target is within 4 blocks horizontally and vertical overlap, if cooldown (20 ticks) is 0, it attacks with 6 damage and, if the head's turning speed is above 0.8, knocks the target sideways by about 1.0 with 0.1 up.

Sequence per fight cycle: orbit (count 15 at spawn) -> intimidate -> crumble (only if target above) or charge -> charge 4 -> orbit (count += 10 + random 0..9) -> intimidate (timer += 15 + random 0..9) -> repeat.

Speeds: slow = turning rate 0.1 and head speed 0; normal = base; fast = charge speed.
The head turns toward the target up to 30 degrees per tick while intimidating and while it has a target; it also randomly sways (20 degree range) when idle.

- Water/lava: when in water or lava, 80% chance per tick to start swimming upward.

### Home area and leash
- Leash box: 46 blocks in X and Z, 7 blocks in Y, centred on the spawner location (spawner sets home).
- Damage from a source outside the home area is ignored (both direct attacker and projectile owner).
- Targets outside the home area are dropped.
- If the naga is leashed when it dies or despawns, the spawner block is put back at the home position.

### Block breaking
- While it has a target and is flagged to break blocks, nearby blocks are broken (exact rules unverified). Crumble mode breaks blocks under the target as above. Each break plays the block's break effect and 20 "crit" particles.

### Drops, sounds, particles
- Drops: not in these classes; inherited from base mob logic (unverified). Plan: use the base naga loot (unverified count).
- Sounds: base sounds (unverified).
- Particles: while dying, 5 explosion particles per tick (large or normal explode chosen randomly). Segment death: 20 large or normal explosion particles when the death counter ends. Crumble: 20 "crit" particles per broken block.
- Music: none found in these classes (unverified).
- Saved data: segment count and damage/heal timer come from base save (unverified exact keys). Home leash saved by base.

### Spawner tile entity (naga)
- Player range: a player within 50 blocks is needed for it to run.
- Visuals while active: 1 smoke and 1 flame particle per tick at random points in the block. Spin angle increases by 1000 / (delay + 200) per tick.
- Delay: starts at 200 + random(0..599) ticks. Counts down only while the world is not peaceful.
- Spawn check: no naga of this type within a 100 x 20 x 100 box around the spawner, else reset delay and stop.
- Spawn position: x and z offset by up to +-4 blocks (random), y offset by -1..+1. Home set to spawner position with leash 46.
- 20 smoke and 20 flame particles around the spawn point, then the spawner block is set to air (one-shot: the spawner vanishes after spawning).

---

## 2. Twilight Lich

- id: `twilight_lich`. Shown name: "Twilight Lich" (from the spawner's name key).
- Hitbox: 1.1 x 2.5 blocks. Fixed max health 100 (not by difficulty).
- Armour: none extra; shield absorbs hits (below).
- Held item by phase: scepter (twilight), scepter (zombie), or none (drops the matching item).
- Immunities: no knockback to shadow clones; cannot be pushed into liquid; immune to damage from another lich; immune to being in liquids; cannot be "popped".

### Shield
- Starts at 5. While shield > 0, the lich takes no health damage. A hit with damage at most 2, or any hit that is not a player attack, only plays the "break" sound. A larger damage hit from a source that qualifies removes 1 shield and plays the break sound.
- Shadow clones ignore damage entirely (fizzle sound, no effect).

### Phases
- Phase = 1 if shadow clone or shield > 0.
- Else phase = 2 if minions left to summon > 0.
- Else phase = 3.

### Phase 1 (shield up)
- Every 15 ticks: "pop" nearby mobs. Within 32 x 16 x 32 of the lich, any mob of the types zombie, skeleton, creeper, spider, cave spider, ghast-like or swarm spider (exact list: six classes plus the swarm spider) that the lich can see is killed (instantly removed with a death effect) and a red magic trail is drawn. One mob per check.
- Teleport toward target's line of sight at timer 60 and spawn shadow clones (up to 2 alive, see clones).
- Attack when target within 20 blocks, attack timer = 0: fire a bolt (if next attack is bolt) or a bomb. Next attack: 2/3 chance bolt, 1/3 chance bomb. Cooldown: 100 ticks.

### Phase 2 (shield gone, minions left)
- Despawn all shadow clones.
- Every 15 ticks: summon a minion on the target if fewer than 3 minions are alive. Each summon uses up 1 of the 9 minions to summon.
- Cooldown state:
  - Target within 2 blocks: melee (lich's melee attack) and cooldown 20.
  - Target within 20 blocks and in range: fire bolt or bomb with cooldown 60. Next attack: 1/2 bolt, 1/2 bomb.
  - Otherwise: teleport to target and cooldown 20.

### Phase 3 (no minions left)
- Only melee: when target within 2 blocks and vertically overlapping, and cooldown <= 0, melee with cooldown 20. Melee damage (the base mob attack for this class) is unverified.

### Teleports
- On a non-blocked hit, after normal damage: if phase is below 3, always teleport to the attacker's line of sight; in phase 3, 1 in 4 chance.
- If the damage source is "in wall" and there is an attacker, teleport to the attacker's line of sight.
- Teleport search: find a block position in line of sight of the target within the usual range; if none, stay.
- Sounds: "mob.endermen.portal" at both ends; trail: teleport trail, red magic or black magic trails (particles below).

### Attacks
- Bolt (projectile, see section 6): 6 damage on hit, speed 0.5 launch, no gravity.
- Bomb (projectile): same launch routine; damage and speed unverified (class not read in full).
- Melee: 6 damage (the base mob attack value returned by the lich's attack-damage function is 6 for the naga; lich melee value unverified).

### Shadow clones
- Up to 2 clones per master. Clone spawns at a line-of-sight spot near the target with a 60 +- 2 tick timer, sets its target to the same player.
- A clone is removed when its master is gone (or no master can be found within 32 x 16 x 32).
- Clones can be "found" as a new master if the original is gone (the clone adopts the nearest non-clone lich that wants a clone).
- Clones show the lich's sparkle particles and do not drop loot.

### Minions (twilight lich minion)
- Summoned at a line-of-sight spot near the target with a black magic trail and "random.pop" sound.
- Equipment by difficulty: chance 0, 25, 75 and 100 percent for easy, normal, hard... (peaceful 0, easy 25, normal 75, hard 100); on hard the equipment chance for the piece is 10 percent, on others 25 percent. Item choices unverified.
- When a lich's minion is hurt by the lich itself, the minion switches to the lich's target and gains two potion effects for 200 ticks (one stronger than the other; effect ids unverified).
- Minion dies when master is gone or dead.
- Minion attacks as base zombie-type melee (unverified).
- Dropped equipment as base mob rules.

### Drops (lich death)
- One scepter: 1/3 zombie scepter, 1/3 life-drain scepter, 1/3 twilight scepter.
- Gold things: count = random(0..2 + looting) + 2. Each is one of five item types (1/5 each); each drop uses a pickup delay of 10 to 39 ticks.
- Item X (up.bn): count random(0..3 + looting) + 1.
- Item Y (up.aX): count random(0..4 + looting) + 5.
- Looting is the looting level of the killer.

### Particles and sounds
- Lich sparkle: "mobSpell" particles, 1 to (factor-1) per tick where factor = (80 - attack timer) / 10; colour off-white/blue normally, orange-red when the next attack is a bomb. Particles scale down as the attack timer nears 0 (sparkle = (1 - (timer+1)/60)^2).
- Shadow clone "fizz": "random.fizz". Shield break: "random.break".
- Shield gone and teleports: "mob.endermen.portal".
- Fire: "mob.ghast.fireball" on each bolt or bomb launch.
- Pop: "random.pop" on minion summon.

### Music
- None found in these classes (unverified).

### Saved data
- Shield strength, minions to summon, next attack type, shadow-clone flag. Key names come from the base NBT helpers (unverified).

### Spawner tile entity (lich)
- Player range 50 blocks.
- Name key "Twilight Lich". Same visuals as the naga spawner (smoke and flame particles, spin).
- Delay: 200 + random(0..599).
- Spawn check: no lich within a 30 x 30 x 30 box around the spawner, else reset delay.
- Spawn position: random offsets like the naga (x/z up to +-4 blocks, y -1..+1; unverified).
- Spawner block removed after spawning (one-shot).

---

## 3. Lich bolt (projectile)

- Class: EntityTFLichBolt. Launch speed factor: 0.5. Gravity: none (0).
- Damage on hit: 6 (ranged).
- Trail: 5 "mobSpell" particles per tick in a blue-violet tint.
- Passes through other lich bolts, lich bombs and shadow clones.
- Reflection: when hit by a player (any damage), it reflects toward the attacker at speed 1.5 with 0.1 spread, its owner becomes that player (so the reflected bolt damages the lich).
- On hit (no pass-through): 8 "iconcrack" particles (item icon of the bolt's item) with random motion, then removed.
- Bolt does not break blocks.

## 4. Lich bomb (projectile)
- Class: EntityTFLichBomb (launched by lich, same launch routine). Details (speed, damage, explosion) unverified; not transcribed.

## 5. Twilight wand bolt
- Class: EntityTFTwilightWandBolt (extends the same base as the lich bolt). Has a trail routine and a hit routine. Launch speed, damage and effects unverified; not transcribed.

---

## 6. Hydra

- id: `twilight_hydra`. Shown name: "Hydra".
- Parts (hitboxes, blocks):
  - Main body: 16 x 12 overall (the entity itself).
  - Body part: 4 x 4 (placed 3 blocks behind the centre, pushes entities away).
  - Two legs: 2 x 3 each (no logic beyond collision).
  - Tail: 4 x 4 (placed 10.5 blocks behind the centre).
  - Heads (7): 3 x 3 each. Head index 0, 1, 2 are "front" heads and start active; heads 3 to 6 start dead (respawn).
  - Necks: 2 x 2 each, five per head (a to e), purely visual positioning.
- Max health: 360 (fixed). The main entity cannot be damaged directly: every direct hit returns false. Damage must go through the heads.
- Armour: when a head's mouth is closed (openness 0.5 or below), incoming damage on that head is divided by 8 (rounded) and applied to the hydra and that head. When the mouth is open above 0.5, full damage applies.
- Damage over distance: range is measured from the attacker; any source beyond 400 blocks is refused.
- Head HP: 120 damage per head before it dies (counted from the head's damage counter).
- Healing: after 1000 ticks with no damage taken, heals 1 HP every 5 ticks.
- Activity factor (how often heads act, used in the head logic): 0.3 on easy and normal, 0.5 on hard.
- Heads spawn as separate entities on first tick (or after a save reload when "spawn heads" is set); the save stores whether heads should spawn and how many heads are active.
- Body and tail and each active head destroy blocks in their box while moving (see block breaking below).

### Head respawn
- When a head's damage exceeds 120: the head enters the dying state (11), its respawn counter is set to 100 ticks, and one random dead head (state 12, counter at -1) also gets the 100-tick counter.
- Dead heads with a counter reaching 0 come back in state 0 (idle, counter 60 ticks in state 0 at start for active heads, 20 for dead ones).

### Head state machine (per head; durations in ticks)
| state | name | ticks | next |
|---|---|---|---|
| 0 | idle | 10 | 0 (auto), or any set-next |
| 1 | bite beginning | 40 | 2 |
| 2 | bite ready (warn sound at tick 60) | 80 | 3 |
| 3 | bite biting (48 damage to every mob in the 1-block box above the head) | 7 | 4 |
| 4 | bite ending | 40 | 13 |
| 5 | flame beginning | 40 | 6 |
| 6 | flame breathing (fire sound every 5 ticks) | 100 | 7 |
| 7 | flame ending | 30 | 13 |
| 8 | mortar beginning | 40 | 9 |
| 9 | mortar launch (one mortar every 10 ticks) | 25 | 10 |
| 10 | mortar ending | 30 | 13 |
| 11 | dying | 70 | 12 |
| 12 | dead | 20 | 12 (stays until respawn) |
| 13 | attack cooldown | 80 | 0 |
| 14 | born | 20 | 15 |
| 15 | roar start | 10 | 16 |
| 16 | roar (roar sound on entry) | 50 | 0 |

- Next state is 0 for idle, and 13 (cooldown) after each attack, unless the attack was a secondary attack (then it goes straight to 0).
- Roar sound plays on state 16. Heads roar once after rebirth (flag reset in idle).

### Attack selection (each tick a head is idle)
- Front heads 0, 1, 2 (only checked when no other head is already doing that attack):
  - Bite: target 4 to 10 blocks away, 1 in 10 chance per check, needs more than 2 active heads and no other head biting.
  - Flame: target 0 to 20 blocks away, 1 in 100 chance.
  - Mortar: target 8 to 32 blocks away, target not above the hydra, 1 in 160 chance.
- Heads 3 to 6: flame (0 to 20 blocks, 1 in 100) and mortar (8 to 32 blocks, not above, 1 in 160) only.
- Secondary attacks: when all heads exist, a random other living entity within 20 blocks (not the current target, not another hydra part, not already targeted by another head) can be attacked by an idle head on the same side: flame if within 20 (1 in 10), mortar if 8 to 32 blocks (1 in 16). Secondary attacks return to idle when done.
- Heads face the target at up to 10 degrees per check, and aim their necks toward it.

### Flame breath
- While state 6: the head tracks its target with speed 0.04 per tick, sets fire to the target for 3 seconds (19 damage). Ends early if the target is another hydra part.
- Breath does not break blocks.

### Bite
- While state 3, every mob in the head's 1-block box above it takes 48 damage (excluding other hydra parts and the hydra).

### Mortar
- Launched at the head's front, 3.5 blocks out and 1 block up, every 10 ticks while in state 9 (25 ticks total, so about 3 mortars). The launch is skipped if the head has no target or its target is a hydra part.
- Mortar: fuse 80 ticks. Direct damage 18 plus 5 fire to entities in its 1-block box when it detonates.
- Mortar explosion: power 0.1 (normal); if it is a "mega" blast (target not visible), power 4, and block resistance is capped at 0.8 (blocks are destroyed).
- A mortar that hits a block without a target stops and counts down its fuse on the ground, shrinking velocity by 0.9 per tick.
- Reflection: when hit by a player, the mortar redirects toward the attacker at speed 1.5 with 0.1 spread, its fuse gets +20 ticks and it stops being on the ground.
- Launch sound: world event 1008 (same as the tower boss).

### Neck and head targeting
- Positioning per state: rotation, neck length and mouth openness come from per-state tables set up when the head container is created (exact angles unverified; not transcribed).

### Block breaking (hydra)
- Each tick on the server, the body box, the tail box, and each active head's box destroy blocks inside them.
- Every 20 ticks, if the surface beneath is unsteady (not solid enough), the box directly below the hydra is also destroyed.
- Flame breath does not break blocks.

### Sounds
- Ambient "mob.tf.hydra.growl"; hurt "mob.tf.hydra.hurt"; death "mob.tf.hydra.death".
- Flame: "mob.ghast.fireball" every 5 ticks while breathing, random pitch.
- Roar: "mob.tf.hydra.roar" at 1.25 volume on state 16.
- Warning: "mob.tf.hydra.warn" at volume 2.0 on state 2 tick 60.

### Particles
- Head particle routine (client): smoke and flame at mouth; death puffs (not transcribed, unverified).

### Drops and music
- Hydra drops: not in these classes; base rules (unverified).
- Music: none found (unverified).

### Saved data
- Whether heads should spawn (bool) and the number of active heads (byte, activates that many heads on load).

### Spawner tile entity (hydra)
- Player range 50 blocks.
- Name key "Hydra". Same visuals as naga.
- Delay 200 + random(0..599).
- Spawn check: no hydra within a 100 x 20 x 100 box, else reset.
- Spawn position: x and z offsets up to +-4 blocks, y -1..+1.
- Hydra spawns with yaw random, home position set to spawner. 20 smoke and 20 flame particles, then spawner block set to air (one-shot).

---

## 7. Tower boss (ur-ghast)

- id: `twilight_tower_boss`. Shown name: unverified (probably "Ur-Ghast").
- Extends the tower ghast (parent class not read; behaviour inherited unverified).
- Hitbox: 16 x 24 blocks.
- Fireball: aimed at the target; spawn point 8.5 blocks forward from the boss's facing, at half height; launch sound world event 1008 (fireball sound).
- After each shot, 1 in 6 chance that it stops being aggressive (stops firing until re-triggered by the parent).
- Does not despawn (the "can despawn" check returns false).
- Tantrums, tears, traps, and the flight path: not in this class (inherited from the tower ghast parent; unverified). The ur-ghast lair traps (boss trap component) are structure code, not entity code; out of this slice.

## 8. Minoshroom

- id: `twilight_minoshroom`. Shown name: "Minoshroom".
- Extends the minotaur class (parent behaviour inherited).
- Max health: 120. Hitbox: 1.49 x 2.9.
- Starts holding a minotaur axe (main hand always equipped; drop chance 1.0).
- Drops: random(0..3) + 2 + random(0..looting). Each drop is one "meef stroganoff" item (food item).
- Does not despawn (the "can despawn" check returns false).
- Texture: minoshroomtaur. Uses the minotaur's model.

## 9. Quest ram

- id: `twilight_quest_ram`. Shown name: "Quest Ram" (unverified wording).
- Extends the sheep class (health and parent behaviour unverified).
- Wool colours: 16 colours (numbered 0 to 15 in the colour-order table). Wool colours are tracked as a 16-bit bitmask; each colour is "present" once set.
- Feeding: right-clicking the ram with a wool block of a colour it does not yet have consumes one wool (unless creative), sets the colour, and plays 50 "mobSpell" particles tinted to that colour. A colour already present is not accepted (default sheep behaviour).
- Reward: when 16 colours are present (count > 15), the ram gives a one-time reward (flag saved): one each of five block types (unverified ids: aA, al, bY, ak, R) and one "crumble horn" item (TFItems.crumbleHorn).
- Home: every 70 to 119 ticks, check the nearest feature; if it is not the quest grove, the ram tries to go home (unverified behaviour); if it is the quest grove, it sets its home to the nearest centre of that grove with a 13-block leash.
- AI: "eat loose" (eats loose wool blocks of its temptation id when adjacent, with a delay), "find loose" (pursues a dropped item of the tempting type at a set speed). Exact speeds and delays unverified.
- Saved data: colour flags (int) and the reward flag (bool).
- Sounds, particles, drops: base sheep rules, plus the colour particles above (unverified).

---

## Oddities and bugs

- Naga: death achievements use an identity check; ports should award on the killing hit only.
- Lich: shield-break test uses an identity comparison with a string for "in wall" source type; port should match the damage type, not the string.
- Hydra: "heads spawn" and head counts are saved, but the head entities are not. On load, heads reappear only if the flag is set; port should recreate heads from the active count.
- Hydra: armour divides by 8 only when the mouth is closed; the rounding is unusual (rounded, not floored) and a 1-damage hit on a closed mouth does nothing. Recommendation: keep the same rounding so balance matches.
- Lich minion: when hurt by its lich, it gets two potion effects; the effect ids are unverified and should be read from the contract before porting.
- Unverified: lich bomb, twilight wand bolt, hydra neck/head rotations, minion equipment item lists, naga breakNearbyBlocks rules, quest ram home and AI speeds, ur-ghast parent behaviour, all drop tables except the lich and minoshroom.

## Recommendations for the port

- Make the naga segment count and health exactly as above (12 max, 1/10 per segment).
- Hydra: implement heads as separate entities that take damage; the main body takes none directly.
- Keep the lich shield rule (5 shields, damage above 2 strips 1 shield) and the phase order.
- Use the spawner rules above (range 50, delay 200 + random 600, one-shot).

## Unverified list (for the orchestrator)

- Drops for naga, hydra, tower boss (base rules).
- Lich bomb and twilight wand bolt numbers.
- Hydra head rotation tables and neck angles.
- Ur-ghast tantrums, tears, flight path (parent class).
- Quest ram sheep parent health and AI speeds.
- Music, ambient sounds for naga and quest ram, boss bar owner.
