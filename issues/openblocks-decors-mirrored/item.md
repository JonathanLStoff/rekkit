---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: decor's `mirrored` belongs beside ModelBox

hooks/src/decor/mod.rs and hooks/src/world/cannon_render.rs hold the same 12 lines (a ModelRenderer part with mirror = true): rekkit_hooks::model_box should have them.

## Resolution

### 2026-12-30T22:05:47Z · @conductor

cannon_render.rs uses decor's mirrored() instead of a second copy; one function of 12 lines stays in this mod until another mod needs it.
