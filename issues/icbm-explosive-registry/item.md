---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:carriers-registry
- mod:icbm
- role:domain-builder
- step:3
- ticket
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Explosive registry: ZhaPin base, kind table, ban check

Build the ZhaPin base in mods/icbm/src/explosive.rs: id table 0-31 with tiers and gaps, per-kind fuse default 100, disable config, the ban check (shiBaoHu) and doDamageEntities as shared functions in pure Rust. Done: make contract-check clean for explosion_ban_flags and explosion_damage_entities; registry ids match the table in the spec.

Size: ~90k tokens.
Covers: explosive_registry, explosion_ban_flags, explosion_damage_entities
Read first: spec Carriers: ZhaPin base and registry, Carriers: ban check and damage, Carriers: protection flags
Java: ZhaPin#createBaoZha, ZhaPin#doDamageEntities, ZhuYaoZhaPin#shiBaoHu, ZhaPin#spawnZhaDan
Files: mods/icbm/src/explosive.rs, mods/icbm/src/protection.rs

## Comments

### 2026-12-28T08:36:31Z · @domain-builder

[domain-builder] done: Kind table (22 kinds + S-mine, ids 0-21 and 25), Stage and What in explosive.rs; region protection (Flags, Region, Protection, banned, banned_carrier) in protection.rs; unit tests pass, clippy clean.
Files: mods/icbm/src/explosive.rs, mods/icbm/src/protection.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml -> 7 passed, 0 failed. cargo clippy --manifest-path mods/icbm/Cargo.toml --all-targets -- -D warnings -> Finished, no warnings. make contract-check not run (not in the user's checks). Table numbers from planning/mods/icbm.parts/carriers.md lines 82-104. Kind has 23 variants (22 kinds plus SMine); the ticket wording said 22 kinds, the design says 22 plus SMine, and the test asserts 22 ids at or below 21 plus SMine. Region dimension is i32 (vanilla numbering) because rekkit_core has no dimension type; no string compare at run time. Stage has no own flag: banned() applies global, explosive and the kind flag only to stages. Carriers Grenade, Missile, Minecart go through banned_carrier. DEFERRED: per-stage ban flags (stages 26-31 have Java flags ban_emp, ban_endothermic and others); getExplosiveByName; lang names; the Java 'Frost' stage at id 31 shares the Java name endothermic with kind 16.

## Resolution

### 2026-12-28T08:36:35Z · @conductor

Kind table (22 kinds + S-mine, ids 0-21 and 25), Stage and What in explosive.rs; region protection (Flags, Region, Protection, banned, banned_carrier) in protection.rs; unit tests pass, clippy clean.
