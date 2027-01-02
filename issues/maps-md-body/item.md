---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# maps.md body still says heights are byte[4096] 0 to 255 (record section, 'Heights are stored as bytes', builder section)

The conductor's answer (16-bit heights, below 0 as 0, above 255 kept) wins and the tickets follow it, but the body text still states bytes; the body should be corrected by the owner of the outline.

## Resolution

### 2026-12-29T23:07:56Z · @issuectl

Corrected in maps.md.
