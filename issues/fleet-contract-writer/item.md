---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-2-2
---

# fleet: contract-writer briefs should leave out checks that need the mod's crate and include the contract format

The brief for a contract ticket lists cargo test and the e2e dry run, which cannot run before mods/<id>/Cargo.toml exists, and e2e-gen, which writes a file outside the ticket. It also lacked the contract format, the harness section the ticket says to read, and the vanilla slot ids (crafting grid 100-108, result 200, furnace 300-302).
