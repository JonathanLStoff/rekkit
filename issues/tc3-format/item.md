---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: format both crates, and drop code nobody can use

Other agents are writing in these crates: change nothing but formatting and the clippy lines named. Do these:
- agent-gate fails on formatting of arcane_ear.rs, arcane_levitator.rs and warding.rs (thaumcraft-3-agent)
- agent-gate fails at cargo fmt: src/ is formatted in the 2024 style but Cargo.toml says edition 2021 (thaumcraft-3-agent-2)
- agent-gate fails on cargo fmt in src/worldgen/silverwood.rs and tree_shape.rs (thaumcraft-3-agent-3)
- hooks crate fails cargo fmt --check in warding.rs and thaumonomicon_map.rs (thaumcraft-3-hooks-6)
- main crate fails cargo fmt --check, so agent-gate fails (thaumcraft-3-main)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
How: run `cargo fmt` in mods/thaumrust_3 and in mods/thaumrust_3/hooks (mind the edition: rustfmt must format src/ the same way the gate checks it; set edition 2024 style in one place if they differ). Leave the dead-code warnings: open tickets will use that code. Done: `cargo fmt --check` passes in both crates and `cargo test --locked` passes in both.

## Comments

### 2026-12-28T14:53:47Z · @hook-engineer

[hook-engineer] done: Ran cargo fmt in both thaumrust_3 crates; format checks, tests, check-mods and agent-gate pass. No code was removed.
Files: mods/thaumrust_3/src/arcane_ear.rs, mods/thaumrust_3/src/arcane_levitator.rs, mods/thaumrust_3/src/magical_saplings.rs, mods/thaumrust_3/src/thaumonomicon_map.rs, mods/thaumrust_3/src/worldgen/silverwood.rs, mods/thaumrust_3/src/worldgen/tree_shape.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_map.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs
STATUS: done
HOOKS: none added or changed; formatting only.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo fmt --check passes in both crates; cargo test --locked: main crate 703 unit and 1 further test passed (1 ignored), hooks crate 256 passed (1 ignored).
Edition: the main crate stays edition 2021 and the hooks crate 2024, with no rustfmt.toml added. The gate passes with cargo fmt on each manifest, which takes the edition from Cargo.toml. To keep it that way, format with cargo fmt --manifest-path <crate>/Cargo.toml, never rustfmt --edition 2024 on files in mods/thaumrust_3/src.
Dead code: the title says to drop unused code, but the ticket body says to leave the dead-code warnings and names no clippy lines, so nothing was removed. The hooks crate still prints many dead-code warnings.

### 2026-12-28T14:58:51Z · @hook-engineer

[hook-engineer] done: Both thaumrust_3 crates are formatted in the 2024 style, set once in a new mods/thaumrust_3/rustfmt.toml; format checks, tests, check-mods and agent-gate pass. No code was removed.
Files: mods/thaumrust_3/rustfmt.toml, mods/thaumrust_3/src/arcane_ear.rs, mods/thaumrust_3/src/arcane_levitator.rs, mods/thaumrust_3/src/aspects/derive.rs, mods/thaumrust_3/src/aspects/table.rs, mods/thaumrust_3/src/aura/flux.rs, mods/thaumrust_3/src/config.rs, mods/thaumrust_3/src/golems/state.rs, mods/thaumrust_3/src/infernal_furnace.rs, mods/thaumrust_3/src/items/connected_logs.rs, mods/thaumrust_3/src/magic_mirror/transport.rs, mods/thaumrust_3/src/magical_saplings.rs, mods/thaumrust_3/src/marker.rs, mods/thaumrust_3/src/recipes/arcane.rs, mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/src/recipes/book.rs, mods/thaumrust_3/src/recipes/infusion.rs, mods/thaumrust_3/src/render/crystals.rs, mods/thaumrust_3/src/research/entries_d.rs, mods/thaumrust_3/src/research/notes.rs, mods/thaumrust_3/src/thaumonomicon_map.rs, mods/thaumrust_3/src/worldgen/hilltop.rs, mods/thaumrust_3/src/worldgen/silverwood.rs, mods/thaumrust_3/src/worldgen/tree_shape.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_map.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs
STATUS: done
HOOKS: none added or changed; formatting only.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass (both run after rustfmt.toml was added); cargo fmt --check passes in both crates; cargo test --locked last runs: main crate 719 unit and 1 further test passed (1 ignored), hooks crate 256 passed (1 ignored).
Style: a plain cargo fmt did not last. Minutes later another agent's new arcane_worktable_screen.rs failed the check, in the 2024 style. So rustfmt.toml sets style_edition 2024 for both crates, as the ticket allows. rustfmt --check on src/lib.rs then passed with --edition 2021 and with --edition 2024. Cargo.toml still says edition 2021 for the main crate. This reformatted more src/ files than the five issues name.
Other agents were writing meanwhile: one main crate run failed arcane_worktable_screen::tests::the_result_lies_on_the_output_slot (y 29 against 28), and one hooks run did not compile because arcane_pressure_plate was unfinished. I changed neither, and both passed on a later run. If either fails again, it belongs to those tickets.
Dead code: the title says to drop unused code, but the ticket body says to leave the dead-code warnings and names no clippy lines, so nothing was removed. The hooks crate still prints many dead-code warnings.

### 2026-12-28T14:58:51Z · @conductor

Report filed, status not changed to done: issuectl close tc3-format: Error: validation: issue tc3-format already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T14:53:47Z · @conductor

Ran cargo fmt in both thaumrust_3 crates; format checks, tests, check-mods and agent-gate pass. No code was removed.
