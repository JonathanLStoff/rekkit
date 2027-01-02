---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:be1-tex-machines
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Textures: machine models

Bring these sheets of thaumcraft/resources/ in the archive to the port's textures, as the asset pipeline does (slices where a 16x16 sprite is needed), and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/alembic.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/bore.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/vortex.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/worktable.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/bellows.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/chesthungry.png

## Comments

### 2026-12-28T04:45:20Z · @asset-smith

[asset-smith] done: The six machine model sheets are copied whole from Thaumcraft.zip to textures/block and recorded in asset-map.json as origin original. check-mods still fails, but on none of these six.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/alembic.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/bore.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/vortex.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/worktable.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/bellows.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/chesthungry.png, mods/thaumrust_3/asset-map.json
TEXTURES: 6 block (whole model sheets, unsliced, byte copies), 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none for this ticket. GENERATED: none. Sizes: alembic 64x32, bore 256x128, vortex 256x256, worktable 128x64, bellows 128x64, chesthungry 64x64. Source: thaumcraft/resources/ in assets/direwolf20/mods/Thaumcraft.zip, taken from the existing extraction in assets/extracted/thaumrust_3 (Bore.png is lower-cased to bore.png). Checks: contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 exits with an error: 30 assets missing (28 textures, 2 creative tab entries), none of them these six. No .json, .rs or .toml in the mod named block/<sheet> for these six when I searched, so check-mods does not exercise them yet and they have not been seen in game. Licence: still open (spec section 10, question 1); the art is marked origin original, which keeps the mod on pre-releases, and a person must settle the licence before it ships.

## Resolution

### 2026-12-28T04:45:20Z · @conductor

The six machine model sheets are copied whole from Thaumcraft.zip to textures/block and recorded in asset-map.json as origin original. check-mods still fails, but on none of these six.
