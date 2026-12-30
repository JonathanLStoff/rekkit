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

# thaumrust_3: warded glass digs too fast by hand when allow_warded_stone is off

Severity low, only with the option off. Owner: hook-engineer. Port: mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, LIKE_ROCK in server_progress() and the /30 in client_progress(). Java: BlockCosmeticOpaque:15 is material rock and, unlike BlockWarded:33 and BlockArcaneDoor:355, does not override canHarvestBlock, so without a pickaxe it digs at 1/100 instead of 1/30 of the speed: hardness 5 takes about 3.3 times as long. The rule that rock without the right tool digs at 1/100 is from knowledge of 1.4.7, not from a source here. Fix: for Glass compare with a block of the rock kind that needs a pickaxe, on both sides.

## Resolution

### 2026-12-28T21:52:24Z · @conductor

In tc3-blocks-points.
