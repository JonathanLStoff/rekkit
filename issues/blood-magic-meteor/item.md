---
created: 2026-12-28
updated: 2026-12-29
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-meteors
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-demon', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Meteor entity and meteor paradigm

The meteor is the one projectile this lane owns (the other 13 are spells lane). Impact runs the meteor paradigm: diamond ore set radius 5, stone 16, iron block 7, nether star 3; chances out of maxChance 1000 from the ore weights in the config. doMeteorsDestroyBlocks (default true) decides block breaks, each through may_change(owner, pos). The crater scan is budgeted per tick and resumes the next tick. Done: make contract-check clean for meteor and meteor_paradigm; their level 3, 4 and 5 scenarios pass.

Size: ~180k tokens.
Covers: meteor, meteor_paradigm
Read first: spec Meteors (common/summoning/meteor), Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: EntityMeteor, MeteorRegistry, MeteorParadigm, MeteorParadigmComponent
Files: mods/blood_magic/src/demon/meteor.rs, mods/blood_magic/hooks/src/glue/meteor.rs

## Comments

### 2026-12-28T23:39:58Z · @blood-magic-worker

[blood-magic-worker] partial: Meteor rules (paradigms, weighted ores, reagent radius and chance, fallback blocks, sphere laid over ticks) and glue (launch, tick, stopped) written; not yet called by the ritual or ticked by glue/mod.rs, so the lint fails on dead code only.
Files: mods/blood_magic/src/meteor.rs, mods/blood_magic/src/lib.rs (one line: pub mod meteor;), mods/blood_magic/hooks/src/glue/meteor.rs
Export for the ritual: pub(super) fn launch(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], focus: &str, reagents: blood_magic::meteor::Reagents) -> bool. at is the ritual stone position; the meteor is summoned at (at.x+0.5, 257, at.z+0.5) and falls 1 per tick. focus is the item id (minecraft:diamond_block, minecraft:stone, minecraft:iron_block, minecraft:nether_star). Reagents { terrae, orbis_terrae, crystallos, incendium, tenebrae } are set by the ritual after its canDrainReagent(…, 1000) checks. launch returns false when focus is not a focus or no display is given. Pure API: meteor::paradigms(&Config), meteor::impact(centre, &paradigm, reagents, &config, &resolve), Impact::step(&mut World) -> bool (true when the sphere is done). Check: lint_hooks blood_magic fails only with 'never used' for glue/meteor.rs items (launch, tick, stopped, the statics) until the ritual and glue/mod.rs call them; glue/tool.rs has 3 type errors that are not ours.

### 2026-12-30T03:55:47Z · @domain-builder-pro

[domain-builder-pro] partial: Meteor finished in code, not played in game. Impact is now the original's blast (power 4x radius, per-tick budget, owner's may_change) and then the ore sphere; it was only a cleared sphere before. Fixed: filler for crystallos is ice (was packed ice); copper and certus quartz ores were missing and the Thermal ore ids named a namespace the mod does not use; fluids and plants now stop the meteor; a meteor over an unloaded chunk waits; meteors in flight and unfinished impacts are saved. The display shows a new meteor model instead of the focus item.
Files: mods/blood_magic/src/meteor.rs, mods/blood_magic/src/world.rs, mods/blood_magic/src/ritual/late.rs, mods/blood_magic/src/demon/mod.rs, mods/blood_magic/src/demon/meteor.rs (deleted placeholder), mods/blood_magic/hooks/src/glue/meteor.rs, mods/blood_magic/hooks/src/glue/acts.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/art/paint/entities.py, mods/blood_magic/art/textures/item/meteor.pixels, mods/blood_magic/asset-map.json, mods/blood_magic/content/assets/blood_magic/items/meteor.json, mods/blood_magic/content/assets/blood_magic/models/item/meteor.json, mods/blood_magic/content/assets/blood_magic/textures/item/meteor.png
Checked: hooks and domain clippy -D warnings clean, contract-check 0 problems, check-mods OK. Domain cargo test runs but has 0 tests; none written (user rule). A throwaway simulation (target/fleet/scratch/blood-magic-meteor/sim) on flat stone ran all four paradigms with and without orbis terrae: done in 2-7 ticks, rules at most about 60 ms in one tick in a debug build, without the engine's cost of the acts. UNPLAYED: contract meteor.json 'meteor flies out of a summon' (L3), the ritual_falling_tower scenarios, save/reload with a meteor in the air, the look of the model, the engine's own cost for a power 64-72 non-breaking explosion. Caps: radius 32 whatever the config says (largest default with orbis terrae is 18). Differences from the Java: blocks the ritual owner may not change stay; a mob hit centres on the floored position, not truncated; the two-tick launch particles at y 255 are left out; boats and minecarts do not stop the meteor; the original's renderer scale bug (size flickers) is not copied. A crash (not a normal stop) in the middle of an impact makes it blast again. Ores with no block in any of our mods (cinnabar, amber, apatite, sunstone, moonstone, iridium) go to the filler, as the Java does.

### 2026-12-30T03:55:47Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T03:55:50Z · @domain-builder-pro

[domain-builder-pro] partial: Meteor finished in code, not played in game. Impact is now the original's blast (power 4x radius, per-tick budget, owner's may_change) and then the ore sphere; it was only a cleared sphere before. Fixed: filler for crystallos is ice (was packed ice); copper and certus quartz ores were missing and the Thermal ore ids named a namespace the mod does not use; fluids and plants now stop the meteor; a meteor over an unloaded chunk waits; meteors in flight and unfinished impacts are saved. The display shows a new meteor model instead of the focus item.
Files: mods/blood_magic/src/meteor.rs, mods/blood_magic/src/world.rs, mods/blood_magic/src/ritual/late.rs, mods/blood_magic/src/demon/mod.rs, mods/blood_magic/src/demon/meteor.rs (deleted placeholder), mods/blood_magic/hooks/src/glue/meteor.rs, mods/blood_magic/hooks/src/glue/acts.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/art/paint/entities.py, mods/blood_magic/art/textures/item/meteor.pixels, mods/blood_magic/asset-map.json, mods/blood_magic/content/assets/blood_magic/items/meteor.json, mods/blood_magic/content/assets/blood_magic/models/item/meteor.json, mods/blood_magic/content/assets/blood_magic/textures/item/meteor.png
Checked: hooks and domain clippy -D warnings clean, contract-check 0 problems, check-mods OK. Domain cargo test runs but has 0 tests; none written (user rule). A throwaway simulation (target/fleet/scratch/blood-magic-meteor/sim) on flat stone ran all four paradigms with and without orbis terrae: done in 2-7 ticks, rules at most about 60 ms in one tick in a debug build, without the engine's cost of the acts. UNPLAYED: contract meteor.json 'meteor flies out of a summon' (L3), the ritual_falling_tower scenarios, save/reload with a meteor in the air, the look of the model, the engine's own cost for a power 64-72 non-breaking explosion. Caps: radius 32 whatever the config says (largest default with orbis terrae is 18). Differences from the Java: blocks the ritual owner may not change stay; a mob hit centres on the floored position, not truncated; the two-tick launch particles at y 255 are left out; boats and minecarts do not stop the meteor; the original's renderer scale bug (size flickers) is not copied. A crash (not a normal stop) in the middle of an impact makes it blast again. Ores with no block in any of our mods (cinnabar, amber, apatite, sunstone, moonstone, iridium) go to the filler, as the Java does.

### 2026-12-30T03:55:50Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
