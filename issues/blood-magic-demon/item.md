---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-base
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-3', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Demon base: tameable owner, demon crystal, drops

EntityDemon is tameable (vanilla owner), constructed untamed. The owner's UUID is saved; the demon crystal (DemonPlacer) carries the demon's kind and drops a crystal on death when dropCrystal is set. Entity spawns are Act::Spawn and damage is Act::Hurt. This ticket owns the registration shell glue/demon.rs that every demon group edits in order after it. Done: make contract-check clean for demon_base and demon_crystal; their level 1, 3 and 5 scenarios pass.

Size: ~150k tokens.
Covers: demon_base, demon_crystal
Read first: spec Demon base (EntityDemon), blood_magic: item registry (slice: items)
Java: EntityDemon, IDemon, DemonPlacer
Files: mods/blood_magic/src/demon/mod.rs, mods/blood_magic/hooks/src/glue/demon.rs
