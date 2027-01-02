---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# tooling: check-mods COMPLETE=1 does not count creative tab entries that have components

scripts/pack_mod.py reports thaumrust_3:essentia_phial and thaumrust_3:wisp_essence as in no creative tab, though the tab has 48 {id, components} entries for each. Until it takes the id of such entries, thaumrust_3 cannot pass COMPLETE=1 without listing an aspectless item the original never lists.

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
