---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: scenario 'a chest in flight survives its chunk reloading' reloads while the chest is held

planning/mods/gravrust_gun.contract/block.json: there is no second right click before reload_chunk. By the spec (2.6) a held thing further than 3.5 from the hold point is moved to its holder, so it goes along and is still held afterwards; the scenario expects it landed. It will probably still fail until it lets go first, as the 'block B' reload scenario does. I did not look up the Java line.

## Resolution

### 2026-12-29T08:11:29Z · @conductor

The block scenarios pass in suites ggj, ggm and ggz.
