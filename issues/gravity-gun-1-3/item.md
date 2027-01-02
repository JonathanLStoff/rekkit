---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun
labels:
- step:1
- mod:gravrust_gun
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: 1 Spec, part items

## Description

## Comments

### 2026-12-28T15:09:37Z · @spec-writer

[spec-writer] done: Part items written: 2 items, recipes, held-gun rules, pose and held models; 13 tickets, 1120k tokens, clean in the ticket check.
Files: planning/mods/gravrust_gun.parts/items.md, planning/mods/gravrust_gun.parts/items.features.json, planning/mods/gravrust_gun.tickets/items.json
STATUS: done
SPEC: planning/mods/gravrust_gun.parts/items.md
TICKETS: 13 tickets, 1120k tokens. Key in another part: items-held-clicks is after entities-wiring (both edit hooks/src/lib.rs).
COUNTS (registered, outlined): items 2, 2 (one item id, two damage values); recipes 2, 2; item renderers 1, 1; item click vetoes 3, 3; entity-interact veto 1, 1; tooltip lines 1, 1; creative tab entries 2, 2; held model geometries 2 classes, 2 (box data is part other's). Blocks, block entities, GUIs, key bindings in this part: none.
NEEDED FROM other, as tickets that must come before mine (add the keys to `after`):
 - box data of ModelGravityGun and ModelGravityGunFancy as mods/gravrust_gun/art/models/simple.json and fancy.json (format under 'Held gun model files'): before items-model-simple and items-model-fancy
 - settings equipGraviGunSound: before items-held-pose; customModel, forceCustomModel: before items-model-choice
 - the equip sound file and sounds.json: before items-held-pose
SHARED FILES for other to order after: hooks/src/lib.rs after items-model-choice (my last ticket on it); asset-map.json (sounds) after items-fancy-textures.
HOOKS: client_click_input, left_click_block, attack_entity, on_item_use_first, use_item, entity_interact, item_tooltip, get_arm_pose, should_cause_reequip_animation_in_slot, client_tick_post, item_model_property. The map's register_special_model_renderer and render_hand are not needed: models are plain JSON.
CORE: none.
UNVERIFIED: the pose table uses 1.4.7 vanilla and Forge hand transforms from knowledge (no source in our packs; the Forge file was not found at the URL tried); needs a screenshot comparison. No engine code was run.
OPEN: 2 (pose table; Fast/Fancy preset)

## Resolution

### 2026-12-28T15:09:38Z · @conductor

Part items written: 2 items, recipes, held-gun rules, pose and held models; 13 tickets, 1120k tokens, clean in the ticket check.
