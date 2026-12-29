---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# contract: explosive_minecart scenario says a vanilla body with kind data; the item scenarios say drop on break; no scenario gives the dispenser front-plus-1.125 offset in blocks

The offset in the brief is read literally (dispenser pos + 0.5 + facing * 1.125); the contract does not pin it, so the test-smith should state the position a dispensed cart must have.
