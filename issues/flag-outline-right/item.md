---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# flag outline: 'right click on a standing flag ... uses the click' is not what the Java does

TileEntityFlag.onBlockActivated (Java lines 53-63) turns the flag 10 degrees and returns false for a standing flag, not sneaking; OpenModsLib OpenBlock.func_149727_a (lines 357-358) returns that value, so the click falls through to the held item rather than being used. The contract tests the turn and the sneak, not 'uses the click'.

## Resolution

### 2026-12-30T01:41:21Z · @conductor

Corrected: the click turns the flag and falls through to the held item on the server.
