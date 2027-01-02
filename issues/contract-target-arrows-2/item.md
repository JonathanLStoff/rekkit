---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# contract target: the 'arrows stuck' scenario summons an arrow that does not stick

inGround at the middle of the cell touches nothing, so the arrow falls out at once; and an arrow in front of the board is picked up by the player at z -1.5. Shoot it with pickup:1b while the player is in spectator mode.

## Resolution

### 2026-12-30T04:54:22Z · @conductor

The arrow is shot at the board while the player is a spectator; passes (rs2).
