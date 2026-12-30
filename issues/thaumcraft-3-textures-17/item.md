---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:o1-tex-aspects
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: aspect icons and parchment

Cut the icons out of ss_tags_1.png and ss_tags_2.png, 8 to a row, the cell being the aspect's id, 63 the unknown one; copy parchment.png. Done: 49 icons named by aspect. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Read first: spec Aspect lists, Research notes in the hand
Java: EnumTag:8-56
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/aspects/, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/notes_parchment.png

## Comments

### 2026-12-28T06:19:39Z · @asset-smith

[asset-smith] done: 49 aspect icons cut from each of the two tag sheets (98 files, 32 px) and the research note parchment copied, all recorded in asset-map.json.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/aspects/, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/notes_parchment.png, mods/thaumrust_3/asset-map.json
TEXTURES: 0 block, 0 item, 99 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none.
Files are named by the aspect keys in src/aspects/aspect.rs (wind, motion, ..., unknown).
gui/aspects/<key>.png is from ss_tags_1.png: white icon in a dark frame, used by UtilsFX#drawTag normally (bw=false).
gui/aspects/bare/<key>.png is from ss_tags_2.png: black icon, no frame, used by drawTag with bw=true and by HandheldItemRenderer#renderResearchNotes on the parchment. The bare/ folder name is my choice; the ticket did not name one.
The original multiplies the icon by the aspect's colour. The bare icons are nearly all black, so on the parchment they stay almost black; that is the original's look. There it draws them at alpha 150 of 255 from 30% of the aspect, and the unknown icon untinted below that.
Cells 13 and 42 of both sheets hold art but no aspect has those ids, so they were not cut.
contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 still fails on 49 missing assets, none of them from this ticket (see follow_ups).

## Resolution

### 2026-12-28T06:19:39Z · @conductor

49 aspect icons cut from each of the two tag sheets (98 files, 32 px) and the research note parchment copied, all recorded in asset-map.json.
