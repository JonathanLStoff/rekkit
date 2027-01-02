---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks: stale merged entries for the redstone and gadgets ids

planning/mods/openblocks.features.json still lists beartrap (block), bricks and sound_overlay (features) from earlier merges; the current ids are bear_trap, brick_manager and sound_events. The merge should drop them, or the check flags them as uncovered.

## Resolution

### 2026-12-29T23:08:01Z · @issuectl

Done.
