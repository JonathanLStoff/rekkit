---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: say who writes hooks/src/lib.rs in the blocks2 tickets

blocks2-drops and blocks2-hazards add drops.rs and hazards.rs but do not list lib.rs, which must register them. The entities and ore_gen2 tickets list it and are chained; the blocks2 ones need it too, ordered with these.
