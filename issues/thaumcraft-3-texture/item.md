---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:sg-tex-wizard
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Texture: wizard villager

Bring thaumcraft/resources/wizard.png of the archive to the villager profession layer: compare its layout with the current villager skin and keep it opaque wherever the original skin is. Note the source. The licence of the original art is an open question in the spec: keep to what it says then. Done: the file is in place and make check-mods reports no missing texture for it. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Read first: spec Wizard villager look
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/villager/profession/wizard.png

## Comments

### 2026-12-28T04:44:07Z · @asset-smith

[asset-smith] done: Wizard villager profession layer in place from the original wizard.png; the hat and hat rim areas are cleared and a mcmeta hides the biome hat. Not yet seen in game.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/villager/profession/wizard.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/villager/profession/wizard.png.mcmeta, mods/thaumrust_3/asset-map.json
TEXTURES: 0 block, 0 item, 0 gui, 1 entity. SOUNDS: 0. UNMAPPED: none for this ticket. GENERATED: none (wizard.png.mcmeta is a new file beyond the ticket's list, not art). Source: assets/direwolf20/mods/Thaumcraft.zip, thaumcraft/resources/wizard.png (64x64 RGB, no alpha), recorded in asset-map.json with origin original. Layout: head, nose, body, arms, legs and robe sit where the current villager skin has them. The current model also has a hat (32,0 32x18) and hat rim (30,47 34x17), which the 1.4.7 model lacks; an opaque layer there would cover the head in purple and black, so both areas are transparent. This layout comparison is from knowledge of the two vanilla models, not from a vanilla file or a render. A script confirmed every other pixel equals the original and is opaque, including the black V at the robe's neck, which the original has no alpha to hide. The mcmeta (villager.hat = full) stops the biome skin's hat showing; Horizon reads it in mobs/villager_hats.rs. Checks: contract-check OWNER=asset-smith is clean. check-mods COMPLETE=1 exits 1 on 30 other entries (28 textures, 2 creative tab entries), none for the wizard. Licence: spec open question 1 is still unsettled, so a person must settle it before this original art ships.

## Resolution

### 2026-12-28T04:44:07Z · @conductor

Wizard villager profession layer in place from the original wizard.png; the hat and hat rim areas are cleared and a mcmeta hides the biome hat. Not yet seen in game.
