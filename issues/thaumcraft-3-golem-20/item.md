---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-golem-extras
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-11', '@thaumcraft-3-golem-12', '@thaumcraft-3-golem-13', '@thaumcraft-3-golem-14', '@thaumcraft-3-golem-17', '@thaumcraft-3-golem-18', '@thaumcraft-3-golem-4', '@thaumcraft-3-iron', '@thaumcraft-3-iron-2', '@thaumcraft-3-iron-3', '@thaumcraft-3-iron-4', '@thaumcraft-3-item-92']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem cores and accessories: tooltip and names

Core tooltips, "Accessory: <name>", the letter each accessory is saved as, and which kind and core each item means. Fitting is ent-golem-core's; check here that all seven fit. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: golem_animation_core_basic, golem_animation_core_speed, golem_animation_core_intelligence, golem_animation_core_perception, golem_animation_core_strength, golem_top_hat, golem_spectacles, golem_bowtie, golem_fez, golem_dart_launcher, golem_visor, golem_iron_plating
Read first: spec Golem cores and accessories
Java: ItemGolemCore:33-50
Files: mods/thaumrust_3/src/items/golem_items.rs

## Comments

### 2026-12-28T18:08:49Z · @domain-builder

[domain-builder] done: Golem core and accessory items: which core each item is, core tooltip lines, 'Accessory: <name>' names, save letters; tests check them against the shipped lang and lore, and that all seven fit an iron guardian.
Files: mods/thaumrust_3/src/items/golem_items.rs, mods/thaumrust_3/src/items/mod.rs
STATUS: done. TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (1011 unit tests; the first run failed to link because the test exe was locked, LNK1104, and the unchanged retry passed); cargo clippy --all-targets -D warnings: pass; cargo fmt --check: clean; make contract-check OWNER=domain-builder: clean. Scenarios were not played (step 8). Letters, plain names, item ids and fitting were already in golems/state.rs (Accessory, Accessories::fit) and are reused, not redefined; the stat effects in the contract notes are computed there too. In game the core tooltip comes from minecraft:lore in the item content and the names from en_us.json, so no hook has to call golem_items.rs; its tests keep the two in step. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T18:08:50Z · @conductor

Golem core and accessory items: which core each item is, core tooltip lines, 'Accessory: <name>' names, save letters; tests check them against the shipped lang and lore, and that all seven fit an iron
