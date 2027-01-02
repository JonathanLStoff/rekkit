---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 spec: the golem in its screen has a fixed pose

The spec says it looks at the pointer. GuiGolemClay:88-117 and the other golem screens draw a fixed pose (body turned 210 degrees, head 20/3), and GuiGolemWood:70-78 uses head 20-headRot/headRot with headRot 30 without the intelligence core and 3 with it. No accessories are drawn there.

## Resolution

### 2026-12-28T22:19:17Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
