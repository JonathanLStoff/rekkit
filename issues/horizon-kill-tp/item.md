---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: /kill and /tp do nothing to an entity a mod declares

administration/commands/mod.rs has an empty arm for Target::General in both. /kill still says "Killed". The port hears minecraft:entity_die at its place instead.
