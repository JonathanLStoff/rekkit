---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:be1-tex-gui-research
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: Thaumonomicon

Bring these sheets of thaumcraft/resources/ in the archive to the port's textures, as the asset pipeline does (slices where a 16x16 sprite is needed), and note the source of each. The licence of the original art is an open question in the spec: keep to what it says then. Done: the files are in place and make check-mods reports no missing texture for them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_research.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_researchback.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/ss_research.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_researchbook.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_researchbook_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemstone2.png

## Comments

### 2026-12-28T06:52:43Z · @asset-smith

[asset-smith] done: The six Thaumonomicon sheets are in textures/gui, pixel-identical to the originals and recorded in asset-map.json; no check reports a problem with them.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_research.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_researchback.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/ss_research.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_researchbook.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/gui_researchbook_overlay.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/guigolemstone2.png, mods/thaumrust_3/asset-map.json
STATUS: done. TEXTURES: 0 block, 0 item, 6 gui. SOUNDS: 0. UNMAPPED: none for this ticket. GENERATED: none.
Source: thaumcraft/resources/ in assets/direwolf20/mods/Thaumcraft.zip. All six are whole sheets (ss_research.png is 256x256 and was not sliced: the ticket names only the whole sheet), listed under copies with origin original. gui_researchback.png and guigolemstone2.png were interlaced, which scripts/art.py cannot read (contract-check crashed), so they were re-saved without interlacing; decoded pixels compared equal. The map notes this for gui_researchback only.
Licence: still open in the spec (Open questions 1); a person must settle it before original art ships.
Both checks still exit with an error, on things outside this ticket. contract-check OWNER=asset-smith: 1 problem, notes_parchment and parchment are the same picture. check-mods COMPLETE=1: 14 missing assets, none of them these sheets (see follow_ups).
Other agents edited asset-map.json while this ticket ran. My six entries were confirmed present afterwards and every entry then had its file. The map is not in git HEAD, so I could not compare it with an earlier version to rule out a lost entry.

## Resolution

### 2026-12-28T06:52:43Z · @conductor

The six Thaumonomicon sheets are in textures/gui, pixel-identical to the originals and recorded in asset-map.json; no check reports a problem with them.
