---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: the game event of /kill does not say which entity died

minecraft:entity_die has no cause, so a mod can only compare places: anything killed at exactly the place of a carried block (a marker, the magnet) makes the block drop itself. maps/cartographer.rs has the same weakness
