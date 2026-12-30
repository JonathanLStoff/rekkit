---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: note the infusion altar's inner glow in its contract

planning/mods/thaumrust_3.contract/infusion_altar.json (test-smith's) does not mention it. Add to notes: BlockInfusionWorkbenchRenderer:23-33 draws ss_world.png#18, animated, colour 0xC000C0, brightness 180 (block light 11), at 0.02..0.98 behind the frame of parts 1-4, plus the inverted sides against opaque neighbours (BlockRenderer:89-139).

## Resolution

### 2026-12-28T22:19:18Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
