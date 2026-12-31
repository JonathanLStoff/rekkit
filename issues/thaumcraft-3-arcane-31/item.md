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

# thaumrust_3: arcane_bore_dig.rs must call particle_bore::bore_dig on the client

glue/blocks/arcane_bore_dig.rs is still empty. TileArcaneBore#b:727-748 plays the block's dig sound and makes the particles when a block is dug: send the dug position and state to the clients and call bore_dig(host, pos, state, bore + orientation) there. Until then the L5 bore scenario cannot run and the code warns as unused.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-bore-dig.
