---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: BlockEntityDrawContext.quad with an alpha (0xAARRGGBB or an extra argument)

The original's reagent opacity is 200 * amount / capacity; quad takes only 0xRRGGBB, so a nearly empty jar looks like a full one. Shortcut comment in relay_render.rs.
