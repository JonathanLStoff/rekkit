---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:core-life-essence
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-blood-4', '@blood-magic-contracts', '@blood-magic-contracts-2']
closed: 2026-12-28
---

# blood_magic: Life essence fluid, bucket of life

hooks/src/glue/fluid.rs: the life essence fluid (LP as a fluid in the tanks; its block and bucket rows are in the block registry section, read them there). bucket_of_life fills and empties with that fluid; the altar recipe bucket_life (minecraft:bucket, tier 1, 1000 LP, consumption 5, drain 0) makes it. registry.rs gets the two registrations. Done: contract-check is clean for life_essence and bucket_of_life, and their scenarios at their levels pass.

Size: ~100k tokens.
Covers: life_essence, bucket_of_life
Read first: spec blood_magic: block registry (blocks part), blood_magic: item registry (slice: items)
Files: mods/blood_magic/hooks/src/glue/fluid.rs, mods/blood_magic/hooks/src/glue/registry.rs

## Comments

### 2026-12-28T20:24:39Z · @hook-engineer

[hook-engineer] partial: life_essence fluid declared as data (sprite, tint, bucket_of_life); bucket_of_life stays a hand-written item; life_essence removed from the creative tab; check-mods passes.
Files: mods/blood_magic/content/data/blood_magic/horizon/fluid/life_essence.json (new), mods/blood_magic/content/data/blood_magic/horizon/creative_tab/blood_magic.json (one entry removed), mods/blood_magic/hooks/src/glue/fluid.rs (doc comment, register stays empty)
HOOKS: none. Fluid fields: tint 0xFFEEEEEE (LifeEssence.getColor 15658734), sprite block/life_essence_all (animated strip), world defaults (tick 5, drop_off 1 = BlockFluidClassic 8 quanta, slope 4, no source conversion; Java sets none), light_level default 0 (Fluid default; Java sets none), world.bucket false so bucket_item blood_magic:bucket_of_life is the declared container (generated bucket collided with the hand-written item). Density 2000 and viscosity 2000 (LifeEssence ctor) have no field in the fluid schema, so not set. canDisplace (LifeEssenceBlock lines 32-38: refuses solid materials) has no knob. registry.rs untouched: no Rust registration needed. CHECK: make check-mods MOD=blood_magic pass; lint_hooks: only the known spell.rs errors, none in fluid.rs or registry.rs. Not proven in game: flow, placement, bucket fill/empty, displacement.
