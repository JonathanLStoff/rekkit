---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:death-grave-search
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-grave-block', '@openblocks-config-table']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: grave place search: pure Rust with unit tests

Build src/death/search.rs as pure Rust (no engine call): the checker is a trait the hook implements, with the polite test (loaded, mineable by the player, air or replaceable) and the brutal test (loaded, mineable, hardness 0 or more, no tile entity). The start Y is clamped to the settings minGraveY..maxGraveY (6..249 in the original; the port's defaults -58..313). The cube has half-size graveSpawnRange / 2 (integer division; default 5, 11 x 11 x 11 = 1331 cells), cells above or below the band are skipped, and the cells are ordered by |dx|+|dy|+|dz| ascending, then by the largest of |dx|, |dy|, |dz| first. The polite pass runs first; the brutal pass only when destructiveGraves is on and the polite pass found nothing. The function returns the first cell that passes, or none. Unit tests: the order of the default cube (the start first, then the six neighbours); the clamp for a death below the bottom limit and above the top limit (no cell below the bottom limit is ever chosen); graveSpawnRange 0 or 1 (half-size 0: the start only); brutal not run when destructiveGraves is off; bedrock (hardness -1) excluded from brutal; a tile entity cell excluded from brutal; liquids and plants accepted by polite only as the checker says. Done: unit tests pass.

Size: ~90k tokens.
Covers: grave_search
Read first: spec Grave placement: the search for a place, Placement at the place (`trySpawnGrave`, `tryPlaceGrave`, `backupGrave`; line 311-379)
Java: PlayerDeathHandler#findLocation, PlayerDeathHandler#POLITE, PlayerDeathHandler#BRUTAL
Files: mods/openblocks/src/death/search.rs

## Comments

### 2026-12-30T18:04:15Z · @domain-builder

[domain-builder] partial: Search for a place and the decision whether there is a grave: written, unit tests pass, not proven in the game.
Files: mods/openblocks/src/death/search.rs, mods/openblocks/src/death/plan.rs, mods/openblocks/src/death/mod.rs
TEST: cargo test of the domain crate pass (554); domain clippy printed no warning; make contract-check NOT run. The only game run (dth1) ended with exit 1 without a scenario result, cause not looked into (token budget).
DIFFERENCES from the original: the height limits are also cut to the level's own height, so a death in the End or the nether gets a grave near its bottom; half of the search cube is at most 32; the API's DROP/DELETE is not ported; when the needed grave item is missing the things drop (the original deleted them, the outline settles this).
LEFT: play the scenarios for the place (destructive pass, below the bottom limit, no place found, stone cell, over air).

### 2026-12-30T19:27:28Z · @domain-builder

[domain-builder] partial: The search for the place of a grave works in every death played; its scenarios still have to be moved into the contract.
Files: mods/openblocks/src/death/search.rs
search.rs not changed by me. Played with the last build (native-050b304-900a5dd47de0): two deaths at one place, lava, water, all stone, the destructive pass, cave air (deG); below the bottom limit, a stone cell, over air (deJ). LEFT: see openblocks-grave-block.json (moving the scenarios, deleting zz_death.json).

### 2026-12-30T19:27:28Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T20:08:00Z · @conductor

unit tests; cave, Nether, lava, no-place and stone-cell deaths pass (gs1, gs5, gs9)
