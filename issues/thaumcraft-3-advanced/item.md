---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-golems-advanced
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem', '@thaumcraft-3-textures-5', '@thaumcraft-3-golem-4', '@thaumcraft-3-mirrors', '@thaumcraft-3-mirrors-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Advanced golem screens

Six slots each with a colour picker, the clay one also with the amount switch, and the six lines. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): golem screens register with golems::body::set_screen and pause the golem (thaumcraft-3-golem-22); golem screens must register with golems::body::set_screen and pause the golem (thaumcraft-3-golem-25). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: golems
Read first: spec Golem screens
Java: GuiGolemClayAdvanced:28-120, GuiGolemClayAdvanced:153-183, ContainerGolemClayAdvanced:8-82
Files: mods/thaumrust_3/src/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens_advanced.rs

## Comments

### 2026-12-28T07:07:44Z · @domain-builder

[domain-builder] done: The advanced clay and stone golem screens are written and wired: six slots, a colour picker each, the clay one's amount switch, the six lines, and the golem pauses while open. Unit tests, clippy on the domain crate and contract-check pass; nothing has been played in the game yet.
Files: mods/thaumrust_3/src/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_clay_advanced.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/golem_stone_advanced.json, planning/mods/thaumrust_3.engine/screens.md
STATUS: done. TEST: cargo test --manifest-path mods/thaumrust_3/Cargo.toml: pass (468 in the main suite). cargo clippy, same crate, --all-targets -D warnings: pass. make contract-check OWNER=domain-builder: matches. The hooks crate compiles; its clippy with -D warnings fails on unused functions, none in this ticket's files (aspect_table, aura, alembic, crucible and others, which later tickets are to call). NOT RUN: the scenarios (step 8). WIRING: both screens register with golems::body::set_screen and call body::pause / body::resume (asked for by thaumcraft-3-golem-22 and -25); three lines in lib.rs: tick, stopped, closed. The menu jsons are new, as the plain golem screens' ticket made its own. CHOICES: the line is drawn by the server on opening and sent with the colours, so it stays the same while the screen is open. The golem's place and size in the panel are those of golem_screens.rs, by eye, not checked in play. Shift-click keeps to 1 item a slot in the stone golem; the original ignored that limit (ContainerGolemStoneAdvanced:66), the contract's note leaves that untested and its [b] scenario expects single items. The colour name on hover is unit-tested, as no scenario can read it. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:07:44Z · @conductor

The advanced clay and stone golem screens are written and wired: six slots, a colour picker each, the clay one's amount switch, the six lines, and the golem pauses while open. Unit tests, clippy on th
