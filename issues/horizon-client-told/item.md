---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a client is told no rotation of a mod's general entity

entity_rotation answers None there (native_entity_refs.rs, no fallback to the tracked copy as entity_position has), though its text says "Side: both". The eye sends its own.
