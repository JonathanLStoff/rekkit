---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: items made in the crucible should rise slowly without gravity

TileCrucible#ejectItem:230-234 overrides the constructor's motion: 0.1 up, gravity 0, sideways 0 for the first stack and up to 0.01 for the others. special_items::spawn_magic_item, which the crucible was told to call, uses the constructor's 0.2 up, up to 0.1 sideways and gravity 0.04. special_items.rs needs a variant with Held { velocity: [x, 0.1, z], gravity: 0.0 }; then change the call in crucible::eject.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-wire-4.
