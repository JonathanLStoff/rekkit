# Twilight Forust outline, part D2: checks and additions to part D

Source: assets/decompiled/TwilightForest (class files carry a TF prefix). Written only from members read. "Unverified" marks anything not confirmed in the classes read. Obfuscated names are kept only as opaque labels where needed to find the code again; they are not behaviour.

## Corrections to part D

### Lich (EntityTFLich, read lines 1-647)

| Item in part D | Result | Note |
|---|---|---|
| Max health 100, fixed | Confirmed | Fixed constant, not by difficulty. |
| Hitbox 1.1 x 2.5 | Confirmed | Set in constructor. |
| Shield starts at 5 | Confirmed | Initial shield 5. |
| Minions to summon 9 | Confirmed | Initial minions-to-summon 9. |
| Max 3 minions alive per lich | Confirmed | Summons only while the count of minions with this lich as master is below 3. |
| Max 2 shadow clones per master | Confirmed | Clone spawns only while this lich has fewer than 2 clones. |
| Phase rule (1 clone or shield, 2 minions left, else 3) | Confirmed | Same order. |
| Phase 2 summon every 15 ticks | Confirmed | Each summon costs 1 of the 9 minions to summon. |
| Phase 1 pop: "zombie, skeleton, creeper, spider, cave spider, ghast-like or swarm spider" | Corrected | Match is by exact class, not subclass, for six classes: five base mob classes (qn, qr, qd, qp, qc; names unverified) and EntityTFSwarmSpider. No ghast class is in the list. Check every 15 ticks, one mob per check, mob must be in a 32 x 16 x 32 box and visible to the lich. Killed mob gets a death effect and a red magic trail from its body to the lich. |
| Phase 1 teleport at timer 60; clone spawn at the same timer | Confirmed | Clone spawn only when the lich is not itself a clone. |
| Phase 1 attack: bolt or bomb when target within 20 and visible; next 2/3 bolt, 1/3 bomb; cooldown 100 | Confirmed | |
| Phase 2 cooldown states: melee within 2 (cd 20); bolt/bomb within 20 and visible (cd 60, next 1/2 bolt); else teleport (cd 20) | Confirmed | |
| Phase 3: melee within 2 blocks and vertically overlapping, cd 20 | Confirmed | Melee damage is in the base melee method, not this class: unverified (part D's "6" is not confirmed). |
| Held item: scepter (twilight), scepter (zombie), or none | Corrected | Phase 1 holds the twilight scepter, phase 2 the zombie scepter, phase 3 holds one item of type up.G (identity unverified). Phase 3 is not empty. |
| Shield: a hit with damage 2 or less, or from a source failing check c(), only plays "random.break" | Confirmed, with detail | Damage above 2 from a source passing check c() removes 1 shield and plays the break sound. Check c() is unnamed here: unverified (probably player attack). Source flagged as a lich is refused outright. |
| Shadow clones ignore damage | Confirmed | Plays "random.fizz", returns no damage. |
| Teleport after a normal hit: phase below 3 always, phase 3 one in four | Confirmed | Teleport target is the attacker. |
| "in wall" source teleports to attacker's sight | Confirmed | Compared with a string by identity (oddity). Port should match the damage type. |
| Teleport search: "usual range" | Corrected | Random point with Gaussian spread 16 blocks horizontal and 8 vertical around the target, up to 100 tries; needs solid ground below and a clear line of sight to the target. Oddity: the failure test compares a counter that never changes, so a null result never happens and the last random point is used even if invalid. |
| Teleport sounds "mob.endermen.portal" at both ends; teleport trail of 128 "spell" particles | Confirmed | Teleport trail: 128 "spell" particles along the path. |
| Lich sparkle: "1 to (factor-1) per tick", off-white/blue normally, orange-red when next attack is a bomb | Corrected | Factor = (80 - timer) / 10; count = random 0..factor-1, or 1 when factor is 0 or less. Colour is teal (0.37, 0.99, 0.89) normally, orange-red (0.99, 0.47, 0.0) when the next attack is a bomb, scaled by sparkle = (1 - (timer+1)/60)^2. |
| Shadow clone timer 60 +- 2 | Confirmed | Timer = 60 + random(0..2) - random(0..2). |
| Clone removed when master gone or not found in 32 x 16 x 32 | Confirmed | Clone searches for a new non-clone master that still wants a clone; if none, it removes itself. |
| Minion summon: black magic trail, "random.pop" | Confirmed | |
| Death drop: 1 scepter, 1/3 each zombie, life drain, twilight | Confirmed | |
| Death drop: gold things count 2 + random(0..2+looting), 1/5 each of five item types, pickup delay 10 to 39 | Confirmed | Five types are items up.G, up.al, up.am, up.an, up.ao (names unverified). |
| Death drop: item up.bn, count 1 + random(0..3+looting) | Confirmed | |
| Death drop: item up.aX, count 5 + random(0..4+looting) | Confirmed | |
| Looting = killer's looting level | Confirmed | Passed as the second argument of the death-drop method. |

Lich death and NBT (read, lines 601-647):
- Sounds: ambient "mob.blaze.breathe", hurt "mob.blaze.hit", death "mob.blaze.death" (corrects nothing; part D did not list them). No music found in the class.
- Kill credit: the player who kills it gets the twilight hunter and twilight lich achievements (confirmed).
- Melee: one melee value of 6 is returned for any target (confirmed; part D's "6" stands).
- Save keys: "ShadowClone" (bool), "ShieldStrength", "MinionsToSummon" (confirmed; part D left these unverified).
- Boss health is written to a synced field every tick (boss bar source is this value; whether the bar is drawn by the mod or the base class is unverified).

### Lich minion (EntityTFLichMinion, read lines 1-107)

- Parent: a zombie-type mob class (confirmed).
- Count cap and summon spot: confirmed above.
- Equipment roll on spawn (confirmed): chance per minion from world difficulty index [0, 0.25, 0.75, 1.0] for peaceful, easy, normal, hard. Piece roll: tier = random(0..1), plus one for each of three independent 7% rolls (tier 0 to 4). Slots are tried from helmet down to boots; the helmet is always tried if empty, and each lower slot first rolls a skip chance of 0.25 on easy/normal and 0.10 on hard, which stops filling the rest on a successful skip. Item for each slot and tier comes from the parent's armour-by-tier table (table not read: unverified).
- Hurt by its lich (confirmed): records its current target, re-sets it, and gains two potion effects for 200 ticks: effect A at amplifier 4 (display level 5) and effect B at amplifier 1 (display level 2). Effect ids are unverified (read from the contract).
- Master gone or removed: its health is set to 0 each tick, so it dies (confirmed).
- Master search: any non-clone lich in the 32 x 16 x 32 box that still wants minions (fewer than 3), with a black magic trail on adoption.
- Hunter achievement only on kill by a player (confirmed).

### Naga (EntityTFNaga, read lines 1-628; segment class and spawner tile entity not yet read)

| Item in part D | Result | Note |
|---|---|---|
| Health 120 easy, 200 normal, 250 hard | Confirmed | Peaceful (difficulty 0) falls to the default 200 (unlisted in part D). |
| Segment HP = health/10 (12, 20, 25) | Confirmed | Fixed at construction from the difficulty-based max. |
| Segment count = floor(health/segHP) + 2 when health > 0, clamped 0 to 12 | Confirmed | Recomputed after each hit and each heal. |
| Speed: 0.6 - (segments/12) * 0.2; segment speed 1.25x | Confirmed | |
| Regen: after 600 ticks with no damage, +1 HP every 20 ticks | Confirmed | Counter resets on each damage taken; segment count resynced on each heal. |
| Damage from a source outside home (owner or direct) is refused | Confirmed | |
| Target dropped if outside home, dead, or over 80 blocks away | Confirmed | |
| Target found: nearest player within 32 blocks, visible, inside home | Corrected | Part D said only "within home area"; search radius is 32 blocks, and the player must be visible. |
| Knockback disabled, not flagged in water or lava | Partly confirmed | Lava flag method returns false (confirmed). Knockback immunity: the method returning false is unnamed here: unverified. |
| Attack: within 4 blocks and vertically within 2.5 blocks; cooldown 20; 6 damage | Corrected | Vertical test is the head box grown by 2.5 blocks each way. Damage 6 (confirmed). |
| Knockback on hit "sideways about 1.0 with 0.1 up" | Corrected | Only when current move speed is above 0.8 (charging). Push is 1.0 along the head's facing direction, 0.1 up. |
| Intimidate: head turns up to 30 degrees per tick toward target; speed 0.1, forward push 0 | Confirmed | |
| Head turn toward path point capped at 30 degrees per tick | Confirmed (added) | |
| Idle sway: "20 degree range" | Corrected | Idle drift is sideways push = cos(age * 0.3) * speed * 0.6 when more than 4 blocks from the path point and not charging. |
| Orbit (circle) count 15 at spawn; each orbit adds 10 + random 0..9 | Confirmed | Radius 12 on even counts, 14 on odd counts, 16 when the count is 2; the count 1 step uses rotation 0.1 (other steps 1.0 rad). |
| Intimidate timer adds 15 + random 0..9 | Confirmed | |
| Crumble: 20 + random 0..19 ticks (part D said 20 to 39) | Confirmed | Same range, stated as 20 to 39 ticks. |
| Charge: 4 steps; each step targets a point 14 blocks from target on the far side (search range 40); speed 1.0 | Corrected | "40" is the path search range, not a speed. Charge speed is the fast tier (1.0). |
| Intimidate speeds: slow 0.1, normal 0.6, fast 1.0 | Confirmed | Speed tiers are the movement factor. |
| After intimidate: flip orbit direction, then crumble if target is above the naga's top, else charge | Confirmed | Test is target feet above naga top. |
| Crumble each tick: break one block at a random spot near the target (range 2 then range 3 per tick); only when target feet are above naga feet | Corrected | Spot: target x and z plus random(range) minus random(range); y is target feet minus random offset, forced to target feet if at or below naga feet. Breaks the block if not air, plus 20 "crit" particles. |
| Water: 80% chance per tick to swim up | Confirmed | Lava check is always false because the class overrides the lava flag to return false (oddity). |
| Block breaking when on ground with a target | Corrected (was unverified) | Every tick while on ground with a target, every non-air block in the body box is broken: x and z from floor(edge - 0.5) to floor(edge + 0.5), y from floor(feet + 1.01) to floor(top + 0.001). Each break drops the block's item, sets air, and plays the break effect (world event 2001). |
| Ambient sound | Corrected (was unverified) | One in three "mob.tf.naga.rattle", two in three "mob.tf.naga.hiss". |
| Hurt and death sound | Corrected (was unverified) | Both "mob.tf.naga.hurt". |
| Death: 5 explosion particles per tick, random "hugeexplosion" or "explode" | Confirmed | Gaussian velocity 0.02 per axis. |
| Drops | Corrected (was unverified) | Item: naga scale (TFItems nagaScale). Count 6 + random(0..5), i.e., 6 to 11. No looting term. |
| Kill credit: twilight hunter and twilight naga achievements to the player behind the damage source | Corrected | Credit by instance check on the source owner, not identity (spec's "identity" oddity is not what the class does). |
| Leash box: 46 blocks in X and Z, 7 blocks in Y, each way from home | Confirmed | Home is stored as NBT "Home" (three numbers). |
| Leash on despawn: spawner block put back at home | Confirmed | Uses the boss spawner block. |
| Despawn: peaceful world; or any segment marked removed (then the head despawns) | Corrected | Head despawns when any segment is removed (the reverse of part D's wording). |
| Save data | Corrected | Keys: "Home" (list of three numbers) and "HasHome" (bool). Segment count is not saved: it is recomputed from health on load. |
| Boss bar | Confirmed (health synced every tick to a data field) | Whether the bar is drawn by the mod or base class is unverified. |
| Music | None found in this class | |
| Naga spawns: 100 x 20 x 100 check | Not in this class | See spawner tile entity (not yet read). |

### Naga segment (EntityTFNagaSegment, read lines 1-169)

- Spacing: 1.5 blocks between each segment and the one in front (corrects nothing; part D left it open). Pulled each tick; if the gap grows beyond 6 blocks it snaps to the ideal spot.
- Each segment's own health field starts at 1000 but its max is 250; part D's "no own health pool" stands in practice: every hit is forwarded to the head (2/3 of damage, rounded) and the segment's health is not used.
- Four environmental damage sources are refused (flash counter reset, no damage). Names of those four sources unverified (part D's list is a guess).
- Every other hit: flash for 10 ticks, then head damage = round(damage * 2 / 3) (confirmed). Refused while the segment is dying.
- Segment attack: every tick, if the head's cooldown is 0, any living mob in its box grown 0.75 blocks each way (not the naga, not a segment) is hit, and the head's cooldown is set to 10 (confirmed). Damage is 2, or 6 against the sheep-class mob (animal class) that the quest ram extends (corrects part D's "animals take 6").
- Knockback from any hit: the knockback method is empty (segment does not move from hits).
- Despawn: head missing or dead, or world peaceful (confirmed).
- Self-destruct: 30-tick countdown, then 20 explosion particles ("largeexplode" or "explode", random per particle) and removal (confirmed).
- Speed: movement factor is 1.25x the head's (confirmed); its pull speed is 1.5x the head's move speed.
- Methods M() true and f_() / J() false: names unverified.

### Tower boss (EntityTFTowerBoss, read lines 1-30; parent EntityTFTowerGhast read in the next section)

- Hitbox 16 x 24 (confirmed).
- Fireball (confirmed): aimed at the target's centre (target half-height). Spawned 8.5 blocks forward along the boss's look vector, at half its height plus the look component. Launch event is world event 1008 at the boss (the fireball sound).
- After each shot, 1 in 6 chance that it stops being aggressive (confirmed).
- Overrides one method to return false (the "can despawn" method name is not known here: unverified; part D's "does not despawn" is consistent with it).
- Tantrums, tears, traps and flight: see the parent section below.
- Boss overrides "af()" to false. The same method is true on the lich bomb. Its name (likely "can despawn") is unverified.
- Boss health: inherited 30 (the parent's max health; the boss does not override it). Part D did not list this.
- Fireball shot: launch 8.5 blocks ahead (parent uses 0.5), at half height plus look component.

### Tower ghast parent (EntityTFTowerGhast, read lines 1-280; tower boss extends it)

Corrections to part D's "inherited, unverified" claims: the class contains NO tantrum, tear, trap-damage, or flight-burst logic. Part D's items for those are not in this class (not found in the parent or the boss). Confirmed numbers below.

- Max health 30. Hitbox parent 4 x 6 (boss 16 x 24). Texture "towerghast.png" with open-eyes and fire variants (3 synced aggro states).
- Aggro ranges: aggro 64 blocks, stare 32 blocks, wander 16 blocks (confirmed).
- Target: nearest player within 64 blocks; kept if within 32 blocks or if it should attack the player (visible and the player's block is dark: check is unnamed). Target cleared if dead.
- Aggro build-up: while the player should be attacked, the counter rises by 1 each tick and plays "mob.ghast.moan" on the first tick; at 20 the ghast turns aggressive. Any tick failing the check resets the counter to 0 (confirmed).
- Hit by a living entity: that entity becomes the target and the ghast becomes aggressive at once (confirmed).
- Aggressive fire cycle (confirmed): the charge counter counts up while aggressive; world event 1007 (charge sound) at 10; fire at 20; then the counter is set to -40 (so about 60 ticks between shots). When not aggressive the counter counts down to 0.
- Fire: one shot per cycle, spawn 0.5 blocks ahead of the parent (boss 8.5), world event 1008; after each shot, 1 in 6 chance the ghast stops being aggressive (confirmed).
- Synced state (confirmed): 2 when the charge counter is above 10 (fire texture), 1 when aggro counter is above 0 or aggressive (open eyes), else 0.
- Flight (confirmed): with no target, a new wander point every 20 + random(0..19) ticks; if outside the home column it picks a point 16 blocks toward the home centre (home centre 128 blocks above the nearest centre) plus random +-16 on each axis. A point is accepted only if the straight path is clear; each accepted point adds 0.1 velocity toward it. Points under 1 block or over 60 blocks away are reset to a random point within 16 blocks. With a target, velocity is zeroed (hovers).
- Home: the parent sets home at the nearest feature centre plus 128 blocks up, radius 64, only when the nearest feature is the dark tower; otherwise it drops home and adds 5 to a counter (counter name unverified). Home area: height between 64 and 256 and inside radius (confirmed).
- Spawn check (method named bs in source): empty box, world not peaceful, no collisions, valid light (confirmed as spawn check, not despawn). Part D said "can despawn", which is the boss's af() override instead (see above).
- Peaceful world: the parent despawns itself (confirmed).

### Minotaur parent (EntityTFMinotaur, read lines 1-115; minoshroom extends it)

- Base max health 30; speed 0.25 (confirmed). Melee damage 7 (confirmed; part D's "6" is the lich's value, not the minotaur's). Minoshroom inherits 7.
- Charge attack AI at speed 0.55; target player, 16-block range (confirmed AI setup).
- Charging flag is synced (127 when charging). A charging hit adds 0.4 to the target's vertical velocity and plays "mob.irongolem.throw" (confirmed).
- Sounds (confirmed): ambient "mob.cow.say", hurt and death "mob.cow.hurt", step "mob.cow.step" at volume 0.15.
- Drops: count random(0..1) + random(0..looting); each is a meef steak if the mob is on fire (fire check name unverified), otherwise raw meef (confirmed).
- Maze map focus: a method drops one maze map focus item; its trigger is unverified.
- Hunter achievement on kill by a player (confirmed).
- Minoshroom overrides the drop method, so the minotaur drop does not apply to it (correction).

### Minoshroom (EntityTFMinoshroom, read lines 1-37; parent EntityTFMinotaur read later)

- Health 120 (confirmed). Hitbox 1.49 x 2.9 (confirmed). Texture "minoshroomtaur.png" (confirmed).
- Starts with a minotaur axe in the main hand; the hand drop chance is 1.0 (confirmed).
- Drops (confirmed): meef stroganoff item (TFItems meefStroganoff), count random(0..3) + 2 + random(0..looting), i.e., 2 to 5 plus 0 to looting.
- Does not despawn: a boolean method returns false (name unverified; the lich also returns false from the same method).

### Quest ram (EntityTFQuestRam, read lines 1-202)

| Item in part D | Result | Note |
|---|---|---|
| Parent: sheep class | Confirmed | Parent is the sheep class; colour-order table is the ram's own (16 bits). |
| Health | Confirmed (new) | 7 (not 8 or unlisted). Hitbox 1.25 x 2.9 (new). |
| Wool colours: 16, bitmask, each present once | Confirmed | Flags are a 16-bit int, one bit per colour. |
| Feeding: wool of a missing colour consumed (unless creative), colour set, 50 "mobSpell" particles | Confirmed | Particles use the colour's RGB table. Also plays "mob.sheep" (volume 5.0, pitch about 0.5 to 0.9). |
| Reward: when 16 colours are present, once (flag saved) | Confirmed | Gives one each of five block types (ids aA, al, bY, ak, R; names unverified) and one crumble horn item. |
| Home every 70 to 119 ticks | Confirmed | Nearest feature is quest grove: home set at nearest grove centre, leash 13. Otherwise home is cleared. |
| Each tick with 16 colours and no reward yet: 5 random-colour particles | Confirmed (added) | |
| Speeds and AI | Corrected (was unverified) | Task at speed 0.38 (task type unverified), tempt on wool at speed 0.25, eat-loose task (no speed; delay in the task class, not read), find-loose at speed 0.25, wander at 0.25, look-at player. |
| Sounds | Corrected (was unverified) | Ambient, hurt and death all "mob.sheep.say"; step "mob.sheep.step" at 0.15. |
| Drops | Corrected | No sheep wool drop logic is used beyond the reward; no breeding (child method returns none). |
| Saved data | Confirmed | "ColorFlags" (int) and "Rewarded" (bool). |

### Hydra (EntityTFHydra: constants, member list, death, drops and sounds read; tick and attack-selection code not read)

- Constants (confirmed): max health 360; healing after 1000 ticks without damage; head respawn 100 ticks; head max damage 120; armour divisor 8.0; heads activity factor 0.3 (set per difficulty in a method, 0.5 on hard is unverified); secondary flame chance 1 in 10; secondary mortar chance 1 in 16; 7 heads.
- Save keys and synced fields: spawn-heads flag and boss health are synced. Part D's head list is structural; the head class count is 7 heads (confirmed).
- Model parts (from the model class, confirmed): body, two legs, four tail segments, three necks each with four segments, three heads each with jaw and frill (model only; head count in the model is 3, the entity uses 7).

### Hydra: death, drops, sounds (read lines 641-748)

- Sounds (confirmed): ambient "mob.tf.hydra.growl" at volume 2.0; hurt "mob.tf.hydra.hurt"; death "mob.tf.hydra.death".
- Kill credit: twilight hunter achievement only (confirmed).
- Death sequence, 200 ticks (confirmed): on the first tick every head's respawn counter is set to -1 (no respawn) and active heads are set to idle-then-end with a 200-tick hurt timer. Every 20 ticks from 20 to 140, one head dies in order (state 11). At 200 the hydra removes itself and drops loot. 20 death particles per tick, "largeexplode" or "explode" with equal chance, spread across the body box.
- Drops (exact, confirmed): hydra chop item, count random(0..2+looting) + 5 calls, each calls a stack of 5 chops: 25 to 35 plus 5 per looting level. Fiery blood item: random(0..3+looting) + 7, so 7 to 10 plus 1 per looting level. Hydra trophy item: exactly 1. Experience orbs: amount from a method not read (unverified). Loot is dropped only if the hydra was recently hit or killed by a player (the condition is partly unverified).

### Hydra head state table (confirmed from HydraHeadContainer lines 110-241)

- Constants (confirmed): flame damage 19, flame burn 3 seconds, bite damage 48, flame breath tracks at speed 0.04, flame breath does not break blocks.
- Durations and next states (confirmed; they match part D's table): 0 idle 10 (next 0); 1 bite beginning 40 (next 2); 2 bite ready 80 (next 3); 3 bite biting 7 (next 4); 4 bite ending 40 (next 13); 5 flame beginning 40 (next 6); 6 flame breathing 100 (next 7); 7 flame ending 30 (next 13); 8 mortar beginning 40 (next 9); 9 mortar launch 25 (next 10); 10 mortar ending 30 (next 13); 11 dying 70 (next 12); 12 dead 20 (next 12); 13 cooldown 80 (next 0); 14 born 20 (next 15); 15 roar start 10 (next 16); 16 roar 50 (next 0).
- Start: an active head starts idle with a 60-tick timer; a dead head starts dead with a 20-tick timer (confirmed).
- Each row holds (pitch, yaw offset, neck length, mouth open). Units of neck length are unverified. Heads 0 to 2 are the front heads; heads 3 to 6 have values only for states 0, 5 to 16 as listed. Empty cells are zero.

| state | head 0 | head 1 | head 2 | heads 3 and 4 | heads 5 and 6 |
|---|---|---|---|---|---|
| 0 idle, 13 cooldown, 14 born | (60, 0, 7, 0) | (10, 60, 9, 0) | (10, -60, 9, 0) | 3:(50, 90, 8, 0) 4:(50, -90, 8, 0) | 5:(-10, 90, 9, 0) 6:(-10, -90, 9, 0) |
| 1 bite beginning | (-5, 60, 5, 0.25) | (-10, 60, 9, 0.25) | (-10, -60, 9, 0.25) | not set | not set |
| 2 bite ready | (-5, 60, 5, 1.0) | (-10, 60, 9, 1.0) | (-10, -60, 9, 1.0) | not set | not set |
| 3 bite biting | (-5, -30, 5, 0.2) | (-10, -30, 5, 0.2) | (-10, 30, 5, 0.2) | not set | not set |
| 4 bite ending | (60, 0, 7, 0) | (-10, 60, 9, 0) | (-10, -60, 9, 0) | not set | not set |
| 5 flame beginning | (50, 0, 8, 0.75) | (30, 45, 9, 0.75) | (30, -45, 9, 0.75) | 3:(50, 90, 8, 0.75) 4:(50, -90, 8, 0.75) | 5:(-10, 90, 9, 0.75) 6:(-10, -90, 9, 0.75) |
| 6 flame breathing | (45, 0, 8, 1.0) | (30, 60, 9, 1.0) | (30, -60, 9, 1.0) | 3:(50, 90, 8, 1.0) 4:(50, -90, 8, 1.0) | 5:(-10, 90, 9, 1.0) 6:(-10, -90, 9, 1.0) |
| 7 flame ending | (60, 0, 7, 0) | (10, 45, 9, 0) | (10, -45, 9, 0) | 3:(50, 90, 8, 0) 4:(50, -90, 8, 0) | 5:(-10, 90, 9, 0) 6:(-10, -90, 9, 0) |
| 8 mortar beginning | (50, 0, 8, 0.75) | (30, 45, 9, 0.75) | (30, -45, 9, 0.75) | 3:(50, 90, 8, 0.75) 4:(50, -90, 8, 0.75) | 5:(-10, 90, 9, 0.75) 6:(-10, -90, 9, 0.75) |
| 9 mortar launch | (45, 0, 8, 1.0) | (30, 60, 9, 1.0) | (30, -60, 9, 1.0) | 3:(50, 90, 8, 1.0) 4:(50, -90, 8, 1.0) | 5:(-10, 90, 9, 1.0) 6:(-10, -90, 9, 1.0) |
| 10 mortar ending | (60, 0, 7, 0) | (10, 45, 9, 0) | (10, -45, 9, 0) | 3:(50, 90, 8, 0) 4:(50, -90, 8, 0) | 5:(-10, 90, 9, 0) 6:(-10, -90, 9, 0) |
| 11 dying | (-20, 0, 7, 0) | (-20, 60, 9, 0) | (-20, -60, 9, 0) | 3:(-20, 90, 8, 0) 4:(-20, -90, 8, 0) | 5:(-10, 90, 9, 0) 6:(-10, -90, 9, 0) |
| 12 dead | (0, 179, 4, 0) | (0, 179, 4, 0) | (0, -180, 4, 0) | 3:(0, 179, 4, 0) 4:(0, -180, 4, 0) | 5:(0, 179, 4, 0) 6:(0, -180, 4, 0) |
| 15 roar start | (60, 0, 7, 0.25) | (10, 60, 9, 0.25) | (10, -60, 9, 0.25) | 3:(50, 90, 8, 0.25) 4:(50, -90, 8, 0.25) | 5:(-10, 90, 9, 0.25) 6:(-10, -90, 9, 0.25) |
| 16 roar | (60, 0, 9, 1.0) | (10, 60, 11, 1.0) | (10, -60, 11, 1.0) | 3:(50, 90, 10, 1.0) 4:(50, -90, 10, 1.0) | 5:(-10, 90, 11, 1.0) 6:(-10, -90, 11, 1.0) |

- Mouth open above 0.5 (full damage) only in states 2, 5, 6, 8, 9, 16. Closed (armour divides by 8) in states 1, 3, 15 as well as idle and the rest.
- Front heads only (0 to 2) have states 1 to 4; heads 3 to 6 do not use them.

### Spawner tile entities (read: naga, lich, hydra; all three extend the same spawner base)

Corrections to part D:
- Naga spawner: range 50 blocks (confirmed). Spawn check: no naga in 100 x 20 x 100 box (confirmed). Home set to the spawner with leash 46 (confirmed; part D's home claim is right).
- Lich spawner: activates only when the closest player is within 9 blocks and the player's feet are above the spawner's y minus 2. Part D's "range 50" is wrong for the lich. Spawn check: no lich in 30 x 30 x 30 box (confirmed). No home is set for the lich (the call is absent).
- Hydra spawner: range 50 blocks (confirmed). Spawn check: no hydra in 100 x 20 x 100 box (confirmed). No home is set for the hydra (part D said it is; the call is absent). Oddity: the spawner's name key is set to "HydraHead" in its constructor, but the entity spawned is looked up by "Hydra". Port should use one key.

Shared spawner rules (confirmed for all three):
- Visuals: each tick, one smoke and one flame particle at a random point inside the block. Spin increases by 1000 / (delay + 200) per tick and wraps at 360.
- Delay: starts 200 + random(0..599). The countdown runs every tick, peaceful or not; only the spawn is blocked on peaceful (corrects part D: it counts down even in peaceful).
- Spawn position: x and z offset by random(-4..4) each, y offset by random(-1..1), random yaw.
- After spawning: 20 smoke and 20 flame particles in a 2-block box around the spawner centre; the spawn-in effect is played on the entity; the delay is reset; the spawner block is set to air (one-shot).
- If the spawn check fails, the delay is reset and the spawner block stays.

### Boss bars, music, sounds (per boss)

- Boss bar: naga, lich and hydra sync their health to a data field every tick (confirmed). Whether the bar is drawn by the mod or the base class is unverified. Tower ghast, minoshroom and quest ram sync no health: no bar found.
- Music: none found. Searched the entity folder for "music", "record" and "jukebox" (case-insensitive): 0 hits.
- Naga: ambient 1/3 "mob.tf.naga.rattle", 2/3 "mob.tf.naga.hiss"; hurt and death "mob.tf.naga.hurt".
- Lich: ambient "mob.blaze.breathe", hurt "mob.blaze.hit", death "mob.blaze.death"; teleports "mob.endermen.portal"; clone fizz "random.fizz".
- Hydra: ambient "mob.tf.hydra.growl" (volume 2.0), hurt "mob.tf.hydra.hurt", death "mob.tf.hydra.death".
- Tower boss: "mob.ghast.moan" on aggro start; world event 1007 (charge) and 1008 (fire); ambient, hurt and death: not in these classes (parent base not read: unverified).
- Minoshroom: inherits minotaur sounds: ambient "mob.cow.say", hurt and death "mob.cow.hurt", step "mob.cow.step" at 0.15.
- Quest ram: ambient, hurt and death "mob.sheep.say"; step "mob.sheep.step" at 0.15; colour add "mob.sheep" at volume 5.0.

### Tower ghast and boss drops

- The tower ghast class has no death-drop method. Its drops, including any "tears", come from the base class, which is not read: unverified. No tear item is referenced in the classes read.

### Minoshroom attack numbers

- Melee 7, inherited from the minotaur (confirmed). Charge hit lifts the target 0.4 upward (confirmed).

## Projectiles (section 2 of the brief)

### EntityTFLichBolt (lich bolt)
- Launch speed factor: 0.5 (confirmed).
- Gravity: none (returns 0.0) (confirmed).
- Damage on a mob: 6, using a projectile damage type from the owner (confirmed). Only living mobs take damage, never a lich clone.
- Reflection: on any damage taken from an entity source, the bolt turns toward that source at speed 1.5 with 0.1 spread. The source becomes the bolt's owner only if it is a living entity (a player is one; the spec's "only by a player" is too narrow). Damage is always absorbed; the reflected bolt can then hit the lich.
- Pass-through: other lich bolts, lich bombs, and shadow clones. A lich (not a clone) is hit normally.
- On hit (not passing through): 8 particles of the item icon of up.bn (random spread), then the bolt is removed on the server.
- Trail: 5 "mobSpell" particles per tick, colour channels random up to 0.17, 0.8 and 0.69, scaled by random 0.5 to 1.0 (blue-violet).
- Block breaking: none in this class (confirmed absent).

### EntityTFLichBomb (lich bomb) (part D said unverified)
- Launch speed factor: 0.35 (new).
- Gravity: 0.001 (new, nearly none).
- Trail: 1 "flame" particle per tick near the bomb, drifting away from its centre (new).
- Any damage from an entity source makes it explode at once; no reflection (new).
- Explosion: power 2.0, no fire, no smoke flags (new). Whether it breaks blocks is decided by the engine's explosion, unverified.
- Hit: explodes unless the target is a lich bolt, a lich bomb, or any lich (including the lich that fired it, so it does not pass through shadow clones only).
- Method "af()" returns true: meaning unverified.
- Direct contact damage: none in the class (the explosion does the damage).

### EntityTFTwilightWandBolt (twilight wand bolt) (part D said unverified)
- Launch speed factor: not overridden (base default, unverified).
- Gravity: 0.003 (new).
- Trail: same 5 "mobSpell" blue-violet particles per tick as the lich bolt (new).
- Hit on a living mob: 6 damage (projectile type) (new). Then 8 item-icon particles and removal.
- No reflection, no pass-through, no explosion, no fire (new; confirmed by absence).

## Unverified after D2 (still open)
- Minion equipment item per slot and tier: the parent zombie's armour-by-tier table (not read).
- Meaning of check c() on damage sources, and of the method af() (lich bomb true; tower boss and hydra false) and bj() (false on lich, naga segment, hydra, minoshroom, quest ram; likely "can despawn").
- Lich held item up.G identity; lich ground-block identities qn/qr/qd/qp/qc.
- Hydra: tick code, attack selection and secondary targeting, mortar class, armour rounding, experience amount, save keys (NBT names not read), sound-volume meaning for aX().
- Tower ghast: parent base drops and base ambient/hurt/death sounds (not read); meaning of aN() 160, bv() 8 and aX() 0.5.
- Naga: names of the four environmental damage sources refused by segments; knockback-immunity method (returns false, name unknown).
- Quest ram: task class names and the eat-loose delay (task classes not read).
