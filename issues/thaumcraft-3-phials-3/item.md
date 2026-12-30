---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-phials
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-phials', '@thaumcraft-3-phials-2', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Phials, wisp essence, jar item: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). One item each with an aspect component, tinted by the aspect; all 48 in the creative tab. The jar item is not in the tab on its own. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: glass_phial, essentia_phial, wisp_essence, jar_of_essentia
Read first: spec Phials and wisp essence, Jar of Essentia
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/glass_phial.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/essentia_phial.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wisp_essence.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/jar_of_essentia.json

## Comments

### 2026-12-28T06:05:51Z · @content-author

[content-author] done: Item definitions, aspect-tinted client items, models, lang keys and 97 creative-tab entries for glass_phial, essentia_phial, wisp_essence and jar_of_essentia. check-mods passes; contract-check still lists an 'icon: no ss_core.png in the archives' line for three of them, as it does for the mod's other sheet textures. Not seen in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/glass_phial.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/essentia_phial.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/wisp_essence.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/jar_of_essentia.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/assets/thaumrust_3/items/essentia_phial.json, mods/thaumrust_3/content/assets/thaumrust_3/items/wisp_essence.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/essentia_phial.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/jar_of_essentia.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
STATUS: done
COUNTS: 0 blocks, 4 items, 0 recipes, 0 loot tables, 3 lang keys added and 1 changed; tab: glass phial + 48 essentia phials + 48 wispy essences, in EnumTag order, appended at the end; jar of essentia not in the tab.
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author: fails with 327 problems for the mod; for these items only 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' on glass_phial, essentia_phial and wisp_essence. Compared by script instead: see SPRITES.
SPRITES: textures compared with cells 176, 177 and 179 of assets/decompiled/Thaumcraft/thaumcraft/resources/ss_core.png.
DATA FORM: the aspect is minecraft:custom_data {aspect: "<key>"}, as own.json. The two client items select on minecraft:component custom_data, which matches only when custom_data is EXACTLY {aspect: key}: native code must add no other entry to it, or the tint is lost and the stacks do not merge with the tab's. An essentia phial without data draws as the empty phial.
LANG: 'Essentia <aspect>' was a placeholder shown literally; the key is now 'Essentia' (no data), and item.thaumrust_3.essentia_phial.of = 'Essentia %s', item.thaumrust_3.jar_of_essentia.of = 'Jar of %s', item.thaumrust_3.jar_of_essentia.holds = 'Holds %s essentia' are there for the native names and tooltip. No item_name component is stored.
RARITY: ItemEssence and ItemWispEssence have no rarity method, nor does the outline of ItemJarFilledItem: common, so none is written.
MISSING: the jar item's fluid (native, or data with custom_model_data; see follow_ups).

## Resolution

### 2026-12-28T06:05:51Z · @conductor

Item definitions, aspect-tinted client items, models, lang keys and 97 creative-tab entries for glass_phial, essentia_phial, wisp_essence and jar_of_essentia. check-mods passes; contract-check still l
