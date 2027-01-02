---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# base.md: soSerious does not gate the serious glasses; correct the claim

planning/mods/openblocks.parts/base.md (settings table: soSerious gates imaginary serious glasses) is wrong: soSerious gates only the brick manager and the fart key (OpenBlocks.java 355, KeyInputHandler). Serious glasses have no config gate.

## Resolution

### 2026-12-30T22:05:47Z · @conductor

The settings table says now that soSerious gates the brick key and BrickManager only.
