---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:bl-warded-stone
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-warded-5', '@thaumcraft-3-warded-6', '@thaumcraft-3-warded-7', '@thaumcraft-3-warded-8', '@thaumcraft-3-warded-9', '@thaumcraft-3-warded-10', '@thaumcraft-3-owned', '@thaumcraft-3-warded-13', '@thaumcraft-3-config', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Warded stones: owner, restoring, wand

Puts the 16 stones on the shared owned-block rules of src/warding.rs (from be2-owned; use its functions, do not copy them): the placer owns it, survival players cannot break it, explosions and pistons do nothing, whatever else removes it is put back on the next tick with its owner, the owner takes it back with a wand. Follows the wardedStone switch: hardness 10 and a drop when off. The colour is a tooltip line. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): use the config values in warded stone, Thaumonomicon and portable hole, then run the 5 L3 config scenarios (thaumcraft-3-use-2). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: black_warded_stone, red_warded_stone, green_warded_stone, brown_warded_stone, blue_warded_stone, purple_warded_stone, cyan_warded_stone, light_gray_warded_stone, gray_warded_stone, pink_warded_stone, lime_warded_stone, yellow_warded_stone, light_blue_warded_stone, magenta_warded_stone, orange_warded_stone, white_warded_stone
Read first: spec Warded stones, Owned blocks
Java: BlockWarded:53-90, WorldTicker:78-98, WorldTicker#addBlockToRestore, ItemWandCasting:150-162
Files: mods/thaumrust_3/src/warded_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_stone.rs

## Comments

### 2026-12-28T15:27:32Z · @domain-builder-pro

[domain-builder-pro] done: The 16 warded stones are registered on the shared warding rules (owner, no survival breaking, put back, owner's wand), with their tooltip line, piston immunity, world tint, and removal from the creative tab when allow_warded_stone is off. Compiled and unit tested, not played in the game.
Files: mods/thaumrust_3/src/warded_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_stone.rs, mods/thaumrust_3/src/warding.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/src/block_tints.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done. TEST: cargo test --manifest-path mods/thaumrust_3/Cargo.toml --lib: pass (765; the 7 of warded_stone again after formatting); cargo test on mods/thaumrust_3/hooks/Cargo.toml: pass (275); clippy: the domain crate is clean, the hooks crate has warnings but none in the files of this ticket. make contract-check MOD=thaumrust_3 still exits 1 with 120 problems for the whole mod: 33 name warded stones, all [scenario -> test-smith] (see the follow_up), none for this role. SCENARIOS: none was played, neither the stones' nor the 5 L3 config scenarios of thaumcraft-3-use-2; they wait for step 8. DONE: thaumcraft-3-16: the block JSON files exist, so DEFINED and its test are gone and warding registers all of BLOCKS, stones included. That was needed for every rule here: owner, digging, restoring, drops and wand were already written in glue/blocks/warding.rs and only skipped the stones. allow_warded_stone (thaumcraft-3-use-2) is read for all of these and now for the creative tab. UNIT TESTS: colour names' list and tints (all 16 against BlockWardedItem.colors), hardness -1 and resistance 599.4 in the block JSON, own drop in the loot table, a second player's and a guest's wand, no owner, option off (any wand, not put back, hardness 10, hidden from the tab). The tooltip and piston hooks themselves have no unit test. ENGINE REFERENCE: CreativeTabEdit::Remove added to items.md, looked up in horizon/crates/horizon-mod-vocab/src/item/creative_tabs.rs. The brief cut the Java at its 12,000 token limit (the ticket's 16 near-identical contracts fill it); I read BlockWarded and BlockWardedItem with make java-show. DEFERRED: hand drops with the option off, see the first follow_up. CORE-NEEDS: none.

## Resolution

### 2026-12-28T15:27:32Z · @conductor

The 16 warded stones are registered on the shared warding rules (owner, no survival breaking, put back, owner's wand), with their tooltip line, piston immunity, world tint, and removal from the creati
