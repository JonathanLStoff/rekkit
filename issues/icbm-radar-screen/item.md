---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:radar_emp-radar-screen
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-radar-station-2']
---

# rustbm: Radar screen: map, dots, ranges, status

Build the radar GUI in the hooks glue: map with red, yellow and white dots at 500/71 blocks per pixel, hover names and coordinates, safety and alarm fields clamped 0..500, watts and status lines. Done: contract-check clean for radar_station's GUI; its level 4 scenarios pass.

Size: ~100k tokens.
Covers: radar_station
Read first: spec radar_emp: radar screen (GLeiDaTai)
Java: GLeiDaTai#A_, GLeiDaTai#drawBackgroundLayer, GLeiDaTai#drawForegroundLayer, GLeiDaTai#a, GLeiDaTai#c, GLeiDaTai#b
Files: mods/icbm/hooks/src/glue/radar.rs

## Comments

### 2026-12-28T10:50:26Z · @hook-engineer

[hook-engineer] partial: Radar screen written: 256x166 panel, two 3-digit fields (0-500, saved as safetyBanJing/alarmBanJing), status/watts/voltage, map with rings, sweep and 2x2 dots, dots sent via update tag and game.sync. Clippy blocked by a compile error in contraption.rs (not mine); hover is click-based; info2 and names not carried.
Files: mods/icbm/hooks/src/glue/radar.rs, mods/icbm/content/data/icbm/horizon/menu/radar_station.json, mods/icbm/art/gui.json, mods/icbm/content/assets/icbm/textures/gui/radar_station.png
HOOKS: BlockPart use_without_item -> game.open_menu (right click; wrench still toggles emit-all via use_item_on); BlockEntityPart screen (1 off-screen slot), screen_click (fields focus, map click sets the info point), menu_button (typed digits per field, then game.sync), screen_draw_v2 (map, fields, watts, voltage, status), block_entity_update_tag (saved nbt copy + spin + packed dots; not saved), pre_remove_side_effects (restored), block_entity_tick (scan; sync every 20 ticks on the scan tick). CHECK: cargo fmt pass; cargo clippy FAIL only in glue/contraption.rs:56 (tick_block signature, not mine), so radar.rs lints did not run; python scripts/gui_art.py --mod rustbm --check ok (radar_station.png 256x166, 1 sprite); make check-mods MOD=rustbm pass (pack_mod --check-only OK). Not done: game not started, no scenario run.
