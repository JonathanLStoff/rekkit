---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# spec altar.md: Crafting cycle heading names func_145845_h for startCycle

TEAltar.java:360 func_145845_h is the per-tick update (updateEntity), not startCycle (TEAltar.java:626). Fix the heading.
