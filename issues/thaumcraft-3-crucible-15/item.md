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

# thaumrust_3: crucible and alembic call their bubble makers

The crucible must call particle_block::crucible_boil, crucible_bubble, crucible_froth and crucible_froth_down, and play the spill sound at volume 0.2 (ClientProxy#crucibleBoilSound:341, not made here); the alembic must call alembic_spill. I found no caller under hooks/src; the froth scenario needs it.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-crucible-melt.
