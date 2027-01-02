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

# openblocks spec: the stencil's sub-type 0 icon is not stencilcover_full

Stencil.java: the enum's ordinal 0 is CREEPER_FACE with iconName creeperface (lines 9 and 37 register openblocks:stencilcover_creeperface). ItemStencil.func_77617_a takes Stencil.values()[dmg].getCoverBlockIcon(), so nothing reads stencilcover_full except the default fallback. The spec's note on stencilcover_full is wrong.

## Resolution

### 2026-12-30T02:02:32Z · @conductor

Corrected in the outline: damage 0 is creeperface; stencilcover_full is only the default for a damage outside the 15 (Stencil.java line 37, OpenBlocks.java line 582).
