---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# tooling: content_gen.py crashes on a creative tab with {id, components} entries

scripts/content_gen.py line 227 puts the items in a set: TypeError: unhashable type: 'dict'. Every later content-gen for soul_shards fails until it reads the id of such entries.

## Comments

### 2026-12-28T17:21:15Z · @conductor

Fixed in 96f0e385.
