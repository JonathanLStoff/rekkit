---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- mod:gravrust_gun
- step:3
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: engine proofs, live

Live, with the built game, once gravity-gun pick up, hold and launch exist: hold and move a boat, a minecart, an item frame and primed TNT (does entity_set_velocity take each?); hold and launch a fireball (does it stay, does it fly on along its new velocity?); look at a held pig, minecart and block entity on the client for jerky motion. Item frames are expected to fail: entity_teleport_to refuses wall-mounted entities. Each failure is a horizon: bug and a deferred line in the spec. Run by the conductor.

## Comments

### 2026-12-28T20:47:58Z · @hook-engineer

[hook-engineer] partial: The gun's presses now come from client_click_input and flying blocks are drawn from a map filled each client tick; checks and unit tests pass, nothing played in the game yet.
Files: mods/gravrust_gun/hooks/src/keys.rs, mods/gravrust_gun/hooks/src/held_gun.rs, mods/gravrust_gun/hooks/src/block_look.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: partial (live proofs are the conductor's)
HOOKS: client_click_input (held_repeat == false) -> keys reads the vanilla clicks and queues the codes, kicks on a launch, then held_gun zeroes them; client_tick_post -> sends the queue, a screen ends the pull, and block_look replaces its map of flying blocks (network id -> block key and properties); register_entity_renderers -> the renderer reads that map. key_mapping_pre and the render-state modifier are gone.
GAPS: the two horizon follow_ups.
CHECK: make check-mods pass; make agent-gate pass; unit tests run separately, pass.
ORDER: client_tick_post is documented to run after the window's tick, so a press is sent in the tick it was seen.
AFTER A SCREEN: the first click input after a screen only records what is down, so a new press in exactly that tick is ignored (as before).
UNPROVEN LIVE: (1) that level_entities_in on a client lists a mod-declared entity; its doc says 'the entities the server tracks' but does not name declared ones; (2) that EntityRef::id equals EntityRenderState.id; (3) that zeroing attack_down/use_down does not change the vanilla values the next tick reports.
TOGGLE OPTION: with vanilla's toggle for attack or use on, attack_down/use_down flip per click, so every second click reads as a release and not as a press. key_mapping_pre followed the physical key.
VERSION: the tooling moved the mod's version from 0.1.8 to 0.1.9 during the checks (Cargo.toml, both Cargo.lock, horizon-mod.toml); not edited by hand.

### 2026-12-28T20:49:06Z · @hook-engineer

[hook-engineer] partial: A click with the button not down now counts as a press and an instant release, so with vanilla's toggle option every click acts; gate and unit tests pass, not played in the game.
Files: mods/gravrust_gun/hooks/src/keys.rs
STATUS: partial (live proofs are the conductor's)
HOOKS: client_click_input (held_repeat == false) -> keys reads the vanilla clicks and queues the codes, kicks on a launch, then held_gun zeroes them; client_tick_post -> sends the queue, a screen ends the pull, and block_look replaces its map of flying blocks (network id -> block key and properties); register_entity_renderers -> the renderer reads that map. key_mapping_pre and the render-state modifier are gone.
GAPS: the two horizon follow_ups.
CHECK: make check-mods pass; make agent-gate pass; unit tests run separately, pass.
ORDER: client_tick_post is documented to run after the window's tick, so a press is sent in the tick it was seen.
AFTER A SCREEN: the first click input after a screen only records what is down, so a new press in exactly that tick is ignored (as before).
UNPROVEN LIVE: (1) that level_entities_in on a client lists a mod-declared entity; its doc says 'the entities the server tracks' but does not name declared ones; (2) that EntityRef::id equals EntityRenderState.id; (3) that zeroing attack_down/use_down does not change the vanilla values the next tick reports.
TOGGLE OPTION: every click acts now; a use that was down is released first (stop, grab or drop, stop). Unit test: with_the_toggle_option_every_click_acts.
SIDE EFFECT: attack or use bound to a keyboard key whose repeat click falls in the tick it is let go counts as one more press; the two cannot be told apart. Whether the engine queues repeats as clicks is not checked.
VERSION: the tooling moved the mod's version from 0.1.8 to 0.1.9 during the checks (Cargo.toml, both Cargo.lock, horizon-mod.toml); not edited by hand.

## Resolution

### 2026-12-29T05:24:38Z · @conductor

Proven live: boat, minecart, item frame, primed TNT and fireball are held, moved and launched (suite ggd). Held blocks are now shown by a block display, which the photo runs of the next build prove; steadiness to the eye is on the list for a person.
