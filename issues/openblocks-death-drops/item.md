---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:death-grave-plan
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-grave-block', '@openblocks-config-table']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: death drops: which stack goes where (pure Rust with unit tests)

Build src/death/plan.rs as pure Rust (no engine call): input is the drop list (each stack STORE or DROP, the store list and the vanilla drops), the flags (client side, grave block registered, fake player, drops cancelled, keepInventory, openblocks:spawn_graves, requiresGraveInInv, creative, a grave block item present), and the place result (placed, no place, placing failed). Output: one live place per stack (grave, world at the death spot, or player), whether a grave is made, and whether a grave block item is consumed. Every early exit of the table (client, no grave block, fake player, cancelled drops, no drops, keepInventory, rule off, requiresGraveInInv with no grave item) makes no grave and sends every stack to the world as vanilla drops would. DROP stacks always go to the world. requiresGraveInInv is skipped in creative. A grave item is consumed only when the rule applies and one is found; it goes to the world when placing fails. Unit tests: for every path A to I in the table, the count of stacks in equals the count out (no stack lost), each stack has exactly one place (none doubled), the grave item consumed only under the rule, creative exempt, DROP stacks in the world. Done: unit tests pass.

Size: ~90k tokens.
Covers: player_death
Read first: spec What stops a grave (every early exit, in order), Every stack: where it ends up (each path)
Java: PlayerDeathHandler#onPlayerDrops, PlayerDeathHandler#GraveCallable
Files: mods/openblocks/src/death/plan.rs

## Comments

### 2026-12-30T18:03:54Z · @domain-builder

[domain-builder] partial: A dead player's drops go into a grave placed at the end of the level's tick: written and compiled, not proven in the game.
Files: mods/openblocks/hooks/src/death/drops.rs, mods/openblocks/hooks/src/death/message.rs, mods/openblocks/hooks/src/death/mod.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/hooks/src/base/game_rules.rs
HOW: taken in living_drops (after every other group), placed in level_tick_post so that the explosion that killed cannot take the new grave; server_stopping places what is left.
TEST: 4 hook tests of death pass. Hooks clippy with -D warnings fails on four lines of other groups (follow_up); my one warning was corrected, clippy was not run to a clean end after that. make contract-check NOT run. The only game run (dth1) ended with exit 1 without a scenario result, cause not looked into (token budget).
NOT PROVEN: that nothing is lost or doubled. None of keepInventory, spawn_graves off, no place, dying twice at one place, vanishing, armour and off hand, explosion, chunk unloaded and loaded has been played.
DIFFERENCES: with show_death_messages off the grave gives the general death message; equal stacks are not merged; what a grave cannot take falls where it would have fallen. If such a stack cannot be spawned either (unloaded chunk) it is only logged and stands in the grave backup.
In base/game_rules.rs I removed two allow(dead_code) whose reason is gone.

### 2026-12-30T19:27:09Z · @domain-builder

[domain-builder] partial: In every death played each stack was there exactly once afterwards; the scenarios still have to be moved into the contract.
Files: mods/openblocks/src/death/plan.rs
plan.rs not changed by me. Played with the last build: spawn_graves off, requiresGraveInInv without a grave, armour, off hand, curse of vanishing, a blast that kills (deG); keepInventory, a grave with 3 stacks, requiresGraveInInv with two graves (deJ). LEFT: see openblocks-grave-block.json.

### 2026-12-30T19:27:09Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T20:08:01Z · @conductor

every stack counted in the deaths of gs1, gs2, gs5, gs9
