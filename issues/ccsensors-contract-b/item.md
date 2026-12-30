---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-2-scaffold
---

# ccrustsensors.contract_b/iron_chip.json: second scenario can never pass

'iron chips in place of the redstone chips make nothing' expects ccrustsensors:iron_chip ==0 and then ==2. The ==0 step must go: ==2 alone proves nothing was made.
