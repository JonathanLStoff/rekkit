---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: ss_core.png #67 is a magenta checker: confirm it is the candle body sprite

The 16x16 sprite is only (192,0,192) and (128,0,128) in 128 pixels each, in the archive too. It has no green, so multiplied by the candle colours lime comes out dark purple, not lime. The port matches the archive exactly, but a person should compare with the original in game: the sheet in this archive may be a placeholder or the renderer may use another sheet.
