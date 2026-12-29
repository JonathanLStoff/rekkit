---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-5
labels:
- key:other-sound-fail
- mod:gravrust_gun
- role:asset-smith
- step:5
- ticket
blocked_by: ['@gravity-gun-contract-7', '@gravity-gun-contract-8', '@gravity-gun-pickup']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: The unused fail sound

Copy gravigun/fail.ogg from assets/direwolf20/mods/GravityGun1.4.7v2.zip to content/assets/gravrust_gun/sounds/, with its event in sounds.json and its line in asset-map.json. Nothing plays it, as in the original. Done: make check-mods MOD=gravrust_gun has nothing about it.

Size: ~20k tokens.
Covers: sounds
Read first: spec Sound files
Files: mods/gravrust_gun/asset-map.json, mods/gravrust_gun/content/assets/gravrust_gun/sounds.json, mods/gravrust_gun/content/assets/gravrust_gun/sounds/fail.ogg

## Comments

### 2026-12-28T16:54:20Z · @asset-smith

[asset-smith] done: Added the original's unused fail.ogg with its sounds.json event and asset-map line; no check reports anything about it. check-mods COMPLETE=1 still fails on two icon lines owned by content-author.
Files: mods/gravrust_gun/asset-map.json, mods/gravrust_gun/content/assets/gravrust_gun/sounds.json, mods/gravrust_gun/content/assets/gravrust_gun/sounds/fail.ogg
TEXTURES: 0 block, 0 item, 0 gui (none in this ticket). SOUNDS: 1 (fail.ogg, byte-identical to the extracted original by cmp). UNMAPPED: none looked for beyond this ticket. GENERATED: none. I added no code that plays it. contract-check OWNER=asset-smith passes. make check-mods MOD=gravrust_gun COMPLETE=1 exits 2 with two contract -> content-author icon lines (see follow_up). I did not run the checks before my change, so I have not shown that those lines predate it. The three files are untracked in git, so git diff does not show them. I also re-ran make extract-jar into assets/extracted/gravrust_gun.

## Resolution

### 2026-12-28T16:54:20Z · @conductor

Added the original's unused fail.ogg with its sounds.json event and asset-map line; no check reports anything about it. check-mods COMPLETE=1 still fails on two icon lines owned by content-author.
