# Fluids, buckets and drink handlers

Source: `cofh\thermalfoundation\fluid\` (TFFluids, BlockFluid*), `TFItems.preInit` (buckets), `plugins\mfr\` (drink handlers, registered in `MFRPlugin.postInit`). Version 1.7.10 R1.2.6 only. CoFHCore base: `cofh\core\fluid\BlockFluidCoFHBase` (extends BlockFluidClassic) and `BlockFluidInteractive` (adds `addInteraction` pairs and `checkForInteraction`/`interactWithBlock`).

Ids: fluid `thermal_foundation:<name>`, flowing form `thermal_foundation:flowing_<name>`, block `thermal_foundation:fluid_<name>`, bucket `thermal_foundation:bucket_<name>`. Config keys live under `Fluid.<Name>`.

## Potion names (1.7.10 field ids)

Effects are written by name, with level and ticks. Java ids: speed `field_76424_c`, slowness `field_76421_d`, haste `field_76422_e`, mining fatigue `field_76419_f`, strength `field_76420_g`, instant health `field_76432_h`, instant damage `field_76433_i`, jump boost `field_76430_j`, nausea `field_76431_k`, regeneration `field_76428_l`, resistance `field_76429_m`, fire resistance `field_76426_n`, water breathing `field_76427_o`, invisibility `field_76441_p`, blindness `field_76440_q`, night vision `field_76439_r`, hunger `field_76438_s`, weakness `field_76437_t`, poison `field_76436_u`, wither `field_82731_v`, health boost `field_76434_w`, absorption `field_76444_x`, saturation `field_76443_y`.

## Fluid properties (`TFFluids.preInit`)

| Fluid | Rekkit id | Density | Viscosity | Temp | Luminosity | Gaseous | Rarity |
|---|---|---|---|---|---|---|---|
| Redstone | redstone | 1200 | 1500 | 300 | 7 | no | uncommon |
| Glowstone | glowstone | -500 | 100 | 300 | 15 | yes | uncommon |
| Ender | ender | 4000 | 3000 | 300 | 3 | no | uncommon |
| Pyrotheum | pyrotheum | 2000 | 1200 | 4000 | 15 | no | rare |
| Cryotheum | cryotheum | 4000 | 3000 | 50 | 0 | no | rare |
| Aerotheum | aerotheum | -800 | 100 | 300 | 0 | yes | rare |
| Petrotheum | petrotheum | 4000 | 1500 | 400 | 0 | no | rare |
| Mana | mana | 600 | 6000 | 350 | 15 | no | epic |
| Steam | steam | -1000 | 200 | 750 | 0 | yes | common |
| Coal | coal | 900 | 2000 | 300 | 0 | no | common |

Still and flow textures: the TF fluid sheets in the archive (`Fluid_<Name>_Still` and `_Flow`, via CoFHBase). Per-fluid texture paths beyond that: NOT READ (extract-jar-assets).

## Block settings (constructors)

Quanta = `setQuantaPerBlock`; levels = the `LEVELS` constant; tick = `setTickRate`; hardness = `func_149711_c`; light = `func_149713_g` (block opacity slot in this code, not the emitted light; emitted light comes from `getLightValue`); particle = `setParticleColor`.

| Fluid | Class base | Quanta | Levels | Tick | Hardness | Light arg | Particle RGB |
|---|---|---|---|---|---|---|---|
| Redstone | CoFHBase | 8 | 8 | 5 | 100 | 2 | (0.4, 0, 0) |
| Glowstone | CoFHBase | 6 | 6 | 10 | 1 | 0 | (1.0, 0.9, 0.05) |
| Ender | CoFHBase | 4 | 4 | 20 | 2000 | 7 | (0.05, 0.2, 0.2) |
| Pyrotheum | Interactive | 5 | 5 | 10 | 1000 | 1 | (1.0, 0.7, 0.15) |
| Cryotheum | Interactive | 5 | 5 | 15 | 1000 | 1 | (0.15, 0.7, 1.0) |
| Aerotheum | CoFHBase | 6 | 6 | 8 | 1 | 0 | (0.65, 0.65, 0.48) |
| Petrotheum | Interactive | 6 | 6 | 10 | 1000 | 1 | (0.4, 0.3, 0.2) |
| Mana | Interactive | 6 | 6 | 10 | 2000 | 2 | (0.2, 0, 0.4) |
| Steam | CoFHBase | 8 | 8 | 2 | 1 | 0 | (0.9, 0.9, 0.9) |
| Coal | CoFHBase (water material) | 6 | 6 | 10 | 100 | 7 | (0.2, 0.2, 0.2) |

Source-making flags (config, default): Glowstone and Aerotheum: Float, Condense/Dissipate (true). Pyrotheum, Cryotheum, Petrotheum: Fall (true, `enableSourceFall`). Finite or infinite source: NOT READ (BlockFluidClassic base not opened).

## Per fluid

### Redstone (`BlockFluidRedstone`)
- Config `Fluid.Redstone.Effect` default true. Only switch.
- Entities: no effect.
- Redstone output: weak signal = `2 * level + 1` (source = level 0), so 1 to 15. Off when Effect is off.
- Drink `DrinkHandlerRedstone` (straw in MFR): for every active potion effect on the drinker that is not flagged (`func_82720_e`, meaning NOT READ), it is replaced by the same effect with level +1 (capped at level 4, amplifier 3) and duration x2 (capped at 9600 ticks). Then the drinker is set on fire for 2 seconds (`func_70015_d(2)`), with a fake lightning bolt and a fake explosion at their position (no block damage, the `false` flag).

### Glowstone (`BlockFluidGlowstone`)
- Config defaults: `Effect` true, `Condense` true, `Float` true, `MaxHeight` 120.
- Entities (every tick inside): a living entity falling faster than -0.2 blocks/tick has fall speed halved and fall distance capped at 20 (else scaled by 0.95). Every 8 ticks (server, not fire-immune): Speed level 1 (`field_76424_c`) and Jump Boost level 1 (`field_76430_j`) for 120 ticks.
- Source: a source with a 1-in-3 roll becomes glowstone block above `MaxHeight` or at world limit, or floats up when fluid above is flowing. Flow above `MaxHeight` thins to nothing.
- Drink: Speed level 3 for 1200 ticks, Jump Boost level 3 for 1200 ticks, Night Vision level 1 for 1200 ticks (`field_76439_r`).

### Ender (`BlockFluidEnder`)
- Config `Fluid.Ender.Effect` default true.
- Entities: every 8 ticks (server), a random point within 8 blocks in x and z and 0-7 up; if not a solid block, the entity is teleported there.
- No block interactions. Drink `DrinkHandlerEnder`: server only; random point within 128 blocks (`strawEnderRange` 16384 squared); if solid, teleport + `portal.trigger` sound, Nausea level 1 for 300 ticks (`field_76431_k`) and Weakness level 1 for 300 ticks (`field_76437_t`); if not, 1-3 ender pearls drop at feet.

### Pyrotheum (`BlockFluidPyrotheum`, interactive)
- Config `Effect` true, `Fall` true.
- Entities: each non-player creeper explodes (radius 6.0, fire and block damage only with mobGriefing) and is removed. Others: no effect.
- Source falls only into pyrotheum with flow (`meta != 0`), or into a block that is flammable from above.
- Interactions (read, all in `preInit`): stone (`field_150347_e`->`field_150348_b`), grass (`field_150349_c`->`field_150346_d`), `field_150354_m`->`field_150359_w`, water (`field_150355_j`, `field_150358_i`)->`field_150348_b`, `field_150435_aG`->`field_150405_ch`, `field_150432_aD`->`field_150348_b`, `field_150433_aE`->air, snow layer `field_150431_aC`->air. Metas 0-7 of `field_150446_ar` keep their meta into `field_150390_bg`. Vanilla names for these field ids: NOT MAPPED. Any other neighbour: if flammable (`isFlammable` from the neighbour's side, which is true for flammable blocks) it becomes fire (`field_150480_ab`); else if its top is solid and the block above is air, fire goes above it. Interaction sound `random.fizz`, pitch 2.2 +/- 0.8, volume 0.5, 1 in 16.
- Fire: fire spread speed 800 (Effect on, else 0), flammability 0, `isFlammable` true on the four horizontal sides (ForgeDirection ordinal above UP) when the block below is not pyrotheum, fire source true when Effect is on.
- Light 15. Drink `DrinkHandlerPyrotheum`: 15 damage (`InternalPyrotheumDamage`), fire 60 ticks, stores `drankLavaTime` in entity NBT.

### Cryotheum (`BlockFluidCryotheum`, interactive)
- Config `Effect` true, `Fall` true.
- Entities (every tick): motion on any axis over 0.05 (either sign) is scaled by 0.05 (slows falls). Every 8 ticks (server): zombies and creepers are replaced by a snow golem (original removed). Blaze takes 10 damage. Blizz and snow golem get Speed level 1 (`field_76424_c`) and Regeneration level 1 (`field_76428_l`) for 120 ticks. Others take 2 damage (cryotheum damage source, invulnerability time kept).
- Source falls like pyrotheum, with no flammable clause (source falls only into cryotheum with flow, `meta != 0`).
- Interactions (read, `preInit` lines 48-59): `field_150349_c`->`field_150346_d`; water (`field_150355_j`, `field_150358_i`) meta 0 -> `field_150432_aD`, and water with any meta -> `field_150433_aE`; lava (`field_150353_l`, `field_150356_k`) meta 0 -> `field_150343_Z`, and lava -> `field_150348_b`; `field_150362_t`, `field_150329_H`, `field_150480_ab` -> air. Also glowstone block (`TFBlocks.blockFluidGlowstone` meta 0) -> `field_150426_aN`, added at line 60. Any other neighbour: if its top is solid and the block above is air, a snow layer (`field_150431_aC`) goes above it. Vanilla names for these field ids: NOT MAPPED.
- `checkForInteraction` runs each random tick and covers the six sides plus the four diagonal-below/above corners at the same y.
- Drink `DrinkHandlerCryotheum`: 15 damage (`InternalCryotheumDamage`), clears fire, Fire Resistance 9600 ticks (`field_76426_n`).

### Aerotheum (`BlockFluidAerotheum`)
- Config `Effect` true, `Dissipate` true, `Float` true, `MaxHeight` 120 (values under 60 reset to 120).
- Entities (per tick): living entities have horizontal speed capped at 0.1; fall below -0.2 halved; fall distance capped at 20 (else halved). Projectiles: horizontal velocity scaled x1.5 by a gaussian. Every 8 ticks (server, not already fire-immune): Invisibility level 1 for 60 ticks (`field_76441_p`), and Water Breathing level 1 for 600 ticks (`field_76427_o`).
- Source above `MaxHeight` or at world limit condenses away. Source with fluid above floats up (1 in 3).
- Drink `DrinkHandlerAerotheum`: Water Breathing 4800 ticks, Fire Resistance 1200 ticks (`field_76426_n`).

### Petrotheum (`BlockFluidPetrotheum`, interactive)
- Config `Effect` true, `Fall` true, `Extreme` false (`Effect.Extreme`, `preInit`).
- Entities (every 8 ticks, server, no fire resistance): Haste level 3 (`field_76422_e`), Night Vision level 1 (`field_76439_r`), Resistance level 2 (`field_76429_m`), each 600 ticks.
- Interactions (`preInit` lines 41-44): `field_150348_b`, `field_150347_e`, `field_150417_aV`, `field_150341_Y` -> `field_150351_n`. Those are the full pair list. `Extreme` true: a hard stone-material block is broken and the fluid consumed, `dig.stone` 0.9 pitch.
- Drink `DrinkHandlerPetrotheum`: 10 damage (`InternalPetrotheumDamage`), Haste level 4 for 6000 ticks (`field_76422_e`), Resistance level 3 for 6000 ticks (`field_76429_m`).

### Mana (`BlockFluidMana`, interactive)
- Config `Effect` true.
- Entities: every 4 ticks, 1-in-100 roll: random point within 8 blocks in x and z, 0-7 up; if not solid, the entity moves there (living via `CoreUtils.teleportEntityTo`, others with `mob.endermen.portal`).
- Interactions (`preInit` lines 39-44): `field_150346_d` meta 0 -> `field_150349_c`; `field_150346_d` meta 1 -> `field_150346_d` meta 2; `field_150359_w` -> `field_150354_m`; `field_150450_ax` meta -1 -> `field_150439_ay` meta 0; `field_150369_x` meta -1 -> `field_150368_y` meta 0; `field_150458_ak` meta -1 -> `field_150391_bh` meta 0. Vanilla names: NOT MAPPED. Else if the top is solid and the block above is air, a snow layer or fire (50/50). `triggerInteractionEffects` on each conversion.
- Light 15. No drink handler.

### Steam (`BlockFluidSteam`)
- Only `preInit` (registers the block, no config). No effects, interactions, drink or bucket.

### Coal (`BlockFluidCoal`)
- Config `Fluid.Coal.Flammable` default true. `isFlammable`/`getFlammability` return it. `isFireSource` false.
- Entities, interactions, light: none (light arg 7 is the block opacity slot).
- Drink `DrinkHandlerCoal`: Haste level 1 for 1200 ticks (`field_76422_e`), Blindness level 1 for 200 ticks (`field_76440_q`).

## Buckets (`TFItems.preInit`)

One `ItemBucket` ("thermalfoundation", meta = fluid index), each with an ore-dictionary name. Meta: Redstone 0, Glowstone 1, Ender 2, Pyrotheum 3, Cryotheum 4, Mana 5, Coal 6, Aerotheum 7, Petrotheum 8. Ore names: `bucketRedstone`, `bucketGlowstone`, `bucketEnder`, `bucketPyrotheum`, `bucketCryotheum`, `bucketAerotheum`, `bucketPetrotheum`, `bucketMana`, `bucketCoal`. No Steam bucket. The third constructor argument (1, 2 or 3): NOT READ.

Fill: right-click a source with the empty vanilla bucket. Dispenser: `TFFluids.registerDispenserHandlers`.

## Declarations (engine and the mods that use it)

- thermal_rustpansion, still form (`mods/thermal_rustpansion/content/data/thermal_rustpansion/horizon/fluid/cryotheum.json`):
  `{"sprite": "thermal_rustpansion:block/cryotheum_still", "bucket_item": "thermal_rustpansion:cryotheum_bucket", "light_level": 0, "world": {}}`. Keys: `sprite`, `bucket_item`, `light_level`, `world` (empty, so engine defaults). No `flowing`, `tint`. Same shape for the other nine files in that folder (aerotheum, coal, ender, glowstone, mana, petrotheum, pyrotheum, redstone, steam). Tag files also exist at `mods/thermal_rustpansion/content/data/c/tags/fluid/*.json` (ten files, contents NOT READ).
- tconstruct, still form (`mods/tconstruct/content/data/tconstruct/horizon/fluid/molten_iron.json`):
  `{"sprite": "tconstruct:block/molten_iron_still", "tint": 4292465348, "bucket_item": "tconstruct:bucket_molten_iron", "light_level": 0, "world": {"tick_delay": 30}}`. Keys: `sprite`, `tint`, `bucket_item`, `light_level`, `world.tick_delay`. Twenty fluid files in that folder. No `flowing` key in either mod's files, so the flowing form is set by the engine's default `world` block, not by the declaration.
- Engine declaration: `horizon/crates/horizon-mod-package/src/content.rs:945` (`WorldFluid`): `tick_delay` (1 or more, default 5), `drop_off` (1-7, default 1), `slope_find_distance` (1-4, default 4), `source_conversion` (bool), `bucket` (bool), `flowing` (namespaced id). Declared in `data/<id>/horizon/fluid/<name>.json` under `world` (content.rs:5009 shows the shape), or in code via `Registrar::declare_world_fluid` (content.rs:941).
- `FluidLook` (content.rs:999): still texture, tint, `light_level` 0-15, bucket item, optional `world`.

## Engine gaps

Each gap: what the original needs, what the declaration lacks, and the nearest playable form today.

- Rising gas (Aerotheum and Steam: negative density, gaseous). The declaration has no gaseous or rising field. Nearest: a block tick in `thermal_rustpansion` that swaps a source with the air block above it (at 1 in 3 for Aerotheum, as in Java), with the flowing form left to the engine.
- Level counts other than 8 (Glowstone 6, Ender 4, Pyrotheum 5, Cryotheum 5, Petrotheum 6, Mana 6, Coal 6, Aerotheum 6). The declaration's quanta range is 4-8 and only `drop_off` shapes flow. Nearest: declare the nearest level count the engine accepts and match spread with `drop_off`; whether 5 and 6 are accepted by the engine is NOT VERIFIED.
- Displacement (a fluid that pushes another block out of its way, the Java's neighbour replace-in-place). No flag. Nearest: the block tick already planned for the interactions above, which replaces the neighbour with the Java's target block.
- Density, viscosity, temperature, hardness (the Java values in the tables above). No fields. Nearest: `tick_delay` as the viscosity proxy (Java 1500-6000 maps to tick_delay 5-30), and the block's own hardness set in its content file.
- Fall-through for source blocks (Fall flags on Pyrotheum, Cryotheum, Petrotheum). No field. Nearest: a block tick that moves a source one block down into the same fluid with flow, as the Java does.
- Per-entity in-fluid hook. No declaration field. Nearest: a block part `entity_tick` (rekkit's existing path in `thermal_rustpansion`), not a declaration.
- Bucket third argument, finite or infinite sources: NOT READ, no engine gap decided.

## rekkit_core and the mods

- rekkit_core: `crates/rekkit_core/src/pipe/liquid.rs`, `liquid_kinds.rs` (pipes), `crates/rekkit_hooks/src/game.rs` (`fill_fluid`, `drain_fluid`), `page.rs` (`fluid`, `fluid_sprite`), `machine.rs` (`tank`, `set_tanks`). No flowing-fluid helper.
- thermal_rustpansion today: `mods/thermal_rustpansion/content/data/thermal_rustpansion/horizon/fluid/` holds 10 fluid files (see Declarations). `art/gen/fluids.py` generates them (no `flowing` or `world` key found there by grep). Its `src/fluid_effect.rs` holds the `Fluid` enum (10 fluids), `potions`, `motion_in`, `cryotheum_damage`, `teleport_target`, `redstone_power`, `is_stone_like`, `fluid_of_block`. `hooks/src/glue/fluids.rs` runs them from `entity_tick` and `FireSource`, `FluidSignal`, `Petrotheum` parts. A builder should reuse these functions and `entity_tick`, not add a second copy.
- `fluid_effect.rs` matches the Java for Aerotheum: invisibility 60 ticks (`field_76441_p`). The earlier "discrepancy" note (Java Fire Resistance) was wrong and is removed. Its Glowstone drink and Coal drink are covered above.
- Tanks and buckets: `set_tanks`, `fill_fluid`, `drain_fluid` cover fill/drain only.

## Open points

- Vanilla effect names for the Java ids in the interaction tables (Pyrotheum, Cryotheum, Petrotheum, Mana): NOT MAPPED.
- Finite/infinite source behaviour: NOT READ.
- Bucket third argument: NOT READ.
- `DrinkHandlerRedstone` flag `func_82720_e`: NOT READ.
- Per-fluid texture paths and tconstruct fluid contents beyond `molten_iron`: NOT READ.
- Potion id mapping for the in-game check: to be confirmed in game, not assumed.
