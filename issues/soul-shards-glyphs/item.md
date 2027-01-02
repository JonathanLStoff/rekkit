---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:blocks-forge-glyphs
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-2', '@soul-shards-contracts-5', '@soul-shards-contracts-3', '@soul-shards-contracts-6', '@soul-shards-hooks', '@soul-shards-soul-10', '@soul-shards-soul-11', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Glyphs from soul crystals to the soul forge

block_animate_tick for oxidized_shards:soul_forge: the 16 columns of the ring, 1 in 10 each, a minecraft:enchant particle for each soul crystal with air between. Return at once for any other block, the hook is asked up to 1,334 times a tick. Put the choice of columns, the midpoint and the speed in a pure function with unit tests (the ring has 16 columns, no midpoint is the forge itself, a blocked lower cell ends the column). Declarations: make hook-show NAME=block_animate_tick, add_particle. Done: the unit tests pass; a harness screenshot of a forge with crystals two blocks away shows glyphs.

Size: ~60k tokens.
Covers: soul_forge, soul_crystal
Read first: spec Soul forge glyphs
Java: BlockSoulForge:107-137
Files: mods/oxidized_shards/hooks/src/forge_glyphs.rs

## Comments

### 2026-12-28T17:15:46Z · @hook-engineer

[hook-engineer] partial: The soul forge glyph hook is written, its 7 unit tests pass and settings.rs is formatted. Still open: agent-gate fails on the formatting of spawned_mobs.rs (outside this ticket), and the harness screenshot has not been taken.
Files: mods/oxidized_shards/hooks/src/forge_glyphs.rs, mods/oxidized_shards/hooks/src/settings.rs
STATUS: the code is complete; two done conditions are open (below).
HOOKS: block_animate_tick -> returns unless the picked state is oxidized_shards:soul_forge, then submits a minecraft:enchant particle for each soul crystal on the 16-column ring with air between. The choice of columns, midpoint and speed is the pure function `glyphs` (with `columns` and `midpoint`).
GAPS: none.
CHECK: make check-mods MOD=oxidized_shards pass. make hooks-cargo MOD=oxidized_shards: 19 tests pass, 7 of them for the glyphs. make agent-gate MOD=oxidized_shards FAIL: it stops at `fmt --check` on hooks/src/spawned_mobs.rs:85 (is_cage_made), so the gate's later steps have not run. Clippy with -D warnings also fails, on unused code in spawned_mobs.rs only; it reports nothing in forge_glyphs.rs or settings.rs.
NOT VERIFIED: the hook has not been seen running in the game. The ticket's screenshot of a forge with crystals two blocks away needs the conductor's build.
settings.rs: rustfmt only, no other change.

### 2026-12-28T17:16:18Z · @conductor

Done as far as it can be: hook written, 7 unit tests pass, settings.rs formatted. The gate failures are in spawned_mobs.rs and go to a ticket of their own. The screenshot of the glyphs is part of soul-shards-play (step 8).

### 2026-12-28T17:17:41Z · @hook-engineer

[hook-engineer] partial: Forge glyphs are written, wired and unit tested; settings.rs is formatted. Not met: agent-gate fails in clippy on unused code in spawned_mobs.rs, and the harness screenshot has not been taken (the conductor runs the game).
Files: mods/oxidized_shards/hooks/src/forge_glyphs.rs, mods/oxidized_shards/hooks/src/settings.rs, mods/oxidized_shards/hooks/src/spawned_mobs.rs
STATUS: partial. No code is left to write for the glyphs themselves.
HOOKS: block_animate_tick -> forge_glyphs::block_animate_tick: returns at once unless the block is oxidized_shards:soul_forge; rolls each of the 16 ring columns 1 in 10 and adds a minecraft:enchant particle for each soul crystal with air between. Pure function glyphs() holds the columns, midpoint and speed. It has not been seen running in the game.
GAPS: none.
CHECK: make check-mods MOD=oxidized_shards pass. make agent-gate MOD=oxidized_shards FAIL: fmt passes now, clippy -D warnings gives 11 dead-code errors in the lib, all in spawned_mobs.rs, none in forge_glyphs.rs or settings.rs. Gate steps after clippy, if any, have not run. Unit tests run directly (scripts/hooks_cargo.py oxidized_shards test): 19 passed, 7 of them for the glyphs.
OUTSIDE THE TICKET'S FILE LIST: ran rustfmt on spawned_mobs.rs (one expression joined onto one line, no change in behaviour) because the gate named it. The ticket said settings.rs was the only formatting the gate refused; it was not.
hooks/Cargo.lock also differs in the worktree (oxidized_shards 0.1.2 -> 0.1.3); I did not edit it by hand, and it matches the mod's version.
TO CLOSE: take the harness screenshot of a forge with soul crystals two blocks away and air between, and settle the clippy failure.

### 2026-12-28T17:17:42Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
