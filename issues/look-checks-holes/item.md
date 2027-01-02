---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
---

# look_checks: holes() needs a way to say why for openblocks:sky

the active sky block is meant to show the sky; the original was opaque too (BlockSky does not override isOpaqueCube) and its hole covers every face beside it, so occludes false changes no picture, only light and the number of faces drawn

## Comments

### 2027-01-01T01:11:52Z · @lead

A block's contract can say "hides_ground": "why" (planning/harness.md); sky.json does. Compared over all mods: only that line went (59ef2fac7).
