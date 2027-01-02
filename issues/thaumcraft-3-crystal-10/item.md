---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-core
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-crystal-7', '@thaumcraft-3-aura-8', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Crystal core: the node magnet

Spin-up, the check of the eight pillar blocks, finding and pulling the node, its vis cost, stopping, saving. Building it with a wand is the multiblock part, which calls activate. Vis, nodes and flux come from the aura system; put calls to it behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): the crystal core calls particle_block::block_runes (thaumcraft-3-crystal-12). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~130k tokens.
Covers: crystal_core, node_magnet
Read first: spec Crystal Core block entity, Node magnet and crystal storage
Java: TileCrystalCore:26-56, TileCrystalCore:92-170
Files: mods/thaumrust_3/src/crystal_core.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_core.rs

## Comments

### 2026-12-28T06:42:29Z · @domain-builder-pro

[domain-builder-pro] done: The crystal core works as TileCrystalCore does: spin-up and down, pillar check, finding and pulling the node, 1 vis every 80 ticks, taking the node in, stopping, saving, and the pillar runes on the client. Unit tests and clippy pass; no scenario was played, and nothing calls activate yet.
Files: mods/thaumrust_3/src/crystal_core.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_core.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done. TEST: cargo test mods/thaumrust_3 pass (413 unit tests, 13 of them new in crystal_core.rs); cargo clippy --all-targets -D warnings pass; hooks crate cargo test pass (176). Hooks clippy without -D warnings: the only warnings in my file are get, activate and edit 'never used', until the wand calls them (with -D warnings the crate fails on these and on many of other tickets). contract-check: nothing for crystal_core or the node_magnet feature; one line is left for multiblock 'Node Magnet': 'build' (contract, already thaumcraft-3-contract-52). NOT PLAYED: no scenario was run; tick, sync, reload and runes are compiled but unseen in the game.

FOR THE WAND (casting): glue::blocks::crystal_core::get(game, pos) -> Option<Core> (has .active) and activate(game, pos) -> bool. WandManager#createNodeMagnet:103-125 spends the 300 vis only if the core is not active already.
FOR THE RENDERER (thaumcraft-3-crystal-11): crystal_core::SPINS.get(pos) -> Option<Spin { core { active, speed, node }, count, rotation }>, moved on each client tick. The runes (TileCrystalCore:59-77) are done here; the two beams (79-91) are not and are part of that ticket.

BEHAVIOUR FROM THE JAVA worth knowing: a stopped core keeps its node, so a magnet built again goes on with that one even if another is closer by then; a pillar check happens only above speed 0.9 and every 20 ticks; obsidian tile keeps a running core going. Saved as plain tags active (byte), speed (float), node (int, -1 for none), because the scenarios read them with `data get block x y z active`.

DIFFERENCES: (1) The clamp of each step to 1/4 block is left out: a pull is 1/20 block and the last step under 0.2, so it can never act. (2) A pillar whose chunk is not loaded counts as whole (the original's getBlockId would load it), so that a core at a chunk border does not stop on reload. (3) A core at rest does not count its ticks; the phase cannot be seen.

ENGINE: added to blocks.md that Tag::Float holds the bits as u32, and that machine::store keeps everything in one string that `data get ... <name>` cannot reach into.

PROCESS: the hook refused a java-show of TileCrystalCore#g as already run, though the first call had been stopped before it ran; I asked for the missing lines 57-91 instead.

DEFERRED: none of this ticket's. CORE-NEEDS: none.

## Resolution

### 2026-12-28T06:42:29Z · @conductor

The crystal core works as TileCrystalCore does: spin-up and down, pillar check, finding and pulling the node, 1 vis every 80 ticks, taking the node in, stopping, saving, and the pillar runes on the cl
