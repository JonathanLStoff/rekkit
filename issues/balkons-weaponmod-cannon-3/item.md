---
created: 2026-12-29
updated: 2026-12-30
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-models
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@balkons-weaponmod-cannon', '@balkons-weaponmod-training', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6']
---

# ferris_weaponry: Cannon and training dummy models

Both renderers as ModelPart trees with the spec's boxes, turned and rocked by the synced state; the barrel follows the pitch; a powered cannon flickers by itself, not with the others. Done: both look as the original from four sides (compare with the boxes in the spec), and the L1 scenarios pass.

Size: ~110k tokens.
Covers: cannon, training_dummy
Read first: spec Cannon model, Training dummy model, Entities on Horizon
Java: WM_RenderCannon#renderCannon
Files: mods/balkons_weaponmod/hooks/src/entities/models.rs

## Comments

### 2026-12-30T08:38:19Z · @hook-engineer

[hook-engineer] partial: Cannon and training dummy are drawn as the original's box models, turned, pitched, rocked and flickering from the synced look; clippy, contract-check and check-mods pass, unplayed: the L1 scenarios and the four-side comparison are still to do.
Files: mods/balkons_weaponmod/hooks/src/entities/models.rs, mods/balkons_weaponmod/hooks/src/entities/cannon.rs, mods/balkons_weaponmod/hooks/src/entities/dummy.rs, mods/balkons_weaponmod/hooks/src/entities/seat.rs, mods/balkons_weaponmod/hooks/src/entities/mod.rs
STATUS: partial (code done, drawn proof missing; no game run was allowed)
START: clippy was clean and models.rs was still its empty 3-line stub: the cut-off worker left nothing.
HOOKS: register_entity_renderers -> models::register_renderers draws ferris_weaponry:cannon and :training_dummy. model_part trees on a 64x32 layout (cannon.png 128x64 scales). CubeListBuilder's own inflate is used, not rekkit_hooks::model_box, which has none.
MODELS (origin; size; inflate; pivot, in 1/16 block), numbers checked against the Java by a leaf:
cannon: barrel -4,0,-16; 6x6x12; 4; 0,9,1, x turn max(-pitch/120, -0.25) rad | bottom 0; 12x1x12; 1; -7,-1,-5 | frame 0; 2x2x2; 1; -2,2,0 | seat_bottom 0; 10x1x8; 1; -6,8,8 | seat_frame 0; 2x1x12; 1; -2,6,0
dummy: left_arm 0; 10x4x4; 0; 6,18,-2 | right_arm -10,0,0; 10x4x4; 0; -6,18,-2 | body 0; 6x8x6; 3; -3,11,-3 | inside 0; 6x8x6; 2; -3,11,-3 | head -5,0,-5; 6x6x6; 2; 1.5,25,1.5 | stick 0; 4x10x4; 0; -2,0,-2
DECISIONS:
1. The spec leaves out a second half turn in the original's drawing: with it the muzzle points opposite to the entity's yaw, and the original's cannon therefore keeps the rider's yaw + 180. The port kept the rider's yaw; it now adds 180 (cannon::face) and seat.rs is mirrored to match, so the rider sits where he did. The ball still follows the rider's own look. A new cannon has yaw 0 (muzzle north) as before.
2. The original's 'y - 0.4' counts from its own entity origin (0.5 above the box bottom for the cannon, 0.41 for the dummy), so from the foot the models are lifted 0.1 and 0.01, not sunk 0.4.
3. place_cannon gives pitch -20, as the original's constructor does (barrel a little raised). A summoned one has pitch 0.
4. The drawing follows half the remaining turn a tick (spec, riding and aiming); the synced look now has 8 numbers, with the last yaw and pitch, for smooth frames.
5. Flicker: worked out from the entity's id and age, on or off redrawn every 2 ticks (about 5 switches a second against 6 for the original at 60 fps), so each cannon has its own and nothing is stored. It does not depend on the frame rate.
6. Brighter: a tint cannot go above white, so the bright state turns off shading by side (set_shade(false): about 1.35 times on north/south, 2 on east/west, none on top). Not an exact 1.5.
7. The damage sum in the rocking falls 1 a tick (dummy) and 0.5 a tick (cannon, the mean of its random 0 or 1), worked out by the client. The original never sent rocking to multiplayer clients as far as the leaf saw; the port shows it.
UNPROVEN, look at in the first drawn run: both stand on the ground and are not inside out; the cannon's muzzle points where the rider looks and he sits on the seat, not on the barrel; barrel goes up when he looks up and stops soon when he looks down; turning is smooth; a hit rocks from side to side and ends upright; the dummy's arms are at the sides and its head on top; textures on the right boxes (faces are upside down against a mob's, as in the original); a powered cannon (saved data) flickers. Also play 'a cannon turns with its rider', 'a cannon shoots where its rider looks' and 'a hit rocks the dummy', because of decisions 1 and 4.
TEXTURES: both exist, none missing. SHARED CRATES: nothing needed.
GAPS: entity shadow, see follow_ups.
CHECK: make check-mods MOD=ferris_weaponry pass; contract-check pass; hooks clippy pass. make agent-gate not run (outside this slice's allowed checks).

### 2026-12-30T09:33:56Z · @hook-engineer

[hook-engineer] partial: Not played yet: the first build is queued behind another build. The drawn run bw1m starts by itself after it. Missing: a drawn run that shows the cannon and the dummy right.
models.rs was compared with spec 2.17 and 2.18 by reading only and matches. See target/fleet/slices/balkons-p1-play.md for the queued commands.

### 2026-12-30T09:33:57Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
