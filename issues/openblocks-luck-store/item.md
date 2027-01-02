---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-luck-store
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-prank-registry', '@openblocks-luck-rolls']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Luck store: save, the hit that lowers it, the timer

src/enchant/store.rs (pure): luck (i32, starts 0), cooldown (starts 0), forceNext (starts false); only luck is saved; the timer step (cooldown down by 1 each tick while luck is at or below 30; the check of canFlimFlam from enchant-luck-rolls). hooks/src/enchant/luck.rs: the store is attached when a player is constructed; luck is saved and loaded in the player's persistent data under OpenBlocks-Luck (player_persistent_data, player_set_persistent_data), zero when absent; death leaves luck at 0 (the Java copies nothing). Each server tick, per player, canFlimFlam (server_tick or entity_tick_post for minecraft:player); when true, the registry's deliverKarma: one prank, luck -= cost, the chat line openblocks.flim_flammed unless the prank is silent. The hit: a player hit by another player (living hurt, attacker a different player) applies the luck rolls of luck.rs, with the armour and held-item levels. Checks its own namespace (openblocks:) before acting. Done: hook tests for the save and load (luck only), zero after death, one check per 301 ticks at luck 30 or below, a forced check at once, and the hit lowering luck; the level-3 and level-4 scenarios of player_luck and flim_flam_enchantment pass.

Size: ~150k tokens.
Covers: player_luck, flim_flam_enchantment
Read first: spec Player luck (FlimFlamEnchantmentsHandler.Luck), Flim Flam enchantment (EnchantmentFlimFlam, FlimFlamEnchantmentsHandler), Hooks
Java: FlimFlamEnchantmentsHandler.Luck, FlimFlamEnchantmentsHandler#onDamage, ServerTickHandler#onPlayerTick
Files: mods/openblocks/src/enchant/store.rs, mods/openblocks/hooks/src/enchant/luck.rs

## Comments

### 2026-12-31T01:16:07Z · @domain-builder-pro

[domain-builder-pro] partial: Luck saved, timer and prank by itself proven in the game; a hit between two players never ran in the game
Files: mods/openblocks/src/enchant/store.rs, mods/openblocks/hooks/src/enchant/luck.rs, mods/openblocks/hooks/src/lib.rs, planning/mods/openblocks.contract/zz_luck.json
Build native-050b304-39cbccc7292b; since then only one unit test was removed from hooks/src/enchant/commands.rs. Scenarios in planning/mods/openblocks.contract/zz_luck.json. Passed: "only the luck is saved" (bbl2; that cooldown and forceNext are not saved is by construction, no scenario shows it), "a death leaves the luck at 0", "with luck -1000000", "with luck -1000" (bbl1). NOT PROVEN in the game: everything a hit between two players does (levels of tool and armour read, rolls taken off, forced prank); the harness has one player. The rules have unit tests, the wiring (living_damage_post, attack_entity, player_tick_pre) has none. The two level 3 statements of flim_flam_enchantment about hits therefore have no scenario. Luck is an attachment openblocks:luck, not the persistent data key of the ticket; data get does not show it. Not checked: what happens to luck when a player leaves the End.

## Resolution

### 2026-12-31T01:17:45Z · @conductor

Committed and compared with FlimFlamEnchantmentsHandler; five scenarios passed (bbl1, bbl2). What needs two players, a hit between them, is its own ticket flim-flam-play for a person.
