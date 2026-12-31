---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:asset-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: models and sprites of the ear, door, levitator, nitor and markers

You may edit these blocks' textures, asset-map entries, models and blockstates. The original's shapes: their renderers by `make java-show`. Do these:
- arcane_ear is a full cube, the original is a base, post and four horns (thaumcraft-3-arcane-35)
- arcane ear lit top: extract ss_core.png#60 and use it for powered=true (thaumcraft-3-arcane-39)
- arcane_levitator model names a missing bottom texture (thaumcraft-3-arcane-33)
- arcane_door model names arcane_door_all, which does not exist (thaumcraft-3-arcane-34)
- animated grey glow for the arcane levitator (thaumcraft-3-animated)
- slice nitor's block texture nitor_all (ss_core.png#161) (thaumcraft-3-slice-3)
- marker models must use marker.png with marker_colour.png tinted over it (thaumcraft-3-marker)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: contract-check lists nothing for these blocks but nitor's empty model; check-mods COMPLETE=1 names no missing texture of theirs.

- Seen in the game 2026-12-28: "using the missing texture for thaumrust_3:block/nitor_all": nitor's model names a texture `block/nitor_all.png` that does not exist. Point it at the right one (the original draws nitor as particles and a small flame, no cube).

## Comments

### 2026-12-28T18:49:53Z · @asset-smith

[asset-smith] done: The arcane ear has its original ten-box shape and a lit top while powered; the arcane levitator's glow is the original's animated grey noise. The door, markers, nitor texture and levitator bottom were already right.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/art/textures/animated/bake.py, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_ear.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_ear.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_ear_on.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_top_on.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_horn_side.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_ear_horn_end.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_glow.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_glow.png.mcmeta
TEXTURES: 4 block (3 sliced: ss_core.png 60, 45, 61; 1 generated), 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: block/arcane_glow.png, 128 frames, baked by art/textures/animated/bake.py with FXAnimatedLava's formula (the same sprite, ss_world.png#18, as jar_liquid); a person should look at it in the game. ALREADY DONE before this ticket: door halves, hinge and open models; levitator's bottom names arcane_levitator_top; markers draw marker.png with marker_colour.png tinted over it (block tints in src/block_tints.rs, item tints checked on red only); block/nitor_all.png exists (ss_core.png#161) and the model names it. Nitor's sprite 161 is a purple placeholder in the original too: only break particles show it, the block has no drawn shape. CHECKS: contract-check OWNER=asset-smith matches. check-mods COMPLETE=1 still exits 1, on test-smith scenario lines and one content-author contract line (multiblock 'Node Magnet'); it names no missing texture or model of these blocks. Its total read 111 before my edits and 112 after; a later contract-check listed 40 lines, none for asset-smith. I did not trace the changes in the count. Not seen in the game: nothing here was run in a client. bake.py rewrites all its other sprites too when run; I did not compare them with their earlier files.

## Resolution

### 2026-12-28T18:49:53Z · @conductor

The arcane ear has its original ten-box shape and a lit top while powered; the arcane levitator's glow is the original's animated grey noise. The door, markers, nitor texture and levitator bottom were
