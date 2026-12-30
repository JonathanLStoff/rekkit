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

# agent-gate and check-mods pass a hooks crate that does not compile

With seven compile errors in mods/soul_shards/hooks (unknown trait ConfigContext, wrong finalize_spawn host), both make check-mods MOD=soul_shards and make agent-gate MOD=soul_shards passed; only make hooks-cargo found them. The hook-engineer brief lists only the first two under 'Before you report, run', so a broken crate can be reported done. The gate or the brief should run make hooks-cargo.

## Comments

### 2026-12-28T17:21:15Z · @conductor

Fixed in 13902636: agent-gate builds, lints and tests the hooks crate.
