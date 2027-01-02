---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: check whether magic mirrors reach a partner in another region

magic_mirror::Worlds reads and writes the partner through the ticking host (is_loaded, load_chunk). A region holds only its own chunks, so a far partner may be unreachable while the level is split: items would not pass and a broken mirror's partner would not be unlinked. Read from the code only, not tried.

## Resolution

### 2026-12-29T06:55:42Z · @conductor

Done: partners the ticking host cannot reach are asked by errands (tc3-regions-rest, tc3-mirror-dimensions); nether mirror and nether hand mirror played.
