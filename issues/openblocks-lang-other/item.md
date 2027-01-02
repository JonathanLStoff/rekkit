---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks lang: other %d, %06X, %.1f and %.2f texts will not be filled in

Today's translations know only %s. In en_us.json: max_level, box, change_box_size, color, luck_*, depth, grave_msg, height, page, structure_pos, total_blocks, uses, width. Whoever writes their code passes the number already formatted and changes the text to %s.

## Comments

### 2026-12-31T01:54:31Z · @conductor

Left on 2026-12-30: only max_level (its screen fills the number in itself, seen right in a photo), page (the info book writes its own numbers) and structure_pos (golden eye, being written). Close when the golden eye is in.

## Resolution

### 2026-12-31T02:49:24Z · @conductor

Last line (structure_pos) takes %s since 3414e5ed9; the debug lines were read in ee13.
