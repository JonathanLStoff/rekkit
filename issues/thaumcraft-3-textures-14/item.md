---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:it-tex-core
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: items on ss_core.png

Slice every item sprite the items part of the spec gives as core#<index> (index = row x 16 + column) out of thaumcraft/resources/ss_core.png through asset-map.json, overlays and tinted greyscale sprites included. The licence of the original art is an open question in the spec: keep to what it says then. Done: the slices are in textures/item and make check-mods reports none of them missing. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Read first: spec Casting wands, Charged wands, Golem placers, Golem cores and accessories, Research items, Thaumium tools and armour
Files: mods/thaumrust_3/asset-map.json

## Comments

### 2026-12-28T05:44:26Z · @asset-smith

[asset-smith] done: Sliced 74 item textures from ss_core.png (66 item sprites, 8 overlay layers) and recorded them in asset-map.json.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/*.png (74 new files, each listed in asset-map.json)
STATUS: done. TEXTURES: 0 block, 74 item, 0 gui. SOUNDS: 0. GENERATED: none. Indexes of the 66 sprites come from each contract's `sprite`; the 8 layers from the spec and the contract notes: research_notes_overlay #139, discovery_overlay #140, essentia_phial_overlay #177, thaumometer_needle #210, golem_core_overlay_1..4 #197-#200. The six shards share #178 and the two phials #176, one file per item because each model names its own. UNMAPPED (left out on purpose): Wand of the Nine Hells #136 (deferred) and the flying carpet #211 (unobtainable in the original); neither has a contract sprite on this sheet. CHECKS: contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 still fails with 49 missing assets, none of them an ss_core item: the only item texture is alumentum (ss_world.png#208), the rest are block textures, particle textures and creative tab entries. LICENCE: every slice has origin original; spec open question 1 is still open, so a person must settle the licence before this art ships.

## Resolution

### 2026-12-28T05:44:26Z · @conductor

Sliced 74 item textures from ss_core.png (66 item sprites, 8 overlay layers) and recorded them in asset-map.json.
