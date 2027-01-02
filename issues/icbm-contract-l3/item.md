---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: contract L3 mentions falling or destruction priming, the Java has none

Only flint and steel (EChe.java:121-128) and the powered rail (EChe.java:75) prime a cart. Falling or being destroyed does not light it (destruction drops the item, EChe.java:130-137). Check the scenario text.
