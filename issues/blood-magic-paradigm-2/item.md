---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:spells-paradigms
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-paradigm', '@blood-magic-spell-2', '@blood-magic-spell-5', '@blood-magic-spell-7', '@blood-magic-spell', '@blood-magic-soul-2', '@blood-magic-acts', '@blood-magic-soul-3']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Paradigm casting: projectile, self, melee, tool (engine side for block and projectile)

Casting in paradigm.rs (pure): the chain's order is castSpell reads its paradigm, runs the chain (modifySpellParadigm), applies the effects, then casts. Projectile: pay the cost (core-network syphon, before the spawn), then spawn one spell projectile with the buffered effects (glue/projectile.rs). Self: apply the effects first (so enhancements count), pay, then run each self effect. Melee: pay, run entity effects and world effects (world effects server side only). Tool: server side only; pay, prepare the tool from the crystal, put it in held slot 0 and run onSummonTool (the item side is spells-mace). The paid cost is LP from the owner's soul network, never EU or RF. The open question on a failed syphon (does the spell still run) is in the spec: read SoulNetworkHandler's syphon path in the Java and keep what it does. Done: make contract-check MOD=blood_magic clean for the four spell_paradigm_* features; L3 (cost paid, effects applied) and L4 (LP powers the cast) scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~150k tokens.
Covers: spell_paradigm_projectile, spell_paradigm_self, spell_paradigm_melee, spell_paradigm_tool
Read first: spec Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool)
Java: TESpellParadigmBlock#castSpell, EntitySpellProjectile#onImpact
Files: mods/blood_magic/src/spell/paradigm.rs, mods/blood_magic/hooks/src/glue/spell.rs, mods/blood_magic/hooks/src/glue/projectile.rs

## Comments

### 2026-12-30T03:58:59Z · @domain-builder-pro

[domain-builder-pro] done: The four paradigms' casting was compared with the Java and four differences fixed; it compiles and lints clean. No scenario was played in game.
Files: mods/blood_magic/src/spell/paradigm.rs, mods/blood_magic/src/spell/projectile.rs, mods/blood_magic/src/spell/crystal.rs, mods/blood_magic/hooks/src/glue/projectile.rs, mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/hooks/src/glue/tool.rs, planning/mods/blood_magic.parts/spells.md
FIXED: (1) self: the original applies the effects twice (TESpellParadigmBlock#castSpell:44, SpellParadigmSelf#castSpell:19), so the chain runs twice for one cost; the port ran it once. Visible for earth offensive (two smash passes) and fire environmental with potency >= 1 (two smelts). (2) self and melee: each effect's acts are carried out before the next effect runs, so it sees the changed world. (3) projectile: the same for each impact of a landed shot. (4) tool: a crystal linked to a tool forger in another level or an unloaded chunk was charged and its chain run as self effects; it now makes the tool. The tool cast also plays the fizz.
UNCHANGED, matches the Java: costs, order of payment, failed syphon (nothing taken, cost/100 health lost, spell still runs), melee order (bodies, then world), tool made after payment. Teleport, Watery Grave and Lightning Bolt casts and scenarios were not touched.
TEST: cargo clippy -D warnings (domain) pass; make hooks-cargo clippy pass; contract-check 0 problems; check-mods OK; cargo test passes but the crate has 0 tests.
UNPLAYED: all cast scenarios of particle_generator, self_augmentator, melee_aggregator, tool_forger and of spell_fx_earth/fire/ice/wind. No scenario covers the double self run, a multi-effect chain's order, or a tool forger in another level.
DEFERRED: within one tick a shot in flight still reads the world as it was at the start of the tick. The body a shot lands on is read once, before its impacts.
CORE-NEEDS: none.

## Resolution

### 2026-12-30T03:58:59Z · @conductor

The four paradigms' casting was compared with the Java and four differences fixed; it compiles and lints clean. No scenario was played in game.
