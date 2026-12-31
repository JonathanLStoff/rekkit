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
beads_id: rk-p2g.12
epic: rekkit-core-3
closed: 2026-12-30
closed_by: conductor
---


# rekkit_core: energy::BlutricityConductor (dynamic RLC) missing

rustpower_2 spec section 11 lists 'new: rekkit_core::energy::BlutricityConductor (full dynamic inductive/RLC circuit simulation matching BluePowerConductor)' as a core gap, and rekkit_core::energy only has the simple BlutricityNode (V/Q/C, Ohm's-law equalisation). The engine currently lives in mods/rustpower_2/src/core/conductor.rs; it should move to rekkit_core once the core row is worked so any other Blutricity mod can share it (crates/rekkit_core/src is outside this bead's row).

## Beads import

- Beads id: `rk-p2g.12`
- Beads status: `open`
- Beads priority: `2`
- Beads type: `feature`
- Created (Beads): 2026-11-03T22:05:02Z

## Resolution

### 2026-12-30T08:21:04Z · @conductor

Moot (12-30): filed 11-12 for rustpower_2 against the old native/mixins layout. rustpower_2 has since been finished, renamed and released on the hooks/ crate without this shared-crate piece. Reopen with the failing scenario if a play shows the behaviour missing.
