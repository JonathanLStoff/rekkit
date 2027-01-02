---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: src/render/arcane_bore.rs fails cargo fmt and its beam flash test, blocking agent-gate

The file has no commits, so it is likely another ticket's work in progress. cargo fmt --check wants changes in it, and the_beams_end_at_what_they_hit_with_a_flash fails at line 572: it expects the flash at y 68.5 within 0.01 and gets [13.313667817477352, 67.34310981372374, -19.5]. x is also off the bore's axis, so the head may not have finished turning to its target after 40 ticks (a guess, not traced): either the test or Head's aim is wrong. Then rerun make agent-gate for tc3-wire-4.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
