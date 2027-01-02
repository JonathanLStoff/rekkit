---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:o1-tex-particles
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: particles and HUD sheet

Cut particles.png, p_large.png and burst.png into the particle sprites the Particles section names (sparkle, bubble, burst frames, smoke 5-8, runes 160-175, wisp), and keep the whole particles.png as the HUD sheet. Done: every sprite has the original's pixels and alpha. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Read first: spec Particles, Goggles HUD, Wand HUD
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/hud_particles.png

## Comments

### 2026-12-28T05:46:26Z · @asset-smith

[asset-smith] done: Cut 76 particle sprites from particles.png and burst.png, copied p_large.png as the wisp sprite and particles.png as the HUD sheet; pixels and alpha match the original.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/hud_particles.png, mods/thaumrust_3/asset-map.json
STATUS: done
TEXTURES: 0 block, 0 item, 1 gui, 77 particle
SOUNDS: 0
UNMAPPED: none for this ticket
GENERATED: none

Sprites (thaumrust_3:particle/<name>), indices from the client/fx Java:
- sparkle_0..3: 32 px, particles.png cells 16-19 (8 to a row). FXSparkle shows 16 + age / multiplier, lifetime 3 x multiplier.
- bore_sparkle_0..15: 32 px, cells 24-39. FXBoreSparkle shows 24 + age % 16. Not in the ticket's list, but the Particles section names the effect.
- bubble_0..3: 16 px, cells 16-19 (16 to a row). bubble_3 is fully transparent in the original.
- smoke_0..3: 16 px, cells 5-8. FXSmokeSpiral shows 5 + age % 4.
- rune_0..15: 16 px, cells 160-175.
- burst_0..31: 128 px, burst.png. burst_31 is fully transparent in the original.
- wisp: the whole 32 px p_large.png.
- gui/hud_particles.png: byte copy of the 256x256 particles.png.

Each slice was compared with its source crop (RGBA) after saving. contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 fails with 48 missing assets, none of them a particle or HUD file; see the follow_up. No code in the mod was found naming these sprites, so the names above are the ones the particle code should use.

## Resolution

### 2026-12-28T05:46:26Z · @conductor

Cut 76 particle sprites from particles.png and burst.png, copied p_large.png as the wisp sprite and particles.png as the HUD sheet; pixels and alpha match the original.
