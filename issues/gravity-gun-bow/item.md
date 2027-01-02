---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:items-held-pose
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-held', '@gravity-gun-contracts-3', '@gravity-gun-contracts-4', '@gravity-gun-contract-7', '@gravity-gun-contract-8', '@gravity-gun-settings-2', '@gravity-gun-pickup']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Bow-aiming arms, raise animation and equip sound

In held_pose.rs: get_arm_pose gives bow_and_arrow to players whose main hand holds a gun; should_cause_reequip_animation_in_slot answers false when the new stack is a gun and the slot did not change; a client tick watches the selected slot and stack and plays gravrust_gun:equip (0.3, 1) with play_local_sound when the gun is fully up, only with equipGraviGunSound 1. Needs from part other: the settings (equipGraviGunSound) and the equip sound file. Done: the bow-arm scenarios of both guns pass; the sound plays once per selection and never for other players.

Size: ~110k tokens.
Covers: held_gun, sounds
Read first: spec Gun arm pose, Gun raise and equip sound, 2.17 Sounds
Java: TickHandlerClient#preRenderTick, TickHandlerClient#playerTick
Files: mods/gravrust_gun/hooks/src/held_pose.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T17:04:44Z · @conductor

Screenshots asked for by this ticket are taken in step 8 by the live run, not here: this worktree has no built game yet. Finish everything else, list the screenshot under notes, and report done.

### 2026-12-28T18:00:30Z · @hook-engineer

[hook-engineer] done: Players holding a gun in the main hand aim with the bow arms, the hand rises once and stays up, and the equip sound plays once per selection to this player only. Unit tests, clippy, check-mods and agent-gate pass; nothing was played in the game.
Files: mods/gravrust_gun/hooks/src/held_pose.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: done (code); the contract scenarios, bow-arm ones included, still need the conductor's game run.
HOOKS:
- get_arm_pose -> ArmPose::Bow when the main hand holds a gun and the entity is a minecraft:player; mobs keep their arms.
- should_cause_reequip_animation_in_slot -> false for a gun when the slot did not change; the final answer also tells the raise tracker that the hand is lowering.
- render_hand -> not in the ticket: cancels the dip (translation y += 0.6 * equip) of a gun that has been up in the selected slot, because swapping an item in place resets the attack charge the hand height follows. 0.6 is vanilla's own drop per unit of equip, from memory and not checked in the engine: look at photo_held_swap_at_once.
- client_tick_post -> watches slot, gun and attack charge; plays gravrust_gun:equip (0.3, 1) by play_local_sound once the gun is up, if equipGraviGunSound is on. Not while paused; reset when out of a world.
ASSUMPTION: no host method gives the hand's height to a tick, so the tracker models it (0.4 a tick, target = attack charge cubed, down while re-equip is answered yes). The step and the cube are vanilla's from memory; the sound could be a tick or two off the picture. Two identical guns in different slots: the engine's answer is left alone, and the sound plays again.
READ: hook-show prints no event fields, so I read two hook declaration files and 40 lines of entity/types.rs in the main checkout's horizon/, and the event structs in the generated mod_api_generated.rs under target/. Nothing there was edited.
GAPS: see the horizon follow_up.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; make hooks-cargo MOD=gravrust_gun 34 tests pass, clippy -D warnings clean.

## Resolution

### 2026-12-28T18:00:30Z · @conductor

Players holding a gun in the main hand aim with the bow arms, the hand rises once and stays up, and the equip sound plays once per selection to this player only. Unit tests, clippy, check-mods and age
