---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:blocks-scaffold
- mod:oxidized_shards
- role:scaffolder
- step:3
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Scaffold the mod: crate, manifest, hooks crate

The mod's skeleton, copied from mods/example_mod without its native/ folder. Crate oxidized_shards, hooks crate rekkit-soul_shards-hooks, version 0.1.0, title Oxidized Shards, author of the original ShadwDrgn. src/lib.rs declares the four domain modules of 'Crate layout'; also create those four files, each only a doc comment (their own tickets write them), and a tests placeholder. hooks/src/lib.rs is an empty impl of mod_api::Hooks here: blocks-wiring adds its modules. No content besides the manifest. Every other ticket of steps 3 and 5 comes after this one. Done: make check-mods MOD=oxidized_shards is clean and cargo test passes for both crates.

Size: ~60k tokens.
Read first: spec 1. Overview & Version Target, Crate layout
Files: mods/oxidized_shards/Cargo.toml, mods/oxidized_shards/horizon-registry.toml, mods/oxidized_shards/content/horizon-mod.toml, mods/oxidized_shards/hooks/Cargo.toml, mods/oxidized_shards/hooks/src/lib.rs, mods/oxidized_shards/src/lib.rs

## Comments

### 2026-12-28T16:22:02Z · @scaffolder

[scaffolder] partial: All skeleton files are written; check-mods is clean and the domain crate's cargo test passes, but the hooks crate has never been compiled because horizon/ is not checked out in this worktree.
Files: mods/oxidized_shards/Cargo.toml, mods/oxidized_shards/Cargo.lock, mods/oxidized_shards/horizon-registry.toml, mods/oxidized_shards/content/horizon-mod.toml, mods/oxidized_shards/hooks/Cargo.toml, mods/oxidized_shards/hooks/src/lib.rs, mods/oxidized_shards/src/lib.rs, mods/oxidized_shards/src/cage.rs, mods/oxidized_shards/src/forge.rs, mods/oxidized_shards/src/shard.rs, mods/oxidized_shards/src/spawn_rules.rs, mods/oxidized_shards/tests/mod_tests.rs
STATUS: partial. CHECK: `make check-mods MOD=oxidized_shards` pass; `cargo test -q --manifest-path mods/oxidized_shards/Cargo.toml` pass (0 tests, placeholders only); `cargo test -q --manifest-path mods/oxidized_shards/hooks/Cargo.toml` FAIL: cannot read horizon/crates/horizon-mod-api/Cargo.toml (path not found). check-mods does not compile the hooks crate, so its pass says nothing about that. The hooks crate has no Cargo.lock yet; the first successful build creates it and it should be committed. To finish: check out horizon/ in this worktree, then run the hooks cargo test. On this PC CMAKE may need to point at the VS 2022 BuildTools cmake; running with that variable set was refused pending approval, as was testing a scratch copy against the main checkout's engine source. Not run: a submodule status command was refused by the fleet guard, and no submodule change was attempted. The hooks crate imports the domain crate as `souls`. ShadwDrgn is credited in the manifest description and registry page; the authors field is Rekkit Contributors, as in the other mods. The hooks modules of 'Crate layout' are left to blocks-wiring, as the ticket says.

### 2026-12-28T16:22:02Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T16:35:35Z · @conductor

Finished: make hooks-cargo MOD=oxidized_shards compiles the hooks crate against the pinned engine from the worktree (0 tests yet). Not split.
