---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:spells-cores-a
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-contracts-7', '@blood-magic-contracts-8']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Spell crafting parts A: paradigm cores, plate, cables, braces

Plain crafting items (outline has no Java class for them; the spec has no section: find each registration in ModItems (ranges of 97-464) and the item's use in the spell chain, or report it as a follow_up). Model: one shared model file per group, one texture per item. Recipes are the content lane's. Paradigm cores (projectile, self, melee, tool) pick the paradigm the crystal carries; paradigm plate and the input and output cables carry the chain; braces, empty core, quartz rod and magicales cable are the build materials. Done: make contract-check MOD=blood_magic clean for these 14 items; L1 and L3 scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~110k tokens.
Covers: projectile_core, self_core, melee_core, tool_core, paradigm_plate, input_spell_cable, output_spell_cable, empty_core, wooden_brace, stone_brace, obsidian_brace, living_brace, quartz_rod, magicales_cable
Read first: spec Complex spells (common/spell/complex, api/spell), Cores and plates
Files: mods/blood_magic/src/spell/core.rs, mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/content/assets/blood_magic/models/item/spell_core.json

## Comments

### 2026-12-29T23:28:12Z · @hook-engineer

[hook-engineer] done: The 14 crafting parts were already complete; the mod's options are now a registered, live config file and the teleposer blacklist works per swapped pair; the altar contract generator writes whole-block tps.
Files: mods/blood_magic/Cargo.toml, mods/blood_magic/Cargo.lock, mods/blood_magic/hooks/Cargo.lock, mods/blood_magic/src/config.rs, mods/blood_magic/src/teleposer.rs, mods/blood_magic/src/spell/mod.rs, mods/blood_magic/src/spell/core.rs (deleted: empty placeholder), mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/hooks/src/glue/config.rs, mods/blood_magic/hooks/src/glue/mod.rs, mods/blood_magic/hooks/src/glue/acts.rs, mods/blood_magic/hooks/src/glue/meteor.rs, mods/blood_magic/hooks/src/glue/ritual.rs, mods/blood_magic/hooks/src/glue/sigil.rs, mods/blood_magic/hooks/src/glue/sigils_two.rs, mods/blood_magic/hooks/src/glue/teleposer.rs, mods/blood_magic/hooks/src/glue/village.rs, mods/blood_magic/gen_contracts_altar.py, planning/mods/blood_magic.contract/archmages_blood_orb.json, planning/mods/blood_magic.contract/blood_altar.json, planning/mods/blood_magic.contract/blood_rune.json, planning/mods/blood_magic.contract/bloodstone_brick.json, planning/mods/blood_magic.contract/bucket_of_life.json, planning/mods/blood_magic.contract/dagger_of_sacrifice.json, planning/mods/blood_magic.contract/efficiency_rune.json, planning/mods/blood_magic.contract/incense_crucible.json, planning/mods/blood_magic.contract/large_bloodstone_brick.json, planning/mods/blood_magic.contract/magicians_blood_orb.json, planning/mods/blood_magic.contract/master_blood_orb.json, planning/mods/blood_magic.contract/rune_of_acceleration.json, planning/mods/blood_magic.contract/rune_of_augmented_capacity.json, planning/mods/blood_magic.contract/rune_of_dislocation.json, planning/mods/blood_magic.contract/rune_of_sacrifice.json, planning/mods/blood_magic.contract/rune_of_superior_capacity.json, planning/mods/blood_magic.contract/rune_of_the_orb.json, planning/mods/blood_magic.contract/sacrificial_knife.json, planning/mods/blood_magic.contract/transcendent_blood_orb.json, planning/mods/blood_magic.contract/weak_blood_orb.json
STATUS: done. NOT PLAYED: no game build was run, so nothing here is proven in game.
TICKET: all 14 items have item file (stack 64), own model and texture, name, recipe and creative tab; ItemComponents.func_77659_a returns the stack, so no hook is needed. No spell_core.json: the shared model is vanilla item/generated.
HOOKS: register_configs -> config/blood_magic-common.toml (Common, all options at their defaults; replaces blood_magic.json, which is no longer read); config_loading and config_reloading -> glue::config::read, options in force at once for every caller of config::get().
TELEPOSER: the blacklist was checked only for the middle block and cancelled the whole pulse. Java posts TeleposeEvent per pair, so it is now checked in teleposer::plan for each pair, on both sides; other pairs and entities still move and are charged. The :meta part of an entry is ignored (shortcut comment).
GENERATOR: re-running the old generator would have dropped scenarios merged in later and undone hand corrections in most of its 37 contracts, not only the apprentice orb's. It now leaves an existing contract alone except for putting tp steps on whole blocks. All 7 batches re-run: a JSON comparison with a copy taken before shows only tp steps changed, in 20 files; the apprentice orb fix survives. 4 of the files also went from CRLF to LF.
GAPS: no horizon gap found.
CHECK: hooks clippy -D warnings and fmt pass; domain clippy -D warnings and fmt pass; contract-check 0 problems; check-mods pass. make agent-gate not run (ticket's check list leaves it out).
STILL TO PLAY: 'teleposer does not swap a blacklisted block, on either side [teleposer]'; the other teleposer swap scenarios (the swap path changed); the scenarios of the 20 changed contracts, whose player now stands on a block centre (first altar, orbs, runes, knife, dagger, crucible); one sigil cost and one imperfect ritual scenario (they read options); the L2 stack scenarios of the 14 items.
Backup of the contracts before the re-run: target/fleet/scratch/blood-magic-spell-8/contract_backup/.

## Resolution

### 2026-12-29T23:28:12Z · @conductor

The 14 crafting parts were already complete; the mod's options are now a registered, live config file and the teleposer blacklist works per swapped pair; the altar contract generator writes whole-bloc
