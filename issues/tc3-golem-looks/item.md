---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-mob-harm']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the guardian's Players switch, dart goal, golem in its screen, dying firebat

# thaumrust_3: the guardian's Players switch, dart goal, golem in its screen, dying firebat

1. **Players switch.** `src/golems/state.rs:640` `flip_target` and the screen's button glue never ask for PvP. `EntityGolemWarrior:93-100` and the spec turn "players" on only when the server allows PvP. Add it (the rule in the domain crate, the server's setting from the glue).
2. **Dart Launcher.** `Shoot::can_continue` in `hooks/src/glue/entities/golems/darts.rs` goes on while its walk lasts, which holds back the melee goal when the foe is too near. In `AIDartAttack:40-42` the navigator it asks is one golems do not use, so the goal ends at once: `can_continue` is `can_use`.
3. **The golem drawn in its screen** follows the pointer. The Java draws a fixed pose, and a wood golem without the intelligence core hangs its head. Draw it the Java's way (read the draw method of the golem's GUI class); the spec's words "looking at the pointer" are wrong and the conductor corrects them.
4. **A dying firebat** falls over to the wrong side: `Look::submit` in `hooks/src/glue/entities/mobs/firebat.rs` needs `-tipped`, as `golems/render.rs` has. Check the wisp and the guardian for the same.

Acceptance: unit tests for 1 and 2; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue, mods/thaumrust_3/src/golems, mods/thaumrust_3/src/golem_screens.rs, mods/thaumrust_3/src/golem_screens_advanced.rs

## Comments

### 2026-12-28T21:58:23Z · @hook-engineer

[hook-engineer] done: Players switch follows the server's pvp rule, the dart goal ends when the foe is too near, golems stand in the original's fixed pose in their screens, a dying firebat falls to the right side. Tests and gate pass; the drawing has not been looked at in the game.
Files: mods/thaumrust_3/src/golems/state.rs, mods/thaumrust_3/src/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/darts.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/firebat.rs
STATUS: done
HOOKS:
1. MenuPart::menu_button_click (golem_screens.rs) reads the game rule minecraft:pvp and passes it to press / GolemState::flip_target: Players goes on only with PvP, and off always. The click still sounds when refused (ContainerGolemIron:28-45). Saved or /data-written Targets are taken without the check, as EntityGolemWarrior:118-120 does.
2. Goal::can_continue of Shoot is can_use. The unit test covers the distance rule (far_enough, 10 blocks squared), not can_continue itself, which needs an engine GoalContext.
3. MenuPart::menu_screen_draw of both golem screen files calls golems::render::in_screen. Pose from the drawGolem methods: body 30 degrees to the viewer's right, head 20/3 degrees yaw/pitch, a smart wood golem 17/3, a wood golem without the intelligence core -10/30. As in the Java the golem there is bare: no accessories, load, cracks, hurt tint, walk or arm motion. Its place is computed from the Java's viewport and matrices (model origin at 18.6, 35.4 in the panel, feet at about y 68). The engine draws screens without perspective, so the original's slight perspective is not reproduced. GuiEntityLook has one turn for body and head, so the head angle goes to our renderer through a thread local set around DrawContext::entity, which calls the renderer synchronously.
4. EntityRenderer::submit of the firebat uses -tipped. The guardian shares golems/render.rs, which already had the minus. Our wisp renderer has no fall at all (billboards), so there is no sign to fix; its Java renderer was not read.
GAPS: the horizon follow_up below.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked pass in the domain crate (1026 unit tests) and in hooks (543). Not checked in a running game.

## Resolution

### 2026-12-28T21:58:23Z · @conductor

Players switch follows the server's pvp rule, the dart goal ends when the foe is too near, golems stand in the original's fixed pose in their screens, a dying firebat falls to the right side. Tests an
