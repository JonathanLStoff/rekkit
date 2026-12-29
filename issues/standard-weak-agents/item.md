---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-2
---

# Standard and weak agents, filling agents and catalysts: max stack is the vanilla default 64, not null

No ctor in potion/ calls setMaxStackSize for these (StandardBindingAgent:18-20, WeakFillingAgent:19-21, PowerCatalyst ctor). Features should say 64 by default so the contract has a number.
