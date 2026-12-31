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

# rustbm: Launcher control panel screen

## Description

## Comments

### 2026-12-28T11:20:11Z · @hook-engineer

[hook-engineer] done: Launcher control panel: right click opens a per-tier screen (X, Z; + detonation height and lock height at t2; + frequency at t3), typed values saved and synced, status/inaccuracy/voltage/energy drawn from the server's stored state.
Files: mods/icbm/hooks/src/glue/launcher.rs, mods/icbm/content/data/icbm/horizon/menu/launcher_control_panel_t1.json, mods/icbm/content/data/icbm/horizon/menu/launcher_control_panel_t2.json, mods/icbm/content/data/icbm/horizon/menu/launcher_control_panel_t3.json, mods/icbm/art/gui.json, mods/icbm/content/assets/icbm/textures/gui/launcher_control_panel.png
HOOKS: BlockPart use_without_item (Control) -> open() -> game.open_menu; BlockEntityPart screen (176x166, one off-screen dummy slot as emp_tower), screen_click (field focus), menu_button (field::split/edit into TARGET IntArray [x,y,z], LOCK, FREQUENCY key 'frequency'; game.sync), screen_draw_v2 (fields, labels, Status/Inaccuracy/Voltage/energy from saved keys). Control is now Control(Tier) so each tier knows its own field count. panel_tick: one added call show() that saves STATUS (code from rustbm::launcher::Status), ACCURACY (launcher::inaccuracy of the linked frame) when they change and syncs; the rest of the tick is unchanged. Clamps: X/Z 5 digits + minus, range +-99999; Y 2 digits 0..99 (spec gives no clamp); lock 2 digits 3..99; frequency 4 digits 0..9999. CHECK: cargo fmt ok; cargo clippy --all-targets -D warnings exit 0; python scripts/gui_art.py --mod rustbm --check ok (launcher_control_panel.png); make check-mods MOD=rustbm exit 0 (Validated rustbm v0.1.0). Game build not run (per brief). Not run: tests (per user rules).

### 2026-12-28T11:20:11Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).
