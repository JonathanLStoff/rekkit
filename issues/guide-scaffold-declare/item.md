---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# guide scaffold: declare the guide modules in src/guide/mod.rs and hooks/src/guide/mod.rs

the guide tickets add shape_solids, shape_polygons, controls, block_entity, builder, item, shape_draw, builder_orbit and block_model, and none of them edits mod.rs; base-scaffold must declare them (listed in the tickets' files)

## Resolution

### 2026-12-29T23:07:55Z · @issuectl

base-scaffold declares every module named in any ticket.
