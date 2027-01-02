---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun
---

# agent-gate passes in a worktree without compiling the mod's hooks crate

In a worktree with no horizon/, `make agent-gate MOD=gravity_gun` passed but left no hooks/Cargo.lock, so the hooks were apparently not built and nothing said so. A step 3 ticket with broken hooks code could pass. It should build them against the main checkout's horizon, or report the skip.
