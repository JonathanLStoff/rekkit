---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: open-blocks
---

# Check the BreakBlockAction#usePlayer return value in a fresh decompile of OpenModsLib

The decompile of OpenModsLib-1.7.10-0.10.1 loses the return statement (the drops come out of a finally block and the variable is never assigned). The port takes the captured drops; the value should be confirmed in a second decompile before the breaker's contract is written.
