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
beads_id: rk-p2g.2
epic: rekkit-core-3
closed: 2026-12-30
closed_by: conductor
---


# rekkit_core: world readings (sky light, day_time, rain/thunder) in block entity tick

Solar panel needs Host::light/day_time/weather in native_block_entity_tick; set RedPower2Mod.solar_env from it.

## Beads import

- Beads id: `rk-p2g.2`
- Beads status: `open`
- Beads priority: `2`
- Beads type: `feature`
- Created (Beads): 2026-11-03T03:32:33Z

## Resolution

### 2026-12-30T08:21:05Z · @conductor

Moot (12-30): filed 11-12 for rustpower_2 against the old native/mixins layout. rustpower_2 has since been finished, renamed and released on the hooks/ crate without this shared-crate piece. Reopen with the failing scenario if a play shows the behaviour missing.
