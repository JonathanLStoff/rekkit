### Block properties
`SoulShards#init` (106 to 108), the constructors. The same for all three: hardness 5, explosion resistance 5 (never set: 1.4.7 derives it from the hardness), stone material, so any pickaxe is needed to get the block and by hand it is lost; step sound "stone" at pitch 1.5, today's metal (`"sounds": "minecraft:iron_block"`). Pistons do not move them (block entities).

| | Soul cage | Soul forge | Soul crystal |
|---|---|---|---|
| Class | `BlockCage`, a vanilla spawner | `BlockSoulForge` | `BlockSoulTower` |
| Shape, collision | full | full | [0.2, 0.2, 0.2, 0.8, 2, 0.8], both |
| Hides its neighbours' faces, stops light | no | yes | no |
| Drawn | holes in the texture (cutout) | solid | by code only |
| Light | 0 | 0, also when lit | 15 |
| Facing | none | to the player, 4 ways | none |
| Port template | `minecraft:stone`, `occludes: false` | `minecraft:white_glazed_terracotta`, state `lit` | `minecraft:stone`, `shapes`, `occludes: false`, `render_shape: ENTITYBLOCK_ANIMATED` |

Not `minecraft:glass` for the cage: glass hides the faces between two of its kind, the original draws them.

### Block faces
`soulshards-b.png`, 256 x 256, 16-pixel cells.

| Block | Face | Sprite |
|---|---|---|
| soul cage | all, filled or not | `soulshards-b.png#0` (124 of its 256 pixels are clear) |
| soul forge | bottom | `soulshards-b.png#16` |
| soul forge | sides and back | `soulshards-b.png#17` |
| soul forge | front, no fuel left | `soulshards-b.png#18` |
| soul forge | front, fuel left | `soulshards-b.png#19` |
| soul forge | top | `soulshards-b.png#20` |
| soul crystal | the turned cube | `crystal.png` (64 x 32, the whole file is the cube) |

- Forge in the world: `BlockSoulForge#d`; the front is the face the block's data names. As an item (`#a(int)`): top 20, the front 18 on the **west** face, 17 elsewhere, always unlit.
- In 1.4.7's inventory view the west face is the left one and a vanilla furnace's front the right one (worked out from vanilla's transform, which is not in our archives). Port: the block model with a `display.gui` rotation of [30, 135, 0] instead of [30, 225, 0] shows the north front on the left.
- 32 to 36 of the sheet belong to the blocks of 6.1: not used.
- The crystal's constructor passes texture 0 and it has no texture file of its own, so its breaking particles are cell 0 of vanilla's terrain, the grey grass top. Port: the model's `particle` is `minecraft:block/grass_block_top`. It looks like a leftover, but it is what the original shows.

### Soul cage signal
Two places read it, both "a signal strong or weak from any side" (`B` or `A` of the world):
- `BlockCage#a(yc, int, int, int, int)`, lines 28 to 35: on a neighbour's change, filled or not.
- `ItemShard#a(ur, qx, yc, ...)`, line 65: when a shard fills the cage, before mob and tier are set.

So a cage put down beside a lit torch does not know the signal while it is empty, but knows it from the moment it is filled. Port: `cage::fill` in `hooks/src/cage.rs` reads `level_has_neighbor_signal` at the cage and stores it, then sets mob, flag and tier, and makes the next tick a wave; `neighbor_changed` stores it too. A tier 5 cage filled under a signal must make no first wave.

The signal only matters at tier 5. The cage gives no signal, has no comparator output and does not change its look.

### Soul cage drops
`BlockCage#a(yc, int, int, int, int, int)`, lines 41 to 61, `#a(int, Random, int)`, `#a(Random)`, `#f`:
- With a pickaxe the cage drops itself, 1. No experience (`#f` is emptied: a vanilla spawner's would come out).
- A **filled** cage also gives one soul shard whenever the block goes, whatever broke it: pickaxe, hand, creative, explosion, `/setblock`. An empty one gives none.
- The shard has the cage's mob and the **first soul of its tier**, 2 ^ (tier + 5): 64, 128, 256, 512, 1024 (damage 960, 896, 768, 512, 0). Souls above that are lost.
- **The special flag is not written** (only `mobtype` and `mobname` are): a wither skeleton cage gives a skeleton shard, a zombie villager cage a zombie shard. This is the original's behaviour and is kept.
- Port: `pre_remove_side_effects` of the cage's part pushes `shard::stack_of(Soul { mob, special: false }, souls)` onto `drops`.

### Soul forge block
- **Placing**: `#a(yc, int, int, int, md)`: the front looks at the player. The glazed terracotta template's `facing` is that face. The neighbour rule of `#setDefaultDirection` only shows for a block no player placed; the port's default is north.
- **Lit**: the front is 19 while `burnTime` is above 0. No light, no smoke, no flame, no sound.
- **Right-click** opens the GUI, on every face.
- **Drops**: `#a(yc, int, int, int, int, int)`, lines 147 to 182: the contents of all three slots, whatever broke it; the block itself only with a pickaxe. Fuel already burning and progress are lost. In the port the game scatters the slots of a block entity's own container by itself: `pre_remove_side_effects` must not add them again.
- `burnRecipes` (line 19) and `isActive` are read by nothing.

### Soul forge glyphs
`BlockSoulForge#a(yc, int, int, int, Random)`, lines 107 to 137, the enchanting table's effect with soul crystals for bookshelves. The only thing a soul crystal does. Client only, at a random display tick of the forge, lit or not:
- The 16 columns of the ring at distance 2 (dx or dz is -2 or 2), each looked at 1 time in 10 (`nextInt(10)`; the vanilla table's is 16).
- In a column, dy 0 then 1: if a soul crystal is there and the block at (dx / 2, dy, dz / 2), rounded towards 0, is air, one glyph. If it is not air, the column ends.
- Particle `enchantmenttable`, today's `minecraft:enchant`, at the forge + (0.5, 2, 0.5), speed (dx + r - 0.5, dy - r - 1, dz + r - 0.5), each r a new `nextFloat`: it flies from the crystal to the forge.
- Port: `block_animate_tick`, `add_particle`. The game picks 667 blocks a tick near the player today, 1000 in 1.4.7: a little rarer. Not an attribute, the harness cannot count particles.

### Soul crystal block
- Bounds are set once in the constructor, for outline and collision: it reaches a block above its own, and starts 0.2 above the floor. Another block can still be put in the space above.
- Drops itself with a pickaxe. No facing, no states, no particles of its own.
- **As an item** (`BRSoulTower#renderInventoryBlock`) it is the same crystal by the same code, turned 90 degrees about y and moved (-0.5, -1, -0.5), with the seed of position 0, 0, 0. It turns and pulses there too.
- Port: item model `minecraft:special` with `register_special_model_renderer`: three parts of one cube model, each posed and tinted by "Soul crystal look" with seed 0 at t = 0. Horizon asks a renderer once for each new stack, so the item stands still.

### Crate layout
For the two scaffold tickets; the files are the ones the tickets of all parts name.
- `mods/oxidized_shards/src/lib.rs`: `pub mod cage; pub mod forge; pub mod shard; pub mod spawn_rules;`, each an empty file with a one-line doc comment.
- `mods/oxidized_shards/hooks/src/lib.rs`: `mod cage; mod cage_look; mod collection; mod crystal; mod forge; mod forge_glyphs; mod forge_screen; mod settings; mod shard; mod spawned_mobs;`. Each has `pub fn register(r: &mut dyn Registrar)`, empty at first, where it attaches its parts; `Hooks::register` calls all ten.
- The game-wide hooks `lib.rs` hands on, each to an empty function of the same name: `living_death` to `collection`, `block_changed`, `chunk_unload` and `level_unload` to `cage`, `tags_updated` to `forge`, `finalize_spawn` to `spawned_mobs`, `block_animate_tick` to `forge_glyphs`, `register_special_model_renderer` to `crystal`, `register_configs`, `config_loading` and `config_reloading` to `settings`. (`screen_draw_v2` belongs to a block entity part: `forge_screen` attaches it in its `register`.)
- After that only the module's own ticket edits a module, and none has to edit `lib.rs`.
