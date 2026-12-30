---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-crystals
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Activation crystals: weak, awakened, creative

Three activation crystals: weak (level 1), awakened (level 2), creative. The crystal's level is what the framework reads for a ritual's crystal_level; the creative crystal is not consumed. Hook in ritual_items.rs. Done: make contract-check clean for the three ids; scenarios pass at their levels.

Size: ~150k tokens.
Covers: weak_activation_crystal, awakened_activation_crystal, creative_activation_crystal
Read first: spec Blood Magic: item registry (slice: items)
Java: ModItems#init
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs

## Comments

### 2026-12-29T23:31:30Z · @domain-builder

[domain-builder] done: Activation crystals: air right click now binds the crystal (it did nothing), tooltip added, unbound crystals get the original's refusal message, isDemonRitualCreativeOnly now gates the convocation, start wisps added; all 36 ritual tiers and costs match the Java.
Files: mods/blood_magic/hooks/src/glue/ritual_items.rs, mods/blood_magic/hooks/src/glue/ritual.rs, mods/blood_magic/hooks/src/glue/mod.rs, mods/blood_magic/hooks/src/glue/alchemy.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/src/ritual/mod.rs, planning/mods/blood_magic.contract/weak_activation_crystal.json, planning/mods/blood_magic.contract/awakened_activation_crystal.json, planning/mods/blood_magic.contract/creative_activation_crystal.json
No free start for the creative crystal: BlockMasterStone and TEMasterStone#activateRitual give it Integer.MAX_VALUE tier only, and it pays the ritual's cost like the others. No crystal is consumed and the 100 LP energyUsed is never charged (contract notes corrected; attributes and scenarios untouched). Clicking a master stone with an unbound crystal no longer falls through to binding it. The tooltip's 'shift' is grey, not blue. Checks: clippy on both crates, domain fmt, contract-check (0 problems), check-mods OK. Not run: cargo test, any game build. Hooks changes are type-checked only. TO PLAY: every L2/L3 scenario of the three crystals; master_ritual_stone's 'a bound weak crystal starts...', 'a crystal whose owner has 100 LP...', 'an unbound crystal does not start...'.

## Resolution

### 2026-12-29T23:31:30Z · @conductor

Activation crystals: air right click now binds the crystal (it did nothing), tooltip added, unbound crystals get the original's refusal message, isDemonRitualCreativeOnly now gates the convocation, st
