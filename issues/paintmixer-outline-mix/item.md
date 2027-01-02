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

# paintmixer outline: a mix reset does not consume nothing

Outline says 'a missing paint input or missing ink resets the progress with nothing consumed', but TileEntityPaintMixer.hasSufficientInk (Java lines 118-153) calls tryUseInk for each short colour and adds 1.0 to its level before it finds a missing dye: the dyes already taken stay in the levels. The outline should say that the dyes already taken stay in the levels.

## Resolution

### 2026-12-30T01:46:47Z · @conductor

Corrected from hasSufficientInk: dyes already taken stay in the levels.
