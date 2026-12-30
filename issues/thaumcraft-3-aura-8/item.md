---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-aura-glue
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-7', '@thaumcraft-3-config', '@thaumcraft-3-flux-3', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aura nodes in the world: saved and ticking

Keep the store as a Level attachment, run the due nodes from the level tick when their chunk is loaded, and offer the functions the other systems call: register a node, draw, test and give vis, spill flux, nearest node, node by key, change a node. Clear the store when the config asks for it. Queue events for the flux event ticket, one per tick. Add what the contracts need to prepare and read a node. Take each flux event off the queue whatever its outcome, so that a failed one never blocks the next. Done: the L3, L4 and L5 aura scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `render.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: aura_nodes, flux
Read first: spec Aura storage, Aura node engine, Engine support
Java: AuraWorldTicker#tickEnd
Files: mods/thaumrust_3/hooks/src/glue/aura.rs

## Comments

### 2026-12-28T05:05:56Z · @hook-engineer

[hook-engineer] partial: Aura nodes are saved with their level, ticked from the level tick, and offered to the other systems with node commands; code complete and 47 hooks tests pass. Left: rerun check-mods and agent-gate after the last edits, and cut 33 characters from world.md.
Files: mods/thaumrust_3/hooks/src/glue/aura.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/Cargo.toml, planning/mods/thaumrust_3.engine/world.md
STATUS: partial (token budget reached).

LEFT: (1) run `make check-mods MOD=thaumrust_3` and `make agent-gate MOD=thaumrust_3` once more. Both passed on the first compiling version, NOT rerun after the later edits (save once a tick, renames, formatting). `cargo test` of the hooks crate was run on the final code: 47 passed. (2) planning/mods/thaumrust_3.engine/world.md is 9,033 characters, 33 over its limit of 9,000. No scenario was played.

HOOKS: level_tick_post (server) -> glue::aura::tick -> updates due nodes in loaded chunks, rolls flux events, takes one event off the queue per tick, hands the nodes to the engine for saving. register_commands / run_mod_command -> glue::aura::commands / run_command -> `thaumrust_3 node add|clear|drain|flux|level|info`.

FOR CALLERS (glue::aura, all take host and work on the level the host is in): add_node, draw_vis (doit false only tests), give_vis, spill_flux, closest, within_base, is_nearby, node, change, pay. tick returns Ticked { update, event }; lib.rs drops it for now as `_ticked`.

DECISIONS: `node drain` draws all or nothing from the nodes that serve the position; `level`, `info` and `flux` use the nearest node at any distance, loaded or not. The event queue is per level and not saved. An event whose node is gone uses its turn and does nothing. remove_aura_nodes clears each dimension once per run of the game, so a second world opened in the same run is not cleared.

ENGINE FINDINGS: an attachment is encoded at every `set`, not at the world's save, so the whole store is encoded at most once per level tick and after each command; the cost grows with the number of nodes and was not measured. A Tag::String holds at most 65,535 bytes, so nodes are saved as JSON in a ByteArray. `execute in <dimension>` enters that level before the command runs, by reading levels.rs and its test, not by playing it.

OUTSIDE THE TICKET'S FILE LIST: I added `rekkit_core` to mods/thaumrust_3/hooks/Cargo.toml (as railcraft's hooks have it), because exchange::tick needs its XorShift64 and no crate already used re-exports it. Please confirm.

TESTS for the contract notes: part payment of a draw above 1, all four node types with flux after a reload, the cap of 100. The exact 50 of a major event and the Pure events are covered by the existing tests of tc::aura::flux.

LINT: clippy's messages on aura.rs are only unused functions, whose callers are other tickets.

GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 passed before the last edits; not rerun on the final code.

### 2026-12-28T05:07:53Z · @hook-engineer

[hook-engineer] done: Aura nodes are saved as a Level attachment and ticked from level_tick_post, with the functions other systems call, a flux event queue that gives one event per tick, and the operator commands the contracts use. No scenario has been played yet, and flux events have no effect until their caller is wired.
Files: mods/thaumrust_3/hooks/src/glue/aura.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/Cargo.toml, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: server level_tick_post -> glue::aura::tick -> runs the nodes whose turn it is in loaded chunks, queues flux events, takes one off the queue per tick whatever its outcome, keeps changed nodes in the attachment. register_commands -> glue::aura::commands -> `thaumrust_3 node add|clear|drain|flux|level|info`. run_mod_command -> glue::aura::run_command -> only for `thaumrust_3 node`.
API for other tickets (all on the host's current level): add_node, draw_vis (doit false only tests), give_vis, spill_flux, closest, within_base, is_nearby, node, change, pay(DueEvent). `tick` returns Ticked { update, event }: a flux event's cost is only taken when the caller calls `pay` after it worked.
remove_aura_nodes: each dimension's nodes are cleared the first time it is used in a run of the game; the config glue writes the option back as false. If a second world is opened in the same run, dimensions already cleared are not cleared again there.
GAPS: no horizon gaps found.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass (both rerun on the final files). cargo test (filter aura) 12/12 pass; the earlier agent recorded all 47 hooks tests passing. Clippy: no errors, but 'never used' warnings, 11 of them in aura.rs, for functions whose callers are other tickets.
NOT VERIFIED: no scenario was played (step 8), so saving through a real chunk or world reload is only shown by unit tests that write and read the attachment's NBT. All `thaumrust_3 node` verbs in the contracts were checked to exist here.
Contract notes covered by unit tests: a draw the nodes can only pay in part, all four types after a reload (glue/aura.rs); cap of 100, cost of 50 for a major event, the event table (src/aura/flux.rs, earlier ticket).
world.md: attachment lines corrected by the earlier agent; now shortened to 8,989 characters.

## Resolution

### 2026-12-28T05:07:53Z · @conductor

Aura nodes are saved as a Level attachment and ticked from level_tick_post, with the functions other systems call, a flux event queue that gives one event per tick, and the operator commands the contr
