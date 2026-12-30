---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# fleet hooks: a command that was refused or never ran is counted as already run

A compound Bash command holding two `make java-show` calls was refused by the permission check, so it never ran. Running each on its own was then refused by hook.sh with 'You already ran ... it is still in your context above', though no output was ever shown. Commands should be recorded only after they have run.
