---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-last-stand-cost
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-enchantment-data', '@openblocks-explosive-last', '@openblocks-explosive-last-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Last Stand cost (pure)

Pure Rust in src/enchant/last_stand.rs: ench = the sum of the Last Stand levels over the four armour pieces (0 to 8); the trigger (ench > 0 and hp - dmg < 1); the required points max(1, 50 * (1 - (hp - dmg)) / ench) as a float, compared exactly with the player's XP points; the points taken as the truncated required value; the outcome (save: health 1, points taken, damage 0, hit cancelled; otherwise the hit goes through). The formula is fixed Rust (no formula text is read). Unit tests: hp 5 dmg 6 ench 1 needs 100, ench 2 needs 50; ench 8 needs 12.5 (13 points needed, 12 taken); hp 0.5 dmg 0.5 needs 50 at ench 1 and 25 at ench 2; the minimum of 1 point; no trigger at ench 0 or when hp - dmg is exactly 1; the save and the not-enough case. Done: cargo test passes for last_stand.rs.

Size: ~60k tokens.
Covers: last_stand_enchantment
Read first: spec Last Stand enchantment (EnchantmentLastStand, LastStandEnchantmentsHandler)
Java: LastStandEnchantmentsHandler#onHurt, EnchantmentLastStand
Files: mods/openblocks/src/enchant/last_stand.rs

## Comments

### 2026-12-30T19:00:22Z · @domain-builder

[domain-builder] partial: The rule of Last Stand is written and its unit tests pass; nothing of this ticket is known to be missing.
Files: mods/openblocks/src/enchant/last_stand.rs
STATUS: partial only because the token budget ended the run and asks for this status. TEST: cargo test passes for last_stand: 100 and 50 points at health 5 and damage 6 with 1 and 2 levels; 12.5 needs 13 points and takes 12; the minimum of 1; a hit that leaves exactly 1 health costs nothing; absorption goes first; /kill cannot be paid. The price is last_stand_cost of src/base/config.rs, the fixed formula. Played together with openblocks-last-stand-2.

### 2026-12-30T19:00:22Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T19:20:29Z · @conductor

save() compared with LastStandEnchantmentsHandler.onHurt; scenarios passed in ks1.
