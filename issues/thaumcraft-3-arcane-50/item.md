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

# thaumrust_3: the arcane bore breaks crystal blocks with the glass sound

glue/blocks/arcane_bore_dig.rs:349 reads the state's own sound (block_states().sound), which is the JSON's minecraft:glass and does not go through the sound_type part. From reading the code, not seen in the game.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-crystal-sound.
