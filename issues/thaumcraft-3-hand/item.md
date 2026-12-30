---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-hand-mirror
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-textures-3', '@thaumcraft-3-magic-5', '@thaumcraft-3-mirrors', '@thaumcraft-3-mirrors-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Hand mirror screen

One slot that sends what is put in it to the linked mirror and gives back what could not go. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/screens.md` and `blocks.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: mirrors
Read first: spec Hand mirror screen, Magic mirrors
Java: ContainerHandMirror:14-156
Files: mods/thaumrust_3/src/hand_mirror_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/hand_mirror_screen.rs

## Comments

### 2026-12-28T07:27:42Z · @domain-builder

[domain-builder] done: Hand mirror screen written and wired (slot, sending, closing on its own mirror, giving back). It compiles and its unit tests pass, but nothing opens it yet: the item's use and the menu file are missing. Not played.
Files: mods/thaumrust_3/src/hand_mirror_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/hand_mirror_screen.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done
TEST: cargo test (mods/thaumrust_3) pass; cargo clippy --all-targets -D warnings (mods/thaumrust_3) pass; make contract-check OWNER=domain-builder clean; the hooks crate builds and its 194 tests pass. The hooks crate has dead-code warnings, among them `open` and `NEXT` of this file until the item calls open.
HOW: each open screen has its own slot storage (MenuSlotPlace::ModItem with our place provider and an ITEM_ITEMS handler), since HeldItem would lock the mirror, which must be able to go into its own slot. The level tick tries once per change of the slot, so a stack kept for lack of vis does not leave by itself later. Closing throws the stack in front of the player, as the original does.
NOT PLAYED, watch for: the slot is emptied on screen after a send by backing the menu again; mirrors are refused on shift-click only, told apart by the cursor.
LIMITS: the slot's storage is not rolled back if the engine aborts a transaction; in the click code read, no abort was found that would lose a stack here. A mirror held on the cursor while its link breaks keeps the link until its next use. The slot is in memory only: a stack left in it is lost if the server crashes, and server_stopped clears it (whether menus close before that was not checked).
DEFERRED: none of the screen's own spec. The scenarios need the two follow_ups.
CORE-NEEDS: none

## Resolution

### 2026-12-28T07:27:42Z · @conductor

Hand mirror screen written and wired (slot, sending, closing on its own mirror, giving back). It compiles and its unit tests pass, but nothing opens it yet: the item's use and the menu file are missin
