---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:5
- mod:thaumrust_3
- role:asset-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: nitor_all texture is missing

The game logs: "using the missing texture for thaumrust_3:block/nitor_all: assets/thaumrust_3/textures/block/nitor_all.png".
No nitor texture is in textures/block. Find what names it (the nitor block model or its particle texture) and give it the texture of the original, or point it at the one that exists.
Done: nothing in mods/thaumrust_3/content names a texture that has no file, `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T17:21:43Z · @asset-smith

[asset-smith] done: nitor_all.png is in place and is the original's sprite (ss_core.png#161); two more models that named missing textures (frost_shard, golem_dart) got new icons. No model names a missing texture; check-mods passes, but COMPLETE=1 and contract-check still fail on other things (see notes).
Files: mods/thaumrust_3/art/textures/item/frost_shard.pixels, mods/thaumrust_3/art/textures/item/golem_dart.pixels, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/frost_shard.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/golem_dart.png, mods/thaumrust_3/asset-map.json
STATUS: done
TEXTURES: 0 block, 2 item, 0 gui made by me
SOUNDS: 0
UNMAPPED: frost_shard, golem_dart (entities, not items, in the original, so no icon exists)
GENERATED: textures/item/frost_shard.png, textures/item/golem_dart.png (for the human to review)

NITOR: I did not create nitor_all.png. It and its asset-map entry were already there when I first looked; both were written at 12:17:22 on Dec 28, together with other block textures, by a run I did not start. I checked it: pixel for pixel ss_core.png#161, which is what BlockNitor#a(int) returns and the contract names. That sprite is a plain magenta square in the original too, so magenta break particles are not by themselves a sign that the texture is missing. Named by models/block/nitor.json (particle). I did not start the game to see that the log line is gone.

CHECKS: make check-mods passes. make check-mods COMPLETE=1 FAILS: essentia_phial and wisp_essence are in no creative tab (not textures, not my files). make contract-check OWNER=asset-smith FAILS with 109 lines, none on nitor, frost_shard or golem_dart: 16 tallow candles, flux_goo and magic_mirror at 6 faces each (108), and the notes_parchment screen (1). Not touched. My reference scan covered models/**/*.json, not texture names in Rust code.

## Resolution

### 2026-12-28T17:21:44Z · @conductor

nitor_all.png is in place and is the original's sprite (ss_core.png#161); two more models that named missing textures (frost_shard, golem_dart) got new icons. No model names a missing texture; check-m
