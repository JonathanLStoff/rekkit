---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:block_entities-sensor-hooks
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-sensor-controller', '@ccsensors-scaffold-mod', '@ccsensors-channel-list', '@ccsensors-contracts-blocks', '@ccsensors-contracts-b']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Remote sensor block entity: container, sides, saving

The block entity on the mod_api container: two one-card slots at (36, 186) and (10, 186), the hotbar at (48, 220), no main inventory, no shift-click; slot rules on the screen, on hoppers and on `/item` alike. A changed slot (also by a hopper or a command) updates state, network and the block's `channel` and `module` states. Leaves the network when unloaded or removed, joins again on load. The menu closes when the block is gone or 8 blocks away. Placing, right-clicking with a card and drops are the blocks part's tickets; channel membership needs the network ticket of the `other` part. Done: these scenarios of the sensor's contract pass: both slot scenarios, the shift-click one and the hopper one.

Size: ~150k tokens.
Covers: remote_sensor
Read first: spec 2.2.1 Sensor state and slots, 8. Hazards, 9. Hooks needed
Java: ContainerComputerSensor#ContainerComputerSensor, SlotComputerSensor#a
Files: mods/ccsensors/hooks/src/sensor.rs, mods/ccsensors/hooks/src/lib.rs

## Comments

### 2026-12-30T02:03:01Z · @hook-engineer

[hook-engineer] partial: The remote sensor's block entity is wired: two one-card slots with one rule for screen, hoppers, pipes and /item, its saved data, its place on the channel list, channel/module block states, 8 block reach, no shift-click, and the screen's layout with its background. It needs content/data/ccsensors/horizon/menu/remote_sensor.json (outside this slice's paths) before the screen can open. Nothing was played in the game.
Files: mods/ccsensors/hooks/src/sensor.rs, mods/ccsensors/hooks/src/sensor_screen.rs, mods/ccsensors/hooks/src/lib.rs, mods/ccsensors/hooks/src/settings.rs
Saved in the block entity's own data: module, channel, probe (ints), name, owner, dimension (texts); stacks are the container's. For the next tickets: sensor::load(&nbt), sensor::save(&mut nbt, &sensor), sensor::card_of(&stack), sensor::spot(level, pos), settings::installed(mod), settings::module_enabled(number). The tick compares slots with the saved numbers and does sync, save, block states and join, so whoever writes a slot (blocks click ticket: Game::set_item_slot) need do nothing else; it takes effect on the next tick. sensor_screen::draw hides the 27 main inventory slots each frame with set_screen_slot (first use in our mods) and draws the picture only: title, lists, name box and keys are ccsensors-remote-sensor-2. can_place_item refuses a filled slot, as a ModContainer has no slot limit; a larger stack or a wrong item that got in is thrown out beside the block; a module card whose mod is gone stays. Cards scatter with the container when the block goes, so block_drops must not list them again. Removal with setblock/fill strict skips pre_remove_side_effects: that sensor stays on the list until the world closes, so readers must check the block is there. Checked: clippy clean, contract-check 0, check-mods OK, and once in a scratch copy that the engine refuses none of the registered parts. The four scenarios of the ticket are unplayed. agent-gate stops at clippy on unused functions in hooks/src/reading.rs, which another worker is filling; the domain tests before it pass. Run it from PowerShell: the Bash shell has no temp folder and links fail.

### 2026-12-30T02:05:14Z · @conductor

Closed by the lead: the partial's only blocker was the missing content file. Added content/data/ccsensors/horizon/menu/remote_sensor.json ({slots 2, data_slots 0}) and made hooks/src/lib.rs export reading; clippy -D warnings, check-mods and contract-check are clean with both workers' files together. Unplayed: slot, shift-click and hopper scenarios. The sensor's screen (title, lists, name box, keys) is the screen ticket's.
