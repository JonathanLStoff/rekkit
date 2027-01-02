---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# fleet: agent-gate passes a mod whose hooks crate does not compile

make agent-gate MOD=thaumrust_3 and make check-mods both passed while falling_goo.rs had a compile error (E0599) that cargo test then showed. A pass of either does not show that mods/thaumrust_3/hooks builds. The cause was not looked into.
