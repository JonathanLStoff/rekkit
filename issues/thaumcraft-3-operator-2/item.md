---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:lk-test-commands
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@markedly-fixed-cactus', '@thaumcraft-3-aura-8', '@thaumcraft-3-aspects', '@thaumcraft-3-casting-4', '@thaumcraft-3-research-20', '@thaumcraft-3-flux-4', '@thaumcraft-3-config', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Operator commands for scenarios: node, aspect, vis

Register the root command `thaumrust_3`, for operators only, with `node`, `flux_event`, `aspect` and `vis` in exactly the spec's forms; o3-research-player adds `research`. `aspect` goes through one small trait that the crucible, alembic and jar tickets implement for their block entity; an unknown block or aspect answers with an error, never a panic. Declare the module in glue/mod.rs. Done: the hooks crate builds and unit tests cover parsing and each error. Also `config get|set` (Test commands section): in memory only, operators only like the rest. `node info` also answers the node's position, and `node list <x y z> <range>` answers every node in range with position, level, base and type. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): `aspect set|get` must call glue::blocks::alembic::set and get (thaumcraft-3-aspect-3); the command `thaumrust_3 vis <player> <amount>` for wands (thaumcraft-3-command-2). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Read first: spec Test commands, Engine support
Files: mods/thaumrust_3/hooks/src/glue/commands.rs, mods/thaumrust_3/hooks/src/glue/mod.rs

## Comments

### 2026-12-28T06:03:11Z · @hook-engineer

[hook-engineer] done: The operator commands node (with list), flux_event, aspect get|set, vis and config get|set are in and wired; unit tests and both checks pass. Not run in the game. aspect reaches only the alembic until the crucible and jar tickets add theirs.
Files: mods/thaumrust_3/hooks/src/glue/commands.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/aura.rs, mods/thaumrust_3/hooks/src/glue/config.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: register_commands -> glue::commands::register -> every usage at operator level 2. run_mod_command -> glue::commands::run -> node goes on to glue::aura, the rest is done there; research and generate are left to others. server_stopped -> glue::config::server_stopped -> drops what config set changed.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 142 hooks unit tests pass; clippy: in the changed files only 'never used' warnings on functions that wait for their callers (aura.rs, net.rs).

Outside the ticket's two files, because the ticket needs it: aura.rs (o2-aura-glue) already had the node commands; added node list and nearest(), made keep() public, and node add/flux/drain now answer with the node's state after them as the spec says, with node flux 0 adding nothing. config.rs keeps the options in memory with their text, so config set works by the names in the file and checks the type; each set leaks one small Config, as current() returns &'static. net.rs sends the changed config to all players.

Answers: node: 'Level L, base B, type, at x y z, aspect n...'; node list: '<n> aura nodes', then one such line each, nearest first; aspect: '<aspect>: <n>'; vis: 'vis: <n>'; config: '<option>: <value>'.
Choices: vis refuses more than the held wand can store; config set without a value empties a text option; flux_event fails with a message when the event does not work (chance, or a wisp or mob event, which flux_events.rs leaves to thaumcraft-3-flux-5). config set remove_aura_nodes true acts only on a dimension not yet opened in this run.

## Resolution

### 2026-12-28T06:03:11Z · @conductor

The operator commands node (with list), flux_event, aspect get|set, vis and config get|set are in and wired; unit tests and both checks pass. Not run in the game. aspect reaches only the alembic until
