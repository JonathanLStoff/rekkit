---
created: 2027-01-02
updated: 2027-01-02
type: bug
status: open
priority: high
epic: acceptably-demonic-door
labels:
- mod:mrfs
- ticket
- role:content-author
- step:4
- fix-first
---

# mrfs: the secure storage picture lacks half of its slots

Seen in the picture itself: `mods/mrfs/content/assets/mrfs/textures/gui/security_storage.png` draws 3 rows of 9 slots (y 43, 61, 79) and the single slot at 12, 24. The block has 6 rows of 9 and that one (`storage_slots` in `mods/mrfs/hooks/src/station.rs`, 55 slots). Items in the rows at y 97, 115 and 133 lie on bare panel, and the panel's bottom frame runs through the first of them.

1. `mods/mrfs/art/gui.json`, `security_storage.png`: add the slots of the rows at y 97, 115 and 133 (x 12 to 156, step 18) and let the upper frame end below the last one. Draw it again with `scripts/gui_art.py`. Change no other picture.
2. `planning/mods/mrfs.contract/security_storage.json` lists 8 columns (x 12 to 138): check the original's container and add the ninth (x 156) if it has it.

Acceptance: `python scripts/crack_checks.py mrfs` no longer lists it; `make contract-check MOD=mrfs` has no new line; a photo of the open screen in the running game with an item in the last row shows it inside a slot.

owns: mods/mrfs/art/gui.json, mods/mrfs/content/assets/mrfs/textures/gui/security_storage.png, planning/mods/mrfs.contract/security_storage.json
