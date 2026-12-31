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

# thaumrust_3: content file horizon/menu/arcane_bore.json is still missing

The bore's container names the menu thaumrust_3:arcane_bore, but content/data/thaumrust_3/horizon/menu has no arcane_bore.json, so its screen has no menu type to open. It needs {"slots": 2}. Already reported by thaumcraft-3-arcane-7; still absent when this ticket ended. Owner: content.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-content-loose-4.
