# Twilight Forust (1.4.7): lead spec for the Rekkit port

Status: lead spec for slice tf-registry (merge pass 2). Built from the part files. Precedence: planning/mods/twilight_forust.partM.md wins over everything; then the later part for the same topic (B3 over B2, D2 over D, C2 over C, K3 over K2, G2 over G). Values marked open were not read in any part file.

## 1. Overview

- Source: Twilight Forust 1.4.7, a second dimension reached by a portal. The archive has no licence text in the part files, so the port works from observed behaviour only. All art is drawn from scratch.
- Port target: Horizon native mod `twilight_forust`, namespace `twilight_forust:`. Names are in planning/mod-names.json.
- Dimension: one custom dimension. Nothing of this mod generates in the Overworld (partM 3).
- Ids: snake_case, one id per variant; metadata variants are never numbers. Vanilla ids are used where vanilla has the same thing (mushroom blocks, stew, mycelium, dirt).
- Counts: see section 9 (exact counts, produced by the check in the merge log).

## 2. Systems (each names its part file)

- Blocks and tile entities: part A (2.1 to 2.8), part A2 (1, 1b, 2). A2 section 5 corrections apply.
- Portal: part M 2 and part B3 section 4. A diamond thrown into a 2x2 water pool ringed by grass or dirt, with nature blocks above the ring, opens four portal blocks with a lightning effect; the diamond is used up.
- Tower devices and translucent walls: part A 2.2, part A2 1b, part A2 2 (builder, reverter). The builder places 17 blocks (part A2 section 5 item 5).
- Items, armour, tools, scepters, charms, maps: part B (section 1 table) and part B3 section 5 (numbers win over part B2).
- Charms and death: part M 1 (a charm of life or keeping is used up when it saves the player), part K3 section 4 for the death order where it does not conflict.
- Crafting: part B3 section 1 (63 rows). Part M 5 adds the ore map recipe.
- Treasure: part B3 section 2 (13 tables). Useless list cleared on tables 5, 10, 12, 13.
- Transformation powder: part B3 section 3.
- Creatures: part C (bodies), part C2 (creature table, ghasts, bolts, AI). Bosses: part D, corrected by part D2. Boss parts are linked entities that pass damage to the boss; players see one boss (partM 7). Boss bypass by teleporter stays (partM 8).
- Worldgen: part E, part H section 6 (biome corrections), part G and G2 (feature grid, maze carving, Nagastone joins, naga courtyard, creature spawn lists).
- Trees and small features: part F, F2, F3.
- Major structures: part G, G2, H (labyrinth), I (tower), J (dark tower).
- Client: part L section 1 to 5; creature models and renderers: part K1, K2, K3 (section 1 table and creature texture table).
- Config and registration: part L section 4. Thaumcraft integration is not ported.
- Not ported: stronghold and hill maze (partM 4, part H sections 4, 5); nether burst (partM 4).

## 3. Registry: blocks

Each row: id | source (plain name, metadata) | behaviour. Hardness and sound per block are open unless a row says otherwise.

### 3.1 Wood, leaves, saplings, plants, hedges, roots, fire jets, nagastone

| id | source | behaviour |
|---|---|---|
| twilight_oak_log | wood log, wood 0 | hardness 2.0, axe level 0, top sprite 0, side sprite 1; burn encouragement 5, flammability 5 |
| canopy_log | wood log, wood 1 | as twilight_oak_log, side sprite 2 |
| mangrove_log | wood log, wood 2 | as twilight_oak_log, side sprite 3 |
| darkwood_log | wood log, wood 3 | as twilight_oak_log, side sprite 12 |
| twilight_oak_leaves | leaves, type 0 | hardness 0.2, light opacity 2; drops sapling 1 in 40 (meta 0); tint from grass average over 3x3 |
| canopy_leaves | leaves, type 1 | as oak leaves; tint = halved mix of grass tint and fixed colour; sapling 1 in 40 (meta 1) |
| mangrove_leaves | leaves, type 2 | as canopy; sapling 1 in 20 (meta 2) |
| rainbow_leaves | leaves, type 3 | tint from block position (three triangle waves, part A2 1 section 1); sapling 1 in 40 (meta 9) |
| tree_of_time_leaves | magic leaves, type 0 | tint blends green and orange by a wave of position; no sparkle |
| tree_of_transformation_leaves | magic leaves, type 1 | tint blends blue and purple-blue; one rune particle per tick on a face with no solid neighbour |
| miners_leaves | magic leaves, type 2 | tint blends yellow and orange-red |
| sorting_leaves | magic leaves, type 3 | fixed map colour 3558403, no tint wave (open; decision, section 8) |
| tree_of_time_log | magic log, tree of time, lit | light 15; every 20 ticks 480 random ticks within 16 blocks (crops and saplings grow); axe level 0 |
| tree_of_transformation_log | magic log, tree of transformation, lit | light 15; once per second turns a random column in a radius-16 circle into enchanted forest biome, loaded chunks only |
| miners_log | magic log, miner's tree, lit | light 15; once per second pulls an ore vein within 32 blocks toward the tree (ore magnet rule, part B3 5); 24-block cap |
| sorting_log | magic log, sorting tree, lit | light 15; once per second picks one stack from the chests within 16 blocks and moves it to the chest holding most of its category if that has a free slot; merges whole stacks only |
| tree_of_time_log_inactive, tree_of_transformation_log_inactive, miners_log_inactive, sorting_log_inactive | magic log base, metas 0 to 3 | same wood, no tick, no light (decision, section 8) |
| twilight_oak_sapling | sapling, meta 0 | random tick, light 9 or more, 1 in 7: grows small twilight oak |
| canopy_sapling | sapling, meta 1 | grows canopy tree |
| mangrove_sapling | sapling, meta 2 | grows mangrove tree |
| dark_canopy_sapling | sapling, meta 3 | grows dark canopy tree |
| hollow_sapling | sapling, meta 4 | grows hollow tree |
| tree_of_time_sapling | sapling, meta 5 | grows tree of time |
| tree_of_transformation_sapling | sapling, meta 6 | grows tree of transformation |
| miners_sapling | sapling, meta 7 | grows miner's tree |
| sorting_sapling | sapling, meta 8 | grows sorting tree |
| rainboak_sapling | sapling, meta 9 | 1 in 7 large rainboak, else small rainboak |
| torchberry_plant | plant, meta 13 | light 8; hangs: needs roots, root strand, grass or dirt above; drops torchberries; breaks when light is below its table value |
| root_strand | plant, meta 14 | needs roots, root strand, grass or dirt below; drops nothing |
| wall_plant | plant, meta 15 | placed on a face of a twilight log; no collision, 1/16 inset |
| plant_grass_tinted | plant, metas 8 and 11 | grass-tinted; drops itself; shears give itself |
| plant_meta_0 to plant_meta_7, plant_meta_9, plant_meta_10, plant_meta_12 | plant, other metas | each drops itself; light 3 (meta 9), 8 (meta 10), 5 (meta 11 is tinted); behaviour names open (section 8) |
| hedge | hedge, meta 0 | short box; touch deals 3 damage and schedules nothing; a left click schedules a 10-tick check that deals 3 damage to players within 4 blocks who look at it, repeating only while someone looks; break deals 3 to the breaker; hardness 2.0; drops nothing |
| thorn_hedge | none | no such block in gameplay; darkwood leaves have no thorns (section 3) |
| roots | roots, meta 0 | hardness 2.0; drops 3 or 4 of a vanilla item (name open) |
| ore_roots | roots, meta 1 | drops one liveroot; used by the ore magnet as an ore |
| fire_jet_idle | fire jet, meta 8 | random tick: if lava source is under it (3x3 search) it removes the lava and becomes fire_jet_popping |
| fire_jet_smoker | fire jet, meta 0 | smoke particles every 4 ticks; no damage |
| fire_jet_popping | fire jet, meta 9 | lava particles and sound every 20 ticks; becomes fire_jet_flame after 80 ticks |
| fire_jet_flame | fire jet, meta 10 | light 15; 60-tick cycle; every 5 ticks sets living entities in a 5x5x5 box alight and deals 2 damage; fire sound every 4 ticks; returns to fire_jet_idle at 60 ticks |
| nagastone_single | nagastone, piece type 0 | hardness 1.5, blast resistance 10; placed alone; head join tried first (part G2 3) |
| nagastone_lower_body | nagastone, piece type 4 | body join from below; ties to a body or head neighbour |
| nagastone_upper_body | nagastone, piece type 8 | body join from above |
| nagastone_joined | nagastone, piece type 12 | connected on both sides; connection rule part G section 11 |

### 3.2 Stone, tower blocks, spawners, trophy, table, jar, antenna

| id | source | behaviour |
|---|---|---|
| mazestone | mazestone, plain | hardness 100, blast resistance 5; eight variants below; harvesting with a tool that is not the mazebreaker damages it by 16 |
| mazestone_brick | mazestone, meta 1 | brick sprite all faces |
| mazestone_pillar | mazestone, meta 2 | pillar sides, plain top and bottom |
| mazestone_brick_decorated | mazestone, meta 3 | decorated sides, brick top and bottom |
| cracked_mazestone | mazestone, meta 4 | cracked sprite all faces |
| mossy_mazestone | mazestone, meta 5 | mossy sprite all faces |
| mosaic_mazestone | mazestone, meta 6 | brick sides, mosaic top and bottom |
| border_mazestone | mazestone, meta 7 | brick sides, border top and bottom |
| tower_wood | tower wood, meta 0 | hardness 40, blast resistance 10; ore dictionary plank wood; drops itself |
| encased_tower_wood | tower wood, meta 1 | encased sprite; same hardness |
| cracked_tower_wood | tower wood, meta 2 | cracked sprite, grey tint |
| mossy_tower_wood | tower wood, meta 3 | mossy sprite, grey tint |
| infested_tower_wood | tower wood, meta 4 | break speed multiplier 0.75; placing or changing to it spawns a towerwood_borer (server); drops nothing |
| reappearing_block | tower device, meta 0 | not locked: right click or power makes it reappearing_block_active; light 0 |
| reappearing_block_active | tower device, meta 1 | light 4; after 2 to 6 ticks becomes tower_translucent_active |
| vanish_block | tower device, meta 2 | same activation as reappearing; blast resistance 6000; becomes vanish_block_active |
| vanish_block_active | tower device, meta 3 | light 4; after 2 to 6 ticks removes itself and sets neighbour vanish blocks (meta 2 or 5) and translucent walls to active; each block visited once per tick |
| vanish_block_locked | tower device, meta 4 | blast resistance 6,000,000; any vanish block within 2 blocks refuses to activate |
| vanish_block_unlocked | tower device, meta 5 | result of unlock (only a locked block with the lock meta); behaves like vanish_block |
| builder_block | tower device, meta 6 | powered: becomes builder_block_active |
| builder_block_active | tower device, meta 7 | light 4; runs the builder: each tick finds the next cell toward the nearest player within 16 blocks, places one translucent wall per 10 ticks inside a 32x32x32 box, up to 17 blocks; stops at once on a blocked cell |
| builder_block_timed_out | tower device, meta 8 | set 60 ticks after the builder stops; unpowered goes back to builder_block |
| antibuilder_block | tower device, meta 9 | light 10; runs the reverter: snapshots a 9x9x9 cube on first use while a player is within 16 blocks; each changed cell is restored with 1 in 10 chance; a restored non-air cell becomes tower_translucent_replaced; tower devices and translucent walls are never restored; drops nothing |
| tower_translucent_idle | translucent wall, meta 0 | hardness 50, blast resistance 2000; small box 0.375 to 0.625; the reappearing timer sets it active |
| tower_translucent_active | translucent wall, meta 1 | after its tick becomes reappearing_block (click sound) |
| tower_translucent_built | translucent wall, meta 2 | placed by the builder; full cube |
| tower_translucent_vanish | translucent wall, meta 3 | after its tick becomes air with a pop; triggers neighbour vanish activation |
| tower_translucent_replaced | translucent wall, meta 4 | reverter replacement; mines at speed 0.3; full cube |
| naga_spawner | boss spawner, meta 0 | hardness 20; spawner for the naga; drops nothing |
| lich_spawner | boss spawner, meta 1 | spawner for the lich; active when the closest player is within 9 blocks and above the block by 2 or more (part D2 spawner section) |
| hydra_spawner | boss spawner, meta 2 | spawner for the hydra; range 50 |
| hydra_trophy | trophy | four facings (floor or wall); skull type kept; owner name only for player-head type; creative break drops nothing; drops itself |
| uncrafting_table | uncrafting table | hardness 2.5; right click opens the uncrafting screen, consumes nothing |
| firefly_jar | firefly jar | light 8; hardness 0.3; box 3/16 inset, full height; two particles per tick on client |
| antenna | antenna (decision, section 8) | no collision; placed on the top or a side of a solid block; links to another transmitting antenna within 7 blocks along a clear line; scheduled tick every 4 ticks |

### 3.3 Placed critters

| id | source | behaviour |
|---|---|---|
| firefly | firefly | light 15; hardness 0; dies (drops nothing) when light is below 12, checked on a random tick with delay 50; glow and wobble tile entity |
| cicada | cicada | sings for 100 ticks every 100 to 199 ticks (volume 1.0, pitch with +/-0.2 random); wobble; not light-emitting |
| moonworm | moonworm | light 14; spins; dies in the dark (light below 12); drops nothing when it cannot stay |

Critter shapes per face: part A2 1b. Attachment: the critter takes the face it was placed against; refused with no solid support on that face. A floating meta 0 critter attaches to the first solid neighbour in the order -x, +x, -z, +z, -y, +y. Critter placement drop: firefly and cicada drop their item when unsupported (part A 2.8; open, decision in section 8).

### 3.4 Portal

| id | source | behaviour |
|---|---|---|
| twilight_portal | portal, meta 0 | hardness -1 (unbreakable by hand); light 0.75 (about 11); walkable, no collision, no drops; forms from the pool rule in section 2; a portal cell with no grass or dirt frame on its axis is removed at once; players only; anti-bounce timer of 10 ticks; entering the portal moves the player to the other dimension with the teleporter (builds an arrival spot when going in); the achievements are unlocked on first entry |

## 4. Registry: items

Stack size 64 unless shown. Durability is the uses number. Use and material numbers are in part B3 section 5 unless shown.

- Food and drops: naga_scale (stack 64, the armour material; 6 to 11 per naga), ravens_feather, torchberries (food, plant seed-like), liveroot (the ore-magnet ore item), venison_raw, venison_steak (cooks from raw), hydra_chop (food, 18 hp; potion effect open), meef_raw, meef_steak, meef_stroganoff (food; stack open), maze_wafer, fiery_blood, borer_essence, carminite, transformation_powder (right click on a listed creature changes it to its pair; each use uses one; stack 64).
- Materials: ironwood_raw (smelts to two ironwood ingots, 1.0 xp), ironwood_ingot, fiery_ingot, steeleaf (ingot-class material).
- Ironwood armour (durability; tier material: base 20, reduction helm 2, chest 7, legs 5, boots 2, enchantability 15): ironwood_helm 220, ironwood_plate 320, ironwood_legs 300, ironwood_boots 260. Enchant: Protection I on each piece (partM 10).
- Ironwood tools (harvest 2, durability 512, speed 6.5, damage 2, enchantability 25): ironwood_sword, ironwood_shovel, ironwood_pick, ironwood_axe, ironwood_hoe. Enchants (partM 10): pick Efficiency I, sword Knockback I, axe Fortune I, shovel Unbreaking I; hoe none.
- Fiery armour (base 25, reduction 4, 9, 7, 4, enchantability 10): fiery_helm 275, fiery_plate 400, fiery_legs 375, fiery_boots 325; each carries fire reaction, level 2.
- Fiery tools (harvest 4, durability 1024, speed 9.0, damage 4, enchantability 10): fiery_sword 1024 (enchant, level 2), fiery_pick 1024 (no enchant), fiery_shovel, fiery_axe, fiery_hoe as listed in part B3 row list (rows 43 and 44 only; open).
- Steeleaf armour (base 10, reduction 3, 8, 6, 3, enchantability 9; partM 9 uses these numbers): steeleaf_helm 110, steeleaf_plate 160, steeleaf_legs 150, steeleaf_boots 130. Enchant level 2 each.
- Steeleaf tools (harvest 3, durability 131, speed 8.0, damage 3, enchantability 9): steeleaf_sword (Looting II), steeleaf_shovel (Efficiency II), steeleaf_pick (Fortune II), steeleaf_axe (Efficiency II), steeleaf_hoe (none).
- Naga armour: naga_scale_tunic 336 (chest), naga_scale_leggings 315 (legs); enchant Fire Protection and Protection (partM 10); material base 21, reduction 2, 7, 6, 3, enchantability 15.
- Special tools (vanilla diamond tier, harvest 3, durability 1561, speed 8.0, damage 3, enchantability 10; open, section 8): minotaur_axe (attack 7), mazebreaker_pick (no tool damage on mazestone).
- Wands: scepter_twilight (99 charges, stack 1; fires a twilight_wand_bolt every 6 ticks while held; recharge with ender pearl), scepter_life_draining (99 charges, stack 1; every 5 ticks drains the entity in a 20-block look ray, one charge per hit; target gets Slowness 3 for 20 ticks; recharge with fermented spider eye), zombie_scepter (9 charges, use duration 30 ticks; spawns a loyal zombie at the look point, Strength 2 for 1200 ticks; recharge with rotten flesh and a potion, rows 11 to 17).
- Maps: magic_map, maze_map (no ores), maze_ore_map (ores shown), these three stack 1; blank_magic_map, blank_maze_map, blank_maze_ore_map stack 64. Map clone recipes fixed to the copy count (partM 9).
- Focus items: magic_map_focus, maze_map_focus (crafted with the maze map recipe; partM 5).
- Tools and utility: ore_meter (unbreakable, work in progress), ore_magnet (stack 1, durability 12; durability lost per block moved; pull after 10 ticks of use; 9 rays, 32 blocks; 24-block vein cap), crumble_horn (stack 1, durability 1024; from tick 10 every 5 ticks a 4x4x4 box 3 blocks ahead: stone to cobblestone 1/5, plain mazestone to cracked mazestone 1/5, cobblestone to gravel 1/5, gravel and dirt break 1/20), peacock_feather_fan (durability 1024; one durability per sneaking use; not sneaking gives Jump Boost 1 for 45 ticks and a launch when the player lacks the effect; sneaking clears flowers in a 4x4x4 box at 1/3 each), moonworm_queen (durability 256; refill recipe).
- Charms (stack 64; each is one charm): charm_of_life_1 (saves at 8 health, Regeneration 1 for 100 ticks), charm_of_life_2 (full heal, Regeneration 4, Resistance 1, Fire Resistance 1, 600 ticks), charm_of_keeping_1 (keeps armour and held item), charm_of_keeping_2 (keeps armour and hotbar), charm_of_keeping_3 (keeps everything). One charm is used up each time it saves the player (partM 1).
- Keys and trophies: tower_key (looked for only, kept on death, never taken; partM 1), hydra_trophy (block form in section 3.2).
- Spawn eggs: one per creature, id `spawn_egg_<creature>` (decision, section 8).

## 5. Registry: creatures, bosses, projectiles

Columns: id | shown name | health | melee attack | speed | armour | experience | hitbox (w x h) | drops (chance) | spawn. "inherited" means the value comes from a vanilla 1.4.7 base; the vanilla value is given in brackets (spider 16, zombie 20, wild wolf 8, skeleton 20, silverfish 8, cow 10, pig 10, sheep 8, chicken 4, slime 4 per size class: size 2 has 8 health, size 4 has 32 health per part G2 section 6 rules).

Passive and neutral animals

| id | shown name | health | melee attack | speed | armour | experience | hitbox | drops (chance) | spawn |
|---|---|---|---|---|---|---|---|---|---|
| bighorn | Bighorn | inherited (sheep 8) | open | inherited (sheep) | open | open | 0.9 x 1.3 | wool as sheep; open | biome list open |
| tiny_bird | Tiny Bird | open (bird base) | none | 0.18 tempt, 0.23 flee | open | 1 | 0.3 x 0.7 | feather (1 item, rate open) | biome list open |
| raven | Raven | open (bird base) | none | 0.25 wander | open | 10 | 0.3 x 0.7 | feather | biome list open |
| penguin | Penguin | open (bird base) | none | 0.25 wander, 0.28 breed | open | 10 | open | none listed | glacier, weight 10 |
| squirrel | Squirrel | open | none | 0.38 wander | open | 1 | 0.3 x 0.7 | none | biome list open |
| bunny | Bunny | open | none | 0.25 wander, 0.38 flee | open | 1 | 0.3 x 0.7 | none | biome list open |
| deer | Deer | inherited (cow 10) | none | open | open | open | 0.7 x 2.3 | leather 0 to 2 (+1 per looting); raw venison 1 to 3 (+1 per looting), cooked when on fire | biome list open |
| boar | Boar | inherited (pig 10) | open | open | open | open | 0.9 x 0.9 | open | biome list open |

Hostile creatures

| id | shown name | health | melee attack | speed | armour | experience | hitbox | drops (chance) | spawn |
|---|---|---|---|---|---|---|---|---|---|
| wraith | Wraith | open | 5 | 0.5 (flying, waypoints) | open | 20 | open | open | tower and dark areas (list open) |
| redcap | Redcap | open | open | 0.28 | open | 20 | 0.9 x 1.4 | coal class item at normal rate; held item iron pickaxe | feature list (G2 6) |
| redcap_sapper | Redcap Sapper | open | open | 0.28 | base + 2, cap 20 | 30 | 0.9 x 1.4 | starts with 3 TNT | feature list (G2 6) |
| kobold | Kobold | open | open | 0.28 | open | 13 | 0.8 x 1.1 | wheat at normal rate; gold nugget 1 + looting at 50 percent | biome list open |
| minotaur | Minotaur | 30 | 7 | 0.25 | open | 30 | open | raw meef 0 to 1 (+ looting); meef steak instead when burning | feature list (G2 6) |
| maze_slime | Maze Slime | 2 x size squared (size 2 or 4) | size + 3 | slime base | open | open | slime size based | charm of keeping 1 (one) on death; splits | labyrinth and darkness rules |
| slime_beetle | Slime Beetle | open | contact 4 | 0.23 | open | 25 | 0.9 x 1.75 | open | biome list open |
| fire_beetle | Fire Beetle | open | breath 2 per tick | 0.23 | open | 25 | 1.1 x 0.75 | open item (fire class) | biome list open |
| pinch_beetle | Pinch Beetle | open | open | 0.23 (charge 0.4) | base + 2, cap 20 | 40 | 1.2 x 1.1 (1.9 x 2.0 when carrying) | open | biome list open |
| tower_golem | Tower Golem | open | open (push up 0.4) | 0.25 | base + 2, cap 20 | 40 | 1.6 x 2.8 | open | tower areas (list open) |
| skeleton_druid | Skeleton Druid | inherited (skeleton 20) | bow ranged, nature bolt | 0.25 | open | 20 | open | torchberries 0 to 2 (+looting); bone-class item 0 to 2 (+looting); open | witch hut and king spider mount |
| mosquito_swarm | Mosquito Swarm | open | poisons with hunger | 0.23 | open | 12 | 0.7 x 1.9 | none | biome list open |
| death_tome | Death Tome | open | tome bolt ranged, 60-tick cooldown | 0.25 | open | 30 | open | enchanted book 50 percent | feature list (G2 6) |
| towerwood_borer | Tower Wood Borer | 15 | 5 | 0.27 | open | open | 0.3 x 0.7 | nothing (no drop; spawns from infested tower wood) | tower wood (infested) |
| tower_broodling | Tower Broodling | inherited (swarm spider 3) | 4 when airborne (50 percent), else 2 | open (swarm spider) | open | 7 | inherited (swarm spider 0.8 x 0.4) | splits into a new broodling 0.9 blocks away when free | tower areas (list open) |
| swarm_spider | Swarm Spider | 3 | 2 (inherited spider) | inherited | open | open | 0.8 x 0.4 | open | feature list (G2 6) |
| hedge_spider | Hedge Spider | inherited (spider 16) | inherited (spider 2) | inherited | open | open | inherited (spider 1.4 x 0.9) | open | hedge maze |
| king_spider | King Spider | 30 | 6 | 0.35 | open | open | 1.6 x 1.6 | open; spawns a skeleton druid on death that rides it | open |
| hostile_wolf | Hostile Wolf | inherited (wild wolf 8) | inherited (wolf) | inherited | open | open | inherited (wolf) | none | hedge maze and dark areas |
| mist_wolf | Mist Wolf | 30 | 6 | inherited (hostile wolf) | open | open | 1.4 x 1.9 | none | dark areas |
| boggard | Boggard | 14 | open | 0.28 | open | open | 0.8 x 1.1 | 1 in 6 item (1 + looting), 1 in 9 item (1 + looting), maze map focus 1 in 5 (1 + looting) | hill 1 feature |
| loyal_zombie | Loyal Zombie | 40 | 7 | 0.3 | open | open | inherited (zombie 0.6 x 1.8, vanilla 20 health not used) | none; cannot breed | summoned by zombie scepter |

Passive flyers and others

| id | shown name | health | melee attack | speed | armour | experience | hitbox | drops (chance) | spawn |
|---|---|---|---|---|---|---|---|---|---|
| mobile_firefly | Mobile Firefly | 6 | none | inherited (bat base) | open | open | 0.5 x 0.5 | none | ambient |
| tiny_firefly | Tiny Firefly | none (not a mob) | none | none | none | none | glow entity, life 10 to 30 ticks | none | spawned by firefly |

Bosses (linked parts pass damage to the boss; players see one boss)

| id | shown name | health | melee attack | speed | armour | experience | hitbox | drops (chance) | spawn |
|---|---|---|---|---|---|---|---|---|---|
| naga | Naga | 120 easy, 200 normal and peaceful, 250 hard | 6 (4 blocks, cooldown 20) | 0.6 minus 0.2 per 12 segments; charge fast tier | open | open | open | 6 to 11 naga scale; no looting | naga spawner |
| naga_segment | Naga Segment | own pool 1000 unused, passes 2/3 of damage to naga | 2 (6 against animal class) | 1.25 times the head | open | open | open | none | linked to naga |
| twilight_lich | Twilight Lich | 100 | 6 | open | open | open | 1.1 x 2.5 | scepter 1 (one of 3 types); gold things 2 to 4 plus looting; item 1 to 4 plus looting (up.bn); item 5 to 9 plus looting | lich spawner |
| lich_minion | Lich Minion | open (zombie base) | open | zombie base | equipment by tier roll | open | zombie base | none; dies when its lich is gone | summoned by lich |
| hydra | Hydra | 360 | open | open | open | open | open | hydra chop 25 to 35 plus 5 per looting; fiery blood 7 to 10 plus 1 per looting; hydra trophy 1 | hydra spawner |
| hydra_head | Hydra Head | per head, respawns after 100 ticks | bite 48 | open | armour divides by 8 when mouth closed | open | open | none | linked to hydra |
| hydra_neck | Hydra Neck | per neck | none | open | open | open | open | none | linked to hydra |
| tower_boss | Tower Boss | 30 (inherited tower ghast) | none (fireball ranged) | flight (open) | open | 160 | 16 x 24 | open | tower areas |
| tower_ghast | Tower Ghast | 30 | fireball (damage open) | flight, float 0.5 | open | 160 | 4.0 x 6.0 | base ghast drops (open) | dark tower |
| mini_ghast | Mini Ghast | inherited (30) | fireball (open) | flight | open | inherited (160) | 1.1 x 1.5 | open | tower areas |
| minoshroom | Minoshroom | 120 | 7 (inherited minotaur) | 0.25 (inherited minotaur) | open | open | 1.49 x 2.9 | meef stroganoff 2 to 5 plus looting (no minotaur drop) | fixed boss |
| quest_ram | Quest Ram | 7 | open | 0.38 task, 0.25 wander | open | open | 1.25 x 2.9 | one of five block sets and one crumble horn, once, on 16 colours | quest grove |

Projectiles (not creatures)

| id | shown name | damage on hit | effect | notes |
|---|---|---|---|---|
| lich_bolt | Lich Bolt | 6 | none | gravity none, launch factor 0.5; reflects any damage back at its source |
| lich_bomb | Lich Bomb | explosion power 2 | none | gravity 0.001; explodes on any damage or hit; no fire |
| twilight_wand_bolt | Twilight Wand Bolt | 6 | none | gravity 0.003; 8 particles on hit |
| tome_bolt | Tome Bolt | 6 | one effect at amplifier 1 (kind open), 3 s at difficulty 0, 9 s at difficulty 1 and 3, 7 s at difficulty 2 | gravity 0.003 |
| nature_bolt | Nature Bolt | 2 | poison amplifier 0: none at difficulty 0; 3 s at difficulty 2; 7 s at difficulty 1 and 3 | gravity 0.003 |
| hydra_mortar | Hydra Mortar | open | fuse explosion | scales up near the end of its fuse |
| moonworm_shot | Moonworm Shot | open | none | gravity 0.5; full brightness |
| slime_projectile | Slime Projectile | open | open | gravity 0.006 |

Creature rules that are not table values

- Mosquito swarm: on hit causes Hunger, amplifier 0, 7 s on difficulty 0 and 1, 15 s on difficulty 2, 30 s on difficulty 3 (partM 6; part C table).
- Mist wolf: Poison amplifier 0 only when the target's light is below 0.1; 0 s on difficulty 0 and 1, 7 s on difficulty 2, 15 s on difficulty 3.
- Hostile wolf: removes itself on every tick in peaceful difficulty.
- Swarm spider: on the first tick spawns one or two more swarm spiders (retries once).
- Shy hostiles (redcap family, kobold, boggard): shy when not recently hurt; avoid the target when it looks at them from 3 to 6 blocks.
- Tower ghast: aggro 64 blocks, stare 32, wander 16; fires after a 20-tick aggro build-up; one shot per ~60 ticks; 1 in 6 chance to stop being aggressive after each shot.
- Naga: segments = floor(health / segment health) + 2, max 12; regenerates 1 health per 20 ticks after 600 ticks without damage; knockback only at speed above 0.8.
- Lich: phases 1, 2, 3; shield 5; up to 9 minions to summon, 3 alive per lich; up to 2 shadow clones; teleports at timer 60.
- Hydra: healing after 1000 ticks without damage; heads respawn after 100 ticks; death sequence 200 ticks.
- Peaceful world removes the tower ghast and the naga (their spawn is blocked; the tower ghast despawns itself).

## 6. Registry: biomes, trees, small features, structures, screens, maps, dimension

### 6.1 Biomes (part E section 2; part H section 6 corrections)

Dimension only. Layer markers are not biomes.

| id | colour | notes |
|---|---|---|
| twilight_lake | 0x0000FF | deep lake |
| twilight_forust | 0x005500 | plain forest |
| dense_twilight_forest | 0x005522 | 25 trees per chunk |
| highlands | 0x556644 | no canopy |
| mushrooms | 0x446622 | canopy mushroom chance 0.2 |
| twilight_swamp | 0x334422 | 3 mangroves per chunk |
| twilight_stream | 0x3253B7 | 2 lily pads per chunk |
| snowy_forest | 0xCCFFFF | snow falls, no rain, 7 trees, no penguins |
| glacier | 0x7777BB | penguins weight 10 |
| twilight_clearing | 0x349B34 | no trees, grass 10, flowers 4 |
| lots_of_mushrooms | 0x663322 | 12 mushrooms, 3 mycelium blobs |
| dark_forest | 0x003311 | dark tower area; dark forest decorator (ground check fixed, partM 9) |
| enchanted_forest | 0x115566 | rainbow trees 1 in 15 |
| fire_swamp | 0x42231A | dead bush 2, 3 trees |

### 6.2 Trees (14 generators, parts F and F2)

small twilight oak, canopy tree, mangrove tree, dark canopy tree, hollow tree, huge canopy tree, small rainboak, large rainboak (one height rule, partM 9), meadow tree, miner's tree, sorting tree, tree of time, tree of transformation, canopy mushroom. Trunk and crown numbers: part F and F2 sections.

### 6.3 Small features (fourteen, part F3)

cave stalactite, outside stalagmite, fire jet, foundation, hanging berries, monolith, mycelium blob, penguins (spawn group), plant roots, wood roots, stone circle, well (3 by 3 and 4 by 4), witch hut (skeleton druid spawner), hollow tree (F3 section 14). Minor feature marker layer fixed (partM 9).

### 6.4 Major structures (parts G, G2, H, I, J)

Hollow hill levels 1, 2, 3 (G 5); hydra lair (G 6); naga courtyard (G 7, floor, walls, pillars, spawner at centre); quest grove (G 8); leaf sphere (G 9); hollow tree trunk (G 10); labyrinth (H 1 to H 3, rooms and corridors; maze carving G2 section 2); dark tower (J); tower (I). Feature grid and selection: part G2 section 1. Labyrinth and naga courtyard are the features that use the maze and courtyard rules. Stronghold and hill maze are not ported.

### 6.5 Dimension

One custom dimension, Twilight Forust. Terrain: sea level 32, world height 128 (part G2 4a). Portal arrival and teleporter: part L section 3.

### 6.6 Screens

- Uncrafting screen: one screen, opened by the uncrafting table (part B section 3). Slot offset bug fixed (partM 9).
- Magic map and ore map: no screen.

### 6.7 Maps

- Magic map: shows the nearby area with the biome colour per part L section 2.
- Maze map: shows the labyrinth; no ores.
- Ore map (maze ore map): shows ores; made by the recipe with a gold block, a diamond block and an iron block plus a maze map (partM 5).
- Copy recipes: each map cloning gives one copy with the count fixed (partM 9).

### 6.8 Uncrafting table

Recipe: 8 crafting tables around a maze map focus. Opens the uncrafting screen; takes an item and returns its ingredients where a recipe exists.

### 6.9 Charms

Charm of life 1 and 2, charm of keeping 1, 2 and 3 (section 4). Death check order: life 2, then life 1; keeping 3, then 2, then 1 (part K3 section 4, with the use rule of partM 1).

### 6.10 Treasure tables (13 tables)

Chest rolls: 4 common, 2 uncommon, 1 rare; the useless list replaces 1 in 4 common rolls where it is not cleared (cleared on tables 5, 10, 12, 13); the ultrarare list replaces 1 in 4 rare rolls. Each entry weight 10. Table contents: part B3 section 2.

### 6.11 Sky

The dimension sky is drawn per part L section 1 (sky colours, sounds and particles). Sky is dimension-only.

## 7. Recipes (part B3 section 1, 63 rows; ids as in part B3)

| group | count | ids (part B3 row numbers in brackets) |
|---|---|---|
| plank from log | 4 | planks_from_log_0 to planks_from_log_3 [1-4]; row 4 result is a copy error (open) |
| tower wood block | 1 | tower_wood_x4 [63] |
| armour (naga, ironwood, fiery, steeleaf) | 16 | naga [6, 7]; ironwood [27-30]; fiery [39-42]; steeleaf [45-48] |
| tools | 17 | ironwood [31-35]; fiery sword and pick [43, 44]; steeleaf [49-53] |
| maps and focus | 3 | empty_magic_map [19], empty_maze_map [20], duplicate row [56] dropped |
| arrow, torch, uncrafting | 3 | arrow_x4 [22], torch_x5 [24], uncrafting_table [36] |
| firefly jar | 1 | firefly_jar [8] |
| scepter recharges | 9 | [9], [10], zombie variants [11-17] |
| focus and ore map | 3 | magic_map_focus [18], empty_ore_map [21] (gold, diamond and iron blocks with maze map, partM 5), stick_from_plant [23] |
| materials | 3 | ironwood_raw [25], fiery_ingot [34], moonworm_queen_refill [55] |
| charm upgrades | 3 | charm_of_keeping_2 [57], charm_of_keeping_3 [58], charm_of_life_2 [59] |
| smelting | 4 | charcoal_from_log [5], ironwood_ingot_from_raw [26], venison_steak_from_raw [37], meef_steak_from_raw [54] |
| map cloning | 3 | clone_magic_map [60], clone_maze_map [61], clone_ore_map [62] |

Items without a craft row (ore magnet, crumble horn, peacock fan, charm of life 1, charm of keeping 1, transformation powder, naga scale, ironwood ingot, zombie scepter) come from treasure or mobs; no rows are invented.

## 8. Decisions and open points

Decisions:
- Charms are used up: one charm of life or keeping is taken from the inventory each time it saves the player (partM 1). Keeping III keeps everything; II keeps armour and hotbar; I keeps armour and held item. Tower key is looked for, never taken, kept on death.
- Portal: diamond in a 2x2 water pool, ring of grass or dirt, nature above; the diamond is used up (partM 2).
- Biome specials, sky, structures and creatures belong to the dimension only (partM 3).
- Stronghold, hill maze and nether burst are not ported (partM 4).
- Bugs fixed (partM 9): uncrafting slot offset, large rainbow oak height, minor feature marker, dark forest ground check, ore meter centre chunk, map cloning count, steeleaf armour uses steeleaf numbers.
- Enchantments on crafted tools follow part B3 levels (partM 10 names are checked against them).
- Mosquitoes cause hunger; kobolds drop wheat and gold nuggets (partM 6).
- Boss parts are linked and pass damage; players see one boss; teleporter bypass stays (partM 7, 8).
- Magic leaves type 3 (sorting) has no tint wave; it uses the fixed map colour 3558403.
- Unlit magic logs are registered as `*_log_inactive` (four ids) for world placement; no tick.
- The antenna block is registered as `antenna`.
- Layer markers are not biomes.
- Vanilla ids used where vanilla has the same thing.
- Tower Wood Borer (`towerwood_borer`) and Tower Broodling (`tower_broodling`) are two different creatures. The borer is the small wood-boring bug from the tower wood (health 15, attack 5, speed 0.27, silverfish sounds); the broodling is a spider hatched in towers (a swarm spider subclass, size 3, experience 7). The infested tower wood spawns the borer.
- Spawn eggs: one id per creature, `spawn_egg_<creature>`.
- Trophy's owner name is written only for the player-head skull type.
- Lich melee is 6 (part D2 confirmed), not 7; lich hitbox 1.1 x 2.5 (part D2); minoshroom hitbox 1.49 x 2.9 (part D2). Tower boss has no melee or speed of minotaur (it inherits tower ghast).

Open points (not read in any part file; port reads them from the source at build time):
- Ghast trap, carminite reactor and their active states (metas 10 to 13): behaviour and timers not read in any part. Only textures are known.
- Plant metas 0 to 7, 9, 10, 12: names and behaviour not read; plant table in part A section 2.5 gives only textures and tint.
- Health, armour, experience and attack for the bird base, squirrel, bunny, redcap family, pinch beetle and others marked open: read from the base-class constructors at port time.
- Spawn lists per biome for the passive animals and most hostiles: part E and F3 not re-read in this slice.
- Roots meta 0 drop item name (vanilla item, name open).
- Potion kinds in treasure and scepter recharges: metadata values only; decode at port.
- Enchantment identities in treasure rows and armour rows: unverified.
- Which vanilla partner the transformation powder uses for minotaur, wraith, redcap, skeleton druid, penguin, raven and swarm spider: set by behaviour (part B3 section 3).
- Ore magnet durability: per block moved (part B3 section 5 correction, part K3 section 5).
- Diamond removed when the portal forms: yes (partM 2).
- Minotaur axe and mazebreaker tier: vanilla diamond numbers inferred.
- Fiery and steeleaf tools beyond the rows in part B3 (fiery shovel, axe, hoe): open.
- Mini ghast and tower ghast fireball damage: unverified.
- Naga hitbox: open (not in part D2).
- Naga courtyard blocks: grass for the floor where no double slab; wall cap slab meta 5 (part G2 5).
