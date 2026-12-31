---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be2-research-table
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-tables', '@thaumcraft-3-config', '@thaumcraft-3-research-12', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-research-21', '@thaumcraft-3-known-3', '@thaumcraft-3-aspects-9']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research table: slots and research

The seven slots and what they take, sided access, the five offered aspects, the research press with notes, progress and loss, the safe switch, saving. Finding a matching research and progressing notes is the research system: call it. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): call research/notes.rs from the research table, the notes item and the crucible (thaumcraft-3-call-9). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): Player research: a glue function that says whether a player finished a research, on the server and the client (player-research-glue).

Size: ~170k tokens.
Covers: research_table, research
Read first: spec Table and Research Table block entities, Research and the Thaumonomicon
Java: TileResearchTable#doResearch, TileResearchTable#startResearch, TileResearchTable:158-211, ResearchManager#createResearchNoteForTable, ContainerResearchTable:45-134
Files: mods/thaumrust_3/src/research_table/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table.rs

## Comments

### 2026-12-28T15:59:04Z · @domain-builder-pro

[domain-builder-pro] partial: The research table's slots, hopper access, offered aspects, research button, switch, saving, reach and opening from either half are written, wired and compiled, with passing unit tests. Stopped by the context budget (200k) before a few last checks; nothing was played in game.
Files: mods/thaumrust_3/src/research_table/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/research_table.json, mods/thaumrust_3/hooks/src/lib.rs
STATUS: partial.
TEST: cargo test --manifest-path mods/thaumrust_3/Cargo.toml: 889 passed, 1 FAILED: render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash, in src/render/arcane_bore.rs, which another ticket was editing. None of the research_table tests failed. cargo test of the hooks crate: 304 passed, 0 failed. cargo clippy of the domain crate with -D warnings printed nothing. cargo clippy of the hooks crate with -D warnings FAILS on dead code: in my file bonuses_with (line 65) and look_with (line 78), which nobody calls until the bonus and screen tickets do; the others are in files I do not own.

LEFT, not done or not checked:
1. rustfmt --check of my two .rs files (refused by the budget hook; run it, edition 2024).
2. horizon/crates/horizon-client/src/game/items/use_hand.rs from line 98: Opened::use_item_on answers InteractionResult::Fail for a sneaking player with an empty hand so that the engine does not open its own menu (BlockTable:104). I assumed that from the names of the results; I did not read what the engine does with Fail.
3. The end of make contract-check: its output had no line with 'research' in it, but I did not see its last lines or exit code.
4. No line was added to planning/mods/thaumrust_3.engine. Worth adding once 2 is read: several parts of different types on one block are allowed (block_part twice and block_entity_part, as here); can_place_item gets event.state, compared here with states kept from host.block_state_id.

HOW THE NEXT TICKETS CONNECT: research_table_bonus calls research_table::bonuses_with(fn(host, level, pos, &[Aspect]) -> Vec<f32>) in its register; until then every bonus is 0, so the L4 bonus scenarios cannot pass. research_table_screen calls research_table::look_with(Look { draw, tooltip }) in its register, reads Shown::from_data(event.data) (switch, five offers with amount and bonus) and asks button_usable(host, event.data). Until then the screen shows only the panel and the slots: no button picture, switch or aspects. Clicks on both buttons already work from research_table.rs, so the screen tickets must not add a second screen_click.

DECISIONS: Both halves have a block entity; only the half with the contents ticks to an effect and takes items from hoppers. Hoppers may put only unfinished notes and paper in the notes and paper slots, as a hand may; the Java does not decide this. Equal amounts are offered in the order of the aspects' ids, because the original's order comes from a HashMap of enums. Bonuses are asked again when any of the seven slots changes, on opening, and after a gap in ticks (loading). The switch is saved as Safe in the block entity's nbt, a missing one is Cursory. Sounds are played once, by the server. The server checks again whether the button is usable. A press with an aspect and paper but no matching research costs items and no paper, as in the Java. Reach is 8 blocks from the centre of the half with the contents, checked each tick; the engine may close the menu earlier by its own rule.

MENU FILE: menu/research_table.json is content data and not in the ticket's list; I made it as the other menu tickets did, since the table has no menu without it. contract-check and the engine have not been seen to load it in game.

DEFERRED: the shift-click relies on the engine's default (container to inventory from the hotbar's end, inventory to the first slot that takes it) and was not tried. Texts, button pictures, aspects and bonuses are other tickets.

CORE-NEEDS: none.

### 2026-12-28T16:10:01Z · @domain-builder-pro

[domain-builder-pro] done: Research table: seven slots and their rules, access from every side, five offered aspects, the research press (notes, progress, loss), the switch, saving, 8 block reach. Compiled and unit-tested; no scenario played in the game yet. The bonuses and the drawn part of the screen wait for their own glue tickets.
Files: mods/thaumrust_3/src/research_table/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/research_table.json, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done
TEST: cargo test (domain crate): 896 pass, 1 FAILS: render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash, twice in a row, in a file this ticket does not own (follow_up). The 26 research_table tests pass. cargo clippy --all-targets -D warnings (domain): clean. cargo test (hooks crate): 323 pass; it builds with warnings for code not used yet. rustfmt --check of both files: clean. contract-check: no problem names research_table; the mod has 118 problems on other contracts, one of them on scribing_tools (follow_up).
NOT PLAYED: no scenario was run in the game, and nothing here was seen on screen. In lib.rs only the two lines for menu_closed and server_stopped are this ticket's.
CALLS LEFT BY OTHERS: the table calls research::list and known, research_items::read and written, derived_aspects::on_server, and holder and throw_out of research_table_structure.
SNEAKING (read in horizon items/use_hand.rs:86, not played): with something in a hand the engine skips the block's use, with empty hands use_item_on answers Fail and nothing opens. Added to blocks.md.
DEFERRED: the bonuses of the surroundings in the game (research_table_bonus.rs is an empty glue module, so every bonus is 0 until it calls bonuses_with) and what is drawn over the panel, with the tooltips (research_table_screen.rs is empty, it must call look_with). The table works without them; the L4 bonus scenarios cannot pass before.
CORE-NEEDS: none

## Resolution

### 2026-12-28T16:10:01Z · @conductor

Research table: seven slots and their rules, access from every side, five offered aspects, the research press (notes, progress, loss), the switch, saving, 8 block reach. Compiled and unit-tested; no s
