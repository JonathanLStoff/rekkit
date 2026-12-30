---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-scaffold
- mod:balkons_weaponmod
- role:scaffolder
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Scaffold the mod: crate, manifest, hooks crate

The skeleton, copied from mods/example_mod without its native/ folder: domain crate, hooks crate (an empty impl of mod_api::Hooks), manifest. No game code and no content. The first ticket of the mod: every ticket under mods/ comes after it. Done: both crates build.

Size: ~60k tokens.
Read first: spec 1. Overview & Version Target, 10. Uses from rekkit_core
Files: mods/balkons_weaponmod/Cargo.toml, mods/balkons_weaponmod/horizon-registry.toml, mods/balkons_weaponmod/content/horizon-mod.toml, mods/balkons_weaponmod/hooks/Cargo.toml, mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/src/lib.rs

## Comments

### 2026-12-29T22:52:27Z · @scaffolder

[scaffolder] done: Skeleton of balkons_weaponmod: domain crate, logging-only hooks crate, content manifest, registry page, asset map, README. Both crates build; check-mods and package-mod pass.
Files: mods/balkons_weaponmod/Cargo.toml, mods/balkons_weaponmod/Cargo.lock, mods/balkons_weaponmod/src/lib.rs, mods/balkons_weaponmod/hooks/Cargo.toml, mods/balkons_weaponmod/hooks/Cargo.lock, mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/content/horizon-mod.toml, mods/balkons_weaponmod/horizon-registry.toml, mods/balkons_weaponmod/asset-map.json, mods/balkons_weaponmod/README.md
STATUS: done
CHECK: cargo check, clippy -D warnings and fmt --check pass on both crates. make check-mods and make package-mod pass. make contract-check fails as expected with 225 problems: 48 missing items, 41 items without a level-2 scenario, 136 attributes without a scenario. Not run, on the lead's order: cargo test (the brief names it; there are no tests and no tests/ folder), native build, game.
NEXT, all tickets: content/ holds only the manifest. Do not add [native], game, horizon or mixins to it: scripts/package_hooks.py appends that table (game = "26.4.1") when it packages, and a second one would be a duplicate table.
NEXT, other-sprites: asset-map.json exists with source_archives set to the client zip and empty slices/copies/generated/vanilla_ok. Sheet sprites that belong to no item id: 54 loaded crossbow, 96 flail with its ball out (spec 6.1).
NEXT, contract test pairs: the 41 level and 136 attribute problems are in planning/mods/balkons_weaponmod.contract/*.json: each attribute needs a scenario of its level that names it in "covers".
NEXT, entities-rules: rules go in src/ (add pub mod lines to src/lib.rs). balkons_weaponmod::own_name(id) is the namespace guard: the part after "balkons_weaponmod:", else None. Nothing calls it yet, as no hook takes an id. rekkit_core is a dependency of both crates, unused so far. hooks/ has no serde or log dependency yet.
RENAME: planning/mod-names.json has ferris_weaponry / Ferris Weaponry; the skeleton uses balkons_weaponmod / Balkon's Weapon Mod in the crate names, the hooks lib name, MOD_ID, the manifest, the registry page, the asset map and the README.

## Resolution

### 2026-12-29T22:52:28Z · @conductor

Skeleton of balkons_weaponmod: domain crate, logging-only hooks crate, content manifest, registry page, asset map, README. Both crates build; check-mods and package-mod pass.
