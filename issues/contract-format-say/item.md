---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# contract format: say which compass side left and right are in faces

make contract-check SCHEMA=1 only says 'as placed facing north'. Left can be the block's own (west) or the viewer's (east); infusion_altar has different sprites on west and east, so two writers can differ without either misreading the Java.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
