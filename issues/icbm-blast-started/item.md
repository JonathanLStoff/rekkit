---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: a blast started in a dimension before its first tick loses its saved blasts

start() creates the dimension's entry, so the next tick does not restore the saved blasts of that dimension. Harmless when the first tick precedes any start, which holds today since no blast starts yet.
