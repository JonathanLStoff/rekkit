# Tinkers' Construct: blocks part

Source: assets/decompiled/TConstruct-1.7.10-1.8.8.build991, the block classes of the world, smeltery, mechworks and slime packages (17 files read, one pass each). Registration names come from the registration calls in the smeltery, world and tools setup classes (grep of `GameRegistry.registerBlock`, not a full read). Not read: the tile entities, item blocks, the landmine's explosion class and screen, the glass pane subclasses, the renderers, the fluid helper.

## Slime plants

### slime_leaves (SlimeLeaves)
Leaves block, one variant (metadata 0). Full cube, no tint. Hardness 0.3. Fancy and fast sprites chosen by the graphics setting. Breaking it drops a slime sapling with chance 1 in 35 (fortune lowers it, floor 1 in 15), and strange food with chance 1 in 80 when metadata bits 0-1 are 0 (fortune lowers it, floor 1 in 20). Creative list: one entry. Counts as leaves for tree decay.

### slime_sapling (SlimeSapling)
Sapling, one variant (metadata 0, texture "slimesapling_blue"). Cross-plane sprite; box x 1.6-14.4, y 0-12.8, z 1.6-14.4 px. Hardness 0.0, grass sound. Plants on grass, dirt, slime grass and crafted soil. Random tick: at 1 in 10, when light 9 or more is above, sets metadata bit 8 (stage 1); at the next such tick it grows a slime tree (tree generator with parameters 5, 4, 1, 0; the generator is not in this part). Bone meal, or a player with creative mode, does the same step at once. Failed tree growth restores the stage. Harvest: the sapling itself.

### slime_grass_tall (SlimeTallGrass)
Tall plant, one variant. Cross-plane box as the sapling, y to 12.8 px. Hardness not set here (inherits the plant's default). Harvest drops ground seed from the grass-seed helper with chance 1 in 8. The item it would drop by itself is none. Sheared: drops itself with its metadata.

## Slime fluids

### liquid_slime (SlimeFluid, registered "liquid.slime")
Fluid block of blue slime, still and flowing sprites "slime_blue" and "slime_blue_flow" (flow on the four sides). Flows like a classic fluid. Random tick: at 1 in 100, when the source (metadata 0) has space in a 3-block cube, spawns a blue slime at the block above; 1 in 300 of those is a king blue slime. Creative list: none.

### liquid_glue (GlueFluid, registered "liquid.glue")
Finite fluid, still and flowing sprites "liquid_glue" and "liquid_glue_flow". Entities inside: horizontal and vertical velocity multiplied by 0.1 each tick (x and z only; the vertical multiplier is not in this code). Living entities get two potion effects: one for 20 ticks at amplifier 4 and one for 30 ticks at amplifier 4. Effect ids are read as constants of the potion class; their names are not confirmed here. Decision: use the movement-slowing and mining-slowing effects of the port's own potion set.

### molten_metal (LiquidMetalFinite, one class per metal, texture name passed in)
Molten metal fluid, finite. Sprites "tinker:<texture>" (still) and "<texture>_flow" (flow). Light 0. Living entities inside: horizontal velocity x0.4. Non-item entities not fire immune take 4.0 damage (lava-type) and are set on fire for 15 seconds. The list of metals and their textures is set where the molten fluids are made (not read here; open).

## Smeltery blocks

### casting_channel (CastingChannelBlock, registered "CastingChannel")
Container block with a tile entity (block_entities part). Not opaque, no normal-cube light, light passes. Hardness 1.0, resistance 10.0. Box y 6-10 px, full x and z (0,6,0,16,10,16); drawn by the channel renderer (model id from the renderer, not read here). Sprite "searedstone" on every face. Right-click: when the held item is the casting channel item, the click does nothing (the item is placed); otherwise it changes the channel's output side, through the tile entity (`changeOutputs`). No screen. No facing.

### lava_tank (LavaTankBlock, registered "LavaTank"), lava_tank_nether (registered "LavaTankNether", texture prefix "nether")
Tank container with a tile entity holding one fluid tank (block_entities part). Hardness 3.0, resistance 20.0. Not opaque, light opacity 1, custom model (tank renderer, model id from it), rendered per pass. Light value from the tile's brightness. Nether variant: same, sound set to the stone-type constant, sprites prefixed "nether_" (e.g. "nether_lavatank_side").

Variants by metadata (metadata 3 and above act as 0):
- 0 "Lava Tank": sides "lavatank_side", top and bottom "lavatank_top".
- 1 "Gauge Tank": sides "searedgague_side", top "searedgague_top", bottom "searedgague_bottom" (the sprite name is spelled "gague" in the original; the variant is a fluid-level gauge by its name).
- 2 "Window Tank": sides "searedwindow_side", top "searedwindow_top", bottom "searedwindow_bottom".

Creative list: metadata 0, 1, 2. Right-click with a held item: a fluid container (bucket or fluid item) that the held item can fill: the whole amount must fit, then fills, consumes one item (or returns its container), and survives in creative. A held empty bucket: drains the tank into it when the tank holds a fillable fluid; with a stack of more than one, the filled bucket goes to the inventory or drops at the player's feet. Always consumes the click when the held item is a fluid container or bucket; does nothing otherwise.
Breaking (player): costs the player 0.025 exhaustion; drops the tank item with its metadata; if the tank holds fluid, the item carries an NBT "Fluid" tag with the fluid. Dropped only when the player is not in creative, or is sneaking. Drop: a single item with pickup delay 10 ticks, only when the game rule for tile drops is on. Placing a stack with a Fluid tag restores that fluid into the new tank.
Neighbour update: tells its servant logic the master changed. Comparator: has an override; the output is the tank's comparator strength.

## Molten and pane blocks

### pane_base (PaneBase, base of the glass panes)
Stained glass pane family, one subclass per colour set. Sprites from a folder and a list of names, "<folder><name>" and "<folder><name>_side" per entry (side sprite on the thin edges). Not opaque, not normal cube. Renders with the pane model (model id from the pane renderer). Creative: one entry per name. Connect rules come from the stained-pane base; not read. Concrete panes ("GlassPane", "GlassPaneStained") are in the smeltery package and are not in this part (open).

## World blocks

### ore_gravel (GravelOre, registered as the gravel block of the world)
Falling sand-type block, six variants by metadata: 0 iron, 1 gold, 2 copper, 3 tin, 4 aluminum, 5 cobalt. Sprites "ore_<metal>_gravel". Hardness 3.0 for variants 0 to 4 and 10.0 for variant 5 (cobalt). Sand sound. Material is the falling-block material. Drops: the ore-gravel item, damage value equal to the metadata. Falls when unsupported, as sand does. Creative: all six. Harvest tool and level: inherited from the sand base (not set here).

### meatblock (MeatBlock, registered "tconstruct.meatblock")
Wood-type block, hardness 1.0, a sound constant of the base (named by the field, not by its sound). Sprites: "ham_skin" and "ham_bone"; the bone sprite is drawn on the two faces along its axis, skin on the rest. Metadata: bits 0-1 kind, bits 2-3 axis (0 vertical, 1 north-south axis, 2 east-west axis). Placement sets the axis from the clicked face. Drops itself. Breaking it runs the leaves-decay check on every block within 4 blocks. Beacon base. Not replaceable by placement. Decision on variants: the original indexes its two sprites with kind times 2 (0, 2, 4, 6), so kinds 1 to 3 read past its array, and only kind 0 is listed in creative. The port keeps one variant (kind 0, named "Meat Block") and ignores the other kinds.

### oreberry_bush (OreberryBush, the cave berry bush class; instances are made in the world setup, not here)
Leaves-base plant, not opaque, grows in the dark. Stages by metadata: 0-3 small (box x 4-12, y 0-8 px), 4-7 medium (x 2-14, y 0-12 px), 8-11 full (x 1-15, y 0-16 px), 12-15 ripe (same box as 8-11, with berries). Random tick: at 1 in 20, when the light level is below 10, adds 4 to the metadata (stages 0 to 4 to 8 to 12) up to 12. Right-click or breaking a ripe bush: returns the bush to stage metadata minus 4 and spawns 1 to 3 cave berries (damage value = type plus the bush's berry offset); an unripe bush gives nothing. Walking into it hurts non-item entities for 1 point (cactus-type damage). Planting: a bush can be planted on a cave plant base; stage 8 and up. Sprites "crops/<name>_fast" and "crops/<name>_fancy" per bush type. Creative: stages 8 up to 8 + the bush's subtype count. Hardness 0.3. Harvest: none (the harvest action gives the berries).

### stone_ladder (StoneLadder, registered "decoration.stoneladder")
Ladder with one sprite "ladder_stone" on every face. Four horizontal facings from the wall it hangs on (ladder rules inherited). Hardness not set (inherited). Creative tab: the decoration tab. Climbing: the ladder base.

### wood_rail (WoodRail, rail with no power)
Rail that does not power. Sprites "woodrail" (straight pieces) and "woodrail_turn" (curves, metadata 6 and up). Max speed 0.3 for carts. Breaks like a rail when the block under it or beside it is removed (rail support check, not a flat rule). Shapes: the rail-base layouts (straight and sloped and curves), metadata as the base. Drops the rail item. Hardness inherited.

## Redstone and traps

### landmine (BlockLandmine, registered "landmine", explosion is a separate class)
Container block with a tile entity (block_entities part). Not opaque, not normal cube, rendered by the landmine renderer. Light: when the camouflage slot holds a block item, the mine gives that block's light; else none. Scheduled tick delay 20 ticks. Explosions do not destroy blocks (the explosion check always refuses). Hardness and resistance not set here (inherit the container default).

Placement: a clicked face attaches it: bottom face, top face, north, south, east or west, each as metadata 0, 5, 4, 3, 2, 1. Bit 8 of the metadata is kept through placement and rotation; its meaning is set in the tile logic (not read here). A mine on the floor or ceiling (metadata 5-6 and 7-0) turns to face the placer in four steps by yaw. A mine with no solid support on the attached side pops off (the support check drops it as an item).

Shape by attachment (pixels, x1 y1 z1 x2 y2 z2): floor (DOWN) 1,0,1,15,1,15; ceiling (UP) 1,15,1,15,16,15; north 1,1,0,15,15,1; south 1,1,15,15,15,16; east 15,1,1,16,15,15; west 0,1,1,1,15,15. Any other value is a full cube (the default).

Trigger (the sensitivity by the tile's trigger type): type 0 "everything": any non-spectator entity in its sensing box; type 1 "mobs": any living entity; type 2 "players": any player; type 3 (and any other value): no entity sensing, redstone only. Redstone power (indirect) also fires it. The sensing box: floor 0.125 inset, y 0-4 px; ceiling y 12-16 px; any other attachment: the whole block. Firing: when the sensing state is on and the tile holds items, it explodes (the explosion class, not read: radius and damage open); a random tick, a neighbour change and an entity stepping on it all check it. The triggering entity is passed to the explosion; with none, a primed TNT entity without source is passed. A sound plays first (click, volume 0.3, pitch 0.6), once per tile.

Breaking: when the tile exists and (the explode-on-break flag is off or it holds no items), the drop is the mine item with damage equal to the trigger type, plus each stored stack dropped with a small upward toss. Break by a cause other than explosion (not the 193 cause) and not while exploding. With the explode-on-break flag on and items inside, breaking explodes it. The flag is false in this class (set elsewhere, not read).

Right-click: opens screen 10 (the landmine screen, class not read), always consumes the click.

Variants: the mine item's damage value is the trigger type, so variants are: 0 "Landmine (any entity)", 1 "Landmine (mobs)", 2 "Landmine (players)", 3 "Landmine (redstone only)". Creative: all four. Decision on naming: the port's own names, the trigger types as above.

Sides and faces: its sprite is the camouflage block's sprite (camouflage item in the tile's slot 3) on every side; with no camouflage, its own sprite (the registration of its own sprites is not read here; open). Drops: the mine item only (the block's own drop is none).

## Not in this part

- BlockFalling: base class of falling blocks (no instance here; falls, removes itself and re-places one block below when unsupported, with a fall-instant static flag). No block of its own in this part.
- LiquidMetalFinite and TConstructFluid instances, PaneBase subclasses and OreberryBush instances: made in the smeltery and world setup (grep found the TConstructFluid helper only). Named in open questions.
- Renderers and model classes (BlockRenderCastingChannel, BlockSkinRenderHelper, BlockCastPage): client drawing, read by name only.
