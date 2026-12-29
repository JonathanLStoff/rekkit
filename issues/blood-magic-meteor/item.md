---
created: 2026-12-28
updated: 2026-12-28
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
