---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-hand-mirror
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-alumentum-3', '@thaumcraft-3-hand', '@thaumcraft-3-keys', '@thaumcraft-3-keys-2', '@thaumcraft-3-keys-3', '@thaumcraft-3-magic-4', '@thaumcraft-3-magic-5', '@thaumcraft-3-owned', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Magic Hand Mirror: linking and opening

Linking, the check on opening with its message, opening the screen, tooltips and glint of the mirror and of the keys. Keys link and unlock in be2-owned. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): hand mirror screen must call magic_mirror_transport::send_by_hand (thaumcraft-3-hand-3); use of the magic hand mirror item (link, check, open the screen) (thaumcraft-3-use-9); menu file for the hand mirror screen (thaumcraft-3-menu); magic mirror transport and hand mirror glue are still empty (thaumcraft-3-magic-11).

Size: ~100k tokens.
Covers: magic_hand_mirror, iron_arcane_key, gold_arcane_key
Read first: spec Magic Hand Mirror, Arcane keys, Hand mirror container
Java: ItemHandMirror:41-102, ItemKey:140-155
Files: mods/thaumrust_3/hooks/src/glue/items/use_items.rs

## Comments

### 2026-12-28T14:12:25Z · @hook-engineer

[hook-engineer] done: The magic hand mirror links, checks its link and opens its screen, with tooltip and glint; its menu file was missing and is added. The arcane keys were already complete in warding.rs. Compiled and unit tested, no scenario played.
Files: mods/thaumrust_3/hooks/src/glue/items/use_items.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/magic_hand_mirror.json, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: ItemPart::on_item_use_first -> HandMirror (use_items.rs) -> links to the clicked magic mirror (custom data, glint, jar sound, message). ItemPart::use_on (client) -> ends a click on a magic mirror, also sneaking, so that the use in air does not follow. ItemPart::use_item -> opens hand_mirror_screen::open if the linked mirror stands, breaks the link if it is gone, does nothing if unlinked or its dimension cannot be had. ItemPart::tooltip -> 'Linked to x,y,z in <dimension>'.
Outside the ticket's file list: magic_mirror_transport.rs, where the link's end is now one function, break_link, used by the item and the open screen. The screen's path left the glint on before. Its sound now plays in the player's level.
KEYS: linking, use, tooltip and glint were already in glue/blocks/warding.rs; nothing changed there.
TESTS: no new unit test. The tooltip texts the contract notes ask for are already tested in src/magic_mirror/mod.rs and src/warding.rs; the new code is only engine calls. Crate tests 602 passed, hooks tests 197 passed; clippy has no warning on the new code.
GAPS: no horizon gap found.
CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check lists nothing for the three items. make agent-gate MOD=thaumrust_3 FAILS at its first step, cargo fmt --check, on src/arcane_ear.rs and src/arcane_levitator.rs, which this ticket did not touch; its later steps did not run (crate tests and clippy of the hooks were run by hand, the harness dry run was not).

## Resolution

### 2026-12-28T14:12:25Z · @conductor

The magic hand mirror links, checks its link and opens its screen, with tooltip and glint; its menu file was missing and is added. The arcane keys were already complete in warding.rs. Compiled and uni
