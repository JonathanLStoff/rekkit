---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-8
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: hooks/src/lib.rs fails cargo fmt --check, so agent-gate fails

In fn install_again (near line 117) rustfmt wants the vec![ModEntry::new(...)] line split. It is in uncommitted Rust changes owned by another role. Format it, then rerun make agent-gate MOD=oxidized_shards; that is all this ticket still needs.

## Resolution

### 2026-12-28T22:45:56Z · @conductor

Formatted; agent-gate passes at 9420bcfc.
