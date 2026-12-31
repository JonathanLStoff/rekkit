---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-sprinkler-drawing
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-sprinkler-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sprinkler: drawing (model, spray)

ModelSprinkler: two rails, two end caps, spray bar that swings about z by 30 degrees times sin(ticks x 0.02) while enabled; texture openblocks:textures/models/sprinkler.png, 64 by 32; the spray (client only, while enabled, tank has fluid, particle setting 0 to 2): fill factor 1, 5 or 20, spacing 0.2, 0.25 or 0.5 along the nozzle, velocity 0.35 up, forward push and side scatter, FXLiquidSpray with the tank fluid's sprite, scale 0.3, gravity 0.7; setting 3 draws nothing. Done: L3 scenario for the swing and L4 spray scenario pass.

Size: ~90k tokens.
Covers: sprinkler
Read first: spec sprinkler
Java: FXLiquidSpray
Files: mods/openblocks/src/machines/sprinkler_render.rs

## Comments

### 2026-12-31T00:33:00Z · @domain-builder-pro

[domain-builder-pro] done: Sprinkler model, swing and spray, played and looked at
Files: mods/openblocks/src/machines/sprinkler_render.rs, mods/openblocks/hooks/src/machines/sprinkler_draw.rs
Build 2 = native-050b304-c4070c8440bf (build 1 failed to compile). Runs: s31 22/22 trials; s32 contract's undrawn 7/11, the 4 others fail only because the harness takes more ticks than they allow, corrected as 'cc fix ...' and passed in s34 4/4; s33 drawn 5/6 (the 6th: a wrong word for the closed screen in my own trial), passed in s35 3/3. Trials: planning/mods/openblocks.contract/zz_sprinkler.json (32); 'the block close by ... and in a slot' was played in s33 under the name '... and in slot and hand'. cargo test 753+1 and clippy on both crates clean, check-mods OK. NOT PROVEN in the game: the particle options 'decreased' and 'minimal' (unit tests only; the engine itself leaves drops out there).

## Resolution

### 2026-12-31T00:33:00Z · @conductor

Sprinkler model, swing and spray, played and looked at
