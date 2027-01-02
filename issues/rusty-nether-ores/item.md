---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: nether-ores-3-2
labels:
- contract
- domain-builder
- mod:rusty_nether_ores
- step:3
closed: 2026-12-28
closed_by: conductor
---

# rusty_nether_ores: match the original: exploding_ores (domain-builder)

Differs from the original (live 10_scenario), for domain-builder:
- scenario 'ores destroyed by an explosion arm the ones around [b]': got 1, expected == 0.0

Recheck: make contract-check MOD=rusty_nether_ores

## Resolution

### 2026-12-28T07:49:23Z · @conductor

No difference from the original any more (make contract-check)
