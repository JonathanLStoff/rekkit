---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-draw-line-magnet
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-crane-drawing', '@openblocks-player-magnet-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Crane drawing: the line from the arm to the magnet, and the magnet

The line and the magnet, client only. src/crane/draw_line.rs: the arm tip (standing: 0.45 back along the body yaw, 0.65 up, 2.4 along the head yaw; sneaking: 0.7 up, 2.0 along the head yaw; other players +1.62 y), the third-person line from the tip to the magnet's top minus 0.1; the first-person line from the magnet's top minus 0.05 to 1.9 blocks ahead at 0.6 above the feet; the two-pass dashed style (yellow stipple 1365 first; black then yellow, factor 5). hooks/src/crane/draw_line.rs: the third-person line in render_player_pre for each player whose magnet this client knows, the first-person line in render_level_stage, and the magnet model (texture openblocks:textures/models/magnet.png, 32 x 32; three plates 6x1x6, 4x1x4, 2x2x2; scale 0.125; drawn at height minus 0.4) in render_non_living_pre. Done: cargo test for the arm tip and line end points; levels 1 and 3 of crane_drawing for the line and magnet pass.

Size: ~130k tokens.
Covers: crane_drawing
Read first: spec Line from the arm to the magnet, Magnet (`EntityMagnetRenderer`, client)
Java: EntityMagnetRenderer#doRender, ClientProxy#preInit
Files: mods/openblocks/src/crane/draw_line.rs, mods/openblocks/hooks/src/crane/draw_line.rs

## Comments

### 2026-12-31T02:47:40Z · @domain-builder-pro

[domain-builder-pro] partial: Line seen in the first and third person in photos of run cc3a; magnet written, not yet seen
Files: mods/openblocks/src/crane/draw_line.rs, mods/openblocks/hooks/src/crane/draw_line.rs, mods/openblocks/hooks/src/crane/magnet.rs, mods/openblocks/hooks/src/lib.rs
Interim report, work goes on. TEST: cargo test (crane) 27 passed, make hooks-cargo passed. Run cc3a (build 1) played only 2 look scenarios without any check of a picture; it is no proof. In it both pictures were missing in the atlas, so backpack, arm and magnet were not drawn; the entries are added and build 2 is running.

### 2026-12-31T03:14:48Z · @domain-builder-pro

[domain-builder-pro] partial: Magnet and line are drawn in both views; two of three strict checks passed in run cc3e. The first-person magnet and line check failed there on its last step and its corrected version is not seen passing.
Files: mods/openblocks/src/crane/draw_line.rs, mods/openblocks/hooks/src/crane/draw_line.rs, mods/openblocks/hooks/src/crane/magnet.rs, mods/openblocks/hooks/src/lib.rs
PASSED in run cc3e (build 3): 'cc3 the magnet of a player seen from the front is drawn before him', 'cc3 the line ten blocks long hangs from the arm over the back to the magnet far below'. NOT PROVEN: 'cc3 the magnet and its line are seen before one's own eyes': in cc3e its checks that magnet and line appear passed, the last one (nothing left after the backpack is off) failed: 3845 pixels differ, at most 300 may. The differing pixels I sampled are sky, so I believe the sky was still changing after 'time set noon'; I added a wait and played it as cc3g, whose result I have NOT read. Its name in zz_crane.json still lacks 'unproven': treat it as unproven. LOOKED AT: short and long line, against sky and ground, turning, behind stained glass and in water, night, pig and cow under the magnet, walking with a chest at tick rate 4. BUG FOUND AND FIXED: in build 2 the magnet swung against its chest while walking; in cc3e it keeps one size over eight photos. Walking was checked by eye only, with a chest only. DIFFERENCES: the magnet hangs some ticks behind a walking player; the first stipple pass is left out, the two others cover every pixel of it; the end of the line of one who sneaks is 0.2 lower than the outline's number, where today's lower arm is. JAVA AGAINST THE OUTLINE: drawLineFPP counts 0.6 from posY, which for the own player is the eyes, not the feet. The magnet's yaw is never set, so it does not turn. ONLY A PERSON: the line seen by a second player.

### 2026-12-31T03:14:49Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T03:54:32Z · @conductor

Committed in be4e01b9b; compared with EntityMagnetRenderer and drawLine/drawLineFPP; its scenarios passed in cc3e and cc3g; photos looked at.
