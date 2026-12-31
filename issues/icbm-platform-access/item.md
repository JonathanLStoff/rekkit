---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:sentry_platform-access-users
- mod:icbm
- role:domain-builder
- step:3
- ticket
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Platform access levels and users (sim)

Pure Rust access rules: AccessLevel NONE..OWNER with ranks, display names and AccessLevel::get rules (name or display name, case-insensitive, ordinal, unknown is NONE); user list with case-insensitive lookup, add (replaces, always succeeds, USER level by command), remove (all matches), saved entries; NBT keys username and ID. Done: contract-check clean for platform_access; its level 4 and 5 scenarios pass. Uses rekkit_core where it applies, no engine types.

Size: ~90k tokens.
Covers: platform_access
Read first: spec sentry_platform: access levels and users
Java: AccessLevel:3-34, UserAccess:3-30, TileEntityTerminal:108-231
Files: mods/icbm/src/sentry/access.rs

## Comments

### 2026-12-28T09:18:28Z · @domain-builder

[domain-builder] done: Access levels with ranks, display names, get, from_ordinal, may_take_ammo and is_admin, and the user list (level_of, add, remove, saved, load). Unit tests pass in a scratch crate, but the rustbm crate does not compile the module.
Files: mods/icbm/src/sentry/access.rs
FILES: mods/icbm/src/sentry/access.rs (rustfmt applied). TEST: scratch crate with #[path] includes of access.rs and turret.rs: cargo test 7 passed (access 3 of them), cargo clippy --all-targets -D warnings clean. mods/rustbm: cargo test 12 passed (none from this module), clippy clean, make contract-check MOD=rustbm OWNER=domain-builder: matches its contract. DEFERRED: the command, screen and NBT glue (engine side); the NBT key names are the constants NBT_USERNAME and NBT_ID; the owner at placement is add(name, AccessLevel::Owner, true) by the caller; the 'other owner exists' rule of access set is the command's. CORE-NEEDS: none. Coordinator: modules declared in sentry/mod.rs; crate clippy clean, 19 unit tests pass.

## Resolution

### 2026-12-28T09:18:28Z · @conductor

Access levels with ranks, display names, get, from_ordinal, may_take_ammo and is_admin, and the user list (level_of, add, remove, saved, load). Unit tests pass in a scratch crate, but the rustbm crate d
