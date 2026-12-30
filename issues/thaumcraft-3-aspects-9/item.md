---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:o3-derive-glue
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects-7', '@thaumcraft-3-aspects-8', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aspects of any item in the world

Feed the loaded crafting, arcane, infusion and crucible recipes, tags and container items to the rules, pass the result to the aspect table's function for complex entries, forget it when data is reloaded, and offer one call: the aspects of this stack, with or without its bonuses. Work out on demand, never all items at start. Must also answer on the client, for the screen display. Done: the L3 scenarios of derived_aspects pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): aspects of items on a client of a remote server (thaumcraft-3-aspects-10); aspects of xychorium, xychoridite and natural aluminium (thaumcraft-3-aspects-11); load the other mods' object aspects in the hooks (thaumcraft-3-load). Also left for it by others (detail in issues/<name>/item.md): feed the game's recipes into aspects::derive and use it for look-ups (thaumcraft-3-feed). Recipes come from the loaded book: `recipe_types::server_book` (server) and `client_book` (client), never a table of your own. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: derived_aspects
Read first: spec Aspects worked out from recipes, Bonus aspects of gear, Engine support
Files: mods/thaumrust_3/hooks/src/glue/derived_aspects.rs

## Comments

### 2026-12-28T15:45:08Z · @hook-engineer

[hook-engineer] done: Any stack's aspects can be asked for on the server and the client, from the loaded crucible, arcane, infusion and crafting recipes, with or without bonuses. Unit tests and checks pass; nothing was played in the game, and nothing calls it yet, so the derived_aspects scenarios have not run.
Files: mods/thaumrust_3/hooks/src/glue/derived_aspects.rs, mods/thaumrust_3/hooks/src/glue/aspect_table.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/src/net.rs, planning/mods/thaumrust_3.engine/items.md
HOOKS: tags_updated, recipes_received -> derived_aspects::forget -> look-ups gather the recipes anew. add_server_reload_listeners -> aspect_table::Loader -> now also loads tc::aspects::objects_mods before the files (thaumcraft-3-load). player_logged_in, datapack_sync (reload) -> aspect_table::logged_in / sync -> send the data packs' entries to the client in parts (message 111, tc::net::{table_messages, TableParts}; thaumcraft-3-aspects-10). player_logged_out, client_player_logging_out, server_stopped -> drop what was kept.
CALLS FOR OTHERS: glue::derived_aspects::on_server(host, &ItemStack, Bonus) and on_client(&dyn ClientHost, &ItemStack, Bonus) -> AspectList, empty for none. aspect_table::{aspects_of, set_derive, table} had no callers and are gone; use these instead.
Outside my own paths I changed src/net.rs (the message), glue/net.rs and glue/aspect_table.rs, because the ticket's text asks for the client's table and the other mods' entries.
GEAR: other mods' armour, swords, tools, hoes, shears and bows get their bonus from the game's tags and prototype numbers. For a tool whose material has its own 'incorrect_for' tag the harvest level is guessed from durability.
NOT CONFIRMED: sending to a remote client is compiled and its parts are unit tested, but no remote client was tried. The unused-code warnings for these functions stay until the callers exist.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test: hooks 298 passed, domain crate 821 passed. cargo fmt --check names src/arcane_bore_screen.rs, which is another ticket's.

## Resolution

### 2026-12-28T15:45:08Z · @conductor

Any stack's aspects can be asked for on the server and the client, from the loaded crucible, arcane, infusion and crafting recipes, with or without bonuses. Unit tests and checks pass; nothing was pla
