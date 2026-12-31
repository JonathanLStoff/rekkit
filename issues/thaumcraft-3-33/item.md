---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: 33 scenarios of 11 warded stones are placeholders for contract-check

make contract-check reports three [scenario -> test-smith] problems each for the 11 stones from black to lime: the 'B' wand and chunk reload scenarios right-click [0, 0, 0] where it finds no placed block, and the 'B' piston scenario reads nothing that can change. I did not look into whether the scenarios or the checker are wrong. The contracts belong to the test-smith.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
