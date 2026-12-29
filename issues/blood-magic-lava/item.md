---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-keys
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-sigil-2', '@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Lava crystal and key of binding

Lava crystal (EnergyItems) stores lava essence; hasEnoughEssence decides the fuel burn in the content lane. Key of binding (ItemDiabloKey, EnergyItems) follows its class for its binding and LP rules, which the spec does not list. Done: make contract-check clean for both; the level 1 and 3 scenarios pass.

Size: ~120k tokens.
Covers: lava_crystal, key_of_binding
Read first: spec Fuel (AlchemicalWizardryFuelHandler#getBurnTime), blood_magic: item registry (slice: items)
Java: LavaCrystal, ItemDiabloKey
Files: mods/blood_magic/src/sigil/key.rs, mods/blood_magic/hooks/src/glue/sigil.rs
