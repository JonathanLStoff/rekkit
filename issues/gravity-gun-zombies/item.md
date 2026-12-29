---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-zombies
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-7', '@gravity-gun-contracts-8', '@gravity-gun-lightning', '@gravity-gun-holding', '@gravity-gun-pick', '@gravity-gun-launch']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Zombies use a gun they hold

zombies.rs: entity_tick_pre for zombies, husks, drowned, zombie villagers and zombified piglins with a gun in the main hand: the 0.008 chance, then 0.6 drop or gun::try_grab, 0.4 gun::try_launch; and turning to what it holds each tick. Leave the hook quickly for every other entity. Done: builds; a unit test for the choice from two random numbers; the zombie_gun scenarios pass.

Size: ~80k tokens.
Covers: zombie_gun
Read first: spec Zombies with a gun
Files: mods/gravrust_gun/hooks/src/zombies.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T19:08:19Z · @hook-engineer

[hook-engineer] done: Zombies, husks, drowned, zombie villagers and zombified piglins use the gun in their main hand and turn to what they hold. Builds, unit tests pass; the 5 zombie_gun scenarios have not been played yet (the conductor runs the game).
Files: mods/gravrust_gun/hooks/src/zombies.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: done; in-game scenarios still to be played by the conductor.
HOOKS: entity_tick_listened -> always listened (any zombie may hold a gun; before, only while something was held). entity_tick_pre -> zombies::entity_tick_pre first (returns at once for other kinds, never cancels), then hold's as before. Each tick 0.008 to act, then 0.6 drop or try_grab, 0.4 try_launch with the held gun's kind; drawn from the level's random. While holding: MobRef::look_at and EntityRef::set_body_yaw to the held thing.
CHOICES: it looks at the middle of the held thing's box, which is what hangs at the hold point; aiming at the eyes would lift it a little each tick. The head turns at the look control's own speed, not the original's 180/5 degrees a tick. By mob_look_at's doc the mob's own AI may replace the look. The scenarios' NoAI zombies should keep their look, as their text expects.
NOT CHECKED: the Java. assets/decompiled does not exist in this worktree, so make java-show failed for TickHandlerServer#worldTick and TickHandlerClient#worldTick; the numbers come from spec section 'Zombies with a gun' and the contract's texts.
VERSION: check-mods said v0.1.7 on its first run and v0.1.8 after agent-gate; I did not edit a version.
GAPS: none.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; the 3 zombies unit tests pass.

## Resolution

### 2026-12-28T19:08:19Z · @conductor

Zombies, husks, drowned, zombie villagers and zombified piglins use the gun in their main hand and turn to what they hold. Builds, unit tests pass; the 5 zombie_gun scenarios have not been played yet
