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

# openblocks: independent review 2 of 4: paint, imaginary, guide, glider, base

## Description

## Comments

### 2026-12-31T05:57:54Z · @parity-critic

[parity-critic] done: Second review of paint, imaginary, guide, glider and base by reading: no blocker, 1 major (the mixer refuses used paint cans), 7 minor; imaginary has no finding.
REVIEW BY READING ONLY; nothing was built or played.
paint: 1 major, 2 minor. Compared: ItemPaintBrush, ItemPaintCan, ItemSqueegee, ItemStencil, BlockCanvas, BlockCanvasGlass, BlockPaintCan, TileEntityCanvas, TileEntityPaintCan, TileEntityPaintMixer, TileEntityDrawingTable, SyncableBlockLayers, WorkerLogic, PaintUtils, OpenBlock, DroppableTileEntity, BlockElevator#recolourBlock, JSON and recipes. Not compared: GuiPaintMixer, GuiDrawingTable, the library's picker and slider, BlockCanvasRenderer, TileEntityPaintMixerRenderer.
imaginary: no finding. Compared: BlockImaginary, TileEntityImaginary (PanelData, StairsData), TileEntityImaginaryRenderer, ItemImaginary, ItemImaginationGlasses, ItemCrayonGlasses, ItemEpicEraser, CrayonMixingRecipe, CrayonGlassesRecipe, EpicEraserRecipe, ItemOpenBlock, recipes and loot. Cost note: targeting.rs `look` goes over all imaginary blocks of the dimension for each player at every change.
guide: 1 minor to be played (unsure), no difference in numbers or shapes. Compared: TileEntityGuide, TileEntityBuilderGuide, BlockGuide, BlockBuilderGuide, ItemGuide, GeometryUtils (ellipsoid, ellipse, line2D), the generators ShapeEquilateral2d, Cuboid, Axes, Planes, Sphere, Cylinder, RotationHelper, BlockRotationMode.THREE_FOUR_DIRECTIONS, Orientation, recipes, settings, loot tables. Not compared: GeometryUtils.line3D, the three renderers, GuideShape's order, COORD_COMPARATOR.
glider: 1 minor. Compared: EntityHangGlider, ItemHangGlider, Vario, BeepGenerator, KeyInputHandler, GliderPlayerRenderHandler, EntityHangGliderRenderer, ItemRendererHangGlider, ClientTickHandler, item JSON, recipes. The thermal noise classes of the game were compared from memory of 1.7.10.
base: 3 minor. Compared: Config (all settings: names, categories, defaults, comments, live or restart), GameRuleManager, RadioVillagerTradeManager, MetaPointer, MetasGeneric (all recipes), EntityEventHandler (blacklist), OpenBlocks (tab, preInit, block and item lists), BlockUtils#get2dOrientation, BaseGuiContainer, ConfigurableFeatureManager, lib.rs wiring of every hook. English texts compared by script: only format signs and left-out things differ. Not checked: the look of the creative tab's order item by item, sounds, textures; what reads hacks.enableExperimentalFeatures in the original (nothing of ours does).

## Resolution

### 2026-12-31T05:57:56Z · @conductor

Second review of paint, imaginary, guide, glider and base by reading: no blocker, 1 major (the mixer refuses used paint cans), 7 minor; imaginary has no finding.
