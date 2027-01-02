---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-wand-frost-hellrod
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-alumentum-2', '@thaumcraft-3-attack', '@thaumcraft-3-attack-2', '@thaumcraft-3-aura-8', '@thaumcraft-3-wands', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wand of Frost

Throwing frost shards. Vis comes from the aura system: call its functions, do not copy it. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Already written: `entities::projectiles::shoot_frost_shard(host, dimension, owner, potency)`; the wand calls it for one shard, takes 1 wear and plays thaumrust_3:ice at volume 0.4, pitch 1.0 to 1.1 (ItemWandFrost#a:23-32). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: wand_of_frost
Read first: spec Wand of Frost
Java: ItemWandFrost:23-32
Files: mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs

## Comments

### 2026-12-28T16:49:57Z · @hook-engineer

[hook-engineer] done: Wand of Frost: each right-click throws one frost shard (with Potency), takes 1 wear less Frugal, plays thaumrust_3:ice and swings the hand. Compiled and unit tested, not played.
Files: mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: ItemPart (wand_of_frost only) -> use_item -> server: shoot_frost_shard, wear 1 only if a shard was thrown, ice at volume 0.4 and pitch 1.0 to 1.1; both sides answer Success. Charging, Frugal and the calm hand come from the shared Charged part and wear(), which already covered this wand; vis goes through aura::draw_vis. No lib.rs line was needed (register is already reached).
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate pass; cargo test of the hooks crate: 366 pass; clippy: no errors, 11 warnings in the crate; rustfmt clean on attack_wands.rs. make contract-check exits 1: the one line my filter showed is a frost_shard scenario (follow_up); nothing was shown for wand_of_frost.
Not played: none of the 12 scenarios was run. The contract has no `notes` for this item; the one new unit test is the pitch range.
Engine reference: added level.dimension().id(h) to items.md, now 19,397 characters, over the 16,000 limit (it was over before this ticket).

## Resolution

### 2026-12-28T16:49:57Z · @conductor

Wand of Frost: each right-click throws one frost shard (with Potency), takes 1 wear less Frugal, plays thaumrust_3:ice and swings the hand. Compiled and unit tested, not played.
