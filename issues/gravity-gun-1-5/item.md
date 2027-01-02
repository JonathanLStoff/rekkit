---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun
labels:
- step:1
- mod:gravrust_gun
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: 1 Spec, part other

## Description

## Comments

### 2026-12-28T15:29:41Z · @spec-writer

[spec-writer] done: Part other written: 13 features (one new, launch_kick), 22 tickets; the check over all 49 tickets is clean. The fuel text of the entities part is wrong and must be corrected before its tickets run.
Files: planning/mods/gravrust_gun.parts/other.md, planning/mods/gravrust_gun.parts/other.features.json, planning/mods/gravrust_gun.tickets/other.json, planning/mods/gravrust_gun.md, planning/mods/gravrust_gun.features.json
SPEC: planning/mods/gravrust_gun.md
TICKETS: 22 tickets, 2230k tokens (8 of them contracts); depend on entities-*, items-guns-content, items-held-clicks, items-held-pose, items-model-choice, items-fancy-textures, blocks-look.
COUNTS over all parts (registered / outlined): items 1 with 2 variants / 2; blocks 0 / 0 (none); entities 1 / 1; block entities 0 / 0 (none, registerTileEntity has no caller); recipes 2 / 2; smelting none; generators none; GUIs and containers none; commands none; key bindings of its own none; keys read 2 / 2; packets 4 / 4 (1 ported); config keys 18 / 18 (itemId not ported); sounds 5 / 5; textures 7 / 7; models 2 / 2 (19 and 57 boxes); renderers 2 / 2; tick handlers 2 / 2; events 3 / 3; player and connection handlers 4 / 4; IMC messages 2 / 2; API methods 2 / 2.
isLookingAtMoon: only its definition, no caller.
FOUND: the launch kick (renderArmPitch - 100 on the attack press), in no earlier part.
ORDER of lib.rs: entities-wiring, items-held-clicks, other-settings, items-held-pose, items-model-choice, blocks-look, other-hold, other-keys, other-launch-kick, other-pull, other-thrown, other-lightning, other-zombies, other-dimensions, other-spiders. asset-map.json: items-sprites, items-fancy-textures, other-sounds, other-sound-fail; no cycle.
DECIDED here, for you to confirm: a pull ends when a screen opens; lightning also changes a gun in the off hand; the spiders use the server's date; the holder and held packets are not ported; bad settings fall back to the default.
MIRROR: false for every box, because the constructors set it after the box is made; that it then has no effect is from knowledge of 1.4.7.
TEXT TO CORRECT, not this part's: 'no shadow' in spec 2.10 and in the entities part (Block in flight entity); the original has radius 0.5.
HOOKS: key_mapping_pre, typed payloads, client_tick_post, render_hand, server_tick, entity_tick_pre, entity_tick_listened, entity_struck_by_lightning, entity_travel_to_dimension, player_changed_dimension, player_logged_out, server_stopping, register_configs, config_loading, config_reloading, play_sound.
CORE: none. OPEN: 0 (the decisions above).
MISTAKE, cleaned up: I ran C:/Users/Taylor/AppData/Local/Temp/gen.py, another session's script, thinking it was mine. It wrote planning/mods/obsidian_pressure_plates.contract/ (6 files) into this worktree; the folder was new and untracked, and I removed those six files and it. gen.py itself is unchanged. I also wrote my own m.py in that same folder without looking first, and later moved it out: if another session had an m.py there, it is lost.

## Resolution

### 2026-12-28T15:29:41Z · @conductor

Part other written: 13 features (one new, launch_kick), 22 tickets; the check over all 49 tickets is clean. The fuel text of the entities part is wrong and must be corrected before its tickets run.
