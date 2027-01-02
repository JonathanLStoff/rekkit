---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: mod block collision and outline that depend on the entity (player's worn glasses; mobs and items pass through)

imaginary blocks are solid to players only and per player: block_collision, block_state_collision, level_collision_boxes and level_block_shape take an empty context; vanilla_block_shapes is entity-aware but only for minecraft: blocks; block_entity_set_shapes publishes one set for all entities. No hook answers a mod block's shape for a given entity.

## Resolution

### 2026-12-29T23:02:29Z · @issuectl

Not a gap: collision_context_shapes for the player class, collision exclusions per player, client_set_block for the outline (imaginary's progress notes, conductor's answers).
