---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-wand-build
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-12', '@thaumcraft-3-casting', '@thaumcraft-3-casting-2', '@thaumcraft-3-casting-4', '@thaumcraft-3-crucible-4', '@thaumcraft-3-crystal-10', '@thaumcraft-3-infernal-4', '@thaumcraft-3-infusion-5', '@thaumcraft-3-magic-6', '@thaumcraft-3-messages-3', '@thaumcraft-3-mobs', '@thaumcraft-3-mobs-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Casting wands: making structures

Right-click dispatch and what it makes: crucible, floating Thaumonomicon, worktable with the wand in slot 10, and the calls that form the infusion altar (be2), infernal furnace and crystal core (multiblocks part: check the shape first, then pay, then form) with their research gates. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): call casting_wand::spend from what a wand pays for (thaumcraft-3-call-15); call the effect senders from the wand, trade wand, Axe of the Stream and wisp (thaumcraft-3-call-17). The node magnet: the wand calls `crystal_core::activate` (issues/thaumcraft-3-wand-9/item.md). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: wand_of_the_apprentice, wand_of_the_adept, wand_of_the_thaumaturge, wands
Read first: spec Casting wand actions
Java: ItemWandCasting:209-227, WandManager:90-125, WandManager:148-165, WandManager:226-240
Files: mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs

## Comments

### 2026-12-28T07:17:18Z · @hook-engineer

[hook-engineer] done: A casting wand now makes a crucible, a floating Thaumonomicon, the infernal furnace and a running node magnet, each paid only after the shape is checked. Unit tests pass; nothing was played in the game.
Files: mods/thaumrust_3/src/items/wand_structures.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: ItemPart::on_item_use_first (server) -> Build in glue/items/casting_wand.rs -> bookshelf (25 vis, spawn_still_magic_item, sparkle 0), any cauldron (25, crucible), obsidian/nether brick/iron bars (100, INFERNALFURNACE, 26 parts with part/level/front, sparkle 4), obsidian totem or crystal core (300, CRYSTALCORE, crystal_core::activate). ItemPart::use_on (client) -> same part -> only answers Success where the wand can make something, so that the off hand is not used.
Already there from other tickets, not changed: table to arcane worktable (glue/blocks/arcane_worktable.rs, OnTable) and the infusion altar with its MAGBLOCK gate (glue/blocks/infusion_altar_structure.rs, OnStone).
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate FAILS at cargo fmt --check, on src/render/crystals.rs only (another ticket's file); the steps after it did not run. Run by hand: cargo test on the main crate, items:: only, 23 pass; cargo test on the hooks crate, 191 pass; clippy on the hooks crate names nothing in casting_wand.rs but spend_quietly unused (older code). make contract-check fails for the mod, in the lines I read on warded stone and arcane door scenarios.
NOT PLAYED: no scenario was run.
CHOICES: lava and powder snow cauldrons count as cauldrons too. Only a lava source is accepted, as the original asks for still lava. The furnace is placed without block updates to its neighbours, as the altar is, so that a collapse hook cannot see it half made; the original did notify. The client does not know whether a core runs already, so there it may skip the off hand on a running magnet.
UNIT TESTS from the contract notes: the 50% discount cap was already tested in wand_vis.rs. New: both shapes, part numbers, prices and research.
GAPS: none in horizon.

## Resolution

### 2026-12-28T07:17:18Z · @conductor

A casting wand now makes a crucible, a floating Thaumonomicon, the infernal furnace and a running node magnet, each paid only after the shape is checked. Unit tests pass; nothing was played in the gam
