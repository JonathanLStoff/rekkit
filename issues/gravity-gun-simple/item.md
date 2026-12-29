---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:items-model-simple
- mod:gravrust_gun
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@gravity-gun-both', '@gravity-gun-contracts-3', '@gravity-gun-contracts-4', '@gravity-gun-box']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Simple held model: generator and four model files

Write gen_models.py, which turns mods/gravrust_gun/art/models/simple.json (the box data of ModelGravityGun, from part other: this ticket cannot start without it) into the four simple model files, with the display entries firstperson_righthand, firstperson_lefthand, thirdperson_righthand and thirdperson_lefthand from the pose table. Generated files are never edited by hand. Done: running the script twice changes nothing; every element is within -16 to 32 and every translation within 80; make check-mods passes; a screenshot in first and third person shows the gun upright, muzzle forward, with one side grip.

Size: ~150k tokens.
Covers: gun_model_simple
Read first: spec Held gun model files, Held gun poses, 2.16 Drawing the gun
Java: ItemRenderGraviGun#renderItem
Files: mods/gravrust_gun/gen_models.py, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_simple_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_simple_third.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_simple_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_simple_third.json

## Comments

### 2026-12-28T17:03:17Z · @content-author

[content-author] partial: gen_models.py and the four simple held model files are written and pass the file checks; the first and third person screenshot the ticket asks for has not been taken.
Files: mods/gravrust_gun/gen_models.py, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_simple_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_simple_third.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_simple_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_simple_third.json
STATUS: partial (only the screenshot is open). COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 4 item models. CHECK: make check-mods MOD=gravrust_gun pass; make contract-check OWNER=content-author pass (files only, scenarios not played); make content-gen NAME=gun_model_simple wrote 0 files. MISSING: none. Verified: a second run writes nothing (--check mode added); 18 elements per view, coordinates -2 to 18; largest translation 4.92; gripside1 only in the first person file, gripside2 only in the third. First person pose: rebuilt from the Java and Forge transforms in a throwaway script, origin, muzzle and up vectors agree with the generated file to 0.001. Third person pose: taken from the spec table, not rebuilt; in hand space the muzzle points to -z and up is +y. NOT verified: how it looks in game. horizon/ is empty in this worktree and items/gravrust_gun.json still names only the flat sprite, so nothing draws these models yet. Choices: every file carries all four display entries; left and right hand entries are equal because Horizon mirrors the left hand itself (item_bake.rs item_transform_matrix, read in the main checkout, whose engine revision I did not compare with this branch). The offset c is (10, -13, 8.5), from all boxes including both grips, so both views share it. The fancy model ticket can add an entry to MODELS; the glow pass is not in the script.

### 2026-12-28T17:04:45Z · @conductor

Everything but the screenshot is done and checked; the screenshot moves to step 8. Report done.

### 2026-12-28T17:04:59Z · @content-author

[content-author] partial: gen_models.py and the four simple held model files are done and the file checks pass; the first and third person screenshot is not done, because horizon/ is empty in this worktree and the item definitions do not select the held models yet.
Files: mods/gravrust_gun/gen_models.py, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_simple_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/held_simple_third.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_simple_first.json, mods/gravrust_gun/content/assets/gravrust_gun/models/item/supercharged_held_simple_third.json
STATUS: partial. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 4 item models. CHECK: make check-mods MOD=gravrust_gun pass; content-gen wrote 0 files; contract-check OWNER=content-author pass (files only, the 7 scenarios were not played). Running gen_models.py again writes nothing and --check is clean. Elements span -2 to 18; largest translation is 4.92 px. Each view has 18 elements and one side grip (gripside1 first, gripside2 third). By calculation only, not seen in game: in first person the muzzle (model -x) maps to -z (forward), the gun's top (model -y) to up, and the grip to the left. In third person the muzzle maps to item -z and the top to item +y; I read that as muzzle forward and gun upright only if the arm is raised forward (bow-style aim), and pointing down with the arm hanging. The left-hand display entries equal the right-hand ones, on the assumption that the engine mirrors the left hand; not checked against Horizon. MISSING: the screenshot in first and third person.

### 2026-12-28T17:05:00Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T17:05:16Z · @conductor

Done: generator and four model files, checks pass; the screenshot is taken in step 8.
