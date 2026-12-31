---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:sentry_platform-terminal-commands
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-platform-access']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Platform terminal: dispatch and commands (sim)

Pure Rust terminal: split by spaces, echo line, prefix dispatch in registration order with N/A, Access Denied., Unkown Command. replies (spelling kept), console add that cuts only lines over 23 characters to 22, 15-line scroll clamp; every command in the terminal heading with its access level and exact replies, including the WIP reply for access set ~root and the leading space in ' User not found.'. The null player of GUI_COMMAND is ignored. Done: contract-check clean for platform_terminal; its level 4 scenarios pass.

Size: ~170k tokens.
Covers: platform_terminal
Read first: spec sentry_platform: terminal
Java: CommandRegistry:7-44, CommandAccess:11-70, CommandUser:12-82, CommandDestroy:11-55, CommandGet:12-71, CommandHelp:10-77, TileEntityTerminal:58-107
Files: mods/icbm/src/sentry/terminal.rs

## Comments

### 2026-12-28T09:42:27Z · @domain-builder

[domain-builder] done: Sentry terminal: pure dispatch, parsed Command enum, all commands and exact replies, console cut at 23/22 and 15-line scroll clamp. make contract-check MOD=rustbm clean.
Files: mods/icbm/src/sentry/terminal.rs
STATUS: done. FILES: mods/icbm/src/sentry/terminal.rs. TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml: 44 passed, 0 failed (includes the 3 terminal tests) at the last run where the crate compiled; clippy -D warnings clean for terminal.rs. Since then the crate fails to compile in another worker's file (E0499 cannot borrow *w as mutable twice, lib and lib test), not in terminal.rs. make contract-check MOD=rustbm OWNER=domain-builder: 'rustbm matches its contract for domain-builder.' DEFERRED: none. Design: Platform view (users list, position) is read-only; commands return Outcome {lines, action, handled}; caller applies Action (DestroyPlatform, DestroyTurret, SetAccess, AddUser, RemoveUser). SetAccess should be applied with UserList::add(name, level, true), which moves the entry to the end of the list. canMachineUse is not checked (always true for the platform). The Java's null-player guard is handled by the caller (no sender means no command). Help listing order follows the spec table (get, access, users, destroy); the Java register order was not in the brief. Help duplicate-dropping is a no-op here (no command has duplicate usage lines), so it is not coded. Java's single space line: no words, no reply after the echo.

## Resolution

### 2026-12-28T09:42:27Z · @conductor

Sentry terminal: pure dispatch, parsed Command enum, all commands and exact replies, console cut at 23/22 and 15-line scroll clamp. make contract-check MOD=rustbm clean.
