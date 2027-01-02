---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: spec wave count vs Java callCount 9 work

ExShengBuo.doBaoZha returns !(callCount > 8) and still does its work for callCount 9 if the caller makes that call; the spec and contract say 9 waves. Port follows the spec. The test-smith or spec owner should confirm the count.
