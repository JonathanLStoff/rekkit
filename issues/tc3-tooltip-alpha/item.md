---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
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

# thaumrust_3: every added tooltip line is invisible (colour without alpha)

# thaumrust_3: every added tooltip line is invisible

Seen in the game: the tooltip box of a wand is wide enough for "This wand currently holds 50 vis", but the line is not drawn. Its colour is `0xAA_AAAA`: without an alpha of FF the engine draws it transparent (the golem screens' `0xFFDD_DDDD` shows).

Give every colour of a tooltip line full opacity: `GREY` in `glue/blocks/crystal_capacitor.rs`, `glue/blocks/warded_stone.rs`, `glue/items/essentia.rs`, `glue/items/essentia_jar.rs`, `glue/items/research_items.rs`, `glue/items/use_items.rs`; `PURPLE` in `glue/blocks/warding.rs` (0xAA00AA); the literals in `glue/blocks/magic_mirror.rs:260` and `glue/items/casting_wand.rs:163`; the golem colours of `use_items.rs` `tooltip_lines`. Put the shared colours in one place (one `GREY`, one `PURPLE`) and use them everywhere. Look through the hooks for any other text drawn with a colour without alpha.

Acceptance: a unit test that every line a tooltip adds has alpha FF; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass; one tooltip seen in a game picture with its second line.

owns: mods/thaumrust_3/hooks/src/glue

## Comments

### 2026-12-28T21:12:58Z · @hook-engineer

[hook-engineer] done: Every line added to an item tooltip is opaque: one GREY, PURPLE and DARK_GREEN in glue/tooltip.rs, used everywhere; the wand's vis line is seen in a game picture.
Files: mods/thaumrust_3/hooks/src/glue/tooltip.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_capacitor.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_stone.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/items/essentia.rs, mods/thaumrust_3/hooks/src/glue/items/essentia_jar.rs, mods/thaumrust_3/hooks/src/glue/items/research_items.rs, mods/thaumrust_3/hooks/src/glue/items/use_items.rs
STATUS: done
HOOKS: ItemPart::tooltip -> the item parts of the files above -> colours now 0xFFAAAAAA, 0xFFAA00AA, 0xFF00AA00 from glue::tooltip.
TESTS: glue::tooltip: the three colours have alpha FF; a scan of the hooks' source requires each event.lines.push((..)) to name one of them (or `colour`, the golem placer's, whose own test compares with the shared constants) and forbids a constant of the same name in that file. It is a source scan, it does not call the parts.
OTHER TEXT: the other text colours drawn in screens and HUDs already have alpha (FF in the constant, or added when drawn: goggles HUD, golem screens). held_notes INK 0x685E4A stays: BlockEntityDrawContext::text takes 0xRRGGBB. Screen tooltips (altar, research table) add plain strings without a colour.
PICTURE: target/e2e-report/part_tooltipalpha/photo_vis_full.png shows 'This wand currently holds 50 vis' in grey under the name; scenario 'wand_of_the_apprentice B: its tooltip changes with the vis it holds [b]' ran drawn, 0 failed. The other tooltips were not photographed.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked (hooks crate) 528 passed.

## Resolution

### 2026-12-28T21:12:58Z · @conductor

Every line added to an item tooltip is opaque: one GREY, PURPLE and DARK_GREEN in glue/tooltip.rs, used everywhere; the wand's vis line is seen in a game picture.
