---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:bl-saplings
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@markedly-fixed-cactus', '@thaumcraft-3-aura-8', '@thaumcraft-3-saplings', '@thaumcraft-3-saplings-2', '@thaumcraft-3-saplings-3', '@thaumcraft-3-silverwood', '@thaumcraft-3-tree', '@truly-astonishing-transport']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Magical saplings: soil and growing

Soil and light rules, growth chances, and grow_greatwood and grow_silverwood, which the elemental hoe calls too. Trees come from the shared shape in src/worldgen; a tree that does not fit leaves the sapling. Silverwood is paid for by the closest node and makes a pure node; nodes and vis come from the aura system, behind its functions, not a copy. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): magical saplings must cancel the oak template's growth and bone meal (thaumcraft-3-magical-4). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: greatwood_sapling, silverwood_sapling
Read first: spec Magical saplings, Greatwood tree, Silverwood tree
Java: BlockCustomPlant:43-93
Files: mods/thaumrust_3/src/magical_saplings.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_saplings.rs

## Comments

### 2026-12-28T14:33:37Z · @domain-builder-pro

[domain-builder-pro] done: Magical saplings: soil, light, falling off, growth chances, no oak growth or bone meal, and shared grow_greatwood / grow_silverwood with vis cost and pure node. Compiled and unit-tested; no scenario has been played yet.
Files: mods/thaumrust_3/src/magical_saplings.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_saplings.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done. TEST: cargo test on mods/thaumrust_3 (5 new unit tests) and on its hooks crate pass; cargo clippy -D warnings on the domain crate is clean, and the hooks crate has no clippy warning in this module. make contract-check still exits 1 with 136 problems in the whole mod; the only one naming a sapling is a placeholder scenario (follow_up). NOT PLAYED: the 32 scenarios wait for step 8, so growth, light, payment and drops are unproven in the game. HOW: random_tick always returns Cancel (no oak), rolls 1 in 25 / 1 in 50 and queues; level_tick_post (line in lib.rs) reads the light above at this hour, draws the vis and builds the tree, because LevelWriteHost reaches neither the sky darkening nor the aura. server_stopped clears the queue. Bone meal: is_valid_bonemeal_target Some(false). The silverwood's vis is tested first, then the tree is shaped, then paid; a refusal changes and costs nothing. The node is at the middle of the block above, as AuraNode's constructor has it. The greatwood uses tree_shape::grow, whose result has no spiders (only generate_greatwood has), so 'never a spider tree' holds by type and has no unit test of its own. The exact chance is tested as the numbers 25 and 50; the roll itself is the engine's next_int_bound(odds) == 0. ENGINE: LevelRef::get_sky_darken(host) -> Option<i32> added to world.md. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T14:33:38Z · @conductor

Magical saplings: soil, light, falling off, growth chances, no oak growth or bone meal, and shared grow_greatwood / grow_silverwood with vis cost and pure node. Compiled and unit-tested; no scenario h
