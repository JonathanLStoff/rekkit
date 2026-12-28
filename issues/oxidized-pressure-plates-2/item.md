---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: obsidian-pressure-plates
labels:
- step:4
- mod:oxidized_pressure_plates
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: click volume and pitch applied twice; moss carpet's map colour and instrument

Found by parity-critic (Check mode).

1. Blocker, hooks/src/plate.rs (CLICK, VOLUME, click, look and the tests of the click): `minecraft:block.stone_pressure_plate.click_on` already holds volume 0.3 and pitch 0.6 in vanilla's sounds.json, and `click_off` 0.3 and 0.5. The port multiplies them again (0.09; pitch 0.36 and 0.30, both clamped to 0.5, so press and release sound the same). The original plays raw random.click at 0.3 with 0.6 / 0.5.
   Fix: press plays `...click_on`, release `...click_off`, both at volume 1.0 and pitch 1.0; silent plates nothing. Change the tests to assert the event and 1.0 / 1.0. Horizon's own plates do the same: horizon/crates/horizon-world/src/level/redstone.rs:704-711.
2. Minor, the 8 files in content/data/oxidized_pressure_plates/horizon/block/: the moss_carpet template's map colour is inherited; the original's material is rock. Give them stone's map colour (the critic read `"map_color": 11` in the engine's MAP_COLORS: verify the key and value).
3. Minor, the same files: the template's note block instrument is inherited; a stone block gives the bass drum. The critic proposes `"instrument": "BASEDRUM"`: verify the key and value.

Done: `make hooks-cargo` test and clippy, `make check-mods COMPLETE=1` and `make contract-check` pass.

## Comments

### 2026-12-28T16:04:21Z · @hook-engineer

[hook-engineer] partial: Click, map colour and instrument are fixed in the files, but check-mods fails: scripts/pack_mod.py does not know the block property 'instrument', which the pinned engine accepts.
Files: mods/oxidized_pressure_plates/hooks/src/plate.rs, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/mossy_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/obsidian_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/shrouded_mossy_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/shrouded_obsidian_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/shrouded_silent_mossy_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/shrouded_silent_obsidian_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/silent_mossy_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/silent_obsidian_pressure_plate.json
STATUS: partial (blocked on the packer's property list; not my file)
HOOKS: look (end of server tick) -> press plays minecraft:block.stone_pressure_plate.click_on, release ...click_off, both at 1.0 / 1.0; silent plates nothing. The click test asserts event, volume and pitch.
MAP COLOUR: "map_color": 11. Key: horizon/crates/horizon-mod-package/src/content.rs:186 (Option<u8>), applied in horizon-client/src/mod_content.rs near 2337 as MAP_COLORS[v]; MAP_COLORS (horizon-items/src/blocks.rs:103) [11] = 7368816 = 0x707070, and horizon-client/src/game/blocks/maps/mod.rs:1949 uses 11 as the fallback for minecraft:stone.
INSTRUMENT: "instrument": "BASEDRUM". Key: horizon-mod-package/src/content.rs:205; name: same file :289; applied in horizon-client/src/mod_content.rs near 2521; engine test horizon-client/src/mod_content_tests.rs:724 uses the same key with an uppercase name. In the pinned commit 241c96ae1f (added by 2789ff2cef).
GAPS: none in horizon.
CHECK: make check-mods MOD=oxidized_pressure_plates COMPLETE=1 FAILS on the files as left: "unknown block properties ['instrument']". With only the instrument lines taken out temporarily, check-mods COMPLETE=1, contract-check and agent-gate passed; the lines were then put back. hooks-cargo test (7 passed), clippy and contract-check pass on the files as left. agent-gate was not run on the files as left.
SIDE EFFECT: during the check runs the tooling changed the mod's version 0.1.3 -> 0.1.4 (Cargo.toml, Cargo.lock, content/horizon-mod.toml) and the old mod name in hooks/Cargo.lock to the new one. Not edited by hand; left as they are.
Not tested in the game.

## Resolution

### 2026-12-28T16:07:03Z · @conductor

Fixed; the packer now knows instrument.
