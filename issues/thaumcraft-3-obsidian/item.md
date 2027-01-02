---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:bl-totem
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@markedly-fixed-cactus', '@thaumcraft-3-flowers', '@thaumcraft-3-flowers-2', '@thaumcraft-3-flowers-3', '@truly-astonishing-transport']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Obsidian totem: the carved sides

Sets the part and the arrangement of the carvings when it is placed and when the block above or below changes, also for totems placed by world generation. Keep the original remainder for negative coordinates, where the order of the sides turns round. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): obsidian_totem has no block definition, so no node magnet can be built (thaumcraft-3-obsidian-3).

Size: ~80k tokens.
Covers: obsidian_totem
Read first: spec Obsidian Totem and Obsidian Tile
Java: BlockCosmeticSolid:36-51
Files: mods/thaumrust_3/src/obsidian_totem.rs, mods/thaumrust_3/hooks/src/glue/blocks/obsidian_totem.rs

## Comments

### 2026-12-28T14:15:38Z · @domain-builder

[domain-builder] done: The obsidian totem picks its sides (single, body, or top with one of 10 carving arrangements) when placed and when the block above or below changes; world generation code gets the state name from Look::state.
Files: mods/thaumrust_3/src/obsidian_totem.rs, mods/thaumrust_3/hooks/src/glue/blocks/obsidian_totem.rs, planning/mods/thaumrust_3.engine/blocks.md
TEST: cargo test pass (606); cargo clippy -D warnings on the domain crate pass; contract-check OWNER=domain-builder clean; the hooks crate compiles with cargo clippy without -D warnings (with it, unused functions in other tickets' files fail). No scenario was played (step 8). The contract has no notes asking for tests; the tests cover the Java formula at all remainders including negative ones, the 10 models' faces against it, and the look rules. DEFERRED: world generation does not place totems yet; that is in two open tickets (follow_up). CORE-NEEDS: none. The block definition reported missing in thaumcraft-3-obsidian-3 exists. ENGINE: on_place runs for players, commands and set_block, not with UPDATE_SKIP_ON_PLACE; noted in blocks.md, which is slightly over its 16,000 character limit.

## Resolution

### 2026-12-28T14:15:38Z · @conductor

The obsidian totem picks its sides (single, body, or top with one of 10 carving arrangements) when placed and when the block above or below changes; world generation code gets the state name from Look
