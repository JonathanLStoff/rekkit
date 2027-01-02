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

# target: the outline says strength is saved and synced, the Java does neither

TileEntityTarget has no writeToNBT for strength and setStrength does not sync; strength resets to 0 on reload, which is harmless (10-tick pulse). Decide: keep the Java (not saved) or save it; the contract follows the Java (only the enabled state is tested for persistence).

## Resolution

### 2026-12-30T00:42:37Z · @conductor

Same finding as openblocks-target-l5, corrected in the outline.
