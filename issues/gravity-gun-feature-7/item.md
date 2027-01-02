---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- mod:gravrust_gun
- step:3
- subsystem
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: feature launch

## Description

## Resolution

### 2026-12-29T04:31:11Z · @conductor

All its scenarios played and passed in the live game (headless suite ggd of 2026-12-28, build native-050b304-2b5c4c02951a, 12 parts), after the click, level and crossing fixes.

### 2026-12-29T06:45:23Z · @conductor

The standing scenario passes again on build 025404d2c9c5 (run ggl1); the launch scenarios pass in suite ggj.

## Comments

### 2026-12-29T06:25:13Z · @hook-engineer

[hook-engineer] partial: In a frozen game a held block stands still again, so a player can stand on it: the newer 'bring' step was taking it out from under them. Not played yet.
Files: mods/gravrust_gun/hooks/src/held.rs, mods/gravrust_gun/hooks/src/hold.rs
STATUS: partial, needs the scenario replayed in a new build.
HOOKS: level_tick_post -> hold: a block that is only out of reach (over 3.5) is not brought to its holder while the tick rate is frozen (held::comes_along); one left far behind (over 10.5) by a teleport still is, frozen or not.
CAUSE (from the code and the scenario's coordinates, not seen live): solidity was never lost. The collidable declaration is unchanged and the engine's player collision reads it with or without a renderer. Commit 71d2f4d6 lowered the bring distance from 10.5 to 3.5; the scenario puts the holder about 5.8 from the hold point, and level_tick_post also runs in a frozen game.
HOLDER: not pushed or lifted by a block brought into them: the engine's collision ignores a box that already overlaps, and it has no push from declared entities. As in the original, they can still land on it by jumping.
GAPS: none.
CHECK: 112 unit tests pass; agent-gate pass; check-mods pass (v0.1.17, version bump made by the checks).
BY HAND: replay 'a player stands on a block in flight'; then the scenarios for held blocks that keep up and for /tp of the holder.

## Reopen Notes — 2026-12-29

_Add rationale for reopening here._
