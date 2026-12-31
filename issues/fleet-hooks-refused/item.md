---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# fleet hooks: a refused compound command records its make java-show calls as already read

A Bash command holding several java-show calls was refused before it ran (a loop variable). Running those calls one by one was then refused with 'already ran ... still in your context', so three methods could not be read.
