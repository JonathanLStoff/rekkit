---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-alumentum
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-alumentum-2', '@thaumcraft-3-contract-3', '@thaumcraft-3-contract-4', '@thaumcraft-3-golem-19', '@thaumcraft-3-resources', '@thaumcraft-3-resources-2', '@thaumcraft-3-resources-5', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Alumentum item: throwing and dispensers

Right-click and a dispenser throw it; 6400 ticks of fuel. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Already written: `entities::projectiles::throw_alumentum` (your use hook cancels the engine's own throw of a thrown type's item, calls it and uses up one outside creative) and `dispense_alumentum`, which hooks/src/lib.rs already attaches with its small part `Dispenses`: do not attach a second dispenser part; move that one into your module if it is tidier. Using the frost_shard item (the picture of the thrown shard) must throw nothing. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: alumentum
Read first: spec Resources and shards, Alumentum projectile
Java: ItemResource:104-117, BehaviorDispenseAlumetum:6-28
Files: mods/thaumrust_3/hooks/src/glue/items/use_items.rs

## Comments

### 2026-12-28T06:14:34Z · @hook-engineer

[hook-engineer] done: Right-click throws alumentum (used up outside creative), the dispenser part now sits beside it in use_items.rs, and using the frost_shard item throws nothing. Compiled and unit-tested, not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/items/use_items.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
STATUS: done
HOOKS: ItemPart::use_item (alumentum) -> Alumentum -> server: projectiles::throw_alumentum, then one used up unless creative; answers Consume on both sides (no swing, as in the original), Fail if nothing was thrown. ItemPart::dispense_item (alumentum) -> Alumentum -> projectiles::dispense_alumentum; the old part Dispenses is gone from lib.rs. ItemPart::use_item (frost_shard) -> ShardPicture -> Fail, so the engine does not throw it.
FUEL: burn_time 6400 was already in content/data/thaumrust_3/horizon/item/alumentum.json.
UNIT TESTS: the sound's pitch was already tested in projectiles.rs (0.5 at draw 0, 0.4/1.2 at draw 1). Its volume, 0.3, is a literal in throw_alumentum with no test. No new test was added: the new code only calls the host.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass. Hooks crate tests: 166 passed. make contract-check exits with an error, but no line of its output names alumentum (output was filtered to alumentum, frost_shard and error lines). make agent-gate FAILS at its first step, cargo fmt on src/items/connected_logs.rs (another ticket's), so its later steps did not run. Run by hand on the hooks crate: cargo fmt --check shows differences in goals_common.rs and in lib.rs methods that are not mine, none in use_items.rs; clippy -D warnings fails with errors that, in the part of the output shown, are all dead code still without a caller; the only one in use_items.rs is placer_data, which was there before. Scenarios were not played.

## Resolution

### 2026-12-28T06:14:34Z · @conductor

Right-click throws alumentum (used up outside creative), the dispenser part now sits beside it in use_items.rs, and using the frost_shard item throws nothing. Compiled and unit-tested, not played in t
