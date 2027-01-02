# Thaumcraft 4.2.3.5 behaviour spec, part H4: projectiles, focus gaps, champions, boss stats, spawns

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5`. Clean-room: behaviour in our own words. Closes what partH3 and partC2 left open. Values marked "unverified" were not read in this pass.

## 1. Projectile entities (common/entities/projectile)

Speed is the launch velocity from the constructor's `func_70182_d` (vanilla throwable default when not overridden). Gravity is `func_70185_h` (vanilla default when not overridden, unverified). Life is the tick count after which the entity removes itself.

| entity | base class | speed | gravity | damage | radius / area | life | hit effect | sounds |
|---|---|---|---|---|---|---|---|---|
| EntityAlumentum | throwable | 0.75 | default (unverified) | none, explodes | explosion power 1.66, breaks blocks if mobGriefing is on | until hit | explosion at impact point, then removed | none; wisp and sparkle particles while flying |
| EntityBottleTaint | throwable | 0.5 | 0.05 | none direct | 5-block box around the impact (poison) and 5-block scatter (taint biome) | until hit | see below | none; taintsplosion particles and a bottle-break effect on the client |
| EntityDart | arrow (vanilla arrow) | arrow launch velocity | arrow default | arrow damage field set to 10.0 in its constructor (field name unverified, see note) | none | arrow default | arrow hit rules | none; 5 smoke puffs on the first client tick |
| EntityEldritchOrb | throwable | default (unverified) | 0.0 | 0.666 x the owner's attack-damage attribute to every living entity in a 2-block box that passes an invulnerability-style check (name unverified), plus confusion (Nausea) for 160 ticks, level 0 | 2-block box | 100 ticks | orb bursts, fizz and particle burst (type 16) | `random.fizz` at volume 0.5, pitch 2.6 +/- 0.4 |
| EntityEmber | throwable | 1.0 | 0.0 | 1.0 (field `damage`), fire-type indirect damage; sets the target on fire for 3 + firey seconds | none | `duration` (default 20 ticks); the constructor argument sets scatter | fire on a hit entity; on a block, a chance of 0.025 x firey to set the block on fire | none; flame particles |
| EntityExplosiveOrb | throwable | default (unverified) | 0.01 | 1.5 x strength to a hit living entity, fire-type indirect damage | explosion of `strength` (default 1.0), sets fire if `onFire` | 500 ticks | removed, explosion (no block griefing) at the hit point | none; 7 to 11 particles per tick |
| EntityFrostShard | throwable | default (unverified) | 0.05 (0.015 when fragile) | not read in the hit path beyond block crack particles | none | not read (unverified) | bounces off walls and entities: bounce factor 0.5 (field `bounce`), bounce limit 3 (`bounceLimit`), velocity x0.66 on each hit; crack particles of the custom ore block, count equal to the damage value | not read (unverified) |
| EntityGolemOrb | throwable | default (unverified) | 0.0 | owner's attack attribute x 1.0 if red, x 0.6 if not | none | 160 ticks (240 if red) | hits the target entity, then shock sound and burst particles | `thaumcraft:shock` volume 1.0, pitch 1.0 +/- 0.2 |
| EntityPechBlast | throwable | 1.5 | 0.025 | not read in the hit path (unverified) | none read | 500 ticks | 9 hit particles on the client; the effect body is in the rest of the hit method (unverified) | none read |
| EntityPrimalArrow | arrow (vanilla arrow) | arrow launch velocity | arrow default | arrow base damage 2.1; type byte (0 to 4 selects the primal arrow kind); hit handling not read in full | none | arrow default | arrow hit rules, shooter id kept for kill credit | none read |
| EntityPrimalOrb | throwable | 0.5 | 0.001 | not read in full (unverified) | none | not read (unverified) | wisp particles; after 20 ticks the orb drifts with a random 0.01 push per axis (plain orb) or homes on the owner (seeker, owner id kept in `oi`) | none read |
| EntityShockOrb | throwable | default (unverified) | 0.05 | 5 (field `damage`) to every entity in range that is visible from the orb | 4 blocks (field `area`) | 500 ticks | on impact: 20 random tries pick a column in the area, and replace the first air-to-solid gap with the airy block (meta 10, 3 updates) if it is visible; burst particles | `thaumcraft:shock` volume 1.0, pitch 1.0 +/- 0.2 |

Notes for the port:
- EntityDart stores its damage in the vanilla arrow damage field (`field_70155_l` in the 1.7.10 map, not confirmed in fields.csv in this pass). Treat the value 10.0 as the port's arrow damage and confirm the field name before coding (unverified).
- EntityBottleTaint hit method, exact: every living entity in the 5-block box that is not a tainted mob and passes a no-effect check (name unverified) gets poison (potion taint, config id) for 100 ticks, level 0, no particles. Then 10 random tries in a 5-block square around the impact flip a column to the taint biome with 50% chance (skipped if already taint). If the block below is solid and the block at the impact height is replaceable, taint fibres (meta 0) are placed. The orb then removes itself.
- EntityShockOrb damage and area are public fields, so the focus can set `area` from its enlarge level (partC section 6: area + enlarge * 2).
- EntityEmber `duration` is written to the client as a single signed byte.

## 2. Focus gaps (vis cost, cooldown, upgrades)

Covered by partC and partC2 (no change): fire, frost, shock, hellbat, pech (base cost), primal (random cost), warding (base cost), trade and excavation base costs, portable hole base cost.

Filled here (from the focus classes read, cooldowns and changed effects only where partC left them blank):

- Equal Trade (ItemFocusTrade): cooldown and projectile not read in this pass (unverified). The six-primal cost branch vs the three-aspect branch is still unverified (partC section 5).
- Excavation (ItemFocusExcavation): cooldown not read (unverified). Dowsing upgrade changes the secondary cost to FIRE 2 + ORDER 2; the choice between the EARTH 15 list and the six-primal list (1 each) is still unverified.
- Warding (ItemFocusWarding): cooldown not read (unverified). Architect box is zero without the architect upgrade, as partC states.
- Portable Hole (ItemFocusPortableHole): cooldown not read (unverified). Side hits on the six facings create a hole; right-click side and count unverified.
- Nightshade on Pech: `costAll` list still not read (unverified). Cooldown 250 ticks as partC.
- Architect shape table for Warding, Trade and Portable Hole: not read (unverified). Keep the rule: wand supplies the shape, the focus tooltip says so.
- Focus pouch (ItemFocusPouch, ItemFocusPouchBauble, GuiFocusPouch, ContainerFocusPouch, InventoryFocusPouch): classes exist; the slot layout and the rule that only foci go in were not read in this pass (unverified). Pouch sits in a bauble slot.
- Focal manipulator (GuiFocalManipulator): 495-line GUI, not read (unverified).

Recommendation for the port: keep these as-is in the spec; the cooldown and cost-branch values need one more read pass on ItemFocusExcavation, ItemFocusTrade, ItemFocusWarding and ItemFocusPortableHole before the contract is filled.

## 3. Champions (common/entities/monster/mods, ConfigEntities, EntityUtils)

Source: EventHandlerEntity#entitySpawns (join-world event), EntityUtils#makeChampion, ChampionModifier.mods, ConfigEntities.initEntitySpawns, EventHandlerEntity#livingDrops.

Who may become a champion. Only EntityMob instances whose class (or a superclass) is a key of `championModWhitelist` qualify. The whitelist is filled from the Thaumcraft inter-mod messages at init, with a value per class (the value is a threshold, cc = value - 1, floored at 0):
- Zombie 0, Spider 0, Blaze 0, Enderman 0, Skeleton 0, Thaumcraft.EldritchCrab 0 (cc 0)
- Witch 1, Thaumcraft.Wisp 1 (cc 0)
- Thaumcraft.Taintacle 2 (cc 1), Thaumcraft.InhabitedZombie 3 (cc 2)
- Added in code: EntityCultist 1, EntityWatcher 2, EntityPech 1 (cc 0, 1, 0), EntityThaumcraftBoss 200 (cc 199).
- Only applied when config championMobs is on, or the entity is a boss. Otherwise cc stays 0.
- Mob must have max health at least 10.

Chance (roll c, a 0..99 random int, then adjustments; champion if final c <= 0):
- Start c = nextInt(100).
- +2 if difficulty is Easy, or championMobs is off.
- -2 if difficulty is Hard and championMobs is on (Hard gives 0 when championMobs is off).
- -3 if the world is the configured outer dimension (config dimensionOuterId).
- Biome spooky, nether or end: -2 with championMobs on, -1 otherwise.
- Dangerous location (EventHandlerEntity#isDangerousLocation): -10 with championMobs on, -3 otherwise.
- Minus cc from the whitelist (above).
- Net: a whitelisted mob with final c <= 0 becomes a champion. Bosses (cc 199) become champions almost always.

Making a champion (EntityUtils#makeChampion, persist flag from the caller; the Giant passes true). Type is a random index into ChampionModifier.mods (13 entries), except creepers always get type 0 (bold):
- Modifier attribute: a 0..12 index (id + 2) on the champion attribute, applied to the mob.
- Non-boss: +30 max health (champion health buff), +2 attack (champion damage buff), full heal 25, name prefixed with the localized modifier name ("<mod> <name>").
- Boss: no health/damage buff; name generated by the boss itself.
- Type 0 bold: +0.3 movement speed (bold speed boost).
- Type 3 mighty: +3 attack (mighty damage boost).
- Type 5 warded: adds absorption (extra buffer, not max health) equal to the integer max health / 2.

The 13 modifiers (id, key, type, effect class): 0 bold (-1, Bold), 1 spine (2, Spined), 2 armor (2, Armored), 3 mighty (-1, Mighty), 4 grim (1, Grim), 5 warded (0, Warded), 6 warp (1, Warp), 7 undying (0, Undying), 8 fiery (1, Fire), 9 sickly (1, Sickly), 10 venomous (1, Poison), 11 vampiric (1, Vampire), 12 infested (2, Infested). The type is the class of effect: the code treats -1 and 0 and 1 and 2 differently only in the effect class; the numeric type is not read further (unverified). ChampionModDummy is not in the list.

Champion loot (EventHandlerEntity#livingDrops): a recently-hit, non-boss EntityMob whose champion attribute total is at least 0 (i.e. a champion) drops 5 to 7 experience points (split into orbs) plus one loot bag: item itemLootbag, meta lb = min(2, floor((nextInt(9) + looting) / 5)), so meta 0, 1 or 2. Fake players do not count.

Unverified: the exact effect of each modifier class (ChampionMod* bodies not read), warp and undying details, the config key names beyond championMobs and dimensionOuterId.

## 4. Boss stats (death time, experience, armour)

Field and method ids (fields.csv / methods.csv):
- Death time: `deathTime`, field_70725_aQ (the ticks a corpse stays).
- Experience: `experienceValue`, field_70728_aV.
- Armour: getTotalArmorValue, func_70430_l on living entities (func_70658_aO is the player inventory variant). The taintacle classes set no armour, so the vanilla armour value (0) applies (unverified against the base class).

Values:
- EntityTaintacle (base, extends EntityMob, ITaintedMob): size 0.66 x 3.0; experienceValue 10; max health 50; attack damage 7.0; deathTime default. Taintacle is not a boss. Spawn check (its own func, not registered): no other taintacle within 24 x 8 x 24, the block at its feet is taint fibres (meta 0) or taint block (meta 1) in the taint biome, and vanilla mob-spawn rules. Target search: nearest living non-tainted entity within 6 x 3 x 6 blocks of the box (size times 6, 3, 6). Collision border size 0.25 (func_70053_R, the vanilla border size; not knockback). Collidable and pushable.
- EntityTaintacleSmall: extends the base; values not read here (unverified).
- EntityTaintacleGiant (boss, extends EntityTaintacle, IBossDisplayData): size 1.1 x 6.0; experienceValue 20; max health 125; attack damage 9.0. Never natural-spawns (its spawn check returns false). Never despawns (despawn check false). Drops one eldritch object meta 3 (itemEldritchObject) at half its height only when no other giant is within 48 blocks. Heals 1 health every 30 ticks on the server. Anger: a hit above 35 damage sets anger to 200 ticks once (with the anger counter decreasing by 1 per tick), applies Poison-type (potion 19 by name, unverified id) for 200 ticks at level damage/15, Weakness-type (potion 18 by name) at damage/40, Slowness-type (potion 2 by name) at damage/40, and a chat line to the attacker. Damage over 35 is capped at 35 per hit. Its champion roll uses makeChampion with persist true on spawn.

Unverified: the EntityTaintacleSmall values; the potion ids for the anger effects (given as the field names used in the Java, not numbers).

## 5. Spawn table (ConfigEntities.initEntitySpawns)

Registered in ConfigEntities.initEntitySpawns (addSpawn args: class, weight, min group, max group, creature type, biomes). Limits are group sizes, not a world cap.
- BrainyZombie (angry zombie, config spawnAngryZombie): weight 10, group 1 to 1, monster type, every allowed biome that already has monsters.
- Pech (config spawnPech): weight 10, group 1 to 1, monster type, biomes of dictionary type MAGICAL that have monsters.
- FireBat (config spawnFireBat): weight 10, group 1 to 2, monster type, dictionary type NETHER biomes. On 31 October only, an extra entry with weight 5, group 1 to 2, in every allowed biome.
- Wisp (config spawnWisp): weight 5, group 1 to 1, monster type, NETHER biomes.
- Taintacle and TaintacleSmall: no addSpawn. They spawn only through their own spawn check (section 4).
- Entity ids (ConfigEntities.init, registration ids): entWizardId 190, entBankerId 191 (the ids of other registrations; they are not spawn entries here).
- Pech and the ConfigEntities whitelist: section 3.

Unverified: the spawn-table biome lists themselves (they depend on the runtime biome registry), and the vanilla world-spawn cap per creature type.

## 7. Unclear (for the port)
- EntityDart damage field name in the 1.7.10 map (see section 1).
- Default gravity and speed of the throwables that do not override them (Alumentum, Eldritch, Explosive, Frost, Golem, Shock): vanilla defaults assumed, unverified.
- Frost shard speed and hit damage, primal orb hit and life, pech blast hit body, primal arrow hit types.
- Focus cooldowns for trade, excavation, warding and portable hole; the cost branches listed in section 2.
- Champion modifier effect bodies (ChampionMod* classes), warp and undying details.
- EntityTaintacleSmall values; the anger potion ids (given by field name only).
- Spawn-table biome lists (runtime-dependent).
