---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks paint_brush: 'at 24 uses' is the 25th change

ItemPaintBrush.java:75 accepts a use while damage <= 24 (MAX_USES 24, line 36) and line 89 calls stack.func_96631_a(1, ...), which returns true only when damage exceeds the max (vanilla attemptDamageItem: damage > maxDamage). So the colour is removed on the 25th change, not the 24th. The contract follows the Java (scenario 'each change costs one damage ...' starts at damage 23 and 24). Outline/spec text 'at 24 uses' should say 25th.

## Resolution

### 2026-12-30T01:45:27Z · @conductor

Corrected: the 25th change (damage must exceed 24).
