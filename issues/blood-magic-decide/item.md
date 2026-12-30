---
created: 2026-12-28
updated: 2026-12-30
type: feature
status: open
priority: normal
epic: blood-magic-5
---

# blood_rust: decide orb crafting remainder (orb must not be consumed)

Same-id crafting_remainder would lose orb NBT; needs a remainder that keeps the stack or an engine hook.

## Decisions

### 2026-12-30T07:58:50Z · @conductor

Decided 12-30: a blood orb used in a recipe stays in the crafting grid with its owner and data untouched (never consumed, never replaced by a fresh orb). Still to verify in the first blood_rust play (run bmp1): craft one orb recipe and check the orb's owner afterwards. If a same-id crafting remainder drops the data, the fix is a craft hook in mods/blood_magic/hooks that puts the original stack back; if the engine has no such hook, log it in planning/horizon-gaps.md.
