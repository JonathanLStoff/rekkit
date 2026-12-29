---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-bound-tools
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-shared', '@blood-magic-soul-3', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Bound pickaxe, axe, shovel and blade

Bound tools are bound to their owner (name and UUID in the item data through core-network-hooks), with activated and sheathed (passive) textures. Right-click is off when disableBoundToolsRightClick is set (default false). The bound blade is the energy sword. Mining and damage rules follow the class; the bound blade's LP is read from its Java. Done: make contract-check clean for the four; the level 2 and 4 scenarios pass.

Size: ~150k tokens.
Covers: bound_pickaxe, bound_axe, bound_shovel, bound_blade
Read first: spec blood_magic: item registry (slice: items), Design: rules that hold everywhere, Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: BoundPickaxe, BoundAxe, BoundShovel, EnergySword
Files: mods/blood_magic/src/bound.rs, mods/blood_magic/hooks/src/glue/bound.rs
