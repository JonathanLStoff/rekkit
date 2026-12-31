---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: homing self-track ordering

Spec line for homing reads 'if it is the missile itself -> setExplode(); muBiao = ...' with no clear end of the branch. I return after setExplode without retargeting. Visible behaviour is the same; check the Java.
