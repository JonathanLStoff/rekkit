---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:items-model-fancy
- mod:gravrust_gun
- role:content-author
- step:3
- ticket
blocked_by: ['@gravity-gun-simple', '@gravity-gun-fancy', '@gravity-gun-contracts-3', '@gravity-gun-contracts-4', '@gravity-gun-box-2']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Fancy held model with glow: four model files

Extend gen_models.py to write the four fancy model files from mods/gravrust_gun/art/models/fancy.json (the box data of ModelGravityGunFancy, from part other: this ticket cannot start without it): the parts with #gun, then the same elements with #glow, light_emission 15, shade false, grown 0.01 px, leaving out faces with no opaque glow pixel. Display entries from the pose table. Done: as items-model-simple, and in the dark only the glow pixels are bright (orange on the normal gun, blue on the supercharged one).

Size: ~150k tokens.
Covers: gun_model_fancy
Read first: spec Held gun model files, Held gun poses, 2.16 Drawing the gun
Java: ItemRenderGraviGun#renderItem
Files: mods/gravrust_gun/gen_models.py, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_fancy_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_fancy_third.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_fancy_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_fancy_third.json

## Comments

### 2026-12-28T17:04:45Z · @conductor

Screenshots asked for by this ticket are taken in step 8 by the live run, not here: this worktree has no built game yet. Finish everything else, list the screenshot under notes, and report done.

### 2026-12-28T17:08:11Z · @content-author

[content-author] done: gen_models.py now writes the four fancy held models with their full-light glow elements; file checks pass, not yet seen in game.
Files: mods/gravrust_gun/gen_models.py, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_fancy_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_fancy_third.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_fancy_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_fancy_third.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 4 item models (55 gun + 9 glow elements per view). CHECK: make check-mods MOD=gravrust_gun pass; make contract-check OWNER=content-author pass (files only); gen_models.py --check clean, simple models unchanged. MISSING: none. Both glow textures have the same 462 opaque pixels, so the supercharged files can share the normal one's elements. 4 of those pixels (x 29, y 0-3) lie in the blank corner of coremain's unwrap, on no face, so they are not drawn. NOT VERIFIED: the 12 scenarios, the poses and the look in the dark were not played or screenshotted. items/gravrust_gun.json and items/supercharged_gravity_gun.json still show only the flat sprite, so nothing draws these models until the held-model choice is wired.

## Resolution

### 2026-12-28T17:08:11Z · @conductor

gen_models.py now writes the four fancy held models with their full-light glow elements; file checks pass, not yet seen in game.
