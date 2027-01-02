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

# thaumrust_3: amber_block and amber_bricks should be redstone conductors

BlockCosmeticOpaque:67-69 answers isBlockNormalCube true, but glass, their template, conducts nothing. Horizon's block JSON has a `redstone_conductor` property (read in mod_content/block_rules.rs:234): set it in both content files, and check its form there and that power passes in the game. Content is outside the hook-engineer's paths.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-jar-sounds.
