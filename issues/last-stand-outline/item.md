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

# last_stand outline: drop the on-line formula attribute

planning/mods/openblocks.features.json (last_stand_enchantment) lists both 'L4: formula read again when lastStandFormula changes (on-line setting)' and 'L4: no formula setting in this version: the formula is fixed Rust'. Decision 3 in planning/mods/openblocks.groups.md makes the formula fixed Rust with no setting, so the on-line setting attribute cannot be met. The L3 'formula text lastStandFormula' attribute and the L3 'fixed formula in Rust' attribute also describe the same rule twice. Java: LastStandEnchantmentsHandler#onHurt line 50 evaluates reductionCalculator; the port keeps the default formula max(1, 50*(1-(hp-dmg))/ench).

## Resolution

### 2026-12-30T02:18:05Z · @conductor

The on-line formula line and the old formula text left the attribute list in 0685148a; the fixed Rust formula (decision 3) is the one statement left.
