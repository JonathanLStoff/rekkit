---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: BlockEntityDraw::quad knows the game's sprites only without 'minecraft:', the GUI only with it

native_draw_quad looks the name up as given; a full id returns false and draws nothing, without a warning.

## Comments

### 2026-12-30T23:55:02Z · @conductor

Checked: native_draw_quad looks the name up in gui.atlas.sprites as given; its doc comment does say block/stone without a namespace, so it is documented, but an unknown name is silent. Wish: accept minecraft: too, or log once.
