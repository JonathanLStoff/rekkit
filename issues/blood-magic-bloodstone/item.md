---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-bloodstone-crystal
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-blood', '@blood-magic-contracts', '@blood-magic-contracts-2']
closed: 2026-12-28
---

# blood_magic: Bloodstone bricks and crystal cluster

hooks/src/glue/altar.rs (after the altar block): bloodstone_brick and large_bloodstone_brick are the tier 4 altar components (4 large bricks at tier 4); crystal_cluster is the tier 6 crystal (4 entries). crystal_cluster_brick: read its class. Shapes and faces from each contract. Done: contract-check is clean for the four ids and their scenarios at their levels pass.

Size: ~90k tokens.
Covers: bloodstone_brick, large_bloodstone_brick, crystal_cluster, crystal_cluster_brick
Read first: spec blood_magic: block registry (blocks part)
Files: mods/blood_magic/hooks/src/glue/altar.rs
