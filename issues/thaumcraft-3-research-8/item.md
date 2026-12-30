---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-research
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-6', '@thaumcraft-3-research-7', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research items: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed). Notes and discovery are not in the creative tab. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: research_notes, discovery, scribing_tools, thaumonomicon
Read first: spec Research items
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/research_notes.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/discovery.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/scribing_tools.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumonomicon.json

## Comments

### 2026-12-28T06:08:46Z · @content-author

[content-author] done: Four research items authored (data, overlay models, tints, creative tab). check-mods passes; contract-check still lists one icon problem for each of the four, because the checker cannot find ss_core.png, a mod-wide fault outside these files.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/research_notes.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/discovery.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/scribing_tools.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/thaumonomicon.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/research_notes.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/discovery.json, mods/thaumrust_3/content/assets/thaumrust_3/items/research_notes.json, mods/thaumrust_3/content/assets/thaumrust_3/items/discovery.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: blocks 0, items 4, recipes 0, loot tables 0, lang keys 4 (already present). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author is NOT clean: 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' for each of the 4 items (209 problems of this kind over the whole mod), so the sprites were not verified by the checker. By hand: the asset-map indexes match the contract (notes 141 + overlay 139, discovery 142 + overlay 140, tools 143, book 158). No name, stack size, rarity or durability problem is listed for the 4 items. Nothing was seen in game. contract-check prints only 40 lines without VERBOSE=1, so grepping its normal output hides problems. Tint: the overlay (layer1) reads minecraft:custom_model_data colors[0], white by default; the base layer is constant white. MISSING: nothing in this ticket's scope; scribing tools recipes are not in the content yet (follow_up).

## Resolution

### 2026-12-28T06:08:46Z · @conductor

Four research items authored (data, overlay models, tints, creative tab). check-mods passes; contract-check still lists one icon problem for each of the four, because the checker cannot find ss_core.p
