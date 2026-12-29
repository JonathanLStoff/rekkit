---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:armour-bound
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-soul-2', '@blood-magic-soul-3', '@blood-magic-shared', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Bound helmet, plate, leggings and boots

Four bound pieces (BoundArmour types 0 helmet, 1 plate, 2 leggings, 3 boots), bound to the owner by UUID through core-network-hooks, with the LP gauge (ILPGauge) read from the owner's soul network. The passive state is the sheathed item. Armour upgrades (sigils) sit in the armour's upgrade slots. The anvil cancels any combine that has a bound piece as input (onAnvilUpdateEvent). Done: make contract-check clean for the four; the level 1, 3 and 5 scenarios pass.

Size: ~150k tokens.
Covers: bound_helmet, bound_plate, bound_leggings, bound_boots
Read first: spec blood_magic: item registry (slice: items), Event hooks (AlchemicalWizardryEventHooks, custom-potion logic left out), Design: rules that hold everywhere
Java: BoundArmour, AlchemicalWizardryEventHooks
Files: mods/blood_magic/src/omega/bound.rs, mods/blood_magic/hooks/src/glue/omega.rs
