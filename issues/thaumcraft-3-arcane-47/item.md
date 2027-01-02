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

# thaumrust_3: arcane bore test the_beams_end_at_what_they_hit_with_a_flash fails

mods/thaumrust_3/src/render/arcane_bore.rs:572 fails in all three runs: the beam's flash is at [13.31, 67.34, -19.5] where the test expects y 68.5. It makes `cargo test` of the domain crate fail for every ticket. Not looked into: either the beam or the test is wrong.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
