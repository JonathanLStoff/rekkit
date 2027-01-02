---
created: 2026-11-12
updated: 2026-12-30
type: feature
status: done
priority: normal
labels:
- core
- for:rustpower_2
- mod
- mod:rekkit_core
- path:crates/rekkit_core
- tier:Hard
- wave:core
beads_id: rk-p2g.4
epic: rekkit-core-3
closed: 2026-12-30
closed_by: conductor
---


# rekkit_core: Blutricity dynamic RLC conductor

BlutricityNode lacks inductor currents/lazy tick voltage; the mod-local BlueConductor could move to core if other mods need it.

## Beads import

- Beads id: `rk-p2g.4`
- Beads status: `open`
- Beads priority: `2`
- Beads type: `feature`
- Created (Beads): 2026-11-03T03:35:48Z

## Resolution

### 2026-12-30T08:21:04Z · @conductor

Moot (12-30): filed 11-12 for rustpower_2 against the old native/mixins layout. rustpower_2 has since been finished, renamed and released on the hooks/ crate without this shared-crate piece. Reopen with the failing scenario if a play shows the behaviour missing.
