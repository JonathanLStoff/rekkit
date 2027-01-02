---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:launchers-support-frame
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-launcher-platform', '@icbm-contracts-launchers', '@icbm-contracts-launchers-2']
---

# rustbm: Launcher support frame: inaccuracy and multiblock cells

Build the support frame for three tiers: 3-tall placement with ground under it, two cells above, inaccuracy 15/7/0, clear its cells on break. No GUI. Done: make contract-check clean for launcher_support_frame_t1..t3; levels 1, 3 and 5 pass.

Size: ~100k tokens.
Covers: launcher_support_frame_t1, launcher_support_frame_t2, launcher_support_frame_t3
Read first: spec ### Launchers: support frame
Java: TFaSheJia#getInaccuracy, TFaSheJia#onCreate, TFaSheJia#onDestroy
Files: mods/icbm/src/launcher.rs, mods/icbm/hooks/src/glue/launcher.rs

## Comments

### 2026-12-28T10:32:59Z · @hook-engineer

[hook-engineer] partial: Review fixes 1 to 7 applied to rustbm launcher.rs and missile.rs; clippy -D warnings passes for mods/icbm/hooks. Point 4 is partial: a platform waits on taken cells instead of being refused.
Files: mods/icbm/hooks/src/glue/launcher.rs, mods/icbm/hooks/src/glue/missile.rs
CHECK: cargo fmt --manifest-path mods/icbm/hooks/Cargo.toml ok; cargo clippy --manifest-path mods/icbm/hooks/Cargo.toml --all-targets -- -D warnings exit 0 (run after the other workers' files compiled). Did not run make check-mods; did not start the game.
POINTS: 1 done: missile.rs item_key is pub(super), new item_of(id) is its inverse over Kind::ALL and the SPECIAL names; launcher.rs item_of(stack) uses it; MISSILE_ITEM/SPECIAL_ITEM removed. 2 done: wait_on_pad(game, missile: Missile); sync passes the Sync::Spawn missile. 3 done: PlatformBlock pre_remove_side_effects calls machine::clear_built(&event.entity.nbt, cells) with the filler cells saved at build (CELLS key, flat int array); build calls machine::set_home(nbt, dimension); nothing pushed to drops (engine drops the container, so slot 0 is not doubled). The waiting missile's display goes on its next tick once the base is air (Pad::Gone -> Fate::Gone); it is not dropped as an item. 4 partial: build() places the fillers only when every cell ends in air; otherwise the platform waits, places nothing and runs no sync. Not done: the original refuses the placement itself; no placement-refusal hook exists in horizon-mod-api (on_place runs after placement). 5 done: AIMS list (dimension, cell, target) written by cruise_tick via set_aim, read by pad_at via aim_of; no lock held across a host call. Entries are replaced per cell but not removed when the cruise launcher breaks. 6 done: Air::stuff uses level.block_state, states.is_air, level.fluid_state and states.is_solid_render (as blast.rs does), so plants and torches are Air. 7 done: collapsible if in remove() rewritten with let-else; needless deref in edit() removed. fire left alone.
