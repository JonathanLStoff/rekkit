---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# agent-gate and check-mods pass on a hooks crate that does not compile

Seen in this ticket: with two E0308 errors in mods/gravity_gun/hooks/src/gun.rs (hooks-cargo clippy failed), make check-mods MOD=gravity_gun and make agent-gate MOD=gravity_gun both passed. A hook ticket can be reported done without building. The gate should run make hooks-cargo for a mod whose hooks/ changed, or the brief should list it under the checks.
