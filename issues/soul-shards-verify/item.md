---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: soul-shards-8
closed: 2026-12-28
---

# soul_shards: verify the soul forge's front looks at the player from four sides

The ticket's done condition; the blockstate maps facing=north to an unrotated north-front model and y 90/180/270 for east/south/west, but placement was not run in a test or in game.

## Resolution

### 2026-12-29T02:42:17Z · @issuectl

Live: the forge put down by a player from north, south, west and east faces the player each time.
