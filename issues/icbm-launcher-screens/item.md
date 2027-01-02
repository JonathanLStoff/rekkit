---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:launchers-screens
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-launcher-registry', '@icbm-launcher-platform', '@icbm-launcher-control', '@icbm-cruise-launcher']
---

# rustbm: Launcher screens: platform, control panel, cruise GUI

Build the three screens from the layout in the spec: platform slot and shift-click, control panel text fields by tier, cruise slots and shift-click, live status and energy text. Done: the three GUIs show the Java layout; make contract-check clean for the GUI slots of the covered ids; level 4 passes.

Size: ~170k tokens.
Covers: launcher_platform_t1, launcher_platform_t2, launcher_platform_t3, launcher_control_panel_t1, launcher_control_panel_t2, launcher_control_panel_t3, cruise_launcher
Read first: spec ### Launchers: screens
Java: GFaSheShiMuo#A_, GFaSheShiMuo#drawForegroundLayer, GXiaoFaSheQi#A_, GXiaoFaSheQi#c, CFaShiDi#b, CXiaoFaSheQi#b
Files: mods/icbm/src/launcher.rs, mods/icbm/hooks/src/glue/launcher.rs

## Comments

### 2026-12-28T10:47:15Z · @hook-engineer

[hook-engineer] partial: Launcher facing set on placement, platform and cruise screens with slot rules and shift-click routing, frames and coordinator get facing, cruise AIMS cleared on removal. Cruise battery and cruise/panel texts not done.
Files: mods/icbm/hooks/src/glue/launcher.rs, mods/icbm/content/data/icbm/horizon/menu/launcher_platform_t1.json, mods/icbm/content/data/icbm/horizon/menu/launcher_platform_t2.json, mods/icbm/content/data/icbm/horizon/menu/launcher_platform_t3.json, mods/icbm/content/data/icbm/horizon/menu/cruise_launcher.json, mods/icbm/art/gui.json, mods/icbm/content/assets/icbm/textures/gui/gui_launcher_platform.png, mods/icbm/content/assets/icbm/textures/gui/gui_cruise_launcher.png
HOOKS: block_entity_part Platform/Control/Cruise: set_placed_by -> set_facing (yaw index 0 south,1 west,2 north,3 east); block_part Oriented on launcher_support_frame_t1..3 and missile_coordinator: set_placed_by; menu_part Load on the 3 platform menus (slot 0 missile, 1 slot) and cruise menu (2 slots, slot 0 cruise_fits, slot 1 nothing); screen/screen_draw_v2 on Platform (slot 84,47) and Cruise (151,23 and 151,47), 176x166, inventory 8,84; use_without_item opens the menu (replaces empty-hand take); pre_remove_side_effects on Cruise removes its AIMS entry; cruise_tick stores home dimension once. Wrench: none, the original's onUseWrench does not rotate. CHECK: cargo fmt pass; clippy: the only error is src/glue/sentry/turret.rs:200 (not mine), launcher.rs clean; gui_art.py ran, --check ok for all 3 screens; make check-mods MOD=rustbm: [OK] Validated rustbm v0.1.0 (emp_tower menu error from earlier is gone). make contract-check not run. Game not started. NOT DONE: control panel screen (later ticket); cruise target fields (need glue/field.rs). Facing rule: I read the spec's round(yaw*4/360+0.5) as floor(yaw*4/360+0.5) (vanilla); a literal Math.round reading would shift by one index.
