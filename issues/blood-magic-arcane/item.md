---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-summon-blocks
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-3', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Arcane plinth and arcane pedestal

The plinth (TEPlinth) and pedestal (TEPedestal) are inventory blocks (TEInventory) that hold the ring items of a summon; their slots and sides are read from the two tile entity classes. The plinth's initialize is the one the summon checks. Each block change goes through may_change first. Done: make contract-check clean for both; the level 1, 3 and 4 scenarios (and photo for the render) pass.

Size: ~140k tokens.
Covers: arcane_plinth, arcane_pedestal
Read first: spec Demon summons (SummoningRegistry, AlchemicalWizardry init lines 1443-1577), Demon base (EntityDemon)
Java: BlockPlinth, BlockPedestal, TEPlinth, TEPedestal
Files: mods/blood_magic/src/demon/plinth.rs, mods/blood_magic/hooks/src/glue/summon.rs
