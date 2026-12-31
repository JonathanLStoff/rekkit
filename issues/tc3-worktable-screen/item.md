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
- role:domain-builder
- ticket
blocked_by: ['@thaumcraft-3-arcane-12']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane worktable: the drawn screen

The screen of the arcane worktable; its slots and crafting are finished by thaumcraft-3-arcane-12. Files: mods/thaumrust_3/src/arcane_worktable_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable_screen.rs, one line in lib.rs or the block's module.
Layout, sprites, texts, the aspect costs with the vis colours and what shows when research or vis is missing: the last block of target/fleet/progress/thaumcraft-3-arcane-12.md, and GuiArcaneWorkbench by `make java-show DIR=assets/decompiled/Thaumcraft MEMBER=GuiArcaneWorkbench#<method>`.
Copy the shape of glue/blocks/golem_screens.rs; read planning/mods/thaumrust_3.engine/screens.md. Write the code by your tenth turn, then let the compiler name what to look up.
Done: it compiles, its layout has unit tests in the pure crate, tests, clippy and `make check-mods MOD=thaumrust_3` pass.

## Comments

### 2026-12-28T14:57:10Z · @domain-builder

[domain-builder] done: The arcane worktable's screen shows the wand's charge, the arcane recipe's cost, the warning and the unpayable result. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/arcane_worktable_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable_screen.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs
STATUS: done. TEST: cargo test of the mod (719 passed, 7 of them new) and of its hooks crate (256 passed): pass; cargo clippy --all-targets -D warnings on the mod: pass; clippy on the hooks crate has no errors and names none of these files (with -D warnings it fails on dead code in other modules); contract-check OWNER=domain-builder and check-mods: pass. How: the block's screen_draw_v2 draws the panel, then calls arcane_worktable_screen::draw. DIFFERS FROM THE TICKET'S NOTES: they say the result is dim; GuiArcaneWorkbench:54-65 sets no dimming colour, so it is drawn at full brightness (gui_draw_item_with). It is at y 28 while the output slot is at y 29 (ContainerArcaneWorkbench:16), as in the original. The costs are only 'n vis' lines: this GUI has no aspect icons. As in the original, the cost and warning also show in creative mode and when a vanilla recipe matches too; without a known recipe or without a wand they do not show. Text shadows (charge and cost yes, warning no) rest on reading the obfuscated font methods a/b as drawStringWithShadow/drawString; not checked against the game's jar. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T14:57:10Z · @conductor

The arcane worktable's screen shows the wand's charge, the arcane recipe's cost, the warning and the unpayable result. Compiled and unit-tested, not played.
