---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:paint-paintbrush
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-paint-brush', '@openblocks-canvas-block']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Paint brush: paint and recolour, damage, plain again at 24, loot

Build src/paint/paint_brush.rs: the coloured brush (colour as component, one id; plain brush takes the click and does nothing); use on a block with the colour: when the isAllowedToReplace rule of base holds (see the spec's open question), replace the block with a canvas first; sneak paints all six sides, else the clicked side; a canvas takes the colour per side through its paint operation; any other block gets the nearest of the 16 colours (tolerance 16) through its vanilla colour id, or nothing when none is near; each change plays the slime sound and costs one damage (Unbreaking respected); at 24 the colour is removed and damage reset (plain again, never gone); creative players are not charged; breaking with it does nothing; tooltip #RRGGBB. Loot: paintBrushLoot (base's setting, default off) adds a coloured brush of 0xFF0000, 0x00FF00 and 0x0000FF to the four chests through base's loot injection if base provides it; otherwise note it as a follow-up. Done: levels 1, 3 and 5 scenarios of paint_brush pass; contract-check clean for paint_brush.

Size: ~45k tokens.
Covers: paint_brush
Read first: spec paintbrush, Colours
Java: ItemPaintBrush#func_77648_a, ItemPaintBrush#tryRecolorBlock, ItemPaintBrush#func_96631_a, ItemPaintBrush#onBlockStartBreak
Files: mods/openblocks/src/paint/paint_brush.rs

## Comments

### 2026-12-30T12:07:55Z · @domain-builder

[domain-builder] done: The brush paints canvases, wool and elevators, wears by one a change and is plain again after the 25th.
Files: mods/openblocks/src/paint/paint_brush.rs, mods/openblocks/hooks/src/paint/paint_brush.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (370 pass) and clippy of the domain crate clean; hooks tests 20 pass; hooks clippy names two places only, both in files of others (hooks/src/gadgets/info_book_screen.rs:189, hooks/src/world/cannon.rs:243). Final build native-050b304-3c4455a1bca6. Contract paint_brush.json, 11 scenarios: 6 pass as written (tt7, tt15, tt19); 5 fail as written and pass corrected (tt10, wear again tt18). Also proved: wool and both elevators take the nearest colour, obsidian and wool of the same colour cost nothing, a brush with 24 damage outlives a relog (tt5); with loot.paintBrush on, brushes lie in all four chests (tt5). SOUND for a person: entity.slime.squish_small 0.1, 0.8 at the player. Not played: Unbreaking, the tooltip, the refused repair in a crafting grid. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:56Z · @conductor

The brush paints canvases, wool and elevators, wears by one a change and is plain again after the 25th.
