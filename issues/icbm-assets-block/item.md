---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-5-extract
labels:
- asset
- mod:icbm
- step:5
---

# rustbm: assets for block glass_pressure_plate

## Description

## Comments

### 2026-12-28T10:15:10Z · @asset-smith

[asset-smith] partial: Sliced 21 missing rustbm textures (7 block _all, s_mine_side, 13 minecart icons) from the original sheets; 13 model-machine blocks still flagged because their models point at block/<name>_all, whose sheets are already in textures/entity.
Files: mods/icbm/asset-map.json, mods/icbm/content/assets/icbm/textures/block/{camouflage,flammable_spikes,glass_button,glass_pressure_plate,poison_spikes,spikes,sulfur_ore}_all.png, mods/icbm/content/assets/icbm/textures/block/s_mine_side.png, mods/icbm/content/assets/icbm/textures/item/{anvil,attractive,breaching,chemical,condensed,contagious,fragmentation,incendiary,rejuvenation,repulsive,shrapnel,sonic,thermobaric}_minecart.png
Sheets: blocks.png sprite N = 32px tile at column N%16, row N//16 (512px sheet); items.png sprite 135 used for all minecart icons per contract. Model sheets already under content/assets/icbm/textures/entity and byte-identical to the originals: cruise_launcher.png=CruiseLauncher.png, emp_tower.png=EMPTower.png, radar.png=Radar.png, missile_coordinator_off.png, launcher0/1/2.png=Launcher0/1/2.png (used by launcher_platform_t1-3, launcher_support_frame_t1-3, launcher_control_panel_t1-3). Still flagged: block/<name>_all for these 13 machines (cruise_launcher, emp_tower, launcher_control_panel_t1-3, launcher_platform_t1-3, launcher_support_frame_t1-3, missile_coordinator, radar_station); the content-author's models must reference textures/entity paths or block copies of the sheets, which is not mine to choose. radioactive_block: no contract file in planning/mods/icbm.contract, so no sprite index; needs spec-writer. Existing pngs were not overwritten. No apply target exists in make help; slices were applied with PIL from assets/extracted/icbm/icbm/textures/. check-mods passes.
