---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards
labels:
- step:1
- mod:oxidized_shards
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: spec part blocks

## Description

## Comments

### 2026-12-28T15:16:48Z · @spec-writer

[spec-writer] done: Blocks part specified: 3 blocks registered, 3 outlined; 9 tickets, 580k tokens, including the two scaffold tickets the mod had none of.
Files: D:/Programming/rekkit/.claude/worktrees/soul-shards-7c1345/planning/mods/oxidized_shards.parts/blocks.md, D:/Programming/rekkit/.claude/worktrees/soul-shards-7c1345/planning/mods/oxidized_shards.parts/blocks.features.json, D:/Programming/rekkit/.claude/worktrees/soul-shards-7c1345/planning/mods/oxidized_shards.tickets/blocks.json
STATUS: done. SPEC: planning/mods/oxidized_shards.parts/blocks.md. TICKETS: 9, 580k.
COUNTS: blocks 3 registered (SoulShards#init 129-131), 3 outlined. BlockDiffuser and BlockInfuser are unregistered: left out. BRSoulTower and ModelSoulTower written up here.
CHECK: fleet-tickets CHECK=1 still fails on 2 lines, neither of this part: no ticket covers the features soul_stealer and settings (the other pass).
SIGNAL: the original reads the cage's signal in both places: BlockCage lines 28-35 (neighbour's change) and ItemShard line 65 (on filling, before mob and tier are set). cage::fill in hooks/src/cage.rs must read level_has_neighbor_signal and store it before it makes the next tick a wave. The items part is right, block_entities is wrong.
DROP: verified in BlockCage 41-61: only mobtype and mobname are written, so the special flag is lost; souls are 2^(tier+5).
SCAFFOLD: no part had one. blocks-scaffold, then blocks-wiring. They also create stub module files (4 domain, 9 hooks) that their files lists do NOT name, because of the 6 file limit: the checker cannot see that overlap, so the orders in the follow_ups matter.
CONTRACT FILES: none written here, the block_entities test tickets own them.
HOOKS: pre_remove_side_effects, block_animate_tick, add_particle, register_special_model_renderer, level_has_neighbor_signal. block_animate_tick and register_special_model_renderer are used by no mod yet. screen_draw is block entity part scoped.
CORE: nothing new.
NOT TESTED: port templates and shapes are from the Horizon docs and other mods, not run. From knowledge of 1.4.7, not our archives: explosion resistance 5, metal step sound, terrain cell 0 = grass top, inventory view of the forge's front.
TOOLING: java-outline takes no class name (use ARGS='--grep ...'); hook-find wants TEXT=; the horizon submodule is empty in this worktree, its docs were read from the main checkout; a git status inside a longer command refuses the whole command.
OPEN: 1 (the crystal's breaking particle: the original's grass top, kept, or crystal.png).

## Resolution

### 2026-12-28T15:16:48Z · @conductor

Blocks part specified: 3 blocks registered, 3 outlined; 9 tickets, 580k tokens, including the two scaffold tickets the mod had none of.
