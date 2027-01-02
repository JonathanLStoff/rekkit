---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:base-game-rule
- mod:openblocks
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Game rule openblocks:spawn_graves on world load

A hook in the hooks crate: on every world load, if the rule openblocks:spawn_graves is not set, set it to true; a rule already set keeps its value. The grave group reads it. Every hook checks its own namespace (openblocks:) before acting. Done: hook tests for the default when absent and for a kept value pass; make check-mods MOD=openblocks is clean.

Size: ~60k tokens.
Covers: game_rule_spawn_graves
Read first: spec Game rules
Java: GameRuleManager:7-23
Files: mods/openblocks/hooks/src/base/game_rules.rs

## Comments

### 2026-12-30T02:47:38Z · @hook-engineer

[hook-engineer] partial: The rule openblocks:spawn_graves is declared (default true) and unit-tested, but clippy with -D warnings fails on two functions nobody calls yet, and nothing was checked in the game.
Files: mods/openblocks/hooks/src/base/game_rules.rs
TEST: hooks-cargo test passes (3 tests here); check-mods clean. hooks-cargo clippy --all-targets -- -D warnings FAILS: spawn_graves and value are dead code until the grave group calls spawn_graves.
HOW: declared with game_rule_bool under minecraft:player. The default stands in for the original's set-on-load; a changed value is the engine's to keep. The tests cover the declaration and how a read value is interpreted, not a saved world. The grave group reads it with crate::base::game_rules::spawn_graves(host).
LEFT: 1. Put #[allow(dead_code, reason = "the grave group is not written yet")] on spawn_graves and value (my edit was refused by the budget guard), then run clippy again. 2. In the game: /gamerule openblocks:spawn_graves answers true, and false survives a reload of the world. 3. agent-gate was not run.

### 2026-12-30T03:04:15Z · @hook-engineer

[hook-engineer] partial: The rule openblocks:spawn_graves is declared and unit-tested, and clippy with -D warnings is clean; not checked in the game.
Files: mods/openblocks/hooks/src/base/game_rules.rs, mods/openblocks/content/assets/openblocks/lang/en_us.json
TEST: hooks-cargo clippy --all-targets -- -D warnings clean; hooks-cargo test 18 passed. check-mods is not clean, see openblocks-config-table.
The grave group removes the two allow(dead_code) when it calls spawn_graves.
LEFT, in the game: /gamerule openblocks:spawn_graves answers true, and a false survives leaving and joining the world (step relog). I had not found how try.py takes a scenario that is in no contract.

### 2026-12-30T03:04:15Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T03:10:16Z · @conductor

Done: true in a new world, false kept after a relog, played (game_rule_spawn_graves).
