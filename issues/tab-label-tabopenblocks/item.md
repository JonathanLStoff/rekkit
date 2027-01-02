---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# tab label tabOpenBlocks has no lang entry in the jar

Creative tab ticket says label tabOpenBlocks; the jar has no such key, so en_us.json keeps the generator's itemGroup.openblocks.openblocks = 'Openblocks'. Conductor to decide the tab's English name.

## Resolution

### 2026-12-30T00:47:18Z · @conductor

Wrong: the jar has itemGroup.tabOpenBlocks=OpenBlocks. The key the game reads is itemGroup.openblocks.openblocks, text OpenBlocks.
