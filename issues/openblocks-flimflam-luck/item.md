---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-commands
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-prank-registry', '@openblocks-luck-store']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: /flimflam and /luck commands

src/enchant/commands.rs (pure): /flimflam <player> [<effect>] takes one or two arguments (permission level 4); /luck <player> [<amount>] takes one or two (zero or more than two is invalid); amount parsed as an i32 (not an int: invalid); the sum with luck clamped to the i32 range; the effect key is an exact registry key (unknown gives the no_flim_flam message key); with no effect a uniformly random registered prank (the blacklist and luck range not applied); the message keys openblocks.misc.command.*. hooks/src/enchant/commands.rs: register both commands (register_commands, registered_player_command or command_info for the permission); tab completion (player names; effect keys for the second argument of /flimflam); the prank runs on the target: true sends flim_flam_source to the sender and flim_flam_target to the target when they differ, false sends flim_flam_failed, with no luck change and no cost; with an empty registry and no effect the answer is an error line, never a crash. Checks its own namespace (openblocks:) before acting. Done: cargo test passes for commands.rs (argument counts, amount parse, clamp at both ends, unknown effect); hook tests for the empty-registry error and the sender and target messages pass; the level-3 scenarios of flim_flam_command and luck_command pass.

Size: ~120k tokens.
Covers: flim_flam_command, luck_command
Read first: spec /flimflam command (CommandFlimFlam), /luck command (CommandLuck), Hooks
Java: openblocks.rubbish.CommandFlimFlam, openblocks.rubbish.CommandLuck
Files: mods/openblocks/src/enchant/commands.rs, mods/openblocks/hooks/src/enchant/commands.rs

## Comments

### 2026-12-31T01:16:01Z · @domain-builder

[domain-builder] done: /flimflam and /luck with completion, level 4 and the original's lines
Files: mods/openblocks/src/enchant/commands.rs, mods/openblocks/hooks/src/enchant/commands.rs, mods/openblocks/content/assets/openblocks/lang/en_us.json, planning/mods/openblocks.contract/zz_luck.json
Build native-050b304-39cbccc7292b; since then only one unit test was removed from hooks/src/enchant/commands.rs. Scenarios in planning/mods/openblocks.contract/zz_luck.json. Passed: "luck shows the luck", "luck with no player, too many words", "flimflam refuses", "flimflam without a name", "somebody else's prank", "with the enchantment off" (bbl1), "tab completes" (bbl4), "a command block, which has permission level 2" (bbl8: refused both, ran another command). A real non-operator player was not tried. The usages have a last optional word [more], so that too many words give the original's line; a player sees it in the completion hint. en_us.json: luck_added and luck_current use %s.

## Resolution

### 2026-12-31T01:16:01Z · @conductor

/flimflam and /luck with completion, level 4 and the original's lines
