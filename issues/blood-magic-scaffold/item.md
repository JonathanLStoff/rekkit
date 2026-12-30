---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-2
labels:
- key:scaffold-mod
- mod:blood_magic
- role:scaffolder
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Scaffold blood_magic: crate, hooks, empty modules

mods/blood_magic/ from mods/example_mod, hooks/ only (no Java). Declare in src/lib.rs: world, network, config (files), and the directories altar, ritual, spell, alchemy, sigil, omega, demon, with an empty mod.rs in each. Also teleposer, bound (files), and routing (in ritual). In hooks/src/glue/mod.rs declare as empty files: acts, network, orb, fluid, registry, altar, rune, sacrifice, incense, ritual, ritual_items, spell, spell_items, projectile, alchemy, reagent, effects, flask, sigil, bound, teleposer, spectral, mimic, omega, forge, demon, summon, meteor, village, routing. Every module is empty and compiles; no lane edits lib.rs or glue/mod.rs after this, except the named ones. Done: the crate builds with the empty modules; no contract covered here. Declare every module that any ticket file in planning/mods/blood_magic.tickets/ names under files (among them src/sigil/spectral.rs and src/sigil/mimic.rs), as an empty file.

Size: ~60k tokens.
Read first: spec Design: crates, Part details
Files: mods/blood_magic/Cargo.toml, mods/blood_magic/src/lib.rs, mods/blood_magic/hooks/Cargo.toml, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/hooks/src/glue/mod.rs

## Comments

### 2026-12-28T19:01:02Z · @scaffolder

[scaffolder] done: blood_magic crate, hooks crate and every ticket-named module created as empty placeholders; cargo check passes for both, check-mods passes.
Files: mods/blood_magic/Cargo.toml, mods/blood_magic/horizon-registry.toml, mods/blood_magic/content/horizon-mod.toml, mods/blood_magic/src/lib.rs, mods/blood_magic/src/**/*.rs (106 files incl. 9 mod.rs; omega/mod.rs and spell/simple/mod.rs were not in the tickets and were added), mods/blood_magic/hooks/Cargo.toml, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/hooks/src/glue/mod.rs, mods/blood_magic/hooks/src/glue/*.rs (31 empty files)
STATUS: done. CHECK: cargo check -j 4 for mods/blood_magic and its hooks: pass. cargo test -q --manifest-path mods/blood_magic/Cargo.toml: pass (0 tests). make check-mods MOD=blood_magic: pass. Modules: src lib.rs declares alchemy, altar, bound, config, demon, network, omega, ritual, sigil, spell, teleposer, world; each dir mod.rs declares its submodules (ritual/routing, spell/impact, spell/simple, sigil/mimic, sigil/spectral included). Hooks glue/mod.rs declares 31 files, each with pub fn register(_r) called from glue::register. No native/ folder, no Horizon pin. horizon-registry.toml was needed by check-mods, so it was added. Cargo.lock files were generated in the crate dirs. Not run: fleet-inbox filing (conductor job).

## Resolution

### 2026-12-28T19:01:02Z · @conductor

blood_magic crate, hooks crate and every ticket-named module created as empty placeholders; cargo check passes for both, check-mods passes.
