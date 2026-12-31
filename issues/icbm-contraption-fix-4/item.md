---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- mod:icbm
- role:hook-engineer
---

# rustbm: spikes, glass button, detector and camouflage faults seen in game

## Description

## Comments

### 2026-12-28T11:38:15Z · @hook-engineer

[hook-engineer] partial: Fixed the detector and glass button scenarios and the spike drop queue key; the detector's lamp is still blocked by its block template, and the spike mob and camouflage stack faults are not proven in code.
Files: mods/icbm/hooks/src/glue/contraption.rs, mods/icbm/gen_contracts_contraption.py, planning/mods/icbm.contract/ (contract files the generator writes: proximity_detector, glass_button, spikes set)
HOOKS: entity_inside -> contraption.rs Spikes::entity_inside: unchanged (Hurt, AddEffect poison, SetFireTicks run before ClearFreeze; flush_step drains run_before writes regardless of ClearFreeze being queued). use_item_on (camouflage.rs) unchanged. GAPS: see follow_ups. Fixes: (1) detector scenarios re-merge joules every 10 ticks (keep_powered), since detector::tick zeroes joules at each check (detector.rs:165); a single merge lasts one check. (2) glass button: the scenarios placed a wall-default oak_button and aimed at y .9; now a floor button (setblock rustbm:glass_button[face=floor,facing=north]) aimed at y .1 (the floor button is 2/16 tall). (3) spike drops: DROPS was keyed by event.dimension.key().to_string() but read by level.dimension_id(); now .key().id(), the same pair explosive.rs uses. Proven by reading code only. Unproven: no game run, build 11 does not have these Rust changes. Checks: cargo clippy clean; lint_scenarios shows only pre-existing inrustrialcraft_2 warnings; make check-mods MOD=rustbm pass; make contract-check exit 2 with 633 pre-existing problems, of which only 2 touch these blocks (camouflage and proximity_detector outline attributes with no test level, spec-writer). CHECK: make check-mods MOD=rustbm pass.
