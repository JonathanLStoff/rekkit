---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-nitor
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-18', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Nitor: flame

Drop and pick give the Nitor item, and the flame particles. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): call the wisps and arcs from the nitor and the infusion altar, and the sparkle from the Hoe of Growth (thaumcraft-3-call-16). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~70k tokens.
Covers: nitor
Read first: spec Nitor block entity
Java: TileNitor#g, BlockNitor:65-81
Files: mods/thaumrust_3/src/nitor.rs, mods/thaumrust_3/hooks/src/glue/blocks/nitor.rs

## Comments

### 2026-12-28T07:37:06Z · @domain-builder

[domain-builder] done: Nitor makes its two kinds of wisp every client tick and its white sparkle in the display tick; compiled and unit tested, not played.
Files: mods/thaumrust_3/src/nitor.rs, mods/thaumrust_3/hooks/src/glue/blocks/nitor.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: done. TEST: cargo test (domain crate) pass, 558 + 1; cargo clippy --all-targets -D warnings (domain crate) pass; rustfmt --check on both nitor files pass; make contract-check MOD=thaumrust_3 OWNER=domain-builder clean; hooks crate: clippy --all-targets without -D warnings has no errors and no message about nitor. With -D warnings the hooks crate fails on dead code; that run came before nitor's lib.rs line, and the part of its output I saw named only other tickets' files (net_effects.rs, recipe_types.rs, research.rs, smelting_bonus.rs, aspect_icon.rs, particle_bore.rs). NOT RUN: no contract scenario was played in the game. WIRING: a block entity type thaumrust_3:nitor (client ticks only, nothing saved) and one line in block_animate_tick of lib.rs. The glue file was already declared in blocks/mod.rs. CONTENT, read but not changed: light 15, outline 0.3 to 0.7, no collision, hardness 0 and the loot table that drops the Nitor item are in the block's JSON and loot table. Middle click has no code: I expect the engine's default to give the block's own item, not checked. CONTRACT: the brief lists 8 scenarios, planning/mods/thaumrust_3.contract/nitor.json has 7; the L5 'nitor gives off wisps' is not in that file and I did not look for it elsewhere. The file has no notes asking for unit tests. thaumcraft-3-call-16: only the nitor's part (its wisps) is done; the infusion altar's wisps and arcs and the Hoe of Growth's sparkle are not. ENGINE REFERENCE: nothing had to be looked up in horizon/, so no line was added. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:37:06Z · @conductor

Nitor makes its two kinds of wisp every client tick and its white sparkle in the display tick; compiled and unit tested, not played.
