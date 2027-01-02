# Thaumcraft 4.2.3.5 spec, part H3: creatures (bosses, eldritch mobs, champions, config, small entities)

Scope: common/entities/monster/boss, monster non-golem creatures not in part H1 (Eldritch Crab, Eldritch Guardian, Watcher), monster/mods (champion modifiers), common/config/ConfigEntities, and the small projectiles and items not covered by the focus parts. Values are from the decompiled source; "unverified" marks what the source does not show.

## Shared boss rules (EntityThaumcraftBoss, extends mob, implements boss display)

- Constructor: experience (field 50 in the base) is overridden by each boss. Follow range 40 blocks, knockback resistance 0.95 (the boss is almost immune to knockback).
- Enrage: any single hit over 35 damage is clamped to 35. The first such hit (while anger is 0) gives the attacker's player a chat line with the boss name and the "tc.boss.enrage" text, and gives the boss for 200 ticks: Nausea/confusion level (damage / 15), Strength level (damage / 40), and Resistance level (damage / 40). Anger is set to 200 ticks and counts down by 1 per tick. While anger is above 0 the boss emits "angryVillager" particles on the client at 1 in 15 chance per tick, around its box, with gaussian velocity 0.02.
- Aggro table: each damage source by a living entity adds (int) damage to that entity's running total (a map from entity id to total). Every 20 ticks while it has a target: a challenger replaces the current target only if its total is greater than the current target's total + 25, greater than 1.1 times it, and greater than the last best. Entities that are dead or farther than 128 blocks are removed from the table.
- Regeneration: every 30 ticks it heals 1.0 health (on the server only).
- Scaling with players: every 20 ticks, the boss recomputes its health and damage bonus. It removes its previous five health and five damage buffs, then re-applies up to min(5, players - 1) of each (the buff tables are fixed). Health is rescaled by the same ratio so current health stays proportional.
- Target drop: a target that is dead is cleared.
- Spawn timer: when non-zero the boss does not run normal AI (it counts down per tick).
- Home position: spawned with a 24-block home range around its spawn point (saved as NBT "HomeX", "HomeY", "HomeZ", "HomeD").
- Drops: on death, one eldritch object item with damage value 3 (dropped at half the boss height) and one loot bag with damage value 2 (1.5 spread).
- NBT: home position only (base); anger and spawn timer are not saved.

## Cultist Leader (EntityCultistLeader, extends the boss)

- Hitbox 0.75 x 2.25. Health 125. Attack damage 5.0. Movement speed 0.32. Experience 40. Knockback: inherited (0.95).
- Titles: fifteen fixed names (Alberic, Anselm, Bastian, Beturian, Chabier, Chorache, Chuse, Dodorol, Ebardo, Ferrando, Fertus, Guillen, Larpe, Obano, Zelipe). One is chosen at random at spawn and saved as NBT byte "title". The display name is "entity.Thaumcraft.CultistLeader.name" formatted with the title and the champion modifier name (if any).
- Gear at spawn: helmet, chest, legs of the cultist leader plate set; boots of the cultist set. Held weapon: the void sword on EASY difficulty, the crimson sword otherwise. Enchantments: each held item gets enchanted with chance 0.5 times the local difficulty factor, level 7 + factor * random(22).
- AI: swimming, a ranged attack (range 16, speed 1.0, interval 30 to 40 ticks, 24 blocks max), melee attack on collide (speed 1.1), move toward restriction (0.8), wander (0.8), watch players within 8 blocks. Targets: hurt-by-target of cultists, and the nearest player.
- Protection: is an ally of cultists and other cultist leaders. It does not attack cleric, knight or leader classes.
- Aura: every tick, cultists within 8 blocks get Nausea (confusion) level 1 for 60 ticks, if they do not already have it. The aura is applied to cultist-class mobs only.
- Ranged attack: needs line of sight. Fires an EntityGolemOrb (from the boss side, flagged as boss) at the target's chest. Speed 0.66 with inaccuracy 3.0, with a 2.0 upward aim offset. Sound "thaumcraft:egattack" (volume 1.0, pitch 1.0 to 1.1).
- The fortune-based loot override is empty, so no fortune bonus applies.
- Loot: one loot bag of damage 2 at 1.5 spread (replaces the base eldritch object drop). Experience 40.
- Spawn: from the cultist portal (stage 12) and the boss roll on world spawn.
- Sounds: attack "thaumcraft:egattack". Other sounds: inherited (unverified).

## Cultist Portal (EntityCultistPortal, extends mob, implements boss display)

- Hitbox 1.5 x 3.0. Health 500. Attack 0. Knockback 1.0 (no knockback). Experience field 30 in the constructor; a getter override returns 5 (which one the game uses: unverified). Does not collide with entities (no pushing), does not take fall damage. Does not move (movement is empty). Render full bright (light 15728880). Tracking check: visible to players within 4096 squared distance (about 64 blocks). Not affected by potions (the potion-add method is empty).
- Heals 1.0 health every tick while its stage is below 12 (server only, no healing at stage 12).
- Stage machine: holds a stage (0 to 12, saved as NBT "stage") and a stage counter (starts at 200). While the counter is above 0 it counts down. Each tick it also checks for a player within 48 blocks before acting. Without a player in range it sets the counter to 30 + random(30) and waits.
  - Stage 0 counter 160: it places four wooden-device block (meta 8) "pillars" 6 blocks away in each of the four horizontal directions, sets the banner facing for each, sends the arc effect packet to players within 32 blocks, and plays "thaumcraft:wandfail".
  - Stage 0 counter between 21 and 149, on multiples of 13: picks a random nearby air block within 5 blocks (not on its own column) and places a loot crate there (meta 0 in 80%, 1 in 15%, 2 in 5%), with the arc effect and "thaumcraft:wandfail".
  - Stages 0 to 4: counter reset to 15 + random(10 minus stage) minus stage; spawns a minion.
  - Stages 5 to 11 (and any other value): counter reset to t + random(5 + t / 3), where t is the timing (see below); spawns a minion.
  - Stage 12: counter reset to 50 + timing * 2 + random(50); spawns the Cultist Leader boss.
  - Each stage transition increments the stage.
- Timing (t): the number of cultists within 32 blocks times 20.
- Minion: 67% cultist knight, 33% cultist cleric (random roll above 0.33 gives a knight). Placed within about 1 block of the portal at +0.25 height, given no equipment override, set to home range 32, and plays "thaumcraft:wandfail". If the stage is above 12, the portal damages itself by 5 to 9 with a generic (fire-type? unverified) source to end the fight.
- Boss spawn: placed the same way as minions, home range 32, plays "thaumcraft:wandfail".
- Contact: a player within 3 blocks takes 8.0 damage (magic-type source attributed to the portal) per touch, with a sound "thaumcraft:zap" (pitch 1.0 with random +/- 0.1).
- Sounds: living "thaumcraft:monolith", hurt "thaumcraft:zap", death "thaumcraft:shock", hurt volume 0.75. Death at 540 ticks (the death animation length).
- Drop: one eldritch object item with damage value 3 at half the portal height.
- On death: explodes with power 2.0 (no fire; block damage flag set off).
- Pulse: sends a pulse byte to clients when it spawns, places, or fires (value 16); the client sets pulse to 10 ticks for a visual.
- NBT: "stage".

## Eldritch Warden (EntityEldritchWarden, extends the boss)

- Hitbox 1.5 x 3.5, eye height 3.1. Health 200. Movement speed 0.33. Attack damage 10.0. Opens doors (navigation flag set). Death experience 500.
- Titles: fifteen fixed names (Aphoom-Zhah, Basatan, Chaugnar Faugn, Mnomquah, Nyogtha, Oorn, Shaikorth, Rhan-Tegoth, Rhogog, Shudde M'ell, Vulthoom, Yag-Kosha, Yibb-Tstll, Zathog, Zushakon), one chosen at spawn, saved as NBT byte "title". Display name uses "entity.Thaumcraft.EldritchWarden.name" with title and champion modifier name.
- Spawn: sets a 150-tick spawn timer (no AI, the spawn animation: a spiral of smoke particles whose radius shrinks as the timer runs down, plus a wisp particle every tick). Gets a shield (absorption) of 66% of max health at spawn.
- Shield: absorption regenerates by 1 point every 25 ticks while below 66% of max health (not while recently hurt). Absorption is taken before health.
- Health regeneration: the boss base heals 1 health every 30 ticks.
- Frenzy: the first time absorption and health reach 0 (not on the client), it enters a frenzy for 150 ticks. While frenzy is active the boss cannot be damaged (any damage is refused) and is treated as invulnerable (the no-collision flag holds).
- Frenzy timeline (counter 150 down to 0):
  - Counter 150: teleports to its home point (the spawn point, saved as the home range). Tries up to 20 random spots within 7 blocks of home with solid floor under and air above; if none, stays put. Teleport fires the ender teleport event; 128 "portal" particles along the path; sound "mob.endermen.portal" at both ends.
  - Counters 120, 110, ..., 10 (every 10 ticks while counter is below 121): a ring of radius (150 - counter) / 8 blocks around the boss. Angle step 2 * d degrees, where d = 1 + counter / 8; points on the ring that are air over a solid block become a temporary "airy" block (meta 11) that lasts 250 to 399 ticks. 30% of points show a block arc effect, the rest a purple sparkle (colour 8388736) to players within 32 blocks. Sound "thaumcraft:zap" volume 1.0, pitch 0.9 to 1.0.
- Ranged attack (no line of sight needed for the orb branch): range 3.0, speed 1.0, attack interval 20 to 40 ticks, max distance 24 blocks. Each shot:
  - 80%: fires an EntityEldritchOrb (see the small-entity section) at the target, with speed 1.0 and inaccuracy 2.0, from a point offset 0.5 blocks to one side of the boss (alternating sides; the arm animation fires on each side). Sound "thaumcraft:egattack" volume 2.0, pitch 1.0 to 1.1.
  - 20% with line of sight: a sonic packet (animation) to players within 32 blocks; knockback of 1.5 horizontal along the boss facing and 0.1 up; two level-0 debuffs for 400 ticks (identities unverified); for a player, adds 3 to 5 temporary warp; sound "thaumcraft:egscreech" volume 4.0, pitch 1.0 to 1.1.
- Melee: the attack-on-collide AI at speed 1.1 (no delay). Targets players, cultists, and whatever hurts it. Does not target the Eldritch Guardian.
- Health bar: the base boss value for the displayed max is unchanged.
- Sounds: living "thaumcraft:egidle", death "thaumcraft:egdeath".
- NBT: "title" (byte). The frenzy state is not saved (unverified).
- Loot: the boss base drops (one eldritch object of damage 3, one loot bag of damage 2).

## Eldritch Golem (EntityEldritchGolem, extends the boss)

- Hitbox 1.75 x 3.5; eye height 3.0 normal, 3.33 when headless. Health 250. Movement speed 0.3. Attack damage 10.0. Experience: base plus 6 (base value unverified). Does not collide with the ground as a standard mob (the stand-on flag is set). No title list; the display name is "entity.Thaumcraft.EldritchGolem.name" with only the champion modifier name.
- Spawn: a 100-tick spawn timer. During the timer it heals 2.0 per tick (the spawn animation is a 150-tick client event).
- Melee: the attack-on-collide AI at speed 1.1. Each hit deals 0.75 times its attack value (7.5) as a mob-type source, with a 10-tick cooldown and a throw animation (client sound "mob.irongolem.throw"). Hit target gets 0.2 upward velocity; when headless, the hit adds 1.5 horizontal knockback along its facing and 0.1 upward.
- Head break (the core mechanic): a hit whose damage exceeds its current health, while not headless, does not kill it. Instead:
  - It becomes headless (saved as NBT "headless").
  - An explosion of power 2.0 with no block damage at 0.75 blocks in front of its head (head height plus 0 to 3.0).
  - Spawn timer set to 100 again, so it heals 2.0 per tick for 100 ticks (up to 200 health back, capped at max).
  - Its ranged AI becomes active: range 3.0, speed 1.0, attack interval 5 ticks, max distance 24 blocks.
  - The hit is refused (no damage taken on the killing blow).
- Headless beam (server): when headless and the charge is 0 or below, it charges: the beam charge rises by 1 per tick up to 150, then stops charging. While charging it sends a lightning event each tick.
- Beam fire: while not charging and charge is above 0, it fires an orb at the target with speed 0.66 and inaccuracy 5.0 (the golem-orb projectile, not boss-flagged). Each shot costs 15 + random(5) charge. Sound "thaumcraft:egattack" volume 1.0, pitch 1.0 to 1.1. Net result: about 9 to 10 orbs per charge cycle of 150 ticks.
- Arcs: while charging, once every tick on the server it picks a random point 2 to 4 blocks away on the ground. If the spot is air with a solid block below, it starts an arc for 8 to 12 ticks between head and that point (sound "thaumcraft:jacobs" volume 0.8, pitch 1.0 with +/- 0.025 random).
- Headless particles (client): a spark every 20 ticks in front of the head, and vent particles (colour 5592405, scale 4.0) at head height.
- Terrain damage: moving golem cracks the block under its feet with particles (1 in 5 ticks). It breaks any loot-crate block under it. It also breaks any block in front of it whose hardness is 0.15 or less (plants, torches and the like).
- Targets: the nearest player and whatever hurts it. Eldritch-mob flag set.
- Sounds: living "mob.irongolem.hit", death "mob.irongolem.death", step "mob.irongolem.walk" (the step is the iron golem's).
- Loot: the boss base drops (one eldritch object of damage 3 and one loot bag of damage 2). Fortune override is empty.

## Taintacle Giant (EntityTaintacleGiant, extends the taintacle base, implements taint mob and boss display)

- Hitbox 1.1 x 6.0. Health 125. Attack damage 9.0. Experience 20.
- Never spawns naturally (the natural spawn check always fails). Always becomes a champion at creation (the champion roll is forced on).
- Enrage: same rule as the boss base: a hit over 35 is clamped to 35; the first such hit (while anger is 0) gives the three effects (Nausea/confusion level damage / 15, Strength level damage / 40, Resistance level damage / 40) for 200 ticks and sets anger to 200. Anger counts down by 1 per tick; while above 0 it shows angry-villager particles on the client (1 in 15 per tick). Chat line to the attacking player with the "tc.boss.enrage" text.
- Regeneration: 1 health every 30 ticks.
- Not a pushable mob: the push-back flag is set, the normal knockback path is the taintacle base's (unverified).
- Drop: one eldritch object of damage 3 at half its height, only when no other Taintacle Giant is within 48 blocks.
- Save: anger is held in a data-watcher short (slot 14); not saved to NBT here.
- Sounds and attack pattern: inherited from the taintacle base (not in this part; see the taint slice).

## Eldritch Crab (EntityEldritchCrab, extends mob; not a boss)

- Hitbox 0.8 x 0.6. Health 20. Attack damage 4.0. Movement speed 0.3 (0.275 while it wears its helmet). Constructor experience value 6; a getter override returns 5 with helmet and 0 without (which one the game uses: unverified). Path-finding: opens doors and can pass through them. Arthropod. Immune to Poison.
- Helmet: one third of crabs spawn helmeted (normal difficulty); every crab spawns helmeted on HARD. The helmet is saved in a data-watcher byte (slot 22, bit 0), NBT "Flags". While helmeted it cannot ride players and its speed is 0.275.
- Helmet break: once its health is at or below 50% (checked after each hit) while helmeted, the helmet is removed, one cultist chest plate item drops, and speed becomes 0.3 (no longer helmeted, so it can latch on).
- Riding: when it is falling (not on the ground, not helmeted) within 2 blocks horizontally of a target player (the player is above it by at least half the player's height, and the player is not already carrying a rider), it latches onto the player's back. While latched it attacks its rider every 10 to 19 ticks. After each attack, on the server, there is a 20% roll to let go.
- AI: swimming, leap at target (leap strength 0.63), melee on collide (speed 1.0), wander (0.8), look idle. Targets whatever hurts it, nearest player, nearest cultist.
- Hit: sound "thaumcraft:crabclaw" volume 1.0, pitch 0.9 to 1.1.
- Hard difficulty group roll: on group spawn, when a 10% roll times the local difficulty factor passes, the group gets a random potion effect at infinite duration (which potion set: unverified; the source uses the potion table).
- Fall damage: no fall damage in the first 20 ticks after spawn.
- Drop on death: one ender pearl with 1 in 3 chance, or when a roll of random(1 + looting) is above 0 (so looting raises the chance). Plus the mob base drop.
- Sounds: living "thaumcraft:crabtalk", hurt "game.hostile.hurt", death "thaumcraft:crabdeath", step "mob.spider.step" volume 0.15.
- Death time: 160 ticks.

## Eldritch Guardian (EntityEldritchGuardian, extends mob; not a boss)

- Hitbox 0.8 x 2.25, eye height 2.1. Health 50. Follow range 40. Movement speed 0.28. Attack damage 7.0. Constructor experience 20; a getter override returns 4 (which one the game uses: unverified). Undead. Opens doors. Not a despawn-immune mob (the despawn check is the mob default).
- Damage: one damage-source class (probably projectile-type; the flag name is unverified) is halved before normal handling.
- Ambient cue: on spawn and every 100 ticks, on the server, players within 16 blocks (24 blocks on HARD) get a sound packet (misc event 2) when the difficulty is not EASY and the dimension is not the outer one.
- Melee: on a hit, if the guardian is on fire and the target has no held item, each hit sets the target on fire for 2 times the difficulty index (0 to 3) seconds, with chance 0.3 times the difficulty index.
- Spawn limit: none spawns if another Eldritch Guardian is inside a 32 x 16 x 32 box around the spawn point. Not on EASY difficulty for the ambient cue (above).
- Outer-dimension rule: in the outer dimension it gets a shield (absorption) of half its max health at spawn, and regains 1 absorption every 25 ticks up to half its max health.
- Ranged AI: range 8.0, speed 1.0, interval 20 to 40 ticks, max distance 24 blocks. Each shot:
  - 90%: fires an EntityEldritchOrb from a point offset 0.5 blocks to one side (alternating sides; arm animation 15 or 16) at speed 1.0 and inaccuracy 2.0. Sound "thaumcraft:egattack" volume 2.0, pitch 1.0 to 1.1.
  - 10% with line of sight: sonic packet to players within 32 blocks; a level-0 debuff for 400 ticks (identity unverified, likely blindness); for a player, 1 to 3 temporary warp; sound "thaumcraft:egscreech" volume 3.0.
- Targets: the nearest player, the nearest cultist, and whatever hurts it. Does not attack other Eldritch mobs.
- Drops: a 50% roll for one wisp essence of 2 Undead, and a separate 50% roll for one wisp essence of 2 Eldritch (both can drop). Plus the mob base drop. A fortune-based drop of one eldritch object (item damage 0).
- NBT: home position (same tags as the boss base).
- Sounds: living "thaumcraft:egidle", death "thaumcraft:egdeath". Arm-lift animation events 15, 16, 17 (client only).
- Death time value: a getter returning 500 (death animation or experience: unverified).

## Watcher (EntityWatcher, extends mob; a floating gaze creature)

- Hitbox 0.85 x 0.85; eye height half its height. Constructor experience 10. Health 30. Attack damage 6.0. Movement speed 0.5. Follow range 16. Does not fall (no-fall flag); not affected by the step sound. Renders full bright? unverified. Death-time getter 160 (death animation or experience: unverified).
- Movement: glides toward a random restricted point with a bobbing motion (sine offsets of 0.05), turning at most 30 degrees per tick, and eases its speed toward the attribute value (0.125 per tick). Drifts with no gravity; velocity decays by 0.9 per tick. Idle wander radius 3 blocks.
- Gaze (the attack): it targets the nearest living entity within 10 blocks. While it has a target it faces it at 90 degrees per tick. Then:
  - Gaze charge: a counter rises 1 per tick up to the charge time: 80 ticks normally, 60 ticks when the elder flag is set. The flag is held in a data-watcher bit (value 4); the spawn path that sets it is unverified.
  - At the first tick, the target id is sent to clients (packet 21) so they draw the beam. Client draws bubble particles along the beam: spacing 0.8 to 1.1 blocks scaled by charge progress.
  - Gazing (bit 2 of the state flags) is set while the target is visible: the watcher turns to the target and its body eases to a tilted gaze pose.
  - When the charge completes and the target is still in view, it deals 1.0 magic damage (plus 2.0 on HARD, plus 2.0 more if elder) followed by its attack value (6.0) as mob damage. Target cleared, charge reset.
  - Attack abort: if the target is no longer in view, the target is cleared. The attack also ends when the target is closer than 3 blocks (not gazing and elder off) - the drop-out rule is: distance squared less than 9 ends the gaze unless elder.
- While gazing: incoming damage is not reflected (see next).
- Thorns: when not gazing, a damage hit from a living attacker (not a projectile-type source, not a magic-type source) reflects 2.0 damage back to the attacker as thorns, with the "damage.thorns" sound (volume 0.5). The watcher then resets to wander.
- Elder: when the elder flag is set and the size is below 1.0, its size becomes 2 x 2 blocks (1.9975).
- Sounds: living "mob.guardian.idle", hurt "mob.guardian.hit", death "mob.guardian.death" on land these switch to "mob.guardian.land.*"; elder uses "mob.guardian.elder.*" variants.
- AI: attack task at priority 3 (starts when it has a living target that is alive), move toward restriction at 1.0 (priority 5), wander (priority 7), watch players and watchers within 8 and 12 blocks, look idle. Targets the nearest living entity within 10 blocks (target selector with a 10-block range).
- Drops: none defined here (the mob base drop only).

## Champion modifiers (monster/mods, ChampionModifier)

Each modifier has an id, a name key ("champion.mod.<name>"), a type number, an effect, and an attribute modifier (UUID-keyed, amount id + 2, operation 0). A normal (no-mod) attribute value is a fixed entry. Effects run on hit unless noted. Chance rolls use the world random; the 40% rolls are per hit.

| id | name | type | effect (per hit or per tick) |
|---|---|---|---|
| 0 | bold | -1 | none (performEffect returns 0; attribute mod only) |
| 1 | spine | 2 | reflects 1 to 3 thorns damage to the attacker (not for thorns damage), sound damage.thorns 0.5 |
| 2 | armor | 2 | every damage except one source class (flag unverified) is multiplied by 19/25 (24% less) |
| 3 | mighty | -1 | none (performEffect returns 0; attribute mod only) |
| 4 | grim | 1 | 40%: Blindness-type debuff (field id unverified) for 200 ticks |
| 5 | warded | 0 | per tick: every 25 ticks, +1 absorption up to half max health |
| 6 | warp | 1 | 33% vs a player: 1 to 3 temporary warp |
| 7 | undying | 0 | every 20 ticks: +1 health |
| 8 | fiery | 1 | 40%: sets the target on fire for 4 seconds |
| 9 | sickly | 1 | 40%: Weakness-type debuff for 500 ticks |
| 10 | venomous | 1 | 40%: Poison for 100 ticks |
| 11 | vampiric | 1 | heals the champion by max(2, damage / 2) on hit |
| 12 | infested | 2 | 40% (server only): spawns a taint spider at the champion, sound thaumcraft:gore 0.5 |

- Colour or particle: none assigned by the effect classes; showFX draws per-modifier particles on the client (details in each showFX method, not read in this part: unverified).
- Type numbers: -1 bold and mighty; 0 warded and undying; 1 grim, warp, fiery, sickly, venomous, vampiric; 2 spine, armor, infested. The meaning of type is not used by the effects shown here (unverified).
- Name: ChampionModifier.mods is the global list; a champion's modifier id is stored in the attribute value (CHAMPION_MOD). Warp and difficulty scaling of the chance: unverified (the champion assignment code is in the entity utilities and was not read).
- Extra loot for champions: unverified (not read).
- Which mobs may become champions: the whitelist from the mod-messaging table in ConfigEntities (see the next section). The Cultist class is set to 1, the Watcher to 2 in the in-code map.

## Spawn and config (common/config/ConfigEntities)

- Entity ids are assigned in order from 0 (special item first, golem bobber last, about 60 classes). Tracking: most projectiles 64 blocks with 20-tick updates; boss and creature entities 64 blocks with 3-tick updates; the cultist portal and the taintacle tiny entities use 20 and 3 tick updates as listed in the registration.
- Config keys that switch spawns (defaults in the config class, not read here: unverified): spawnAngryZombie (brainy zombie), spawnPech, spawnFireBat, spawnWisp.
- Spawn weights (weight, min group, max group, biome set):
  - Brainy zombie: 10, 1 to 1, every biome that has monster spawns (only if spawnAngryZombie).
  - Pech: 10, 1 to 1, MAGICAL biome-dictionary biomes with monster spawns (only if spawnPech).
  - Fire bat: 10, 1 to 2, NETHER biomes; plus an extra 5, 1 to 2, every allowed biome on October 31 only (only if spawnFireBat).
  - Wisp: 5, 1 to 1, NETHER biomes (only if spawnWisp).
- Monster entities without a spawn line here (cultists, golems, taintacles, crab, guardian, warden, golem, watcher): no ConfigEntities spawn rule; their spawns are set elsewhere (unverified).
- Eggs (spawn egg base colour, spot colour as decimal): Brainy zombie 16761087/32768; Giant brainy zombie 16761087/16384; Wisp 16761087/16777215; Fire bat 16761087/12582912; Pech 16761087/4194368; Mind spider 11184810/4210752; Eldritch guardian 2236962/4210752; Eldritch warden 5579298/4210752; Cultist knight 16732245/128; Cultist cleric 16732245/8388608; Cultist leader 16732245/5263440; Cultist portal 16732245/16732415; Eldritch golem 5592405/4210752; Eldritch crab 5592405/5570560; Inhabited zombie 5601109/5570560; Thaum slime 16761087/16744703; Taint spider 16761087/4210752; Taintacle 16761087/8388736; Taintacle tiny 16761087/8388752; Taint spore 16761087/8388720; Taint swarmer 16761087/8388704; Taint swarm 16761087/8388688; Tainted chicken 16761087/12632256; Tainted cow 16761087/8272443; Tainted creeper 16761087/65280; Tainted pig 16761087/15702511; Tainted sheep 16761087/8421504; Tainted villager 16761087/65535; Taintacle giant 16761087/8421504.
- Eggs without a mapping: cultist portal's registration has one (listed); the spore and swarm entities have one; the Watcher, the wizard and banker ids (190, 191) are declared but not registered here.
- Champion whitelist (mod-message table): Zombie 0, Spider 0, Blaze 0, Enderman 0, Skeleton 0, Witch 1, Eldritch crab 0, Taintacle 2, Wisp 1, Inhabited zombie 3; in-code: cultist 1, watcher 2. The number meaning is unverified.

## Small entities (common/entities and projectile)

- Eldritch orb (thrown, lifetime 100 ticks). Thrown by the Warden and Guardian at speed 1.0, inaccuracy 2.0 (Warden and Guardian shots). On impact (server): all living entities within 2 blocks of the thrower (not undead-flag, not the thrower's own shot) take 0.666 times the thrower's attack value, plus Mining Fatigue-type debuff (field id unverified) 160 ticks level 0. Sound "random.fizz" 0.5, pitch 2.6 +/- 0.4; burst particle event 16; lifetime reset to 100 so it despawns next tick.
- Golem orb (thrown). Fired by the Cultist Leader (speed 0.66, inaccuracy 3.0, boss flag) and the Eldritch Golem beam (speed 0.66, inaccuracy 5.0, not boss flag). On impact: an entity hit takes the thrower's attack value times 1.0 (boss flag) or 0.6 (other); sound "thaumcraft:shock" 1.0, pitch 1.0 +/- 0.1; one burst; removed.
- Alumentum (thrown, speed 0.75). On impact (server): explosion of power 1.66 with block damage set by the mob-griefing rule; removed.
- Bottle of taint (thrown, speed 0.5). On impact (server): every living entity within 5 blocks that is not a tainted mob and not undead-flag takes Taint Poison (config potion id) for 100 ticks level 0. Then 10 tries: random column within 5 blocks; 50% it converts the biome to the taint biome; if the spot below is solid and the block at the spot is replaceable, it places taint fibres. Client: 100 taint-splosion particles and the bottle-break effect.
- Falling taint (fall block entity). Gravity 0.04 per tick, horizontal and vertical motion damped by 0.98 per tick. Fall-time 1 check: the origin must still hold the block, else it removes itself. Lands on any solid block (not the flux goo at metadata 4 or above, not the excluded blocks): sound "thaumcraft:gore" 0.5; places the taint block with its metadata if the spot is replaceable; removes itself. Damage on landing: 2.0 per block, max 40. Removed after 100 ticks outside the world or 600 ticks total. Client: 10 land particles.
- Aspect orb (experience-like item). Lifetime 150 ticks, health 5, carries an aspect and a value. Tracking 120 blocks, 20-tick updates. Pickup adds its aspect value to the player (the mechanics beyond this are in the aspect slice).
- Special item (EntityItem subclass, tracked 64 blocks, 20 ticks, invulnerable to damage: the damage method returns without harm). Permanent item (special item subclass that never despawns: its age is reset each tick). Following item (special item, tracking 64, no velocity updates).
- Primal orb, frost shard, dart, primal arrow, pech blast, shock orb, explosive orb, ember: registered with a 64 block range (listed in ConfigEntities) but their speed and damage were not read in this part: unverified.

## Oddities and bugs

- Cultist portal stage 12 boss spawn: the portal sets its own self-damage only above stage 12, so after the boss spawns the portal is damaged by minion spawns only; the boss spawn has no minion cap (unverified).
- The Watcher gaze range check, the enrage and potion ids: several potion identities are unverified by name; the port should use the nearest intent (confusion, strength, resistance; confusion for the portal aura).
- Eldritch Golem beam: the charge loop depends on the head being broken, and the arcs are server-driven; keep both.
- Eldritch Warden frenzy: the damage refusal list (two source classes) and the ring blocks use the air-block marker; keep the 250 to 399 tick lifetime.
- Experience and death-time getters return values (500, 540, 160, 4, 5, 20 style) that the source uses through different methods; the port should use the constructor experience values and set a death time of 20 ticks for all, unless the death animation length is proven (unverified).
- Champion whitelist numbers and the mod type numbers have no consumer in this part (unverified).
- Taint bottle biome conversion uses the taint biome object directly; the port needs its own biome id.

