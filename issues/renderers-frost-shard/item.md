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

# Renderers for frost_shard, golem_dart and alumentum projectiles

The frost_shard and golem_dart items have the empty model, so both fly invisible until register_entity_renderers draws RenderFrostShard and RenderDart. Alumentum would be drawn as its item, but RenderAlumentum draws nothing: it needs a renderer that draws nothing plus its particles.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket ent-golem-darts (its text names this issue).
