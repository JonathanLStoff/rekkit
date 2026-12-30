---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:be1-tex-crystals-jars
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: crystals and jars

Bring these sheets of thaumcraft/resources/ in the archive to the port's textures, as the asset pipeline does (slices where a 16x16 sprite is needed), and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/crystal.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/crystalcapacitor.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/jar.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/jarbrine.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/brain2.png

## Comments

### 2026-12-28T06:21:49Z · @asset-smith

[asset-smith] done: The five crystal and jar model sheets are in place as unmodified copies of the originals and recorded in asset-map.json. contract-check passes for asset-smith; check-mods COMPLETE=1 still fails on 49 assets, none of them these five files.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/crystal.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/crystalcapacitor.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/jar.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/jarbrine.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/brain2.png, mods/thaumrust_3/asset-map.json
TEXTURES: 5 block (whole model sheets), 0 item, 0 gui. SOUNDS: 0. UNMAPPED: warded_jar_all (see follow_up). GENERATED: none. Source: thaumcraft/resources/<same name>.png, taken from the extraction already in assets/extracted/thaumrust_3 (source_jar assets/direwolf20/mods/Thaumcraft.zip); SHA-1 of each copy equals the extracted file. I did not re-extract or compare against the archive itself. Sizes: crystal, jar, jarbrine 64x32; crystalcapacitor 128x64; brain2 256x128. Copied whole because they are model sheets, like alembic.png and bellows.png; no 16x16 slices were made. Licence: spec section 10, question 1 is still open: a person must settle it before original art ships. All five are marked origin original. No block model names these five sheets yet, so nothing has been seen in game.

## Resolution

### 2026-12-28T06:21:49Z · @conductor

The five crystal and jar model sheets are in place as unmodified copies of the originals and recorded in asset-map.json. contract-check passes for asset-smith; check-mods COMPLETE=1 still fails on 49
