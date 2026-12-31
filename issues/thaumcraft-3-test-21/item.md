---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: test the_beams_end_at_what_they_hit_with_a_flash fails in src/render/arcane_bore.rs

arcane_bore.rs:572 panics with [13.313667817477352, 67.34310981372374, -19.5]; it failed in both of my full runs. The file belongs to the arcane bore's render ticket. Until it passes, cargo test of the whole crate fails for everyone.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
