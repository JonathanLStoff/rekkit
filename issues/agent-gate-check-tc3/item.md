---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# agent-gate and check-mods pass while the mod's hooks crate does not compile

make agent-gate MOD=thaumrust_3 printed 'Gate passed' when cargo test on mods/thaumrust_3/hooks failed with eight errors. A ticket can be reported done on code that does not build.
