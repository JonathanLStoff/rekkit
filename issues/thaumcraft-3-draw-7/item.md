---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: draw the brain in a jar (render_essentia)

glue/blocks/render_essentia.rs was still empty when I read it. The state to draw is ready: glue::blocks::brain_jar::LOOKS.get(&pos), then turn(partial) in radians for the brain and wobble() in degrees for the jar ([wobblex turned around z, wobblez turned around x]), as in TileJarRenderer:27-30 and 76-99.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket be1-render-jars.
