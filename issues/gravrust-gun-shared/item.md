---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: gravity-gun
labels:
- mod:gravrust_gun
closed: 2026-12-29
---

# gravrust_gun: shared logger, then a full replay

The `log` crate is shared by all mods of a game, so the first logger set gets every mod's lines. Use `rekkit_hooks::logging` (register, write_down) in place of the logger in mods/gravrust_gun/hooks/src/logging.rs, then play the whole suite and every drawn scenario on the new build.

## Comments

### 2026-12-29T08:47:48Z · @hook-engineer

[hook-engineer] partial: gravrust_gun logs through the shared rekkit_hooks::logging; its own logger is gone. The replay is the conductor's.
Files: mods/gravrust_gun/hooks/src/logging.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/settings.rs
STATUS: partial, not played.
HOOKS: register, server_tick and server_stopping call rekkit_hooks::logging; logging.rs keeps first_time, place, server_stopped and SAID.
NAME: both crates are named for the mod (gravrust_gun_hooks, gravrust_gun; `gravity` is only the hooks' alias for the second), so mod_of gives gravrust_gun, packaged or not. The domain crate logs nothing itself. From the code, not seen live.
MESSAGES: the settings warnings no longer start with a second 'gravrust_gun: '.
DEPENDENCIES: none dropped, log is still used.
GAPS: none.
CHECK: hooks unit tests, agent-gate and check-mods COMPLETE=1 pass (v0.1.21, version bump made by the checks).

### 2026-12-29T10:43:55Z · @gravity-gun-conductor

Done. The mod logs through rekkit_hooks::logging (44d19f08). Played on native-050b304-f198ad666049: 226 headless + 88 drawn scenarios, all but the two grabablePlayers ones that need a second player. Five drawn ones failed while five games ran at once and pass alone: their waits lasted too long (a cow had already arrived or landed, a held click repeated on a lever, a supercharged click long enough to tear out a block). With all 12 mods, parts 1 to 3 of 12 (native-050b304-bc1e9c89f573): one check counted litter of the Nether as spilled cargo; corrected, 3 of 3. Known weakness: those five scenarios can fail again on a busy computer.
