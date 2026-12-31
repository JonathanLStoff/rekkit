---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:launchers-platform
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-shared-machine', '@icbm-contracts-launchers', '@icbm-contracts-launchers-2']
---

# rustbm: Launcher platform: 3x3 multiblock, missile slot, launch

Build the platform for three tiers: the 7-cell multiblock, one missile slot (ItDaoDan or ItTeBieDaoDan), the missile sync, range by tier (min 10, far limit by tier), launchMissile with the frame's inaccuracy. The flight itself is the missiles slice; call its spawn API only. Done: make contract-check clean for launcher_platform_t1..t3; levels 1, 3 and 5 pass.

Size: ~180k tokens.
Covers: launcher_platform_t1, launcher_platform_t2, launcher_platform_t3
Read first: spec ### Launchers: platform
Java: TFaSheDi#g, TFaSheDi#setMissile, TFaSheDi#launchMissile, TFaSheDi#shiTaiYuan, TFaSheDi#onCreate, TFaSheDi#onDestroy
Files: mods/icbm/src/launcher.rs, mods/icbm/hooks/src/glue/launcher.rs

## Comments

### 2026-12-28T10:25:05Z · @hook-engineer

[hook-engineer] partial: Launcher glue written (platform, control panel, cruise launcher, pad_at, claim); check not green. The coordinator's review follow-up was not started: the token budget ran out first.
Files: mods/icbm/hooks/src/glue/launcher.rs
HOOKS: launcher_platform_t1..t3: BlockPart use_item_on/use_without_item (insert and take a missile by hand), BlockEntityPart block_entity_tick (builds 6 filler cells once, then missile sync via super::missile::wait_on_pad and remove). launcher_control_panel_t1..t3 (joins capacity per tier): block_entity_tick links an adjacent platform, rising redstone (native_neighbor_signal) launches when Panel::can_launch, aim via aim_spread with frame inaccuracy, super::missile::launch with lock_height. cruise_launcher: use_item_on/use_without_item with cruise_fits, sync with cruise_payload, rising redstone launches with missile::CLIMB. pad_at(&Game, pos) -> Pad and claim(&mut Game, cell, id) are pub(super). CHECK: make check-mods MOD=rustbm not run. cargo fmt ran. Last clippy: only glue/machine.rs:133 E0502 (not mine) and a missing missile::claim (since added, not re-verified).

COORDINATOR REVIEW, NOT DONE (all open): (1) item ids: MISSILE_ITEM rustbm:missile and SPECIAL_ITEM rustbm:special_missile are wrong; use missile.rs item_key and a new item_of(id) inverse (pub(super)), per-kind item ids rustbm:<kind>_missile. (2) wait_on_pad(game, missile: Missile) -> Option<u32>; drop the separate spawn point. (3) pre_remove_side_effects for the platform: drop the held missile only if the engine does not already drop Items; queue filler cells via machine::clear_later (radar worker); missile display removal via pad_at Pad::Gone, check the pure flight so the item is not dropped twice. (4) placement: refuse when the 6 cells are not air, per planning/mods/icbm.parts/launchers.md lines 7-35; do not overwrite blocks. (5) cruise targets: per-dimension list written by cruise_tick and read by pad_at. (6) missile.rs Scene::stuff: match the original's EDaoDan collision check, not 'not air/water/lava'. (7) missile.rs lints: collapsible if at :250, needless deref at :274.

NOT DONE also: break handling in the cell, cruise battery charge, cruise aim easing, tier and facing as flat save keys (tier from block id, facing from block state), shiBaoHu protection (shortcut comment), setting cells on placement (done on first tick). Corrections for target/fleet/inbox/icbm-missile-entity.json item line not made.
