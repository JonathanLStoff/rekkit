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

# thaumrust_3: obsidian totem body and carving textures are not used by any model

blockstates/obsidian_totem.json names only block/obsidian_totem (sides = sprite 47), and no model uses obsidian_totem_body or obsidian_totem_carving_0..3. The L4 scenarios need the body when a totem is above, and a carving picked by side and position when one is only below.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
