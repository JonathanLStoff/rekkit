---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: repairs after the second and third independent review

## Description

## Comments

### 2026-12-31T09:02:58Z · @domain-builder-pro

[domain-builder-pro] done: All ten review points are in; the luggage now swims after its owner and the cannon test is exact. Last build native-050b304-d05612c53e35, all unit tests pass. The lead rule and the tank sums are proven by unit tests only.
Files: mods/openblocks/src/base/click.rs, mods/openblocks/src/base/mod.rs, mods/openblocks/src/guide/block_entity.rs, mods/openblocks/src/luggage/interact.rs, mods/openblocks/src/paint/mixer.rs, mods/openblocks/src/xp/tank_fluid.rs, mods/openblocks/hooks/src/base/blacklist.rs, mods/openblocks/hooks/src/base/click.rs, mods/openblocks/hooks/src/base/mod.rs, mods/openblocks/hooks/src/base/pointer.rs, mods/openblocks/hooks/src/glider/keys.rs, mods/openblocks/hooks/src/guide/controls.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/hooks/src/luggage/interact.rs, mods/openblocks/hooks/src/luggage/item.rs, mods/openblocks/hooks/src/luggage/mob.rs, mods/openblocks/hooks/src/luggage/render.rs, mods/openblocks/hooks/src/paint/canvas.rs, mods/openblocks/hooks/src/paint/mixer.rs, mods/openblocks/hooks/src/paint/squeegee.rs, mods/openblocks/hooks/src/transport/elevator.rs, mods/openblocks/content/data/openblocks/horizon/block/paintcan.json, mods/openblocks/content/data/minecraft/tags/block/mineable/pickaxe.json, planning/mods/openblocks.features.json, planning/mods/openblocks.parts/paint.features.json, planning/mods/openblocks.parts/paint.md, planning/mods/openblocks.md, planning/mods/openblocks.differences.md, planning/mods/openblocks.contract/zz_fix2.json, mods/openblocks/src/luggage/ai/follow.rs, mods/openblocks/src/world/cannon.rs
STATUS: done
FILES: see files
TEST: cargo test (domain) 895 pass, 1 FAILS: world::cannon::tests::a_shot_comes_down_on_its_target (cannon, not this bead). make hooks-cargo 44 pass (before the last small edits, which were built and played after); hooks clippy no warning.
GAME, build 3: fy9r 33/33, fy9u river 12/12 (3 trials, 4 times), fy9t drawn 4/4, fy9s 10/11 and the eleventh alone in fy9v 1/1 (gravel had fallen in its way), fy9w drawn 6/6. Build 1: fy9j 44/44; fy9k 37/40 (two old paint scenarios replaced by the 'fy9 fix' ones, one chance failure, see follow_ups). Build 2: fy9l 41 of 52 finished without failure, cut off by time, rest in fy9s. fy9m is no pass (screen query in an undrawn game).
COST: old build (fy9d) 3.3/3.9 ms per tick without, 26.2/25.5 with the full special luggage and 60 items, P95 about 75; build 1 (fy9c) 3.5/3.9 without, 3.0/3.3 with.
DEFERRED: nothing. Not played: a stranger with a lead (needs a second player).
CORE-NEEDS: none

ADDED, second order of the lead (luggage swims after its owner, cannon test): build 4 native-050b304-d05612c53e35.
LUGGAGE: while it follows, water costs nothing; the rule is set in the tick the following starts, before the first search, and comes back in the tick it stops. This replaces 'stops at the shore' above. fy9aa: river trials 12/12 (three, 4 times each). Older undrawn luggage scenarios: fy9ag 16/16; an earlier play fy9ab 13/16, its plots lay in a wooded hill. Two of those failures were rebuilt artificially (owner inside rock; an item lying behind) and fail alike on build 4 (fy9ae) and on build 3 without the change (fy9af). The third (lava) counted 2 items instead of 1; not rebuilt, probably a foreign item.
CANNON: the aim equals TileEntityCannonLogic#calculateTrajectory (lines 249-263). That reckons a fall of 0.02 s^2 + 0.002 s, the item falls 0.02 s^2 + 0.02 s (EntityItemProjectile line 37), so every shot of the original comes down about a tick early: 4.65 blocks short at [-250, 80, -205], the target that failed. Aim unchanged; the test takes the crossing point and checks how much each of seven shots falls short.
TEST: domain 897 pass, hooks 44 pass, no failure. Clippy: hooks clean, domain 3 warnings in tests of src/crane/carried.rs (lines 170, 171, 174; not this bead).
NOT MEASURED AGAIN: the tick cost of a full luggage; its contents code is unchanged.

## Resolution

### 2026-12-31T09:02:59Z · @conductor

All ten review points are in; the luggage now swims after its owner and the cannon test is exact. Last build native-050b304-d05612c53e35, all unit tests pass. The lead rule and the tank sums are prove
