---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-crystals
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
---

# blood_magic: Activation crystals: weak, awakened, creative

Three activation crystals: weak (level 1), awakened (level 2), creative. The crystal's level is what the framework reads for a ritual's crystal_level; the creative crystal is not consumed. Hook in ritual_items.rs. Done: make contract-check clean for the three ids; scenarios pass at their levels.

Size: ~150k tokens.
Covers: weak_activation_crystal, awakened_activation_crystal, creative_activation_crystal
Read first: spec Blood Magic: item registry (slice: items)
Java: ModItems#init
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs
