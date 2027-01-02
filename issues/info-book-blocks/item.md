---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# info book: blocks on their pages are shaded, the original draws them without shades

GuiComponentItemStackSpinner#renderItem turns lighting off (glDisable 2896) for everything. Items are drawn so now. Blocks kept the shades they had before, since a canvas would be a plain white spot. For the original's look: draw.unlit(true) always, in info_book_picture.rs.

## Resolution

### 2026-12-31T16:33:42Z · @conductor

Kept on purpose and written into openblocks.differences.md (2d07a8b23): without shades a canvas is a plain white spot.
