---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-keys
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-5', '@gravity-gun-contracts-6', '@gravity-gun-holding', '@gravity-gun-pick', '@gravity-gun-launch', '@gravity-gun-held']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Attack and use keys to the server

keys.rs: key_mapping_pre for key.attack and key.use turned into press and release edges, a one-byte typed payload to the server (shape: mods/computercraft/hooks/src/glue/net.rs), and its handler: 1 gun::try_launch, 2 hold's drop or gun::try_grab, 3 off the pulling list; 1 and 2 only with a gun in the sender's main hand, 3 always. A release is sent when a screen opens during a pull. Give the client side of the launch press a function the launch kick can hang on. Done: builds; the keys_and_packets, hold_and_drop, pick_up, targeting, launch and block scenarios pass.

Size: ~120k tokens.
Covers: keys_and_packets
Read first: spec Keys to actions, 2.2 Keys and packets
Java: MapPacketHandler#handleServerPacket
Files: mods/gravrust_gun/hooks/src/keys.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T18:23:31Z · @hook-engineer

[hook-engineer] done: Attack and use presses go to the server as a one-byte payload and launch, pick up, drop or stop the pull. It compiles and unit tests pass; the contract scenarios have not been played in the game yet.
Files: mods/gravrust_gun/hooks/src/keys.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: done, in-game scenarios NOT run (the conductor builds and starts the game): keys_and_packets, hold_and_drop, pick_up, targeting, launch and block still have to be played.
HOOKS: key_mapping_pre -> press/release edges of key.attack and key.use, never cancelled; client_tick_post -> keys::client_tick: with a screen open (current_screen) sends the release of a pull and takes over mapping_physical_down, so a key kept down through a screen is no new press; register -> payload gravrust_gun:key, whose handler does 1 try_launch, 2 hold::drop or try_grab, 3 off the pulling list (1 and 2 only with a gun in the sender's main hand, 3 always, other bytes ignored).
LAUNCH KICK: hang it on keys::launch_pressed(host), empty for now, called on each counted attack press before the send.
DIFFERS FROM THE JAVA: worldTick sends the release only with a gun in the main hand; here the release of any press that was sent is sent whatever is in the hand by then, so no pull is left on the list.
PULL: hold::after_holding is still empty, so key 2 at nothing only puts the player on the pulling list and nothing moves yet; the scenario 'opening the inventory during a pull ends the pull' says little until the pull is written.
GAPS: controller presses do not reach key_mapping_pre (follow_up).
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks-cargo clippy --all-targets -D warnings pass; hooks-cargo test 51 passed (5 new in keys.rs). hooks-cargo fmt --check fails only on held_model.rs, not touched here.

## Resolution

### 2026-12-28T18:23:31Z · @conductor

Attack and use presses go to the server as a one-byte payload and launch, pick up, drop or stop the pull. It compiles and unit tests pass; the contract scenarios have not been played in the game yet.
