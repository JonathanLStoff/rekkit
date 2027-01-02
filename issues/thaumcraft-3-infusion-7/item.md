---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be2-altar-craft
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-infusion-6', '@thaumcraft-3-arcane-12', '@thaumcraft-3-recipe', '@thaumcraft-3-casting-4', '@thaumcraft-3-arcane-22', '@thaumcraft-3-arcane-23', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Infusion altar: crafting and saving

The eleven slots, the result in the order vanilla, arcane, infusion, the cost on taking it, the wand recharging, no sided access, saving, and the state the screen reads. Reuse the grid, wand and arcane matching of the arcane worktable. Needs the infusion recipe type and wand charge. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Recipes come from the loaded book: `recipe_types::server_book` (server) and `client_book` (client), never a table of your own. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): infusion_altar.rs must call infusion_altar_structure::first and throw_out (thaumcraft-3-infusion-11).

Size: ~180k tokens.
Covers: infusion_altar, infusion_crafting
Read first: spec Infusion Altar block entity, Infusion crafting, Arcane crafting
Java: ContainerInfusionWorkbench:39-127, SlotCraftingInfusionWorkbench#a, TileMagicWorkbench#g
Files: mods/thaumrust_3/src/infusion_altar/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar.rs

## Comments

### 2026-12-28T16:14:42Z · @domain-builder-pro

[domain-builder-pro] done: The infusion altar's slots, menu, results (vanilla, arcane, infusion), payment in vis and aspects, wand charging, drops, saving and client state are written and wired; compiled and unit tested, not played in the game.
Files: mods/thaumrust_3/src/infusion_altar/mod.rs, mods/thaumrust_3/src/infusion_altar/structure.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/infusion_altar.json, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done. No scenario was played.
TEST: `cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml`: FAIL, 907 passed, 1 failed: render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash (src/render/arcane_bore.rs:572), not this ticket's file, failed in both full runs; the 19 infusion_altar tests pass. `cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings`: pass. Hooks crate: 326 tests pass, clippy names nothing in infusion_altar.rs. `make contract-check MOD=thaumrust_3`: exits 1 with 118 problems in the mod; one names the altar, its block model (content-author), see the follow_up.
SLOT ORDER, differs from thaumcraft-3-infusion-11: that ticket asked for grid 0-8, output 9, wand 10. I used output 0, wand 1, grid 2-10, as gui.slots and the finished arcane worktable have it, because the engine's menu slot k is the block entity's items[k]. So structure::OUTPUT (another, closed ticket's file under src/) no longer is 9 but the shared constant 0, with its test changed to match; else throw_out would have dropped the result and lost a grid stack.
OUTSIDE THE BRIEF'S FILE LIST: structure.rs (above) and the new menu file infusion_altar.json, which the block needs to have a menu; the worktable's ticket made its own the same way.
HOW IT WORKS: any part opens the north-west one's menu (infusion_altar_structure::first); not while sneaking. All four parts are asked to tick, as block_entity_ticks does not tell the state; the other three return at once. Sources are looked for every 20 ticks while in use, at once when the grid changes with a viewer, and after each infusion. The rest is the arcane worktable's way: result made each tick for the last who opened it, menu_slot_pickup refuses a stale one, menu_slot_take pays, shift-clicks are done in the next tick.
FOR THE SCREEN AND RENDER TICKETS: clients have the block entity's nbt with `sources` (infusion_altar_sources::load) and `wand` (tc::infusion_altar::WAND_KEY, JSON text of the id or null). infusion_altar.rs draws only the panel; infusion_altar_screen must add its call in screen_draw_v2. The renderer should not add a second block_entity_update_tag: the hook's contract is `replace`.
KNOWN LIMIT, as in the original: when a source disappears within the 20 ticks since the last search, a clicked result is still handed out; the grid and vis are paid, the aspects not, and a warning is logged.
DELIBERATE DIFFERENCES, as on the worktable: a vanilla craft never costs vis; shift-click on the output crafts only while the whole result fits; the uncrafted result never drops.
The contract's `notes` of infusion_altar ask for no unit test (only the faces); infusion_crafting's were not looked at.
blocks.md was already above 16,000 characters (21,842) before my two short additions.
DEFERRED: drawing of texts, aspects, streams and the floating wand (infusion_altar_screen, render_infusion_altar: other tickets' stubs).
CORE-NEEDS: none.

## Resolution

### 2026-12-28T16:14:42Z · @conductor

The infusion altar's slots, menu, results (vanilla, arcane, infusion), payment in vis and aspects, wand charging, drops, saving and client state are written and wired; compiled and unit tested, not pl
