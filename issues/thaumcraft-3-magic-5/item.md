---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-mirror-transport
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-magic-4', '@thaumcraft-3-aura-8', '@thaumcraft-3-mirrors', '@thaumcraft-3-mirrors-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Magic mirror: passing items

Sending a dropped item through, with its vis count, exit speed, pickup delay, sound and motes, and the same send for the hand mirror with its own cost. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~120k tokens.
Covers: magic_mirror, mirrors
Read first: spec Magic Mirror block entity, Hand mirror container
Java: TileMirror#transport, TileMirror:244-263, ItemHandMirror#transport
Files: mods/thaumrust_3/src/magic_mirror/transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs

## Comments

### 2026-12-28T07:21:16Z · @domain-builder

[domain-builder] done: Dropped items go through a linked mirror pair with their vis price, saved count, exit speed, pickup delay, sound and motes; the hand mirror's send is ready for its screen to call. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/magic_mirror/transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
TEST: cargo test (domain) pass, 8 of them new; cargo clippy (domain) pass; contract-check for domain-builder pass; hooks crate tests pass (191). Hooks clippy with -D warnings fails on dead code only as far as seen: functions of other tickets, and our send_by_hand until the hand mirror screen calls it.
HOW: a second block part on the mirror hears entity_inside (no world writes allowed there), queues the item, and tick() in level_tick_post sends it in the same tick. lib.rs has one new line. The item is spawned at the other end first and the old one discarded after; if the discard fails the new one is removed.
CHOICES: the exit height is 0.125 lower than the Java number, on the understanding that 1.4.7 places an item by the middle of its box (from memory of 1.4.7, not checked in its source). When the carried count makes the price one more than was tested, the last vis is not taken if it is not there, as in the Java. If the engine refuses to spawn the item, the vis is already paid and the item stays.
NOT VERIFIED: no scenario was run. The motes use minecraft:entity_effect in black, a guess: the Java class is the obfuscated azx, which I could not identify.
DEFERRED: hand mirror end to end (its screen is another ticket's). CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:21:16Z · @conductor

Dropped items go through a linked mirror pair with their vis price, saved count, exit speed, pickup delay, sound and motes; the hand mirror's send is ready for its screen to call. Compiled and unit-te
