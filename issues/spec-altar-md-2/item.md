---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# spec altar.md: the no-LP drain applies only to crafting recipes

TEAltar.java:432-486: the progress drain (progress -= int(efficiency x drain)) sits in the !canBeFilled branch only. The spec bullet is written as a sibling of both recipe kinds; make it explicit.
