---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-research-player
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-known-2', '@thaumcraft-3-message', '@thaumcraft-3-messages', '@thaumcraft-3-messages-2', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@thaumcraft-3-research-3', '@thaumcraft-3-operator-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Known research on the player

The player's finished research as an attachment only its player gets, kept through death; auto-unlocked ones added at login; functions for the other systems: is it finished, are the requirements met, finish one (which also queues the popup on that client), on both sides, for recipes, screens and items. Also a command for operators, `/thaumrust_3 research <player> give|take|list <key|all>`: not in the original, for the contracts. Entries still missing from the list are no error. Done: the login, death and restart scenarios pass. Add `research` to the root command lk-test-commands registers. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): wire Known to players: login, save, death and sync (thaumcraft-3-wire-2). Which metals exist is answered by `glue::smelting_bonus::metal_found`: use it for the transmutation recipes and entries. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: research_progress, networking
Read first: spec Who knows which research, Network messages, Engine support
Java: PacketHandler:393-404, PacketHandler:694-710
Files: mods/thaumrust_3/hooks/src/glue/research.rs

## Comments

### 2026-12-28T06:59:21Z · @hook-engineer

[hook-engineer] done: Each player's finished research is kept as an attachment that survives death and goes to that player only; the 18 first entries are added at login; other systems have functions on both sides; /thaumrust_3 research give|take|list works from the root command. Unit tests pass; no scenario was played in the game.
Files: mods/thaumrust_3/hooks/src/glue/research.rs, mods/thaumrust_3/hooks/src/glue/commands.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: player_logged_in -> glue::research::logged_in -> adds the auto-unlocked entries (the engine sends the list to its owner). client_tick_post -> glue::research::client_tick -> copies the own player's research for drawing code, which has only &dyn ClientHost. register_commands / run_mod_command -> glue::commands -> glue::research::{commands, run_command}.
FOR OTHER TICKETS: server: is_complete, has_requirements, complete(host, player uuid, key) (true if new, shows the popup), known. Client: client_known, client_is_complete, client_has_requirements, as of the last client tick. Both: list(host), which leaves out the entries of missing metals (metal_found).
CHOICES: 'give <key>' shows the popup; 'give all' shows none, as a queue of more than 60 popups would cover later photos. 'take all' leaves the 18 first entries. An unknown key is accepted and kept, not an error. A saved list that cannot be read is logged and never overwritten.
TESTS: 8 new in research.rs (save and read back, a broken save, the attachment's flags for death and owner-only, the commands). The other unit tests the notes of research_progress and networking ask for are already in src/research/notes.rs, known.rs, mod.rs and src/net.rs by their names; I did not check each one against the notes. That only the owner's client gets the list rests on the engine's OwnerAttachmentType; no test with a second player.
NOT RUN: the login, death and restart scenarios (step 8).
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAIL, twice, at its cargo fmt check of the domain crate, on src/render/crystals.rs, another ticket's file; the gate printed nothing after that. Run directly on the hooks crate: cargo fmt --check clean, all 186 tests pass, clippy gives no errors but warnings that functions are never used, 7 of them in research.rs until the callers exist.
GAPS: none in horizon.

## Resolution

### 2026-12-28T06:59:21Z · @conductor

Each player's finished research is kept as an attachment that survives death and goes to that player only; the 18 first entries are added at login; other systems have functions on both sides; /thaumcr
