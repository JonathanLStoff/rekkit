# Thaumcraft 4.2.3.5 spec, part H1: monsters and bosses

Scope: common/entities/monster (non-golem), monster/boss, monster/mods (champion modifiers). Model boxes are a separate slice. Values are from the decompiled source; "unverified" marks what the source does not show.

## Wisp (EntityWisp, extends flying mob, implements monster)

- Hitbox 0.9 x 0.9. Flying: no walking triggers (step sound off). Health 22. Attack damage 3.0 (knockback attribute removed from the base set). Max 5 wisps per group is not set here; spawn cap is in the spawn rule below.
- Type: a string aspect tag held in the data watcher (slot 22) and saved as NBT "Type". Set on first tick if empty:
  - In the Eerie biome: one of DARKNESS, UNDEAD, ENTROPY, ELDRITCH, POISON, DEATH (uniform 1/6 each).
  - Elsewhere: 9 in 10 a random primal aspect, 1 in 10 a random compound aspect.
- Colour: the aspect's colour. Each tick, on the client, 50% chance to emit a wisp particle around its body (random offset up to 0.35 blocks in each axis, rising speed 0.1). On spawn and on death a burst particle at body height +0.45.
- Movement: picks a random waypoint within 16 blocks on each axis (rejected if closer than 1 block or farther than 60 blocks). Every 2 to 6 ticks it nudges velocity 0.1 toward the waypoint if the straight line is clear (checked against collision boxes every block, and the waypoint's column must have air for 11 blocks below); otherwise the waypoint is reset to its own position.
- Aggro: being hit by a living entity (direct or source) sets the target and a 200-tick aggro timer. Without a target, each tick has a 1/1000 chance to pick the nearest entity (living, within 16 blocks), which then gets a 50-tick timer. A target that dies is dropped. Target within 16 blocks: the wisp turns to face it.
- Attack: while it can see the target, an attack counter goes up by 1 per tick. At 20 it plays "thaumcraft:zap" (volume 1.0, pitch 1.1), sends a zap packet to players within 32 blocks, then rolls damage:
  - Target not moving (all velocity components 0.1 or less): 66% chance of damage 4.0 (3 + 1).
  - Target moving: 40% chance of damage 3.0.
  - Counter resets to a random value from -20 to -1 (a 1 to 2 second pause). When it cannot see the target, the counter falls by 1 per tick.
- Death: no drop roll; an essence item (ConfigItems wisp essence) is dropped only when the type is a valid aspect, carrying 2 of that aspect. Death sound "thaumcraft:wispdead". Burst particles.
- Sounds: living "thaumcraft:wisplive", hurt "random.fizz", death "thaumcraft:wispdead". Hurt-sound and living-sound pitch and volume: unverified (defaults).
- Experience: 2.
- Spawn rule (monster spawn check): the dimension must have light (not the Nether/End style no-sky check), counting wisps within 16 blocks must be under 8, the sky light at the feet must be at most a random 0-31 value, and the block light must be at most a random 0-7 value (sky-darkened check uses a temporary sky level of 10 for stormy weather). Plus the vanilla monster spawn check. Biome and weight/group values: see common/config/ConfigEntities (not in this part).
- Persistence: removed when the world difficulty is peaceful.
- NBT: "Type" string.

## Fire bat (EntityFireBat, extends hostile mob)

- Hitbox 0.5 x 0.9. Health 5 (15 when "devil"). Attack 1.0 normal; when "summoned": 2 + damBonus (3 + damBonus when devil); when devil and not summoned: 3.0 (the devil flag sets the attack base only through the summoned path, see Oddities). No gravity (fall damage and fall step are disabled, no step sound). Full-bright render (light 15728880). Not affected by suffocation/in-wall damage flags; immune to fire, explosion and "fall" damage only if flagged (damage check: skip when the attacked source is fire-type, the magic-type or explosion-type; cannot be hit while the summoned check passes).
- Data flags (watcher slot 16, one byte, saved as NBT "BatFlags"): bit 0 hanging, bit 1 summoned, bit 2 explosive, bit 3 devil, bit 4 vampire. NBT "damBonus" (byte) adds to summoned attack.
- Hanging: at spawn it hangs from the ceiling (block above must be solid). Stays still and turns head randomly (1 in 200 per tick). A player within 4 blocks, or a solid block removed above it, wakes it (sound "mob.bat.hurt"-style event 1015). Hit wakes it. While hanging it sets its vertical position to the block's top.
- Flying: wanders to random points in a box 7 x 6 x 7 around itself (1/30 chance per tick, or when reached within 4 blocks, or when the target goes solid). Speed eases toward 0.5 horizontal and 0.7 vertical. Each tick while flying there is a 1 in 100 chance to hang again when a solid block is above.
- Chase: targets the nearest living player within 12 blocks (none when summoned). While chasing, it moves toward the target's chest height (eye height times 0.66). A creative-mode player is dropped as target.
- Summoned bats lose 2 health per tick (fire-type or wither damage source from the mod's own calls) so they expire.
- Attack (touch): when its box overlaps the target's vertical span and the target is within max(2.5, target width times 1.1), with a 20-tick cooldown:
  - Summoned: target is "recently hit" for 100 ticks.
  - Vampire: the owner (if set) gets 26 ticks of the vampire potion at level 2; the bat heals 1 health.
  - Explosive or a 1-in-10 roll (not devil): the target loses its fire-immunity timer and the bat explodes with power 1.5 (plus 0.33 times damBonus when explosive); the bat dies.
  - Not vampire and a 50% roll: sets the target on fire for 4 seconds when summoned, 2 otherwise.
  - Else: knockback (vanilla) with the target's velocity restored afterwards.
  - Plays "mob.bat.hurt" (volume 0.5, pitch 0.9 to 1.1).
- Particles: when explosive, a flame-coloured generic particle around the body each tick; when not vampire, smoke and flame particles on the client each tick.
- Death drop: gunpowder when not summoned; otherwise nothing. Chance and amount: unverified (vanilla drop roll).
- Sounds: idle "mob.bat.idle" (not played when hanging with 3-in-4 chance), hurt "mob.bat.hurt", death "mob.bat.death". Living-sound pitch is scaled by 0.95. Hurt pitch 0.1 volume.
- Spawn: sky-light-limited. Random 0-6 sky/block light value must be at least the light level at the feet (light must be at most that roll); otherwise the vanilla hostile check applies. Weight and biome: common/config/ConfigEntities (not read here).
- Experience and bonus handling: vanilla hostile values (unverified).

## Brainy zombie, giant brainy zombie, inhabited zombie

- Brainy zombie (EntityBrainyZombie, extends the vanilla zombie): health 25, attack 5.0. Armour: vanilla zombie armour plus 3, capped at 20. Reinforcement (spawn-helper) chance set to 0. Retaliates: hurt-by-target AI (no call for help).
- Brainy zombie drops: rotten flesh, 3 independent rolls of 50% for 1 each (Items rotten flesh). Then one zombie brain (ConfigItems zombie brain) when a roll of 0 to 9, minus the looting level, is at most 4 (50% at looting 0), thrown with spread 1.5.
- Giant brainy zombie (EntityGiantBrainyZombie, extends brainy): experience 15. Health 60, attack 7.0 base. Scale: hitbox and model are multiplied by (1.2 + anger); anger starts at 1.0 and is stored as a data watcher float (slot 20). Each hit adds 0.1 anger (cap 2.0). Above 1.0, anger falls by 0.002 per tick and the hitbox is reset to 0.6 x 1.8 times (1.2 + anger). Attack each tick: 7.0 + (anger - 1.0) x 5.0 (7 at rest, 12 at anger 2.0). Leap AI at speed 0.4 when close to a target.
- Giant brainy drops: 12 rolls of 50% each giving rotten flesh stack 2 (two loops of 6 rolls). Brain: same rule as brainy but stack 2 and spread 2.0. On death, one rare roll of 4: Thaumcraft resource meta 2 (spread 2.0), vanilla item field_151172_bF (unverified name), vanilla item field_151174_bG (unverified name), or Thaumcraft resource meta 6 (spread 2.0).
- Inhabited zombie (EntityInhabitedZombie, extends the vanilla zombie): health 30, attack 5.0, reinforcement chance 0. Attacks zombies only on its own hurt rule; targets EntityCultist within the nearest-attackable AI (priority 3). Fights cultists.
- Armour on spawn: a Cultist plate helmet always (slot 4). Chest plate with chance 0.6 (0.9 on Hard), leggings with the same chance. Boots not given.
- Death: no item drops. It spawns an Eldritch crab (EntityEldritchCrab) at its eye position with the helmet flag set, then removes itself. The crab replaces it on death; XP orbs are still dropped when recently hit and "doMobLoot" is true. Death does not spawn the usual death particle; instead 20 "explode" particles near the body (gaussian velocity 0.02).
- Sounds: living "thaumcraft:crabtalk"; hurt "game.hostile.hurt". Death sound: unverified (inherits zombie death).
- Spawn rule: none beyond the vanilla zombie check, except it refuses to spawn when another inhabited zombie is within 32 blocks horizontally and 16 vertically.

## Pech (EntityPech, extends the hostile mob, implements ranged attacker)

- Hitbox 0.6 x 1.8; eye height 0.66 x height. Health 30, attack 6.0, movement speed 0.5. Armour: vanilla plus 2, capped at 20. Does not drop or take knockback immunity (knockback resistance 0; never "can be pushed" through its AI flag). Ambient talk interval 120 ticks, sound volume 0.4.
- Types (data watcher slot 13, byte, NBT "PechType"). Name keys entity.Thaumcraft.Pech.name (type 0 and default), .1.name (type 1), .2.name (type 2):
  - 0 Pech: plain, carries random gear (below).
  - 1 Wand pech: carries a casting wand with the Pech focus and vis; attacks with a blast projectile.
  - 2 Bow pech: carries a bow; shoots arrows.
- Spawn gear (20 rolls): roll 0 or 12 gives a casting wand with the Pech focus, and each of Earth, Entropy, Water gets 2 to 7 vis, Air, Fire, Order get 0 to 3 vis. Roll 1, 3, 5 to 9 give one vanilla tool or weapon each (exact vanilla item mapping unverified). Rolls 2, 4, 10, 11, 13 give a bow. Roll 14 to 19 give nothing. On spawn: a wand holder becomes type 1 (ranged reach 0.1), a bow holder becomes type 2.
- Mood: anger (short, data slot 14) counts down by 1 per tick. Attacking a Pech with a player as source sets every Pech within 32 x 16 x 32 angry at that player too. Angry: target set, anger timer 400 to 799 ticks (random), tamed flag cleared, "thaumcraft:pech_charge" sound (volume 0.4) on the first angry transition; a 100-tick re-charge sound while chasing; angry particles 1 in 15 ticks on the client. Tamed flag (byte slot 16): tame Pech get a happy-villager particle 1 in 25 ticks and avoid players with the avoid AI instead of fleeing at priority 4.
- Combat AI by gear: bow holder uses the arrow AI (speed 0.6, attack interval 20 to 50 ticks, range 15); wand holder uses the blast AI (speed 0.6, interval 20 to 30 ticks, range 15); empty hands use melee (speed 0.6). Avoid AI: moves away from players within 8 blocks (speed 0.5 walking, 0.6 running). Only angry Pech target anything (no default targeting). Heals 1 health every 40 ticks.
- Bow shot: arrow speed 1.6, inaccuracy 14 minus 4 times difficulty. Damage = 2 x the attack scale + gaussian 0.25 + 0.11 x difficulty. Power and Punch enchantments apply (power adds 0.5 per level plus 0.5; punch adds knockback). Sound "random.bow" with pitch variation.
- Wand shot: blast projectile (type 1, 0.1 chance of a special variant) with velocity 1.5, spread 4.0, sound "thaumcraft:ice" (volume 0.4, pitch 1.0 to 1.1).
- Loot: a 9-slot inventory (NBT "Loot", list of stacks). A Pech only picks up items that are either valued (see trade table below) while not tamed, or that fit into an existing stack or an empty slot. It stops wanting items once 5 or more slots are filled (despawn check: it does not despawn while 5 or more slots are full).
- Death: each loot slot drops at 88% chance (spread 1.5). Then for each of 1 + looting rolls: 50% chance of a mana bean carrying 1 random primal aspect. Then 1 + looting in 10 chance of Thaumcraft resource meta 18. Then vanilla drops. Rare death drop: Thaumcraft resource meta 9 (always, spread 1.5).
- Trade (playLivingSound AI, every 3rd idle tick check): when another Pech is within 4 x 2 x 4 blocks, both play "thaumcraft:pech_trade" and show the trade animation (packet 17), otherwise the happy animation (packet 16). Sound events: idle "thaumcraft:pech_idle", hurt "thaumcraft:pech_hit", death "thaumcraft:pech_death".
- Spawn rule: the dimension must be the Overworld (provider id 0) and the biome must be magical (BiomeDictionary MAGICAL type) and not the taint biome, or it must be the magical forest or eerie biome. Fewer than 4 Pech within 16 blocks. Plus vanilla hostile spawn check. Weight and group: ConfigEntities (not read here).
- Pech taming and valued items: a Pech accepts valued items (item-id table below, or any item whose object tags include GREED aspect; value = min(32, GREED amount)). Each accepted valued item is consumed one at a time; each one tames the Pech with chance (nextInt(10) < value), clears anger, and plays happy particles (packet 18). Tamed Pech do not pick up valued items.
- Valued item table (value to tame): mana bean 1; vanilla items with obf ids field_151043_k and field_151153_ao 2; field_151079_bi 3; field_151045_i 4; field_151166_bC 5 (vanilla mapping unverified).
- Right-click: a tamed Pech opens GUI id 1 on the server (the GUI class is not in this part; its slot layout is unverified). An untamed or angry Pech falls back to the vanilla interaction. Holding a name tag blocks the GUI.
- Trade tables (static, filled at class load; tier number = the trade level in the entry, item = stack):
  - Type 0 (Pech, 19 entries): tier 1 mana bean, nugget meta 16, nugget meta 31, nugget meta 21, nugget meta 17 (only if copper ingot found), meta 18 (only if tin found), meta 19 (only if silver found), meta 20 (only if lead found). Tier 2 vanilla item field_151072_bj, Thaumcraft custom plant meta 0, potion/vanilla meta 8201, meta 8194. Tier 3 vanilla item field_151062_by, Thaumcraft resource meta 9, vanilla field_151153_ao meta 0, potion meta 8265, meta 8262. Tier 4 Thaumium pickaxe. Tier 5 vanilla field_151153_ao meta 1, two custom plant meta 1 entries.
  - Type 1 (Wand pech, 23 entries): tier 1 mana bean, shards meta 0 to 5 (6 entries). Tier 1 resource meta 9; tier 2 resource meta 9, potion meta 8193, meta 8261; tier 3 Haste enchanted book level 1, field_151153_ao meta 0, potion meta 8225 and 8229; tier 4 crystal meta 0 to 6 (7 entries); tier 5 field_151153_ao meta 1, Repair enchanted book level 1, pouch focus, Pech focus, vis amulet meta 0.
  - Type 2 (Bow pech, 20 entries): tier 1 mana bean, candle meta 0 to 14 (15 entries); tier 2 vanilla field_151073_bk, potion meta 8194, meta 8201, Power enchanted book level 1; tier 3 field_151062_by, resource meta 9, potion meta 8270, meta 8225, field_151153_ao meta 0; tier 4 Thaumium boots; tier 5 field_151153_ao meta 1, runic ring meta 0, Punch enchanted book level 1 (ids 21 and 22), Flame and Infinity-type enchanted books level 1 (ids field_77343_v and field_77342_w, unverified names).
  - The tier is the trade's price level, the entry is what the trade gives. Trade price, count per trade and the GUI's slot positions are not in this class (see GUI slice).
- Pech health regen: 1 health every 40 ticks. Pech never despawn while holding 5 or more loot slots (see above).
- Experience: vanilla hostile value.

## Taint creatures: chicken and cow (EntityTaintChicken, EntityTaintCow; hostile, tainted)

- Taint chicken: hitbox 0.5 x 0.8. Health 8, attack 3.0, speed 0.4. Armour 2. Cannot be pushed (no vanilla step-down fall damage: fall damage is 0). Never despawns (no despawn). Flaps: each tick a wing flap value moves by 1.2 up (airborne) or down (grounded), and grounded-state wing rate 2.0 per tick. Ignores fall damage.
- Taint chicken AI: swims; attacks players on contact (speed 1.0) and leaps at targets (0.3); attacks villagers and animals (speed 1.0); wanders at 1.0; looks at players within 6 blocks. Targets: hurt-by-target, then the nearest player, villager (not forced), and animal. Sounds: living "mob.chicken.say", hurt and death "mob.chicken.hurt", pitch 0.7.
- Taint chicken drops: taint resource meta 11 (1 in 4) otherwise meta 12, spread equal to half the height. No drop from looting adjustments.
- Taint cow: hitbox 0.9 x 1.3. Health 40, attack 6.0, speed 0.27. Ignores fall damage (no-fall flag). Pushed around by players (knock-back immune off). Attacks players (speed 1.0), villagers (1.0), and animals (1.0); wanders at 1.0; looks at players within 6 blocks. Targets the same as the chicken, plus animals after priority 8.
- Taint cow drop: taint resource meta 11 (50%) or meta 12 (50%), spread half the height.
- Sounds: living "mob.cow.say", hurt and death "mob.cow.hurt", step "mob.cow.step" volume 0.15, pitch 0.7 for living sound and volume 0.4 for the ambient sound.
- Spawn rule: none specific; hostile taint biome placement is set by ConfigEntities (not read here).
- Particles: on spawn (first 5 ticks, client), particleCount(10) splooshFX bursts.

## Taint creeper (EntityTaintCreeper, tainted, no XP, no vanilla drop roll)

- Hitbox 0.6 x 1.7 (inherits creeper body; size per model slice). Health 30, attack 2.0, speed 0.25 (set twice in code, same value). Never drops XP (no-XP flag).
- Fuse: 30 ticks. Ignition by the vanilla swell AI (plays "random.fuse", volume 1.0, pitch 0.5, on first tick of fuse). Fall damage adds 1.5 times the damage to the fuse (capped at 25 ticks). Flash intensity = (last + (now - last) x partial) / 28.
- Explosion: strength 1.5, no fire, no block loss? (block destruction flag: vanilla explosion on the server, unverified whether it breaks blocks). After the fuse:
  - Every living entity within 6 blocks that is not tainted and not a player-style "no-poison" target gets the taint poison potion for 100 ticks, level 0.
  - 10 random positions within 5 blocks (x/z): each 50% chance it converts the biome at that column to the taint biome; if the block below is solid and the block at the position is replaceable, it places taint fibres (block id ConfigBlocks taint fibres, meta 0).
  - Then the creeper dies (removed).
- Client: while fusing, 100 "taintsplosion" particles at the end (particleCount(100) per tick); splooshFX on the first 5 ticks.
- Targets: nearest player (priority 1, no sight requirement), hurt-by-target (priority 2). Avoids ocelots within 6 blocks (speed 1.0 walking, 1.2 running). Swims, wanders at 1.0, looks at players within 8 blocks.
- Drops: taint resource meta 11 or meta 12 (50/50), spread half the height. No XP.
- Sounds: hurt "mob.creeper.say", death "mob.creeper.death", pitch 0.7.
- Spawn rule: none specific (ConfigEntities).

## Taint pig (EntityTaintPig, tainted, no XP)

- Hitbox 0.9 x 0.9. Health 20, attack 4.0, speed 0.275. Armour 2. Pathing: no-fall flag on (fall damage cancelled by the "doesn't take fall damage" flag, unverified).
- AI: swims; attacks players on collide (speed 1.0); attacks villagers (1.0, with memory); wanders 1.0; looks at players within 6 blocks; attacks animals (priority 8). Targets: hurt-by-target, then nearest player, nearest villager, nearest animal.
- Drop: with 1 in 3 chance, one taint resource meta 11 or 12 (50/50), spread half the height.
- Sounds: living and hurt "mob.pig.say", death "mob.pig.death", step "mob.pig.step" volume 0.15, pitch 0.7 for ambient.
- Particles: splooshFX burst on first 5 ticks (client).

## Taint sheep (EntityTaintSheep, implements shearable, tainted, no XP)

- Hitbox 0.9 x 1.3. Health 20, attack 3.0, speed 0.25, armour 1.
- Behaviour: convert AI (AIConvertGrass) turns grass near it into taint grass over time. Eating animation: the sheep sets sheep timer to 40 ticks when it receives event 10 (grass eaten), head pitch tween of 4 to 36 ticks.
- Wool flag: bit 4 (value 16) of data slot 16, saved as "Sheared".
- Shearing: once per sheep; sets the sheared bit and drops 1 to 3 wool (Blocks wool, meta 10) each.
- AI: swims; convert AI priority 2; attacks players (1.0) and villagers (1.0); wanders 1.0; looks at players within 6 blocks. Targets: hurt-by-target, nearest player, nearest villager.
- Drop: with 1 in 3 chance, taint resource meta 11 or 12 (50/50). No XP.
- Sounds: living, hurt and death all "mob.sheep.say"; step "mob.sheep.step" volume 0.15.

## Taint spider (EntityTaintSpider, extends the vanilla spider, tainted)

- Hitbox 0.4 x 0.3 (small). Health 5, attack 2.0. Experience 2. Targets players within 12 blocks (no sight check). Render scale 0.4 (client); vertical offset 0.1 (unverified meaning).
- Drop: 1 in 6 chance of taint resource meta 11 or 12 (50/50), spread half the height.
- Sounds: vanilla spider sounds with pitch 0.7.

## Taint spore (EntityTaintSpore, tainted, implements spawn data)

- Size: data slot 16 (byte), saved as NBT "Size" stored as size minus 1. Spawns at size 2. Hitbox width and height = max(0.15 x size, 0.5). Experience 200 ticks of talk interval (func_70627_aG = 200) and drop value follow the size; growth: +1 size every 1200 ticks while size is below 10.
- Health 1.0 (plus 1 health per size lost? no: max health attribute is fixed at 1.0), attack 1.0. Knockback 0.1. No fall step, no collision push (movement x/z zeroed by a custom move-entity override; cannot be pushed up).
- Standing on taint fibres with metadata 4 pins it: the spore cannot move there. Taint biome: outside the taint biome, the spore takes 1 damage every 20 ticks (damage source: magic-type).
- Burst: when it is not on the fibres pad (or is hit while on it), it bursts: "thaumcraft:gore" (volume 1.0, pitch 0.9 to 1.0). Number of spiders = size / 3 + random 0 to size/2. Each spider is a taint spider placed at random positions around the spore's box. If the block below is fibres with meta 4 it is set to meta 3 (wears out). The spore is removed. Stepping on it (player contact) bursts it too. Without a burst the spore splashes 50 particles.
- Death: drops taint resource meta 11 or 12 (50/50), spread half the height.
- Sounds: living "thaumcraft:swarm"; hurt and death "thaumcraft:gore".
- Attack: none (no attack AI; its own AI is off, the path-finding AI is disabled).

## Taint spore swarmer (EntityTaintSporeSwarmer, extends the spore)

- Size fixed at 10 (hitbox 1.0 x 1.0, experience/attack as spore). Health 75, attack 1.0. Immune to player contact bursts (player touch does nothing). Damage taken: client splash of 10 particles; the base damage applies.
- Every 500 ticks, when a player is within 16 blocks (spawn counter), it bursts a taint swarm: 1 swarm entity (EntityTaintSwarm) at its position plus 0.5 height, with random yaw, plus "thaumcraft:gore" sound. Client: 25 splash particles and removes its swarm particles on the burst packet (event 6).
- Client swarm particles: rises toward 500 minus spawn counter over 25 ticks.
- Living sound "thaumcraft:roots" (other sounds as spore). Death drop as spore.
- Note: the swarmer's tail code (lines 121 to 163 of the source) is not read in this part; the remaining lines are unverified.
- Correction to the swarmer: its drop is two independent 50% rolls (each taint resource meta 11 or 12), not a single roll; its client light and brightness read the block at head height (scaled 0.66 of its height).

## Taint swarm (EntityTaintSwarm, tainted, flying swarm)

- Hitbox 2.0 x 2.0. Health 30, attack 2 + damBonus (NBT "damBonus", byte). Summoned flag: bit 1 of data slot 16 (value 2). Experience counted (the no-XP flag is off). Light 15728880. Not pushed by water. Vertical speed damped to 0.6 each tick.
- Sounds: living silent (empty string), hurt and death "thaumcraft:swarmattack". Hurt pitch 0.1 volume.
- Swarm particles (client): keeps at least 10 and up to 25 swarm particles at a 0.22 spread, rising 15 blocks, 0.08 height.
- AI: flies toward a target (same flight pattern as the fire bat, see the firebat section): currentFlightTarget picked in a box around itself. Attacks the nearest living target as the AI flags allow; no XP-less rule; does not spawn naturally (its check returns no despawn).
- Correction: the swarm has a 1-in-30 flight retarget and a 1.5-times slower horizontal pull toward its flight target than the fire bat; a player target uses the same up/down pull at 0.7 vertical and 0.025 horizontal. Summoned swarms take 5.0 damage every tick (self-destruct timer; damage source unverified). Non-summoned swarms only fly inside taint biome columns (flight targets are rejected outside it). Attack when touching (box overlap, horizontal distance under 3.0, cooldown 10 to 14 ticks): on a living target it applies Weakness level 1 (potion field id 18, 100 ticks, amplifier 0); summoned swarms also mark the target recently hit for 100 ticks. Hurt sound "thaumcraft:swarmattack" (volume 0.3, pitch 0.9 to 1.1).
- Swarm drop: 50% chance of one taint resource meta 11. Spawn: light at most a random 0 to 6 value (same as the fire bat). Attack 2 + damBonus; health 30.

## Taint villager (EntityTaintVillager, tainted, village-bound, no XP)

- Health 30, attack 4.0, speed 0.3. Hitbox per vanilla villager (unverified). Keeps to its village: re-reads the nearest village (radius 32) every 70 to 119 ticks and restricts movement to 0.6 of the village radius. Uses vanilla village AI: move indoors, open doors, move through village, wander at 1.0, watch players within 3 blocks and villagers within 5 blocks (chance 0.02).
- Targets: hurt-by-target, then nearest player with sight check. Attacks players on collide (speed 1.0). Joining an attack reports to its village.
- Drops: 50% chance of taint resource meta 11 or 12 (50/50), spread half the height; plus taint resource meta 18 with chance (1 + looting) in 13, spread 1.5. No XP.
- Sounds: living "mob.villager.idle", hurt "mob.villager.hit", death "mob.villager.death", pitch 0.7. Splash particles on the first 5 ticks (client).

## Taintacle (EntityTaintacle, tainted, pinned tentacle, 3 blocks tall)

- Hitbox 0.66 x 3.0. Health 50, attack 7.0. Experience 10 (set as the drop value). Render offset 0.25. Not pushed by movement (horizontal movement zeroed, cannot fall). Immune to suffocation and in-wall damage.
- Spawn rule: no nearby taintacle within 24 x 8 x 24 blocks; the block at the feet is taint fibres (meta 0) or taint block (meta 1) in the taint biome; plus the vanilla light check (sky/block light at most a random 0 to 6 value).
- Damage each 20 ticks when the biome under it is not the taint biome: 1 damage.
- Aim: targets the nearest non-tainted living entity within 6 x height (18 blocks) horizontally and 3 x height (9 blocks) vertically. Turns to face the target at 5 degrees per tick.
- Attack: when the target's box overlaps its vertical span and it is within the height (3 blocks) and the attack cooldown is 0: sets cooldown to 20 ticks, attacks with damage 7 plus Strength (+3 shifted by level) or minus Weakness (-2 shifted by level), with the enchantment bonuses. Plays "thaumcraft:tentacle" (volume height/8, pitch 1.3 minus height/10). Knockback from the Knockback enchantment times 0.5, flame from Fire Aspect (4 seconds per level).
- Spawn tentacles: when hit by something more than 16 blocks away, or when the target is more than its height away from the tentacle while the target stands on the ground (not for the small form): spawns a small taintacle near the target and sets a 40 to 59 tick cooldown. A small taintacle is only spawned when the biome is eldritch or taint (with taint material under the feet). In an eldritch biome, the target spot may become taint biome with taint fibres (meta 1 one time in 4, otherwise meta 0) if it is an air block next to a solid block.
- Agitation: while the target is within 7 x height (21 blocks) it is "agitated": the flail intensity grows by 0.2 per tick (cap 3.0) and then falls back to 1.0.
- Drops: taint resource meta 11 or 12 (50/50), spread half the height, then vanilla drops.
- Sounds: living "thaumcraft:roots" (volume 1.0, pitch 1.3 minus height/10); hurt and death "thaumcraft:tentacle"; attack "thaumcraft:tentacle" pitch 1.3 minus height/10.
- Particles: 'tentacle arising' effect while it grows in the first 10 x height ticks (client).

## Small taintacle (EntityTaintacleSmall, extends the taintacle)

- Hitbox 0.22 x 1.0. Health 8, attack 2.0. Experience 0. Lifespan 200 ticks, then it takes 10 damage with the generic kill source.
- Never spawns naturally. Never spawns further tentacles (small form skips the spawn branch).
- Drops: nothing (empty drop, placeholder item id 0).

## Thaumic slime (EntityThaumicSlime, tainted; partial, see end)

- Size stored as data slot 16 (byte, starts at 1, 2, 4 or 8 at random for natural spawns), NBT "Size" stored as size minus 1. Hitbox 0.25 x sqrt(size) + 0.25 on each side. Max health equals size. Experience equals int(sqrt(size)). Attack strength equals size.
- Jumps every 10 to 29 ticks at spawn; on landing it emits slime-jump particles (count i x 8, where i = int(sqrt(size))), a landing sound "mob.slime.big" when size is above 3, else "mob.slime.small" (pitch random about 1.25), and gets a squash value of -0.5.
- Spit: while a player is within 16 blocks it faces the player. With size above 3, every 101 ticks (spit counter, starts at 100) and when the player is more than 4 blocks away it spawns a flying slime launched from its own position toward the player (velocity 1.5, spread 0.0075 times 1.0 gaussian, arc 0.2 times distance). A flying slime starts at size 1 and takes the spit's target.
- Merge: a slime looks for a bigger-than-100-tick-old slime with size below 100 within 16 x 8 x 16 blocks when hit (closest merge target chosen in the helper; merge action not in the first 200 lines).
- Peaceful difficulty: a slime with size above 0 is removed.
- Drop, sounds and the merge/damage tail: not in this read; see the next correction (pending).

## Mind spider (EntityMindSpider, extends the vanilla spider, not tainted)

- Hitbox 0.3 x 0.3. Health 1.0, attack 1.0. Experience 1. Render scale 0.3 (client). Targets the nearest player within 12 blocks (no sight check). Does not step, cannot be pushed up.
- Harmless flag (data slot 22, byte; NBT "harmless"): a harmless mind spider does not attack and drops no experience. Harmless spiders take 0 "hitbox" step (movement tweak 0.0 instead of 0.1). Setting harmless sets a life span of 1200 ticks (the spider removes itself after that tick count); a non-harmless spider lives forever (life span Integer.MAX_VALUE).
- Viewer (data slot 23, string; NBT "viewer"): the name of the player the spider is bound to.
- Drops: none (empty drop, placeholder item id 0).
- Sounds: vanilla spider sounds with pitch 0.7.
- Thaumic slime, finished: merge target is the nearest slime that is older than 100 ticks and smaller than 100 in size; when within the sum of both hitboxes it adds its size to that slime (capped at 100) and dies. Non-spit slimes hop toward the nearest player (jump delay 8 to 23 ticks, divided by 3 when a player is near). Hitting or landing: splits when it dies with a health at or below 0 and its int(sqrt(size)) is above 1: spawns int(sqrt(size)) size-1 slimes in a grid around its position, then dies. Contact damage: when within 0.8 x i squared (i = max(1, int(sqrt(size))), 3 if launched and i equals 2), damage = size (attack strength) with the vanilla attack sound. Only slimes with size above 0 do contact damage. Drop: nothing above size 3; below size 3, 1 in 3 chance of taint resource meta 11. Living sound / hurt / death: "mob.slime.big" when size above 3, else "mob.slime.small". Jump sound only above size 3, landing sound only above size 5. Gore sound "thaumcraft:gore" (volume 1.0) on shrinking. Spit flying slimes are fresh size-1 slimes.

## Cultist (EntityCultist, base for knight, cleric, leader; hostile, cannot be pushed by other cultists)

- Hitbox 0.6 x 1.8. Health (default), attack 4.0, speed 0.3, follow range 32.0. Experience 10. Pathing: opens doors, moves through them. Cannot be targeted by other cultist types (targets filter excludes cleric, leader, knight); cultists are not hostile toward cultists (same-team check).
- Drops (1 roll, 10 faces): 1 in 10 Thaumcraft resource meta 9; 1 in 10 meta 17 (roll 1); 3 plus looting out of 10 for meta 18. Each dropped at spread 1.5. Plus vanilla drops. On death (the special hook): one eldritch object meta 1 at spread 1.0.
- No natural armour or weapon in the base class (armour set by subclass). Home position saved as "HomeX/Y/Z/D" when set.
- Sounds: vanilla zombie-like hostile sounds (unverified).

## Cultist knight (EntityCultistKnight, extends cultist)

- Health 36 (fixed). Ai: swims; attacks any living target on contact (speed 1.0); opens doors; moves toward restriction 0.8; wanders 0.8; watches players within 8 blocks. Targets: cultist hurt-by-target (AICultistHurtByTarget, calls for help), then the nearest player (sight check).
- Gear: cultist plate helmet, plate chest, plate legs, cultist boots every time (slots 4, 3, 2, 1). Weapon slot 0: an iron-style vanilla sword (field_151040_l, unverified exact item). Rare (1 in 100 at normal difficulty, 1 in 20 on Hard): void sword (ConfigItems void sword) with 1 in 5 (helmet slot becomes robe helmet), otherwise thaumium sword (1 in 2 chance of removing the helmet slot).
- Enchantment: when the gear is a held item, a 25 times regional-difficulty chance of enchanting the weapon at level 5 + difficulty x random 0 to 17.

## Cultist cleric (EntityCultistCleric, extends cultist, ranged, implements ranged attacker)

- Health 30. Armour: robe helmet (slot 4), robe chest (3), robe legs (2) always; cultist boots (1) with chance 0.1 (0.3 on Hard). No weapon.
- AI: swims; altar focus AI (priority 1, goes to a ritual altar); long-range attack (speed 2.0 approach 1.0, interval 20 to 40 ticks, range 24); melee on collide (1.0); opens doors; moves toward restriction 0.8; wanders 0.8; watches players within 8 blocks. Targets: cultist hurt-by-target, nearest player (sight check).
- Ranged attack: with chance 0.66 or less it fires three small fireballs (spread gaussian, Y offset +0.5 above the eye), sound vanilla fire event 1009 on the server; otherwise (chance above 0.66) it fires a golem orb (EntityGolemOrb, ritual mode) with speed 0.66 and inaccuracy 3.0 and sound "thaumcraft:egattack" (volume 1.0, pitch 1.0 to 1.1).
- Ritualist flag: bit 0 of data slot 16, saved as NBT "Flags". Ritualists (set by the altar AI) do not drop XP (func_70692_ba = not ritualist) and turn their head toward the altar block (HomeX/Y/Z) on the client; their rotation speed is 10 degrees for pitch and the path speed for yaw. Taking damage clears the ritualist flag.
- Spawn data: sends the home position (three ints) to the client, home distance 8 on the client.
- Living sound "thaumcraft:chant" (ambient); XP talk interval 500 ticks.
- Drops: same as the cultist base (see above).

## Partial status and open items (H1)

- Not read yet in this part (no section written): cultist leader, cultist portal (boss room), eldritch crab, eldritch guardian, watcher, eldritch warden, eldritch golem (boss), giant tentacle, and the champion modifiers under monster/mods.
- Oddities to resolve in the port: the fire bat "devil" attack line (1.0 normal, summoned 2 plus bonus, devil summoned 3 plus bonus); the fire bat summoned self-damage (2 per tick) uses an unnamed vanilla damage source; the taint slime merge and spit rules are final above.
