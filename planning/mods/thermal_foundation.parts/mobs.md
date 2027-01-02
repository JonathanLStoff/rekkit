### Mobs: Blizz, Blitz, Basalz and their bolts

Source: `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118`. Three mobs share one shape (same attack routine, same movement, same light rule) but differ in biomes, drops, living sounds, particles, bolt impact, targeting and potion effect. Nothing below is assumed to match across mobs unless the row says "same".

Entity classes: `cofh\thermalfoundation\entity\monster\EntityBlizz.java`, `EntityBlitz.java`, `EntityBasalz.java` (all extend EntityMob). Bolts: `cofh\thermalfoundation\entity\projectile\EntityBlizzBolt.java`, `EntityBlitzBolt.java`, `EntityBasalzBolt.java`, `EntityBlazeBolt.java` (all extend EntityThrowable). Renderers: `cofh\thermalfoundation\render\entity\RenderEntityBlizz.java`, `RenderEntityBlitz.java`, `RenderEntityBasalz.java`. Model: `cofh\thermalfoundation\render\model\ModelElemental.java`. Bolt icons and render registration: `cofh\thermalfoundation\core\ProxyClient.java`.

#### Mob stats

| Value | Blizz | Blitz | Basalz | Source |
|---|---|---|---|---|
| Max health | 20 (vanilla default, class does not set it) | same | same | no override; vanilla EntityMob default |
| Movement speed | 0.7 (vanilla default, class does not set it) | same | same | not set in ctor or applyEntityAttributes |
| Follow range | 16 (vanilla default); 32 in the task-less AI | same | same | vanilla default |
| Attack damage (melee) | 6.0 | 6.0 | 6.0 | `func_110147_ax` overrides the EntityMob default of 2.0 with 6.0 |
| Experience | 10 | 10 | 10 | ctor, `field_70728_aV` |
| Hitbox | NOT READ (no setSize in ctor) | same | same | ctor |
| Shadow size | 0.5 | 0.5 | 0.5 | renderer ctor, `super(ModelElemental.instance, 0.5F)` |
| Armour | NOT READ (no override) | same | same | |
| Fall damage | none (`func_70069_a` empty) | none | none | |
| Fire / water | NOT READ (no override of isInWater or fire handling) | same | same | |
| Brightness value (`func_70013_c`) | 2.0 | 2.0 | 2.0 | all three read |
| Render light (`func_70070_b`) | 15728880 (full sky and block light) | same | same | all three read |
| Synced attack flag | watcher id 16, byte 0 | same | same | `func_70088_a` |

Health, speed and follow range use the vanilla EntityMob values listed above (20, 0.7, 16). The three classes do not set them. Hitbox and armour are inherited and NOT READ here.

#### Movement (`func_70636_d`, same routine in all three, differing only in particles)

- Height offset: re-rolled every 100 ticks (`heightOffsetUpdateTime` = 100) to `0.5 + gaussian * 3.0`, server side only.
- When the target's eye is above the mob's eye plus the offset, vertical speed eases each tick: `vy += (0.3 - vy) * 0.3`.
- While airborne and falling (`vy < 0`, not on ground), vertical speed is multiplied by 0.6 each tick.
- Ambient sound: each tick a 1 in 400 chance (`nextInt(400) == 0`), position centre plus 0.5, volume `nextFloat * 0.2 + 0.1` (0.1 to 0.3), pitch `nextFloat * 0.3 + 0.4` (0.4 to 0.7).
- Ambient particles: 2 per tick, at a random point in the hitbox footprint and 0 to 0.2 of its height, zero velocity.

| Mob | Ambient particle | Ambient sound (`SOUND_AMBIENT`) |
|---|---|---|
| Blizz | `snowballpoof` | `mobBlizzAmbient` (`mob/blizz/ambient`) |
| Blitz | `cloud` | `mobBlitzAmbient` (`mob/blitz/ambient`) |
| Basalz | `townaura` | `mobBasalzAmbient` (`mob/basalz/ambient`) |

`SOUND_AMBIENT_FREQUENCY` is 400 in all three.

#### Sounds

| Event | Blizz | Blitz | Basalz |
|---|---|---|---|
| Living (idle) | random of 3: `mobBlizzBreathe0/1/2` | random of 3: `mobBlitzBreathe0/1/2` | random of 2: `mobBasalzBreathe0/1` |
| Attack (ranged shot) | `mobBlizzAttack`, volume 2.0, pitch `(r1 - r2) * 0.2 + 1.0` (0.8 to 1.2) | `mobBlitzAttack`, same | `mobBasalzAttack`, same |
| Hurt | `mob.blaze.hit` | `mob.blaze.hit` | `mob.blaze.hit` |
| Death | `mob.blaze.death` | `mob.blaze.death` | `mob.blaze.death` |

Sound names are defined in `assets/thermalfoundation/sounds.json`. Idle-sound interval: the mob base class (vanilla), NOT READ here.

#### Attack pattern (`func_70785_a`, identical in all three; read in Blitz and Basalz, Blizz by earlier pass)

The second argument is the plain distance to the target in blocks (1.7.10 passes the distance itself, not its square): melee under 2 blocks, shooting under 30 blocks.

- Melee: if the attack cooldown is 0 or less, the argument is below 2.0 (2 blocks), and the target's box overlaps the mob's box vertically: cooldown set to 20 ticks, `attackEntityAsMob` (6.0 damage).
- Ranged: if the argument is below 30.0 (30 blocks) and the cooldown is 0, the mob advances its volley counter `firingState`:
  - state 1: cooldown 60, attack mode on, no bolt.
  - states 2 to 4: cooldown 6, bolt fired (3 bolts in total).
  - state 5: cooldown 80, `firingState` back to 0, attack mode off, no bolt.
- Each bolt spawns at the mob's X and Z, Y = mob Y + height / 2 + 0.5. Attack sound plays at the same moment.
- The body turns to face the target: yaw `atan2(dz, dx) * 180 / PI - 90`. Pitch is not changed.

| Value | Blizz | Blitz | Basalz |
|---|---|---|---|
| Melee range | argument < 2.0 and vertical overlap | same | same |
| Melee cooldown | 20 ticks | 20 | 20 |
| Melee damage | 6.0 | 6.0 | 6.0 |
| Ranged range | argument < 30.0 | same | same |
| Shots per volley | 3 | 3 | 3 |
| Cooldown after first entry | 60 | 60 | 60 |
| Cooldown between bolts | 6 | 6 | 6 |
| Cooldown after last bolt | 80 | 80 | 80 |
| Bolt spawn height | mob Y + height / 2 + 0.5 | same | same |

#### Targeting (`func_70782_k`)

Blizz, Blitz and Basalz share the same `func_70782_k`: the nearest player within 16 blocks (`func_72856_b`, 16.0) that the mob can see (`func_70685_l`). If none qualifies, `getClosestVictim(16.0)`.

`getClosestVictim(range)` differs per mob. It builds a cube of half-size `range` (16 blocks) around the mob and keeps entities of one class (`EntitySelectorInRangeByType`, which applies the range; its exact check is NOT READ):

| Mob | Class searched | Choice |
|---|---|---|
| Blizz | `EntityBlaze` | a blaze is always preferred over a closer non-blaze; among blazes (or among non-blazes if no blaze) the smallest squared distance wins |
| Blitz | `EntityVillager` | nearest villager by squared distance |
| Basalz | `EntityVillager` | nearest villager by squared distance |

So a Blizz with no visible player attacks a blaze within 16 blocks first; a Blitz or Basalz with no visible player attacks a villager within 16 blocks. Blizz's case is read in full.

#### Drops (`func_70628_a`, on death when killed by a player or recently hit; looting level `var2`)

| Mob | Drop 1 | Drop 2 | Count rule |
|---|---|---|---|
| Blizz | `Items.snowball` (vanilla item; corrected from blaze powder) | `TFItems.rodBlizz` | drop 1: `nextInt(4 + L)` (0 to 3 + L); drop 2: `nextInt(2 + L)` (0 to 1 + L) |
| Blitz | `TFItems.dustNiter` | `TFItems.rodBlitz` | both `nextInt(2 + L)` (0 to 1 + L) |
| Basalz | `TFItems.dustObsidian` | `TFItems.rodBasalz` | both `nextInt(2 + L)` (0 to 1 + L) |

Each count is rolled separately and each item is spawned once per count (`func_70099_a`, no spread). Drop routine read in an earlier pass; not re-read in this pass.

#### Spawning (`initialize`)

| Value | Blizz | Blitz | Basalz |
|---|---|---|---|
| Creature type | monster | monster | monster |
| Biome types included | COLD and SNOWY (read) | PLAINS (NOT READ) and SANDY (read) | MOUNTAIN (NOT READ) and WASTELAND (read) |
| Biome types removed | END | END | END |
| Weight | 10 | 10 | 10 |
| Group size | 1 to 4 | 1 to 4 | 1 to 4 |
| Global egg colours (`registerGlobalEntityID`) | 14744575 / 7071487 | 15792383 / 16773077 | 6316128 / 11774883 |
| Global ID source | `EntityRegistry.findGlobalUniqueEntityId()` | same | same |
| Mod-specific fallback | `registerModEntity`, tracking 64, update 1, velocity true; no egg | same | same |

Blizz's `initialize`: if `enable` and `useGlobalId`, it takes a global ID and registers it with the egg colours. On failure it logs an error and falls back to a mod-specific ID from `CoreUtils.getEntityId()`, with no spawn egg. Blitz and Basalz follow the same structure (their `addSpawn` calls read).

Light rule (`func_70814_o`, identical in all three): with `restrictLightLevel` off, the spawn always passes. With it on, the spawn fails if the sky light is greater than `nextInt(32)`; otherwise it passes if the block light (with the thundering value forced to 10 when it rains) is at most `nextInt(spawnLightLevel)`. With `spawnLightLevel` 8, the block-light check is `<= nextInt(8)`.

Config (static block, read in Blizz and Blitz; Basalz partly):

| Key | Category | Default | Clamp | Blizz | Blitz |
|---|---|---|---|---|---|
| `Enable` | `Mob.Blizz` (Blizz only) | true | none | read | category NOT READ |
| `UseGlobalId` | `Mob.Blizz` (Blizz only) | true | none | read; false removes the spawn egg | NOT READ |
| `Light.Limit` | `Mob.Blizz.Spawn` | true | none | read | read (`Mob.Blitz.Spawn` category read at Blitz line 311 area; exact string NOT READ) |
| `Light.Level` | `Mob.Blizz.Spawn` | 8 | 0 to 15 | read | read |
| `MinGroupSize` | `Mob.Blizz.Spawn` | 1 | 1 to 10 | read | read |
| `MaxGroupSize` | `Mob.Blizz.Spawn` | 4 | `spawnMin` to 24 | read | read |
| `SpawnWeight` | `Mob.Blizz.Spawn` | 10 | none | read | read |

Basalz: `Light.Limit` and `SpawnWeight` read; other keys NOT READ. Config reader for Blitz `Light.Limit` lives in Blitz's static block (line 311); category string for Blitz and Basalz NOT READ.

Entity id: `entityId` starts at -1, set in `initialize`.

#### Bolts (EntityThrowable projectiles)

All four bolts: `initialize` registers the bolt with `registerModEntity` (tracking 64, update 1, velocity true, id from `CoreUtils.getEntityId`) under the names `blizzBolt`, `blitzBolt`, `basalzBolt`, `blazeBolt`. Gravity `func_70185_h` is 0.005 in all four (the vanilla EntityThrowable default is 0.03 and is overridden here). Light (`func_70070_b`) is 15728880 (full bright) in all four. Each bolt has three constructors (`World`, `World, EntityLivingBase`, `World, x, y, z`) that call the throwable base directly. Launch velocity, speed and spread are inherited from the vanilla EntityThrowable (launch speed 1.5, inaccuracy 1 as the base default) and are not set here. `accelMultiplier` (0.2, Blizz bolt only) is a public static field with no use in the Blizz bolt class; its use: NOT READ elsewhere.

Hit handling: each bolt's damage source is a nested static `DamageSource...` (extends `EntityDamageSource`) with `causeDamage(bolt, thrower)` returning an `EntityDamageSourceIndirect`. The damage source names (death-message keys) are:

| Bolt | Damage source name |
|---|---|
| Blizz | `blizz` |
| Blitz | `blitz` |
| Basalz | `basalz` |
| Blaze | `blaze` |

On any hit (mob or block) the bolt plays its 8 impact particles and removes itself (`func_70106_y`). Server side only (`ServerHelper.isServerWorld`).

| Bolt | Hit same mob type | Hit any other living or entity | Hit a block | Impact particles (8 each) |
|---|---|---|---|---|
| Blizz | 0 damage, no effect | 8.0 damage if the target is wet (`func_70045_F`), else 5.0; effect only if the damage was dealt and the target is living | places a snow layer (`Blocks.snow_layer`) in the air block in front of the hit face, only if the block below it is solid on top | `snowballpoof` |
| Blitz | 0 damage, no effect | 5.0 damage; effect only if dealt and living | no block change | `cloud` |
| Basalz | 0 damage, no effect | 5.0 damage; effect only if dealt and living | no block change | `explode` |
| Blaze | 0 damage if the target is a Blitz (only that type is immune) | 5.0 damage; sets the target on fire for 5 seconds (`func_70015_d(5)`) if dealt and living | no block change | `cloud` |

Blaze bolt: the only immunity is Blitz (not Blizz or Basalz). The blaze bolt has no potion effect and no snow layer. Who fires the blaze bolt: NOT READ (no spawn site in the Blizz, Blitz or Basalz classes; the bolt's launcher is outside the files read here). Its render icon is the `DustBlaze` icon (ProxyClient).

#### Potion effects on bolt hit

| Bolt | Constructor | Potion field (vanilla `Potion` static) | Effect | Duration | Amplifier | Curative items | Effect id |
|---|---|---|---|---|---|---|---|
| Blizz | `PotionEffectBlizz(100, 2)` | `Potion.field_76421_d` | slowness (field `76421_d` per Facts) | 100 ticks | 2 (level 3) | cleared | the field's `id`, NOT READ (vanilla value not in jar) |
| Blitz | `PotionEffectBlitz(100, 2)` | `Potion.field_76431_k` | nausea (field `76431_k`) | 100 ticks | 2 (level 3) | cleared | NOT READ |
| Basalz | `PotionEffectBasalz(100, 2)` | `Potion.field_76437_t` | weakness (field `76437_t`) | 100 ticks | 2 (level 3) | cleared | NOT READ |

The effect applies on the hit only if the damage was dealt and the target is living. The effect is a new `PotionEffect` copy each hit, applied with `func_70690_d`. The `Potion` class is vanilla and not in this jar; the numeric ids are NOT READ.

#### Model and textures

`ModelElemental` (shared by all three renderers, `ModelElemental.instance`):

- 12 rods: each a box of 2 x 8 x 2 pixels, texture offset (0, 16). Rod centres are set each frame from the entity's age and (for rods 0 to 3) a 9 pixel radius at height -2 ± cos; rods 4 to 7 use a 7 pixel radius at height +2 ± cos; rods 8 to 11 use a 5 pixel radius at height 11 ± cos (motion formulas in `func_78087_a`).
- 1 head: box 8 x 8 x 8 pixels, origin (-4, -4, -4), texture offset (0, 0). Head yaw and pitch follow the mob's head rotation.

Texture sheets (PNG headers read from `assets/agrarian/mods/ThermalFoundation-[1.7.10]1.2.6-118.jar`):

| Mob | Texture path (in the mod) | Pixel size |
|---|---|---|
| Blizz | `assets/thermalfoundation/textures/entity/Blizz.png` (`thermalfoundation:textures/entity/Blizz.png`) | 64 x 32 |
| Blizz, Christmas (HolidayHelper) | `assets/thermalfoundation/textures/entity/xmas/Blizz.png` | 64 x 32 |
| Blitz | `assets/thermalfoundation/textures/entity/Blitz.png` | 64 x 32 |
| Basalz | `assets/thermalfoundation/textures/entity/Basalz.png` | 64 x 32 |

Only Blizz has a Christmas variant in code. Blitz and Basalz always use their normal sheet.

Bolt sprites (inventory icons through `RenderEntityAsIcon` in `ProxyClient`): Blaze bolt uses `IconRegistry.getIcon("DustBlaze")`; Blizz, Blitz and Basalz bolts use `TFItems.itemMaterial` metadata of `dustBlizz`, `dustBlitz`, `dustBasalz`. The bolt icons are those item sprites; their sprite files are the drop-dust strips below. Pixel sizes for `DustBlaze` NOT READ.

Item sprites for drops (for reference): `RodBlizz.png` 16 x 16, `RodBlitz.png` 16 x 16, `RodBasalz.png` 16 x 16, `DustBlizz.png` / `DustBlitz.png` / `DustBasalz.png` 16 x 176 (animated strips).

Renderers: all three extend `RenderLiving` with `ModelElemental` and shadow size 0.5; each registers itself with `RenderingRegistry.registerEntityRenderingHandler` in a static block. `ProxyClient` calls each renderer's `initialize` on client load (lines 80 to 82).

#### Corrections to the earlier pass (mobs_lexicon.md, not edited)

- Blitz and Basalz are not Blizz copies: different drops, sounds (Basalz has 2 idle sounds), particles (`cloud`, `townaura` for the mob; `cloud`, `explode` for bolts), bolt rules (no wet bonus, no snow layer), potion effects (nausea and weakness, not slowness), and targeting (villagers, not blazes).
- Melee threshold 2 blocks, shooting threshold 30 blocks (plain distances).
- Blizz melee damage, ranged shot count, cooldowns and bolt spawn height: confirmed.
- Melee cooldown 20, ranged cooldowns 60/6/80: confirmed.
- Blitz and Basalz have no fall damage (`func_70069_a` empty), as Blizz.
- Bolt gravity 0.005 (not the vanilla throwable 0.03) in all four bolts.
- Blitz and Basalz have full-bright render light and brightness 2.0 (read).

#### Open (NOT READ)

- Hitbox, armour, fire and water behaviour: inherited, values not read from this jar.
- Potion effect ids (the `.id` of `Potion` fields 76421_d, 76431_k, 76437_t): not read.
- Bolt `accelMultiplier` (0.2): no use found in the Blizz bolt class; uses elsewhere NOT READ.
- Blaze bolt launcher (what fires it): NOT READ.
- `EntitySelectorInRangeByType` range check body: NOT READ.
- Config category strings for Blitz and Basalz (`Enable`, `UseGlobalId`, `Light.Limit` category): NOT READ beyond the keys above.
- Biome types PLAINS (Blitz) and MOUNTAIN (Basalz): NOT READ.
- Idle-sound interval and the base mob's living-sound logic: vanilla, NOT READ.
- Bolt sprite sheets and `DustBlaze` size: NOT READ.
- Blizz, Blitz and Basalz drop routine (`func_70628_a`): read in an earlier pass; not re-read here.
- Launch speed, spread and gravity of the throwable base as applied here: vanilla EntityThrowable values (speed 1.5, inaccuracy 1, gravity 0.03) apply only where the bolt class does not override; gravity is overridden to 0.005.
