---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: openblocks-4-check
---

# openblocks: the golden egg's beams vanish behind stained glass

Photo target/e2e-report/part_gltmp2/photo_tmp_egg_a.png. egg/golden_egg_draw.rs draws at AfterTranslucentBlocks with the depth test, and stained glass has written its depth. By reading, luggage/render.rs, world/cannon_render.rs and the last stage of maps/projector_draw.rs and maps/cartographer_draw.rs draw at the same stage and should have it too; not photographed behind glass.
