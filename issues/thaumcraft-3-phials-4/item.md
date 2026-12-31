---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-phials
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-6', '@thaumcraft-3-aspects', '@thaumcraft-3-item-92', '@thaumcraft-3-phials', '@thaumcraft-3-phials-2', '@thaumcraft-3-phials-3', '@thaumcraft-3-warded-4', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Phials: filling and emptying

8 essentia from an alembic or jar into an empty phial, and from a filled one into a jar, through their add and take functions. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): phials and wisp essence must store their aspect as custom_data {aspect: "<key>"} (thaumcraft-3-phials-5). Also left for it by others (detail in issues/<name>/item.md): name filled essentia phials and jars of essentia from their aspect (thaumcraft-3-name-5). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: glass_phial, essentia_phial
Read first: spec Phials and wisp essence
Java: ItemEssence:67-130
Files: mods/thaumrust_3/hooks/src/glue/items/essentia.rs

## Comments

### 2026-12-28T14:44:27Z · @hook-engineer

[hook-engineer] done: Phials work in code: a glass phial takes 8 from an alembic or warded jar, an essentia phial pours 8 into a warded jar; name and tooltip come from the aspect. Compiled and unit-tested, not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/items/essentia.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: ItemPart glass_phial.on_item_use_first (server) -> fill: at 8 or more takes 8 through alembic::take / warded_jar::take, gives one phial with custom_data {aspect: key}, or drops it at the block when no slot has room (the slot of the used phial does not count as free, as in the original), uses one glass phial, swim sound 0.25/1. ItemPart essentia_phial.on_item_use_first (server) -> pour: jar empty, or same aspect and at most 56; no glass phial back. Both: use_on answers Consume on both sides on their target blocks, so that the off hand is not used after. essentia_phial.item_name -> 'Essentia <aspect>' (lang key .of); tooltip -> the aspect's meaning. Creative uses the phial up too: the original's onItemUseFirst does that.
WIRING: essentia.rs was already declared and registered in glue/items/mod.rs; no line in lib.rs is needed.
GAPS: no horizon gap.
CHECK: make check-mods MOD=thaumrust_3 pass. make agent-gate MOD=thaumrust_3 FAILS at its first step, cargo fmt on mods/thaumrust_3/Cargo.toml, on files of other tickets (first follow_up), so its later steps did not run through it. Run directly instead: cargo test of the hooks crate 242 passed (9 of them new, in essentia.rs), clippy shows nothing for essentia.rs, rustfmt --check of essentia.rs clean, contract-check names no phial problem. The 19 scenarios were not played (step 8).
UNIT TESTS: 48 tints and 48 creative entries (read from the content JSON), tooltip, sound, threshold of 8, room at 56/57, full inventory, aspect round trip, name key.
NOT DONE HERE: the name of jar_of_essentia (thaumcraft-3-name-5) belongs to it-jar-item.

## Resolution

### 2026-12-28T14:44:27Z · @conductor

Phials work in code: a glass phial takes 8 from an alembic or warded jar, an essentia phial pours 8 into a warded jar; name and tooltip come from the aspect. Compiled and unit-tested, not played in th
