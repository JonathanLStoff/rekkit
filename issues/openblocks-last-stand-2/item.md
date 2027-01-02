---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-last-stand-hook
- mod:openblocks
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-last-stand', '@openblocks-explosive-last', '@openblocks-explosive-last-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Last Stand hook: damage, XP and health

hooks/src/enchant/last_stand.rs: on the player's incoming damage (living_incoming_damage to cancel, living_damage_pre for the logic): sum the four pieces' Last Stand levels, call the pure rule of src/enchant/last_stand.rs (enchant-last-stand-cost), and on a save set health to 1 (living_set_health), take the points (player_set_experience_points), set the damage to 0 and cancel the hit; otherwise the hit goes through. The module line is declared by the scaffold. Checks its own namespace (openblocks:) before acting. Done: hook tests for the save, the not-enough case, ench 0 and the exact-one case pass; the level-3 scenario of last_stand_enchantment passes.

Size: ~70k tokens.
Covers: last_stand_enchantment
Read first: spec Last Stand enchantment (EnchantmentLastStand, LastStandEnchantmentsHandler), Hooks
Java: LastStandEnchantmentsHandler#onHurt
Files: mods/openblocks/hooks/src/enchant/last_stand.rs

## Comments

### 2026-12-30T19:00:18Z · @hook-engineer

[hook-engineer] partial: Last Stand takes experience instead of a life, before a totem or a death comes into it; all its level 3 and 4 scenarios pass.
Files: mods/openblocks/hooks/src/enchant/last_stand.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial, stopped by the token budget. Played on the last build (native-050b304-6cf9ddb79be0), run kka: the eight contract scenarios of levels 3 and 4; the totem stays when the points are enough and is used when they are not (kk10); /kill kills with 200 levels and four pieces (kk11); absorption, a second hit, and health and level right after a relog (kk12). HOW IT MEETS THE GRAVES (kk16): a save leaves no grave, a death without points makes one. It works in living_damage_pre and lowers the damage so that 1 health is left: there is no death, so hooks/src/death is never told. Armour and experience are read at the start of the player's tick and the points are taken at the next one. By the code, not played: two saves in one tick count what is already owed, a player who leaves pays first, and the points never go below 0. DIFFERENCE: armour or experience changed within the very tick of a hit counts from the next tick on. There are no hook tests, only unit tests and runs.

### 2026-12-30T19:00:19Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T19:20:29Z · @conductor

Hook compared with the handler; levels 1 to 4, totem, /kill, absorption and no grave after a save passed in ks1.
