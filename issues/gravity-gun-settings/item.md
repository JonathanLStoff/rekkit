---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:items-model-choice
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-bow', '@gravity-gun-item-3', '@gravity-gun-contracts-3', '@gravity-gun-contracts-4', '@gravity-gun-settings-2']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Settings decide the held model

In held_model.rs answer item_model_property for gravrust_gun:custom_model (customModel is 1) and gravrust_gun:fancy_model (forceCustomModel 2 or 0: mods cannot read the Fast or Fancy preset), and no other name. Needs the settings customModel and forceCustomModel from part other. Done: the hand-model scenarios of both guns pass; changing the setting changes the model in hand without a restart.

Size: ~60k tokens.
Covers: gun_model_simple, gun_model_fancy, gravrust_gun, supercharged_gravity_gun
Read first: spec Held gun model choice
Java: ItemRenderGraviGun#renderItem
Files: mods/gravrust_gun/hooks/src/held_model.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T17:04:45Z · @conductor

Screenshots asked for by this ticket are taken in step 8 by the live run, not here: this worktree has no built game yet. Finish everything else, list the screenshot under notes, and report done.

### 2026-12-28T18:03:59Z · @hook-engineer

[hook-engineer] done: item_model_property answers gravrust_gun:custom_model and gravrust_gun:fancy_model from the client settings in force; compiled and unit tested, the in-game hand-model scenarios have not been played.
Files: mods/gravrust_gun/hooks/src/held_model.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: done
HOOKS: item_model_property -> gravrust_gun:custom_model is customModel == 1; gravrust_gun:fancy_model is forceCustomModel != 1 (0 and 2 are fancy); any other property is left untouched. The settings are read on every call, and config_reloading already replaces them, so a saved change should show without a restart.
GAPS: none new. Known from the spec: ClientHost::graphics_options has no Fast/Fancy preset, so forceCustomModel 0 is always fancy.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; make hooks-cargo MOD=gravrust_gun test pass (37, 3 of them new) and clippy --all-targets -D warnings pass.
NOT VERIFIED: the ticket's done condition (hand-model scenarios of both guns, model change without a restart) needs the game, which this role does not start. The conductor should play the gun_model_simple, gun_model_fancy and both guns' 'custom model in the hand' scenarios before closing.

## Resolution

### 2026-12-28T18:03:59Z · @conductor

item_model_property answers gravrust_gun:custom_model and gravrust_gun:fancy_model from the client settings in force; compiled and unit tested, the in-game hand-model scenarios have not been played.
