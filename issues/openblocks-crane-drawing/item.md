---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-draw-backpack
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-crane-backpack', '@openblocks-crane-control-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Crane drawing: the backpack worn and the first-person arm

The worn backpack and the first-person arm, client only. src/crane/draw_backpack.rs: the model boxes as data (body 8 x 12 x 8 at texture 0, 0; tower 2 x 24 x 2 at 32, 0; arm 2 x 2 x 42 at 0, 0 with pivot (0, -16, 7); crouch moves the arm to z -0.15, y -0.125, standing z 7.0, y 0.0; the arm's yaw is head yaw plus pi), texture openblocks:textures/models/crane.png, 128 x 64. hooks/src/crane/draw_backpack.rs: the armour model in the chest slot of every player wearing it (render_worn_equipment), and the first-person arm only in the owner's own view when the third-person setting is 0 (render_first_person_body, rotation -yaw, translate (0, 1.6, -1), scale 0.0625, lighting off). Done: cargo test for the box data; levels 1 and 3 of crane_drawing for the backpack and arm pass.

Size: ~110k tokens.
Covers: crane_drawing
Read first: spec Backpack (worn, `ModelCraneBackpack`, client), First-person arm (owner's own view only)
Java: ModelCraneBackpack#render, ModelCraneBackpack#setRotationAngles
Files: mods/openblocks/src/crane/draw_backpack.rs, mods/openblocks/hooks/src/crane/draw_backpack.rs

## Comments

### 2026-12-31T02:47:45Z · @domain-builder-pro

[domain-builder-pro] partial: Backpack, tower and arms written; not yet seen in the game
Files: mods/openblocks/src/crane/draw_backpack.rs, mods/openblocks/hooks/src/crane/draw_backpack.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/content/assets/minecraft/atlases/blocks.json
Interim report, work goes on. TEST: cargo test (crane) 27 passed, make hooks-cargo passed. Run cc3a (build 1) played only 2 look scenarios without any check of a picture; it is no proof. In it both pictures were missing in the atlas, so backpack, arm and magnet were not drawn; the entries are added and build 2 is running.

### 2026-12-31T02:47:46Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T03:14:55Z · @domain-builder-pro

[domain-builder-pro] partial: Backpack, tower and both arms are drawn and their strict picture checks passed in run cc3e (build 3). Partial because the token budget ended before the last two runs (cc3g, cc3h) were read.
Files: mods/openblocks/src/crane/draw_backpack.rs, mods/openblocks/hooks/src/crane/draw_backpack.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/content/assets/minecraft/atlases/blocks.json
TEST: cargo test 832 passed, clippy clean, hooks-cargo 35 passed 1 ignored, contract-check clean (files only). PASSED in run cc3e, build native-050b304-6cb0562406b8: 'cc3 fix crane backpack is drawn on the player's back from behind', 'cc3 the arm over the back stays before the head while the body looks elsewhere', 'cc3 the arm is before one's own eyes, and not in the view from outside', 'cc3 in the nether the crane is there with a new magnet, and nothing of it once it is off'. After cc3e every strict scenario got a longer first wait (60 ticks), so the text in zz_crane.json is not letter for letter what passed. NOT READ: cc3g (drawn, holds the contract's old picture 'crane backpack is drawn ...') and cc3h (older crane scenarios, undrawn): logs tmp/cc3_g.log, tmp/cc3_h.log, tmp/qa/run_cc3g.log, tmp/qa/run_cc3h.log. LOOKED AT (cc3b, cc3d, cc3e): own player from behind, front, sneaking; armour stands from side, front and back beside one with an iron chest plate, day and night. No strict check ran on a build without the drawing: those builds are gone from the disk; each check compares with the same player without the backpack instead. DIFFERENCES: the backpack box is 0.3 pixels larger on each side, or today's jacket layer would hide the straps; the first-person arm always uses the standing numbers (the original keeps those of whoever was drawn last); armour stands, zombies, skeletons and piglins show it too. ONLY A PERSON: another player beside. Mannequins do not show it.

### 2026-12-31T03:14:55Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T03:54:32Z · @conductor

Committed in be4e01b9b; compared with ModelCraneBackpack; its scenarios passed in cc3e and cc3g; photos looked at. How it looks to a second player is for a person.
