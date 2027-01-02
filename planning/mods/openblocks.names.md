# OpenBlocks: the hidden vanilla names (1.7.10)

The decompiled Java shows vanilla fields and methods by code (`field_150480_ab`). This table gives their 1.7.10 names; use it instead of guessing or writing "name not checked". It was written by the conductor from the 1.7.10 mapping, no mapping file is on this machine; most recipes in Config.java agree with it. A code that is not here is "not checked". Look one up with grep, do not read the table whole.

A name that changed since: wool, carpet and dye are now one id per colour; `wooden_slab`, `stone_slab`, `fence` are per material (`smooth_stone_slab`, `oak_fence`); `noteblock` is `note_block`; `snow_layer` is `snow`; `grass` is `grass_block`.

## Blocks

field_150350_a air, field_150349_c grass, field_150346_d dirt, field_150357_h bedrock, field_150355_j water, field_150360_v sponge, field_150359_w glass, field_150367_z dispenser, field_150323_B noteblock, field_150331_J piston, field_150325_L wool, field_150338_P brown_mushroom, field_150333_U stone_slab, field_150342_X bookshelf, field_150343_Z obsidian, field_150478_aa torch, field_150480_ab **fire**, field_150486_ae chest, field_150462_ai crafting_table, field_150468_ap ladder, field_150429_aA redstone_torch, field_150430_aB stone_button, field_150431_aC snow_layer, field_150432_aD ice, field_150434_aF cactus, field_150421_aI jukebox, field_150422_aJ fence, field_150415_aT trapdoor, field_150411_aY iron_bars, field_150381_bn enchanting_table, field_150377_bs end_stone, field_150467_bQ anvil, field_150438_bZ hopper, field_150404_cg carpet

## Items

field_151037_a iron_shovel, field_151035_b iron_pickaxe, field_151036_c iron_axe, field_151034_e apple, field_151031_f bow, field_151032_g arrow, field_151044_h coal, field_151038_n wooden_shovel, field_151039_o wooden_pickaxe, field_151053_p wooden_axe, field_151051_r stone_shovel, field_151050_s stone_pickaxe, field_151049_t stone_axe, field_151047_v diamond_shovel, field_151046_w diamond_pickaxe, field_151056_x diamond_axe, field_151055_y stick, field_151011_C golden_shovel, field_151005_D golden_pickaxe, field_151006_E golden_axe, field_151007_F string, field_151016_H gunpowder, field_151024_Q leather_helmet, field_151027_R leather_chestplate, field_151026_S leather_leggings, field_151021_T leather_boots, field_151020_U chainmail_helmet, field_151023_V chainmail_chestplate, field_151022_W chainmail_leggings, field_151029_X chainmail_boots, field_151028_Y iron_helmet, field_151030_Z iron_chestplate, field_151165_aa iron_leggings, field_151167_ab iron_boots, field_151161_ac diamond_helmet, field_151163_ad diamond_chestplate, field_151173_ae diamond_leggings, field_151175_af diamond_boots, field_151169_ag golden_helmet, field_151171_ah golden_chestplate, field_151149_ai golden_leggings, field_151151_aj golden_boots, field_151145_ak flint, field_151147_al porkchop, field_151133_ar bucket, field_151116_aA leather, field_151117_aB milk_bucket, field_151118_aC brick, field_151119_aD clay_ball, field_151121_aF paper, field_151122_aG book, field_151110_aK egg, field_151113_aN clock, field_151100_aR dye, field_151103_aS bone, field_151097_aZ shears, field_151079_bi ender_pearl, field_151074_bl gold_nugget, field_151069_bo glass_bottle, field_151061_bv ender_eye, field_151062_by experience_bottle, field_151166_bC emerald, field_151156_bN nether_star, field_151134_bR enchanted_book

## Effects (`Potion`; also by number)

field_76424_c 1 speed, field_76421_d 2 slowness, field_76419_f 4 mining_fatigue, field_76430_j 8 jump_boost, field_76431_k 9 nausea, field_76428_l 10 regeneration, field_76441_p 14 invisibility, field_76440_q 15 blindness, field_76436_u 19 poison; number 23 is saturation

## Materials, step sounds, enchantments

- `Material`: field_151578_c ground, field_151575_d wood, field_151576_e rock, field_151573_f iron, field_151574_g anvil, field_151586_h water, field_151587_i lava, field_151583_m sponge, field_151580_n cloth, field_151594_q circuits, field_151592_s glass
- step sounds: field_149769_e stone (the default), field_149766_f wood, field_149767_g gravel, field_149779_h grass, field_149777_j metal, field_149778_k glass, field_149775_l cloth, field_149776_m sand, field_149773_n snow, field_149774_o ladder, field_149788_p anvil
- `Enchantment`: field_77346_s fortune, field_77336_l bane_of_arthropods

## Methods

- Block: func_149711_c setHardness, func_149752_b setResistance, func_149715_a setLightLevel, func_149672_a setStepSound, func_149675_a setTickRandomly, func_149676_a setBlockBounds, func_149668_a collision box, func_149743_a addCollisionBoxesToList, func_149633_g selection box, func_149719_a setBlockBoundsBasedOnState, func_149695_a onNeighborBlockChange, func_149674_a updateTick (scheduled **and** random ticks), func_149738_a tickRate, func_149749_a breakBlock, func_149696_a onBlockEventReceived, func_149697_b dropBlockAsItem, func_149745_a quantityDropped, func_149742_c canPlaceBlockAt, func_149662_c isOpaqueCube, func_149686_d renderAsNormalBlock, func_149646_a shouldSideBeRendered, func_149645_b getRenderType, func_149688_o getMaterial, func_149691_a getIcon
- World: func_147439_a getBlock, func_72805_g getBlockMetadata, func_147438_o getTileEntity, func_147437_c isAirBlock, func_147468_f setBlockToAir, func_147465_d setBlock, func_147464_a scheduleBlockUpdate, func_147452_c addBlockEvent, func_72864_z isBlockIndirectlyGettingPowered, func_72872_a getEntitiesWithinAABB, func_72838_d spawnEntityInWorld, func_72908_a playSoundEffect, func_72956_a playSoundAtEntity, func_72869_a spawnParticle; field_72995_K isRemote (true on the client)
- Entity and player: func_70093_af isSneaking, func_70694_bm getHeldItem, func_70106_y setDead, func_70690_d addPotionEffect, func_70037_a readEntityFromNBT, func_70014_b writeEntityToNBT, func_145747_a addChatMessage; `field_71075_bZ.field_75098_d` in creative mode
- Item: func_77648_a onItemUse, func_77659_a onItemRightClick, func_77625_d setMaxStackSize, func_77637_a setCreativeTab, func_77662_d isFull3D (drawn held like a tool), func_77848_i setAlwaysEdible (food), func_77849_c onFoodEaten; EntityLivingBase func_71038_i swingItem; `field_77994_a` the stack's count
- Block entity: func_145845_h updateEntity (every tick), func_145839_a readFromNBT, func_145841_b writeToNBT

## Facts every group needs

- **The library is here too:** `assets/decompiled/OpenModsLib-1.7.10-0.10.1` (`make java-show DIR=<it> MEMBER=...`). A class under `openmods.` is read there, not written as "not checked": `ColorMeta` and `ColorUtils` (the 16 colours), `SyncedTileEntity`, `GenericInventory`, `GenericTank`, `EnchantmentUtils` (levels and points), `OpenBlock`.
- `openmods.block.OpenBlock`: hardness 1.0 unless the block sets it, step sound stone, breaking drops the block entity's inventory.
- **Blocks and items in a recipe:** a block in a *shaped* recipe matches every metadata (`Blocks.field_150325_L` = wool of **any** colour, tag `minecraft:wool`; `field_150404_cg` any carpet; `field_150333_U` any stone slab, `field_150422_aJ` the oak fence); in a *shapeless* recipe only metadata 0 (**white** wool). An item matches metadata 0 only, unless the code gives another (32767 = any).
- Ore names: `ingotIron` `c:ingots/iron`, `ingotGold` `c:ingots/gold`, `nuggetGold` `c:nuggets/gold`, `dustRedstone` `c:dusts/redstone`, `dustGlowstone` `c:dusts/glowstone`, `gemLapis` `c:gems/lapis`, `stickWood` `c:rods/wooden`, `dyeX` `c:dyes/x`, `slimeball` `c:slime_balls`, `blockGlass` `c:glass_blocks`, `paneGlass` `c:glass_panes`, `blockGlassColorless` `c:glass_blocks/colorless`, `plankWood` `minecraft:planks`, `chestWood` `c:chests/wooden`, `cobblestone` `c:cobblestones`, `stone` `c:stones`, `blockRedstone` `c:storage_blocks/redstone`.
- The elevator's jump and sneak: the client fires once when the key goes down (jump or sneak key pressed now, not in the tick before), not while it is held.
- Effects and motion: an effect or a push that a player must feel is applied where the player's movement is decided. In the original the block entity runs on both sides and each side moves its own player.

## Engine features already found (do not report these as gaps)

`make hook-find TEXT="<name>"` prints each one's text.

- A neighbouring block changed: `neighbor_changed` (block part). Placed: `set_placed_by`. Scheduled and random tick: `tick_block`, `random_tick`. An entity in the block: `entity_inside`.
- Put an entity or player somewhere exact: `entity_teleport_to`; push: `entity_push`, `entity_set_velocity`; on the client the local player: `push_player`.
- Open a mod's screen from an item: `player_open_mod_menu`, its slots over the mod's own storage: `player_back_mod_menu_slots`. An item that holds items: `item_container` (registrar), `item_container_insert`, `item_container_extract`.
- Use a block from any distance, or as a machine: `level_use_item_on_block`. Turn a block: write its state with another facing, `block_state_rotated` for the vertical axis.
- The world's seed: `level_seed` (the slime chunk rule is plain arithmetic on it).
- Drawing: a block entity `block_entity_submit` with `BlockEntityDrawContext` (`block`, `model_part`, `kept_model`, `quad`, `rotate_about`); in the world `render_level_stage` with `WorldDrawContext` (`pipeline_quads`). A line is a thin box or quad.
- A worn thing that is no armour: an item in the head slot is drawn with its own model (`head` display).
- Is a place in a village: `level_is_village` (yes or no only; the village's own numbers no longer exist in the game).
- Take a picked-up stack away (`/dev/null`): `item_picked_up` is asked as the player touches the item, before the pickup; with `item_entity_set_never_pickup` or by changing the item entity there.
- A click on a block: `use_without_item` (empty or any hand), `use_item_on_block` (with the held item, as a dye on an elevator); both sides ask it, the server decides.
- A tag on a stack (the pointer's and the cursor's stored place, a map's number, a luggage's contents): `rekkit_hooks::bridge::{custom_data, set_custom_data, remove_custom_data}`.
- A block entity's or item's `draw.quad` finds the game's own sprites only without `minecraft:` (`entity/enchantment/enchanting_table_book`), a screen only with it; a mod's sprites always with their namespace. A wrong name draws nothing and says nothing.
- The renderer of a mod's own declared entity that is not living is never asked (`general_renderer` has no caller): draw it in `render_level_stage`, as the cartographer does. Living ones, items, orbs, TNT and thrown things are asked.

## The project's own shared code (use it, do not write it again)

- `crates/rekkit_core` (pure Rust): `fluid` (`FluidTank`, `FluidStack`), `inventory`, `side` (which side gives or takes), `multiblock`, `util`.
- `crates/rekkit_hooks`: `game::Game` (one handle on the world: read and set blocks and their properties, drops, slots of a container, fluids in and out, sounds, light, time, the player's look and held stack), `machine` (`load`, `store`, `get`, `put`, `tank`, `set_tanks`: a block entity's own state in its save), `model_box` (`ModelBox::new(at, size, offset)`: the originals' `addBox` turned into quads for a block entity renderer; `block_box`), `page::Page` (a screen over its own texture: parts, sprites, text, buttons, fluid gauges), `bridge` (stacks and their tags), `logging`.
- Shapes to copy for a whole small mod: `mods/oxidized_shards` (block entity, screen, tag on an item, drops), `mods/oxidized_pressure_plates` (plain blocks), `mods/thermal_expansion/hooks/src` (machines with sides, tanks and screens).
- A villager profession and its trades: `register_villager_professions` (the radio villager is `openblocks:radio`, the setting radioVillagerId only turns it off at -1).
- A block that shows the sky through the world (the sky block): a mod pipeline with `writes_depth()` and nothing visible (alpha 0), its quads drawn at `RenderLevelStage::AfterSky`: terrain and entities behind it then fail the depth test and the sky stays. Needs a look in the game early.
- Any vanilla entity at a point with motion and an owner (an arrow, an ender pearl, a skeleton with a helmet): `summon` with its compound (`Motion`, `Owner`, `equipment` ...), as the /summon command takes it. Read and change one: `entity_nbt`, `entity_merge_nbt`.
- An entity of the mod's own has no synced value: the server sends a payload when it changes (`add_payload`), and once to a player who starts to see it.

More vanilla names: field_70122_E on ground, func_70090_H in water, func_70608_bn sleeping, field_70181_x motion y, field_70159_w motion x, field_70179_y motion z, field_70143_R fall distance, field_70759_as head yaw, field_70761_aq body yaw, field_70177_z yaw, field_70125_A pitch, field_70165_t / field_70163_u / field_70161_v position x / y / z, field_71093_bK dimension (0 the Overworld), func_82737_E total world time, func_72820_D time of day, func_83015_S the real date (`Calendar`), func_72896_J raining, func_71121_q the server player, func_70097_a attackEntityFrom, func_70645_a onDeath, func_70071_h_ onUpdate, func_72839_b entities in a box except one.
- A dropped item that never despawns: `Age` -32768 through `entity_merge_nbt`; an entity entering the world, items too: `entity_join_level`; unhurt: `entity_set_invulnerable`. The mod's own mob keeps its owner in its own state, its own goals read it (`mob_add_goal`).

func_70903_f setTamed, func_70904_g setSitting, func_70909_n isTamed, func_70902_q getOwner.
- Text in the world: `BlockEntityDrawContext::text`. A player's inventory by slot: `player_set_inventory_slot`, `player_inventory_slots`, everything at once `player_take_inventory`. A chat line to one player: `rekkit_hooks::game::Game::native_chat`. Chest loot: `loot_table_load`.
- Additive drawing in the world: a pipeline of the mod's own, `register_render_pipelines` with `PipelineBlend::Additive`, drawn with `pipeline_quads`.
- Shapes per kind of entity: `outline_context_shapes` / `collision_context_shapes` in the block's JSON (item, player, living, other). A player who walks through certain blocks: `entity_set_collision_exclusions` (server) and `set_collision_exclusions` (client), 64 boxes. Another block for one client: `client_set_block`, `player_show_block`. Pick block: `clone_item_stack`.
- Sleeping without a bed: `living_set_sleeping_pos` and `can_continue_sleeping`.
- The nearest structure: `level_find_nearest_structure` (an id or a `#tag`, a radius in chunks).
- A block entity removed in any way: `pre_remove_side_effects`; the block: `affect_neighbors_after_removal`. A player's skin on a client: `client_player_skins`; any texture on an entity: a renderer of the mod's own (`register_entity_renderers`).
- Is a state a full cube to walk on: `block_state_collision` (fixed shape, empty context), not `block_state_solid_render` (that is opacity).
- A stack's damage: `ItemStack::damage`, `ItemStack::set_damage`.
- `on_use_tick` (item part) names no entity for the player whose turn it is: `host.acting_player()` does.
- An entity a mod declares (`declare_general_entity`): nothing rides it when it is not saved, the game does not move it while it is ridden, `teleport_to` and `/tp` do not move it (`/tp` says it did), `/kill` is told only as the game event `minecraft:entity_die` with its place. Move it with `displace`; for a far jump make a new one. `summon` needs its full record: Motion, Fire, Invulnerable, Payload, PayloadVersion, Rotation, UUID, `horizon:attachments`.
- A mob on a player's head: `start_riding` refuses a player as vehicle (`horizon-mob-cannot`). Move it there at the end of each level tick and send `minecraft:set_passengers` to who sees it (`player_send_packet`, `player_start_tracking`).
- A tooltip's own lines: `item_tooltip` (client hook), a key held there: `host.is_key_down("key.keyboard.left.alt")`.
- An entity a mod declares has no renderer of its own: draw it as a part of the world (`render_level_stage`, `pipeline_quads`); the client finds them by a synced attachment (`host.query`). A client is told no rotation for it: put yaw and pitch into that attachment (`KEPT` in `eye/golden_eye_entity.rs`).
- The nearest structure: `find_nearest_structure` answers as `/locate`: it takes the first ring of cells with a find, so a village in the next cell can be nearer than the one it names.
- In a scenario `tp @s @e[...]` stops the whole run: write `teleport`. `/give` refuses an item with its greatest damage: wear it out or craft it instead.
- A model on whoever wears an item: `register_entity_render_state_modifiers` puts what the layer needs on the picture, `register_entity_layers` draws it (`crane/draw_backpack.rs`: `sheet`, `find`, `face` also draw textured boxes in the world; `dashes` in `src/crane/draw_line.rs` makes dashes of screen pixels).
- A block out of the world, chests too: a `minecraft:block_display` that is never saved and follows it (`crane/draw_carried.rs`; any `mounted_block` gets one by itself).
- In 1.7.10's drawing `posY` of the own player on a client is the height of the eyes, of everyone else the feet.
- A block with a side in a structure that is turned or mirrored: the block parts `rotate` and `mirror` (`base/turning.rs`, one for all of ours: a new block with a `facing` goes into its list, a test finds it otherwise). Nothing turns what a block entity saves (a flag's angle, a canvas's paint).
- In a scenario `messages` needs a count (`["messages", "30"]`), and a changed attribute (`gravity`) stays for the next scenario: put it back.
