---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: call worldgen::nodes from chunk_load for new chunks

The node_placement scenarios need the wiring: implement nodes::Site on the engine's queries, skip chunks that got a node from a mound, hilltop or structure, run in the overworld (flat too) and the Nether but not the End, register the node, place the totem, and find the nearest temple or witch hut for structure_node.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket og-nodes (its text names this issue).
