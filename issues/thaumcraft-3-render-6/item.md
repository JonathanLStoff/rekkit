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

# thaumrust_3: render/arcane_bore.rs fails its beam test and cargo fmt

It blocks agent-gate for the whole mod. the_beams_end_at_what_they_hit_with_a_flash (src/render/arcane_bore.rs:572) expects the flash at y 68.5 and gets [13.31, 67.34, -19.5], every run; cargo fmt --check also differs in three places. The file is untracked and was last written 10:57 on 2026-12-28, probably by a ticket still in work. I did not find out whether the code or the test is wrong.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

Settled since: the tests pass (2026-12-28 12:35), the contracts name the strips, the slot numbers are translated.
