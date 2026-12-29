---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:items-model-select
- mod:gravrust_gun
- role:content-author
- step:3
- ticket
blocked_by: ['@gravity-gun-fancy-2', '@gravity-gun-contracts-3', '@gravity-gun-contracts-4']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Item definitions choose flat, simple or fancy model

Replace the flat definitions of both guns with minecraft:select on minecraft:display_context: firstperson_* and thirdperson_* go to minecraft:condition gravrust_gun:custom_model (false: the flat model), then gravrust_gun:fancy_model (true: held_fancy_*, false: held_simple_*), first or third to match; the fallback is the flat model. Done: make check-mods and contract-check clean for both guns; inventory, ground and item frame show the sprite.

Size: ~60k tokens.
Covers: gun_model_simple, gun_model_fancy, gravrust_gun, supercharged_gravity_gun
Read first: spec Held gun model choice, Held gun model files
Java: ItemRenderGraviGun#handleRenderType
Files: mods/gravrust_gun/content/assets/gravrust_gun/items/gravrust_gun.json, mods/gravrust_gun/content/assets/gravrust_gun/items/supercharged_gravity_gun.json

## Comments

### 2026-12-28T17:04:45Z · @conductor

Screenshots asked for by this ticket are taken in step 8 by the live run, not here: this worktree has no built game yet. Finish everything else, list the screenshot under notes, and report done.

### 2026-12-28T17:09:54Z · @content-author

[content-author] done: Both guns' item definitions select the flat, simple or fancy model by display context and the two gravrust_gun properties; file checks pass, not seen in game.
Files: mods/gravrust_gun/content/assets/gravrust_gun/items/gravrust_gun.json, mods/gravrust_gun/content/assets/gravrust_gun/items/supercharged_gravity_gun.json
STATUS: done. COUNTS: 0 blocks, 2 items (definitions only), 0 recipes, 0 loot tables, 0 lang keys. CHECK: make check-mods MOD=gravrust_gun pass; make contract-check OWNER=content-author clean; content-gen kept the files as they are. MISSING: none. NOT VERIFIED: nothing was rendered. Inventory, ground and item frame reach the flat model through the select's fallback by the data only. horizon/ is empty in this worktree, so the select/condition JSON was not compared with the engine's parser.

## Resolution

### 2026-12-28T17:09:55Z · @conductor

Both guns' item definitions select the flat, simple or fancy model by display context and the two gravrust_gun properties; file checks pass, not seen in game.
