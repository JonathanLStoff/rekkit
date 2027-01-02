---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-robes
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-robes', '@thaumcraft-3-robes-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Robes and Thaumometer: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). Armour values, uses, equipment assets and repair with enchanted fabric. The thaumometer has two layers. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: thaumaturges_robe, thaumaturges_leggings, thaumaturges_boots, thaumometer
Read first: spec Goggles, robes and Traveller boots, Repair by vis, Thaumometer
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumaturges_robe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumaturges_leggings.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumaturges_boots.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumometer.json

## Comments

### 2026-12-28T06:16:46Z · @content-author

[content-author] done: Robe, leggings, boots and thaumometer have their item data, worn layer, enchantable tags, two-layer thaumometer model and creative-tab entries. check-mods passes; contract-check's only problem for the four is the icon comparison, which cannot run because asset-map.json names no source archive.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumaturges_robe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumaturges_leggings.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumaturges_boots.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumometer.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/assets/thaumrust_3/equipment/robes.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/thaumometer.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/chest_armor.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/leg_armor.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/foot_armor.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/durability.json, mods/thaumrust_3/content/data/minecraft/tags/item/enchantable/equippable.json
STATUS: done
COUNTS: blocks 0, items 4, recipes 0, loot tables 0, lang keys 4 (already present, unchanged)
CHECK: make check-mods MOD=thaumrust_3 pass
CONTRACT-CHECK: not clean for the mod: 327 problems for content-author. One each for these four items: 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json'; no name, stack size or durability problem is reported for them. The sprites are therefore NOT verified against the original by the check. The rest I saw are other tickets' entries.
MISSING: none
No contract scenario was run. Vis discount, mending by vis and the turning needle are native code, not in this ticket.
Choices: robes use the iron armour templates with armour, durability, enchantability 25, repair item and worn layer replaced (robes.png, robes_1 on the body and feet, robes_2 on the legs); equip sound is the generic one. They are in the minecraft enchantable/* tags, not chest_armor/leg_armor/foot_armor, so they can be enchanted but not trimmed. The thaumometer uses the iron_nugget template (no use of its own).

## Resolution

### 2026-12-28T06:16:47Z · @conductor

Robe, leggings, boots and thaumometer have their item data, worn layer, enchantable tags, two-layer thaumometer model and creative-tab entries. check-mods passes; contract-check's only problem for the
