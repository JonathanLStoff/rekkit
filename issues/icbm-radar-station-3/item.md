---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: radar_station does not force its chunk (initiate ticket, spec radar_emp initiate)

The spec says the radar requests a NORMAL chunk ticket once and forces its chunk. Needs a ticket controller registered in glue/registry.rs and chunk_set_mod_forced as glue/quarry.rs does. Not in the contract scenarios, so not in this ticket.
