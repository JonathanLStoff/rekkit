---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: call the aura functions from wands, mirrors, crucible, node placement and the other users of vis

add_node, draw_vis, give_vis, spill_flux, closest, within_base, is_nearby, node and change in glue/aura.rs have no caller yet (dead_code warnings). The wand, hand mirror and broken crucible scenarios of aura_nodes and flux need them.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket it-wand-vis (its text names this issue).
