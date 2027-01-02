---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-5-extract
closed: 2026-12-29
closed_by: conductor
---

# openblocks: content-author gaps block check-mods COMPLETE=1 (about 425 missing textures/sounds in contract, e.g. crayon_glasses, cursor, devnull, gliderwing)

make check-mods MOD=openblocks COMPLETE=1 fails; the missing entries are content-author items, not asset-map entries

## Resolution

### 2026-12-30T00:58:49Z · @conductor

Not a mistake: the content files are step 3's own tickets, and the check stays red until they are done.
