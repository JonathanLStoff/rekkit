---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contracts: golem scenarios click from too far away, so the golem's screen never opens

For the test-smith. In advanced_clay_golem, advanced_stone_golem, stone_golem, wood_golem and tallow_golem ('drops its bucket and carried stack') interact_entity does not reach the golem; the later slot, hat, cookie and attack steps fail from that. Add a tp to about 1.5 blocks from the golem before each interact_entity, as the [b] scenarios do, then rerun. This is what blocks the acceptance of tc3-shift-click.

## Resolution

### 2026-12-29T02:22:25Z · @conductor

Done: scenarios corrected or added and played; the driver walks up to a creature and checks its aim before it clicks.
