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
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: ThaumRust 3 under the new main's rules: a test's examples, two sprite names, the game log

# thaumrust_3: ThaumRust 3 under the new main's rules: a test's examples, two sprite names, the game log

The new main forbids comments in code (AGENTS.md); they are already stripped from the mod by scripts/strip_code_comments.py. Three things are left:

1. `mods/thaumrust_3/src/recipes/book.rs`: the test `one_recipe_of_each_kind_loads_and_is_found` read its three example recipes from the file's own top comment (`examples()`), which is gone. The old text: `git show HEAD:mods/thaumrust_3/src/recipes/book.rs | sed -n 1,50p`. Put the examples in the test module as raw string constants and read them there. Keep every assertion.
2. `mods/thaumrust_3/content/assets/minecraft/atlases/blocks.json` adds `minecraft:particle/flame` and `minecraft:particle/lava` under their own names; a mod's atlas entries may now make only sprites of its own namespace. Give each entry `"sprite"`: `thaumrust_3:particle/scorch_flame` and `thaumrust_3:particle/scorch_lava` (the `resource` stays), and use those names in `SCORCH_LOOKS` of `hooks/src/glue/items/wand_draw.rs` (line 578). Check that nothing else of the mod names the two old sprites.
3. The hooks call neither `rekkit_hooks::logging::register()` nor `logging::write_down(host)`, so their log lines never reach the game's log. Wire both as mods/example_mod/hooks/src/lib.rs does (lines 14, 24, 28), in `hooks/src/lib.rs` and the mod's existing server tick / stopping hooks.

No comments in any .rs or Cargo.toml. Do not change behaviour otherwise.

Acceptance:
- [ ] cargo test in mods/thaumrust_3 passes; `make hooks-cargo MOD=thaumrust_3 CMD="clippy --all-targets -- -D warnings"` is clean
- [ ] `make check-mods MOD=thaumrust_3 COMPLETE=1` is OK with no WARN about the log
- [ ] `py -3 scripts/strip_code_comments.py --check mods/thaumrust_3/src mods/thaumrust_3/hooks` finds none

owns: mods/thaumrust_3/src/recipes/book.rs, mods/thaumrust_3/hooks/src, mods/thaumrust_3/content/assets/minecraft/atlases/blocks.json

## Comments

### 2026-12-30T03:54:08Z · @hook-engineer

[hook-engineer] done: The recipe book test has its own examples, the two scorch sprites are in the mod's namespace, and the mod's log lines are wired to the game's log. All checks pass; not tried in the game.
Files: mods/thaumrust_3/src/recipes/book.rs, mods/thaumrust_3/content/assets/minecraft/atlases/blocks.json, mods/thaumrust_3/hooks/src/glue/items/wand_draw.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/Cargo.lock, mods/thaumrust_3/hooks/Cargo.lock
STATUS: done
HOOKS: register -> also calls logging::register(), first; server_tick and server_stopping -> logging::write_down(host). The mod had neither of those two hooks (the ticket says existing), so both are new and do only this. SCORCH_LOOKS names thaumrust_3:particle/scorch_flame and scorch_lava; a search of the mod's rs, json, toml, py and wgsl files before the edit found the old names only in the two files changed.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 COMPLETE=1 pass, no WARN; make agent-gate pass; cargo test in the mod and in the hooks pass; hooks clippy -D warnings and fmt clean; strip_code_comments --check finds none.
Both Cargo.lock files are outside the ticket's owns list: they have a one-line change each. Cargo reported moving rekkit_core 0.1.6 -> 0.1.7 when the checks ran on the hooks; I did not edit them by hand.
Not checked in the game: the log lines arriving, and the wand scorch marks drawing with the renamed sprites.
Unused scratch script: target/fleet/scratch/tc3-new-main/edit.py (it was never run; the edits were made directly).

## Resolution

### 2026-12-30T03:54:08Z · @conductor

The recipe book test has its own examples, the two scorch sprites are in the mod's namespace, and the mod's log lines are wired to the game's log. All checks pass; not tried in the game.
