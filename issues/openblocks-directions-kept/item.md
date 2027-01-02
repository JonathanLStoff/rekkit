---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# openblocks: directions kept in block data do not turn with a structure

rotate and mirror give a part the block state only, and make hook-find names no hook for a template's block entity data. The angle of a standing flag (flag.rs), of a fan (fan.rs) and a cannon's aim (cannon.rs) are saved data; by their contracts also the projector's rotation and a canvas's paint and covers per side. From the code, not tried in the game.
