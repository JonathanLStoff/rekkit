---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:1
closed: 2026-12-28
closed_by: conductor
---

# rustbm spec slice: launchers

Part mode on the slice launchers: files in target/fleet/parts/icbm_slices/launchers.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:10:34Z · @spec-writer

[spec-writer] done: Launchers slice written: platform (3 tiers, 3x3 multiblock), support frame (3 tiers), control panel (3 tiers), cruise launcher, shared machine block and item, launcher registry, computer peripheral, screens.
Files: planning/mods/icbm.parts/launchers.md, planning/mods/icbm.parts/launchers.features.json, planning/mods/icbm.tickets/launchers.json
Counts: 11 blocks (launcher_platform_t1..t3, launcher_support_frame_t1..t3, launcher_control_panel_t1..t3, cruise_launcher, machine), 1 item (machine_item, 13 damages), 1 multiblock (launcher_platform_multiblock), 2 features (launcher_registry, launcher_computer_peripheral), 0 entities; 15 tickets (8 contract tickets of test-smith step 2: a/b for platform, frame, panel, cruise+machine; 7 code tickets step 3), about 1310k tokens. Ids not in the decided list: machine, machine_item, launcher_platform_multiblock (chosen by me, conductor may rename). Depends on other slices: contraption-disrupter-logic (frequency.rs; cruise, registry are after it); the missiles slice ticket for EDaoDan spawn, faShe and shiBaoHu (key unknown, not named in any ticket); carriers-registry not needed. Radar/EMP/coordinator (metadata 3, 4, 6) only named in the machine block, owned by radar_emp. Unread: GUI sizes (xSize/ySize set in base constructors, not read), ZhuYao.DAO_DAN_ZUI_YUAN value, ZhuYaoZhaPin.shiBaoHu body, TFaSheQi.canAttachToSide/attach/detach bodies, IBJiQi getters (a(int), b(int), d(ItemStack), a(), getTextureFile), BJiQi drop quantity beyond a(Random), TIC2Storable voltage default for the cruise, TFaSheDi and cruise lack of ITier interface (cruise item is one damage). make fleet-tickets MOD=rustbm CHECK=1 reports 6 problems that are not this slice's: entity missile, entity turret_seat, features missile_flight, missile_launch, missile_protection, missile_chunk_loading (covered by the missiles slice). Did not run make fleet-inbox or spec-merge (as the slice brief says).

## Resolution

### 2026-12-28T08:10:34Z · @conductor

Launchers slice written: platform (3 tiers, 3x3 multiblock), support frame (3 tiers), control panel (3 tiers), cruise launcher, shared machine block and item, launcher registry, computer peripheral, s
