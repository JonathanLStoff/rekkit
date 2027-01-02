---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the formed infusion altar has no glow behind the holes of its frame

Severity medium. Owner: content-author (asset-smith if a tinted sprite is needed). Port: mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar.json, infusion_altar_2.json, infusion_altar_3.json and infusion_altar_4.json hold only the outer cube. Java: BlockInfusionWorkbenchRenderer#renderWorldBlock:23-33 also draws, for metadata 1-4, sprite 18 of ss_world.png (the animated one, ClientProxy:225) at brightness 180 in colour 12583104 (0xC000C0, purple): once as the inside faces of the full cube and once as a cube from 0.02 to 0.98. The frame textures have holes for it: 11 transparent pixels in each side texture, 44 in the 32x32 top. The port therefore shows no purple animated glow there. Fix: add an inner glow cube to the four models as arcane_levitator.json does with thaumrust_3:block/arcane_glow, tinted 0xC000C0 and lit, and record it in planning/mods/thaumrust_3.contract/infusion_altar.json, whose faces and part_faces do not mention it. Not confirmed with a screenshot.

## Resolution

### 2026-12-28T21:38:19Z · @conductor

In tc3-altar-glow / tc3-altar-charge.
