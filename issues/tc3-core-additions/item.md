---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:domain-builder-pro
- ticket
closed: 2026-12-27
closed_by: conductor
---

# rekkit_core for thaumrust_3: bounded random numbers and reading single NBT tags

Two additions to `crates/rekkit_core` that thaumrust_3 needs (issues rekkit-core-xorshift64 and rekkit-core-read). Own `crates/rekkit_core/src/` (the util and inventory modules and their tests), and in thaumrust_3 only `src/worldgen/hilltop.rs` and `src/research/notes.rs`.
1. `util::XorShift64`: `below(n)`, a whole number from 0 to n - 1 without modulo bias worth noticing (n = 0 gives 0), and `unit()`, a float from 0 up to but not 1. Replace the private `below` and `unit` in the two thaumrust_3 files by them; their tests must keep passing (a test that pins a sequence may only change if the sequence does: say so).
2. `inventory::ItemStack`: read single NBT tags by name as typed values from `extra`, so recipe ingredients can compare one tag (ShapedArcaneCraftingRecipes:78-87). `extra` keeps its meaning and its text; nothing that uses it today may change.
Only additions: no signature that another mod uses changes. Done: unit tests for both; `cargo test` and clippy pass in rekkit_core and thaumrust_3, and every other mod that depends on rekkit_core still compiles and passes its tests (a failure that was there before is named in the report, not fixed).

## Comments

### 2026-12-28T03:58:45Z · @domain-builder-pro

[domain-builder-pro] done: rekkit_core has XorShift64::below and unit, and ItemStack::tag and component, which read single typed NBT tags from extra; thaumrust_3's two files use below and unit instead of private copies.
Files: crates/rekkit_core/src/lib.rs, crates/rekkit_core/tests/core_tests.rs, mods/thaumrust_3/src/worldgen/hilltop.rs, mods/thaumrust_3/src/research/notes.rs
STATUS: done

WHAT: util::XorShift64::below(n) redraws the few values past the last whole run of n, so it has no modulo bias; n = 0 gives 0. unit() is an f32 in 24 bits, 0 up to but not 1. For the small n thaumrust_3 uses, below draws what the private `next_u64() % n` drew (a redraw has a chance of about n in 2^64), so no thaumrust_3 test changed. inventory::ItemStack::tag(name) reads one entry of the stack's minecraft:custom_data, component(name) one whole component; both return the new inventory::NbtTag (all 13 types, with as_i64, as_f64, as_str). Tags are equal only when type and value are, as in ShapedArcaneCraftingRecipes:78-87. The format read is the one rekkit_hooks::component_text writes. The `extra` field, its text and can_merge are unchanged; no existing signature changed.

FOR THE RECIPE WORK: rekkit_hooks::bridge::set_custom_data writes every entry as a String tag, so a number stored through it reads back as NbtTag::String, not Int. An ingredient compared with such a stack must name the type the port writes.

TEST: rekkit_core: cargo test pass (17), clippy -D warnings pass. thaumrust_3: cargo test pass (169 + 1, 1 ignored), clippy --all-targets -D warnings pass. Other mods that depend on rekkit_core, cargo test: buildrust, computercraft, equivalent_rust_2, inrustrialcraft_2, not_enough_items and thermal_expansion compile, but cargo runs 0 tests in each, so this shows only that they compile. rustpower_2: 560 pass, 1 fails (looks::tests::the_models_know_every_look). That test uses neither addition: it compares gate_looks.json byte for byte with LF text, and the file is LF in the index but CRLF in this Windows checkout. It was not run on the code before this change. cargo check of the hooks crates of these eight mods and of applied_energistics, railcraft and example_mod: no errors.

NOT CHECKED: mods/rustpower_2/tmp_work/Cargo.toml also names the core or hooks crate; it was not built. Nothing was run in the game.

DEFERRED: none.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T03:58:45Z · @conductor

rekkit_core has XorShift64::below and unit, and ItemStack::tag and component, which read single typed NBT tags from extra; thaumrust_3's two files use below and unit instead of private copies.
