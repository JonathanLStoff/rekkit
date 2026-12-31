---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: intake capacity is fixed at the largest radius's 2,000,000 J

TDianCiQi.getMaxJoules depends on banJing (1,000,000 to 2,000,000 J); machine::joins takes one fixed capacity, so a small-radius tower keeps extra EU that Java would reject.
