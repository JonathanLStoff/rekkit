---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# flux_goo and obsidian_totem models use the old texture names

models/block/flux_goo.json names flux_goo_all and obsidian_totem.json names obsidian_totem_side; this ticket's names are flux_goo and obsidian_totem_single (same tiles). Once the models switch, remove the duplicate PNGs and their asset-map.json entries.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-models-c.
