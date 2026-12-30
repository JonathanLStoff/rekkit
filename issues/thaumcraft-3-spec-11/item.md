---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: the iron guardian's target switches need the intelligence core

The spec's Iron golem guardian section says its targets are four switches in its GUI. GuiGolemIron:47 and :95 draw them and take clicks only for golem type 2 (intelligence). A builder working from the spec alone would show them for every core, and a contract_b scenario fails that.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
