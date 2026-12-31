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

# thaumrust_3: arcane bore beam test fails

mods/thaumrust_3/src/render/arcane_bore.rs:572: the_beams_end_at_what_they_hit_with_a_flash expects the flash at y 68.5 within 0.01 and gets [13.3137, 67.3431, -19.5]. It fails every run, so cargo test of the domain crate is red. Cause not looked into.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
