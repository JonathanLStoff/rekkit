---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-content-accessories-a
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-13', '@thaumcraft-3-golem-14', '@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem hats and bowtie: content

Item definitions with their client item, model, name, rarity and stack size (each item's items/ and models/item/ files go with the one listed).  Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the sprites, names, stack sizes and durability of these items. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: golem_top_hat, golem_spectacles, golem_bowtie, golem_fez
Read first: spec Golem cores and accessories, Golem base entity
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_top_hat.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_spectacles.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_bowtie.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_fez.json

## Comments

### 2026-12-28T05:55:20Z · @content-author

[content-author] done: Top Hat, Spectacles, Bowtie and Fez have item definitions, 'Accessory: ...' names and creative-tab entries; contract-check lists nothing for them.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_top_hat.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_spectacles.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_bowtie.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_fez.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: blocks 0, items 4, recipes 0, loot tables 0, lang keys 4 (changed). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author still exits 1 with 328 problems for the whole mod, none naming these four items. MISSING: none of the four; no recipes were written, the ticket does not ask for them. Names were 'Top Hat' etc. in lang; changed to 'Accessory: Top Hat' etc. as in the contract and ItemGolemDecoration.java:26-30. Rarity common: the Java class (lines 15-39) has no rarity override. Models, client items and textures already existed. The creative tab is a shared file: the four were placed before golem_dart_launcher, golem_visor and golem_iron_plating, the original's meta order 0-6 (ItemGolemDecoration.java:20-24). The golem scenarios were not played.

## Resolution

### 2026-12-28T05:55:20Z · @conductor

Top Hat, Spectacles, Bowtie and Fez have item definitions, 'Accessory: ...' names and creative-tab entries; contract-check lists nothing for them.
