---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: node flux answers with the aspect's amount

The spec says what each debugging command answers ("aspect get answers <aspect>: <amount>"; planning/mods/thaumrust_3.md, the commands list). `node flux <pos> <aspect> <amount>` answers with the whole node ("Level 40, base 40, normal, at ..."), so 251 contract steps that read a node's flux with amount 0 take the level for the flux.
Make `node flux` answer `<aspect>: <amount>`: the nearest node's flux of that aspect after adding (0 when there is none). hooks/src/glue/aura.rs, the "flux" arm. A test in the hooks crate shows both an adding and a reading (amount 0) call.
Done: cargo test --locked passes in both crates.

## Comments

### 2026-12-28T17:32:24Z · @hook-engineer

[hook-engineer] done: `node flux` answers `<aspect>: <amount>`: the nearest node's flux of that aspect after adding, 0 when it has none.
Files: mods/thaumrust_3/hooks/src/glue/aura.rs
STATUS: done
HOOKS: RunModCommandEvent -> glue::aura::run_command -> the `node flux` arm answers `<aspect>: <amount>` (same form as `aspect get`) instead of the whole node. With no aura node in the dimension it still fails with `No aura node`, as the other node commands do; the ticket's 0 is taken to mean the node has none of that aspect. add, drain, info and list still answer with the whole node.
TEST: flux_answers_with_the_amount_of_the_aspect covers adding and reading (amount 0); the old flux assertions in a_change_answers_with_the_state_after_it, which expected the whole node, were removed.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked passes in both crates (hooks 436, core 1004 unit tests). The contract scenarios were not played in the game. The hooks test build shows 5 dead-code warnings, none naming code from this change.

## Resolution

### 2026-12-28T17:32:24Z · @conductor

`node flux` answers `<aspect>: <amount>`: the nearest node's flux of that aspect after adding, 0 when it has none.
