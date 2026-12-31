---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# ccrustsensors spec 2.6.1: the refinery never gives liquidId or quantity

The original asks the refinery tile for fields that only its tanks have, so both keys are left out; the spec lists them.
