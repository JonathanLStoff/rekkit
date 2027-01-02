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
beads_id: rk-p2g.5
epic: rekkit-core-3
closed: 2026-12-30
closed_by: conductor
---


# rekkit_core: per-rotation side config for ModContainer faces

Java getStartInventorySide depends on tile Rotation; native_block_entity_container only sees the block id

## Beads import

- Beads id: `rk-p2g.5`
- Beads status: `open`
- Beads priority: `2`
- Beads type: `feature`
- Created (Beads): 2026-11-03T03:38:30Z

## Resolution

### 2026-12-30T08:21:05Z · @conductor

Moot (12-30): filed 11-12 for rustpower_2 against the old native/mixins layout. rustpower_2 has since been finished, renamed and released on the hooks/ crate without this shared-crate piece. Reopen with the failing scenario if a play shows the behaviour missing.
