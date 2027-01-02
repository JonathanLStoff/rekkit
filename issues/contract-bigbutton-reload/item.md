---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# contract bigbutton: the reload scenario presses for 8 ticks and a reload lasts some 260

With 64 items, reading the wire before the reload and the end state after it, it passes.

## Resolution

### 2026-12-30T04:54:22Z · @conductor

Uses 64 items so the press outlasts the reload; passes (rs1).
