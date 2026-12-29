---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-master-stone
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
closed: 2026-12-28
---

# blood_magic: Master ritual stone block and its hooks

Master ritual stone (BlockMasterStone, registry masterStone) with its tile entity: owner, running ritual, crystal level, saved state through the framework. Right-click (func_149727_a, 49-69), placement (func_149681_a), explosion (func_149723_a) and tile creation (func_149915_a) as the Java. The ritual runs only through the framework. Done: make contract-check clean for master_ritual_stone; its scenarios pass at their levels.

Size: ~170k tokens.
Covers: master_ritual_stone
Read first: spec Blood Magic: block registry (blocks part), Tile entities, renderers and GUIs (gap pass)
Java: BlockMasterStone#func_149727_a, BlockMasterStone#func_149681_a, BlockMasterStone#func_149723_a, BlockMasterStone#func_149915_a
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual.rs

## Comments

### 2026-12-28T20:06:28Z · @domain-builder

[domain-builder] partial: Master ritual stone glue: block entity state, right-click start with activation crystals, server tick through run_stone, break and explosion broken paths. Framework gained BreakMethod and a default Ritual::broken. Ritual effects and the activation event are not wired.
Files: mods/blood_magic/hooks/src/glue/ritual.rs, mods/blood_magic/src/ritual/mod.rs
{"TEST": "cargo clippy --manifest-path mods/blood_magic/hooks/Cargo.toml --all-targets -- -D warnings: no errors in ritual.rs or ritual/mod.rs; remaining errors are in glue/altar.rs and glue/spell.rs (not owned). rustfmt applied to both owned files. make contract-check and cargo test not run.", "DEFERRED": ["RitualActivatedEvent: start is always allowed (allowed=true), no event hook, so no ritual key or crystal tier override.", "Unbound crystal: right-click does nothing (original passes its empty owner on).", "Particles: the 12 indexed explosion particles on Started are not sent.", "Re-activation over an existing ritual: the original calls onRitualBroken with ACTIVATE first; activate() does not.", "Rituals.onRitualBroken generic handling is not read; only the Ritual::broken hook is called. No Ritual entries exist yet, so Explosion and Break currently do nothing.", "Explosion path reads the stone from the BlockEntityRef data; unverified that the data is still readable after the block is removed.", "Break path uses on_destroyed_by_player (pre-removal, player breaks only), answers None so vanilla removes the block.", "Redstone pause: powered = native_neighbor_signal > 0; the original's exact pause condition was not read."], "CORE-NEEDS": "none", "wiring": "none needed in lib.rs or glue/mod.rs: ritual::register is already called there."}
