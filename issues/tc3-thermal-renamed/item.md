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
- role:domain-builder
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: ThaumRust 3: Thermal Expansion is now thermal_rustpansion

# thaumrust_3: ThaumRust 3: Thermal Expansion is now thermal_rustpansion

The new main renamed the mod `thermal_expansion` to `thermal_rustpansion` (its namespace too), so three places in ThaumRust 3 name items that no longer exist:

- `src/recipes/bonus.rs:164` `NUGGET_MODS` and its test (line 464)
- `src/research/entries_a.rs:122` `Item("thermal_expansion:lead_nugget")`

Use `thermal_rustpansion` in all three. Check that the item ids still exist in mods/thermal_rustpansion/content/data/thermal_rustpansion/horizon/item/ (one `ls` filtered by nugget), and that nothing else in mods/thaumrust_3 (hooks, content, tests) names the old id. No comments in code; change nothing else, nothing in mods/thermal_rustpansion.

Acceptance:
- [ ] cargo test in mods/thaumrust_3 passes and `git grep thermal_expansion -- mods/thaumrust_3` finds nothing

owns: mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/src/research/entries_a.rs

## Comments

### 2026-12-30T04:50:13Z · @domain-builder

[domain-builder] blocked: All three thermal_expansion names in thaumrust_3 are now thermal_rustpansion, but cargo test and clippy cannot run: committed rekkit_core does not compile.
Files: mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/src/research/entries_a.rs
STATUS: blocked (edits done, acceptance test not met). TEST: cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: FAIL twice, in rekkit_core, before thaumrust_3 is compiled; cargo clippy --all-targets -D warnings: FAIL, same errors; make contract-check MOD=thaumrust_3 OWNER=domain-builder: pass (files only). So the edits have not been compiled or tested. git grep --untracked thermal_expansion -- mods/thaumrust_3 finds nothing (hooks, content and tests included). lead_nugget, silver_nugget and tin_nugget exist in mods/thermal_rustpansion/content/data/thermal_rustpansion/horizon/item/. DEFERRED: none. CORE-NEEDS: the duplicate XorShift64::unit fixed (follow_up). TO CLOSE: once core compiles, rerun cargo test and clippy; no further edit is expected for this ticket. An attempt to test against a patched scratch copy of core was refused by the permission prompt, so no copy was made.

## Resolution

### 2026-12-30T04:51:15Z · @conductor

Edited; it could not compile because of the merge (two XorShift64::unit in rekkit_core). Tested in tc3-core-unit.
