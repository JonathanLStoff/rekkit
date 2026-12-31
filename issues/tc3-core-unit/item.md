---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:domain-builder-pro
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: rekkit_core: two XorShift64::unit after the merge

# thaumrust_3: rekkit_core: two XorShift64::unit after the merge

The merge of main left two `XorShift64::unit` in crates/rekkit_core/src/lib.rs: ours (line 2020, f32) and main's (line 2043, f64, used by its `gaussian`). The crate does not compile.

1. Keep main's `unit` (f64) and `gaussian` exactly as they are. Rename ours to `unit_f32` (same arithmetic, same draws from the generator).
2. Use `unit_f32` wherever ours was meant: crates/rekkit_core/tests/core_tests.rs line 307 and every `.unit()` call on an XorShift64 in mods/thaumrust_3 (`git grep -n "\.unit()" -- mods/thaumrust_3`). Do not switch a caller to f64: seeded results must stay the same.
3. tc3-thermal-renamed (thermal_expansion -> thermal_rustpansion in src/recipes/bonus.rs and src/research/entries_a.rs) is edited already but could not be tested: run its tests here too.

No new comments in code.

Acceptance:
- [ ] cargo test in crates/rekkit_core and in mods/thaumrust_3 pass
- [ ] `make hooks-cargo MOD=thaumrust_3 CMD="clippy --all-targets -- -D warnings"` is clean

owns: crates/rekkit_core/src/lib.rs, crates/rekkit_core/tests/core_tests.rs, mods/thaumrust_3/src, mods/thaumrust_3/hooks/src

## Comments

### 2026-12-30T04:53:09Z · @domain-builder-pro

[domain-builder-pro] done: The f32 XorShift64::unit is now unit_f32 in rekkit_core and at its callers in core_tests.rs and thaumrust_3; main's f64 unit and gaussian are unchanged. Both crates' tests pass and clippy is clean for thaumrust_3 and its hooks.
Files: crates/rekkit_core/src/lib.rs, crates/rekkit_core/tests/core_tests.rs, crates/rekkit_core/Cargo.lock, mods/thaumrust_3/src/aura/exchange.rs, mods/thaumrust_3/src/research/notes.rs, mods/thaumrust_3/src/worldgen/tree_shape.rs, mods/thaumrust_3/Cargo.lock, mods/thaumrust_3/hooks/Cargo.lock
STATUS: done
TEST: cargo test -q --manifest-path crates/rekkit_core/Cargo.toml: pass (17). cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (1066 unit, 26 in the integration tests). cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings: clean. make hooks-cargo MOD=thaumrust_3 CMD="clippy --all-targets -- -D warnings": clean. Clippy was not run on rekkit_core on its own.
RENAME: six calls in thaumrust_3 (two each in exchange.rs, notes.rs, tree_shape.rs) and one in core_tests.rs; the arithmetic and the draws are the same, so seeded results do not change. No caller was moved to f64.
tc3-thermal-renamed: its edits to src/recipes/bonus.rs and src/research/entries_a.rs were already in the working tree, not made here; they pass in the same thaumrust_3 run, and no thermal_expansion is left in src, hooks/src or tests.
LOCK FILES: three Cargo.lock files, outside the ticket's owned paths, each differ by one line. The hooks one was written by cargo in this run (rekkit_core 0.1.7 -> 0.1.8); the diffs of the other two were not looked at and may predate this run. Commit them with the change.
DEFERRED: none
CORE-NEEDS: none

## Resolution

### 2026-12-30T04:53:09Z · @conductor

The f32 XorShift64::unit is now unit_f32 in rekkit_core and at its callers in core_tests.rs and thaumrust_3; main's f64 unit and gaussian are unchanged. Both crates' tests pass and clippy is clean for
