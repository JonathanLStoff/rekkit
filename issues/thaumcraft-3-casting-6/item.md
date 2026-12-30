---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:it-wand-service
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-6', '@thaumcraft-3-arcane-7', '@thaumcraft-3-casting', '@thaumcraft-3-casting-2', '@thaumcraft-3-casting-5', '@thaumcraft-3-crucible-5', '@thaumcraft-3-crucible-9', '@thaumcraft-3-golem-4', '@thaumcraft-3-owned', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Casting wands: crucible, alembic, bore and golems

Crafting from and spilling the crucible, pouring and spilling the alembic, turning the bore and its base, turning a golem back into its item, and passing owned blocks to be2-owned's take-back. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `entities.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): call casting_wand::spend from what a wand pays for (thaumcraft-3-call-15); native code that makes a golem placer stack with a core must also set custom_model_data strings[0] (thaumcraft-3-native-6); the wand that turns a golem back into its item must write its data with use_items::placer_data (thaumcraft-3-wand-8); the wand on a bookshelf must call spawn_still_magic_item (thaumcraft-3-wand-6). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: wand_of_the_apprentice, wand_of_the_adept, wand_of_the_thaumaturge
Read first: spec Casting wand actions
Java: ItemWandCasting:91-130, ItemWandCasting:191-207, ItemWandCasting:229-264, WandManager:278-301
Files: mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs

## Comments

### 2026-12-28T16:08:32Z · @hook-engineer

[hook-engineer] done: The three casting wands now craft from and spill crucibles, pour and spill alembics, and turn golems back into their items. The bore, its base and the warded blocks already had their wand parts. Compiled and unit-tested, not played; agent-gate does not pass yet because of another ticket's unformatted file.
Files: mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, planning/mods/thaumrust_3.engine/items.md
HOOKS: ItemPart::on_item_use_first (server) -> casting_wand::Service -> crucible: casting_wand::spend(vis_cost), then crucible_wand::perform, or a spill when sneaking; alembic: all of it into the boiling crucible it faces, or flux when sneaking (sound bubble 0.2). ItemPart::use_on (client) -> Service -> ends the click where the wand does something, read from the synced block entities. ItemPart::item_interact_mob (both sides) -> Service -> golem: drops its placer with core and accessories (use_items::placer_data), sound zap, discards the golem; no vis, no owner check, as in the original.
Already there and left as they were: arcane_bore::OnBore, arcane_bore_base::OnBase, warding::TakeBack, and the bookshelf's spawn_still_magic_item call in casting_wand.rs. No line in lib.rs was needed: items/mod.rs already calls casting_wand::register.
thaumcraft-3-native-6 (custom_model_data strings[0]) no longer applies: use_items.rs draws the core overlay from the property thaumrust_3:golem_core, which reads custom_data, so the wand's placer sets custom_data only.
On the client a golem always answers Success. A crucible with aspects that boils also answers Success when the wand cannot pay, because the client does not know the price; the off hand is then not used after it.
The covered contracts have no notes field, so they ask for no extra unit tests; I added 6 for the crucible and alembic decisions, the alembic's facing and the pitch. The golem's item has no unit test of its own (it needs a host).
GAPS: no horizon gaps found.
CHECK: make check-mods MOD=thaumrust_3 pass. All 323 tests of the hooks crate pass; its clippy gives no error, and casting_wand.rs has one warning (spend_quietly unused, see follow_up). make agent-gate MOD=thaumrust_3 FAILS at its first step, cargo fmt on the mod's src crate, so its later steps did not run. The first run named src/render/arcane_bore.rs and src/research_table/mod.rs; a later fmt check named only src/render/arcane_bore.rs. make contract-check MOD=thaumrust_3 fails with 118 problems for the whole mod; my filter for lines naming wand_of_the_ showed none, and I did not read the others. No scenario was played.

## Resolution

### 2026-12-28T16:08:32Z · @conductor

The three casting wands now craft from and spill crucibles, pour and spill alembics, and turn golems back into their items. The bore, its base and the warded blocks already had their wand parts. Compi
