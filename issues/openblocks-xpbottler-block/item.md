---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-xpbottler
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-xpbottler-data', '@openblocks-machines-side', '@openblocks-xpjuice-fluid']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xpbottler: block and block entity

Block BlockXPBottler and its entity: four directions, opaque cube with the five face textures; 2 slots (glass bottles only in slot 0, XP bottles out in slot 1); the 160 mB xpJuice tank. Server tick: fill 10 mB per tick from the XP faces (auto-drink); eject one bottle, extract one glass bottle (auto flags); 40-tick work while there is room, a glass bottle and a full tank; on completion the sound openblocks:bottler.signal (0.5, 0.8), one glass bottle is taken, the tank is emptied, one XP bottle is added. Saves the inventory, progress, tank, sides and flags. Done: L3 slot rules and L4 fill and 40-tick bottling scenarios pass; a save round-trip keeps them. Read the library's WorkerLogic in its one method to settle whether progress resets when the condition drops.

Size: ~140k tokens.
Covers: xpbottler
Read first: spec xpbottler
Java: BlockXPBottler, TileEntityXPBottler
Files: mods/openblocks/src/machines/xpbottler.rs, mods/openblocks/hooks/src/machines/xpbottler.rs

## Comments

### 2026-12-30T20:09:13Z · @domain-builder-pro

[domain-builder-pro] partial: INTERIM, work goes on: code and data written and compiled, nothing played in the game yet
Files: mods/openblocks/src/machines/xpbottler.rs, mods/openblocks/hooks/src/machines/xpbottler.rs
STATUS: partial. Interim report, written only because the first native build is still running; this agent replaces it when the scenarios have been played. TEST: cargo test (machines) passes, hooks compile, check-mods passes. No scenario of this bead has been seen to pass in the game.

### 2026-12-30T21:21:57Z · @domain-builder-pro

[domain-builder-pro] partial: The XP bottler works in the game; one corrected scenario still has to be played (token budget reached)
Files: mods/openblocks/src/machines/xpbottler.rs, mods/openblocks/hooks/src/machines/xpbottler.rs
STATUS: partial (token budget). TEST: cargo test machines passes (29), hooks clippy shows nothing for these files, check-mods passes. Run jjm5 on build 3 (native-050b304-bc1dd91089b0, machines source the same as the tree): placed in four directions, placed by a player, three glass bottles, output full at 64, auto extract, auto eject, chunk reload, recipe, and my trial of ten bottles across a chunk reload (1600 mB used, nothing lost) pass. Run jjm2 (build 1): game hopper above and below and a dropper reach the slots only through a chosen side. Run jjm4 (build 2): an empty bottler takes glass from a game hopper after its chunk was loaded again. LEFT: play 'one XP bottle after 40 ticks' as corrected in the follow_up. CORE-NEEDS: none.

### 2026-12-30T21:21:58Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:26Z · @conductor

Commit 7c26c0e0d. Bottling time, output, progress, conservation on break and chunk reload played in jl1 to jl3; code compared with TileEntityXPBottler.
