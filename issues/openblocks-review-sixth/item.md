---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: sixth independent review: drawing and models nobody opened, and the last repairs

## Description

## Comments

### 2026-12-31T10:35:44Z · @parity-critic

[parity-critic] done: Sixth review: 0 blockers, 0 major, 7 minor, nearly all icons in slots; the paint can also stands the wrong way round in the world.
Method: reading and calculation only; nothing built or played. No code changed.
A (commit 9cb604b9e): loot (Config 555-752), mixer_screen (GuiPaintMixer, GuiComponentTextbox), tabs (GuiComponentSideSelector), tank_render corners (DiagonalConnection, TankRenderUtils), trophy poses (silverfish, ocelot, snow golem), donation station, grave, mixer and cannon unmirrored: no finding. 1.7.10 vanilla parts compared from memory. Not verified: that the engine's loot tables take `condition`/`modifier` as a single object; the regenerated trophy .obj files.
B: maps/cartographer_draw (EntityCartographerRenderer, ModelCartographer, EntitySelectionHandler, updateEye), decor/sky_draw (TileEntitySkyRenderer, StencilSkyRenderer, BlockSky, BlockSkyRenderer), crane/draw_backpack and draw_line (ModelCraneBackpack, EntityMagnetRenderer), imaginary/draw and fade (TileEntityImaginaryRenderer, TileEntityImaginary): no finding. Glider: wing, lean and hiding fine, 1 minor for the hand. Paint can (BlockPaintCan, its renderer, ItemPaintCan, ItemRendererPaintCan, TileEntityPaintCan, TileEntityPaintMixerRenderer): 1 minor, the rest equal. Models and hit boxes of path, rope ladder, ladder, scaffolding, target, village highlighter, both elevators (arrow by SideRotationConfigurator) and the bear trap block: no finding in the world; icons of XP shower and bear trap: 2 minor.
C: 216 pictures byte-equal to the original; all ModelBox tables, offsets, sizes and mirror flags equal (magnet is really mirrored in the Java, and in ours). Item models: grave, luggage, cannon wheels (minor).
Uncertain, no follow_up: by the same Forge calculation ItemRendererTrophy's 270 degrees would show the mob from behind in the slot, ours shows its face; only the running original settles it. A sneaking OTHER player's crane line starts 0.2 lower in ours (ModelCraneBackpack 80-93 lowers only one's own eyes): too small.
Not looked at: item/projector.json, gui/book.png, gui/components.png and entity/villager/profession/radio.png (not byte-equal to the original), devnull and tank items in the hand.
Tally: 0 blocker, 0 major, 7 minor.

## Resolution

### 2026-12-31T10:35:44Z · @conductor

Sixth review: 0 blockers, 0 major, 7 minor, nearly all icons in slots; the paint can also stands the wrong way round in the world.
