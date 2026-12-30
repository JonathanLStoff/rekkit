---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:block_entities-controller-hooks
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-remote-sensor', '@ccsensors-scaffold-mod', '@ccsensors-contracts-blocks', '@ccsensors-contracts-b', '@ccsensors-contract-controller', '@ccsensors-second-contract']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Sensor controller block entity: container, buttons, owner

As the sensor's: one slot at (10, 186), blank or encoded transmitter card. New, Encode, Decode and SetOwner as menu buttons handled on the server, each checked against the state that shows the button, SetOwner also against the owner. A card put in the slot by hand changes no channel. Sends channel, owner and sensor names to whoever has the screen open. Channel membership needs the network ticket of the `other` part. Done: the contract's slot, New, Decode, Encode and hopper scenarios pass (the button ones once the screen ticket has drawn them).

Size: ~160k tokens.
Covers: sensor_controller, packets
Read first: spec 2.3.1 Controller state, slot and channel, 2.13.1 What the port must send
Java: ContainerSensorController#ContainerSensorController, SlotComputerTransmitter#a, TileEntitySensorController#encodeTransmitter, TileEntitySensorController#newChannel, TileEntitySensorController#onDataPacket
Files: mods/ccsensors/hooks/src/controller.rs, mods/ccsensors/hooks/src/lib.rs

## Comments

### 2026-12-30T02:13:05Z · @hook-engineer

[hook-engineer] done: Sensor controller block entity: one transmitter card slot, New/Decode/Encode/SetOwner checked on the server, owner set on placing, channel joined on load and left on unload or removal, menu closes beyond 8 blocks. Helpers shared with the sensor live in sensor.rs and sensor_screen.rs. Clippy clean; contract-check and check-mods pass; a temporary registration fixture was accepted. Nothing was played in a game and agent-gate was not run.
Files: mods/ccsensors/hooks/src/controller.rs, mods/ccsensors/hooks/src/controller_screen.rs, mods/ccsensors/hooks/src/sensor.rs, mods/ccsensors/hooks/src/sensor_screen.rs, mods/ccsensors/hooks/src/lib.rs, mods/ccsensors/content/data/ccsensors/horizon/menu/sensor_controller.json
Saved data: channel, owner, dimension, sensor_names (JSON text, machine::get::<Vec<String>>, renewed every 10 ticks and on a channel change). Menu data slots: 0 button id shown (0 none, 1 New, 2 Decode, 3 Encode), 1 channel or 0, 2 card present, 3 owner known since the last load. Button 4 is SetOwner. SCREEN ticket: pages and buttons are not drawn; SetOwner's look (live only for the owner, once per opening) is not done: read the owner from the block entity in screen_draw_v2, as screen_click gets no position; the server already refuses other players. PERIPHERAL ticket: `controller::load(nbt, items, spot)` and `controller::members(game, channel) -> Vec<calls::Member>`; the attached block state is never set yet, nor are computers counted. CLICKS ticket: set_placed_by for the controller is done in controller.rs, and other block hooks for this block must be forwarded from the BlockPart impl there, since a second part is refused; for a card put in by a click save put_in_by_click's result with controller::save, and the next tick joins the channel and changes the look. SetOwner and Encode write Owner_<channel> only on a card that already has custom data (spec 4.2). Card tooltip Mode:Public not done: outside this brief.

## Resolution

### 2026-12-30T02:13:05Z · @conductor

Sensor controller block entity: one transmitter card slot, New/Decode/Encode/SetOwner checked on the server, owner set on placing, channel joined on load and left on unload or removal, menu closes bey
