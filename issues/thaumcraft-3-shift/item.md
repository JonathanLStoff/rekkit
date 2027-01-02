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

# thaumrust_3: a shift-click on the infusion altar's result searches the sources again before the first craft, the original does not

craft_all in hooks/src/glue/blocks/infusion_altar.rs calls sources::find and makes the offer anew before the first craft, so a source that ran low since the last search stops a shift-click craft, while a normal click goes through. The original's ContainerInfusionWorkbench#b:81-115 goes straight to the slot's take, which uses the sources already linked. It was outside this ticket (take() only), so it is left as it was.

## Resolution

### 2026-12-28T22:19:11Z · @conductor

In tc3-last-points, taken into the contract, or seen in the step 8 run.
