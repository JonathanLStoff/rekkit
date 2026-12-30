### Gun items
`ItemGraviGun`, `CommonProxy#initModPart`. One 1.4.7 item (id 13190) with damage 0 and 1; two items here.

| Item | Original | Sprite | Tooltip |
|---|---|---|---|
| `gravrust_gun` | damage 0 | `gravigun/items.png#0` | none |
| `supercharged_gravity_gun` | damage 1 | `gravigun/items.png#1` | `Supercharged`, grey, right under the name |

- Both are named "GravRust Gun". Stack size 1, no durability (the damage value was the variant), no rarity, no glint, Tools and Utilities tab, normal gun first.
- The tooltip is a line of the `item_tooltip` hook at index 1, not lore (lore is purple and italic).
- `items.png` is 256x256, 16 px cells; only indexes 0 and 1 hold a sprite.
- What each does differently: spec 3. With fuel on, creative players and players under `keepInventory` use both free of charge (decided, Q5). `fail` and `gravigun.stop` stay silent, as the original (decided, Q3).

### Gun recipes
`CommonProxy#initModPart`. Shaped, one result each: `DEI` / `EGE` / `IEO`, D `minecraft:diamond`, E `minecraft:ender_pearl`, I `minecraft:iron_ingot`, O `minecraft:obsidian`; G `minecraft:glowstone` (the block) for the normal gun, `minecraft:nether_star` for the supercharged one.

### Held gun stops normal clicks
`ItemGraviGun#onBlockStartBreak`, `#onLeftClickEntity`, `#onItemUseFirst` (all return true), `EventHandler#onInteract`, `TickHandlerClient#preRenderTick`. With either gun in the main hand:
- No block is dug or broken, in creative either; digging under way is reset every frame, so no cracks.
- No entity is hit, and none is used (trading, mounting, shearing, item frames).
- No block is used: chests, doors, levers and buttons stay as they are.
- No arm swing.
- The off hand did not exist: with the gun in the main hand the off hand's use is stopped too; a gun only in the off hand does nothing and stops nothing.
- Client: `client_click_input` with no clicks and no held buttons, in both of its phases. Server, for a client that sends the action anyway: `left_click_block`, `attack_entity`, `on_item_use_first`, `use_item`, `entity_interact`, each cancelled only when the main hand holds one of our two items.
- The attack and use keys must still reach the gun's own key handling (2.2), which listens to `key_mapping_pre`, not to clicks.

### Gun raise and equip sound
`TickHandlerClient#preRenderTick`.
- Choosing another hotbar slot that holds a gun: the hand lowers and rises as for any item. Once it is fully up it stays up.
- The gun changing in the same slot (supercharged by lightning): shown at once, no lowering.
- `equip` (volume 0.3, pitch 1) plays to the local player only, at the moment the gun is fully up after a slot change, or at once when a gun appears in the slot already selected. Gun to gun in another slot plays it again. Setting `equipGraviGunSound` 0: never.

### Gun arm pose
`TickHandlerClient#playerTick`, `ItemGraviGun#b_` (use action bow). Every player holding a gun aims with both arms as with a drawn bow, always, seen by others and by oneself in third person (the inventory figure too). Never in first person: there the gun sits in the plain idle pose, with no bow pull. The original did it by keeping the player "in use"; port the pose only (`get_arm_pose`: `bow_and_arrow` for the main hand), not the slower walking that being in use brings. Zombies holding a gun keep their own arms.

### Held gun model choice
`ItemRenderGraviGun#handleRenderType`, `#renderItem`. Only the held view is custom; inventory, ground, item frame and head show the flat sprite.

| Setting or option | Drawn in hand |
|---|---|
| `customModel` 0 | flat sprite |
| `forceCustomModel` 1 | simple model |
| `forceCustomModel` 2 | fancy model |
| `forceCustomModel` 0 (default) | original: fancy with Fancy graphics (1.4.7's default), simple with Fast; port: fancy |

Port with data, no drawing code: `items/<gun>.json` is a `minecraft:select` on `minecraft:display_context`. `firstperson_*` and `thirdperson_*` lead to a `minecraft:condition` on `gravrust_gun:custom_model`, then one on `gravrust_gun:fancy_model`; every other context is the flat model. The hook `item_model_property` answers the two properties from the settings. `ClientHost::graphics_options` has no Fast or Fancy preset, so 0 means fancy until Horizon offers one; players on slow machines set 1. "First person" of the original (own player, first-person camera, not the inventory figure) is exactly the `firstperson_*` contexts.

### Held gun model files
`ItemRenderGraviGun#renderItem`. Four geometries, each with a normal and a supercharged texture:

| Model file (`models/item/`) | Side parts | Textures |
|---|---|---|
| `held_simple_first`, `held_simple_third` | `gripside1` first, `gripside2` third | `model_normal`, `model_supercharged` (64x32) |
| `held_fancy_first`, `held_fancy_third` | `sidehandleL`, `gaugethingyL` first; `sidehandleR`, `gaugethingyR` third | `gg_grav`, `gg_supergrav` (256x32), glow `gg_grav_glow`, `gg_supergrav_glow` |

- The supercharged files (`supercharged_held_...`) have the normal one as parent and only change the textures.
- Glow: the whole fancy model drawn a second time with the glow texture, unshaded, at full brightness. The glow textures are only ever fully clear or fully opaque (462 opaque pixels), so the original's blending comes down to cutout: repeat the elements with texture `#glow`, `light_emission` 15, `shade` false, grown by 0.01 px so they do not flicker, leaving out faces with no opaque glow pixel.
- `mods/gravrust_gun/gen_models.py` writes the files from the parts data, `mods/gravrust_gun/art/models/simple.json` and `fancy.json` (from part `other`), one entry per box: `{"part": name, "tex": [u, v], "box": [x, y, z, w, h, d], "pivot": [x, y, z], "rot": [x, y, z] in radians, "mirror": bool, "view": "both"|"first"|"third"}`, with `"texture_size": [w, h]` at the top.
- Box to element: old model units are pixels. `from` = pivot + box offset, `to` = `from` + size, rotated about the pivot; the old order is Rz * Ry * Rx (x applied first), the same as an element's `{"x", "y", "z", "origin"}` rotation in Horizon (`bake.rs`, `ElementMatrix::from_rotation`), so the angles go in as they are, in degrees.
- Faces, old box unwrap at (u, v), size w, h, d: -x (u, v+d, d, h), -z (u+d, v+d, w, h), +x (u+d+w, v+d, d, h), +z (u+2d+w, v+d, w, h), -y (u+d, v, w, d), +y (u+d+w, v, w, d); divided by the texture size, times 16. `mirror` swaps u on each face and swaps the two x faces.
- Elements must lie within -16 to 32. Move the whole model by one offset `c` (pixels) so its middle is at 8, 8, 8.

### Held gun poses
The `display` entries that put the gun where 1.4.7 did. They are 1.4.7's own hand pose, Forge's `renderEquippedItem` (translate (0, -0.3, 0), scale 1.5, rotate 50 y, 335 z, translate (-0.9375, -0.0625, 0)) and `renderItem`'s transforms, multiplied and taken apart for today's hand (first person (0.56, -0.52, -0.72); third person -90 x, 180 y, (1/16, 1/8, -5/8)). Rotation in degrees, order Rx * Ry * Rz; one unit of the model is 1/16 block.

| Model | Rotation x, y, z | Scale x, y, z | Translation `t`, blocks |
|---|---|---|---|
| fancy, first person | -48.34, 86.57, -127.22 | 0.42, 0.42, 0.42 | -0.1648, 0.1646, 0.4380 |
| fancy, third person | 84.62, -80.92, -99.98 | -0.6563, 0.6563, 0.6563 | -0.0088, 0.0286, -0.0461 |
| simple, first person | 159.23, 86.85, 25.79 | 0.6, 0.6, 0.6 | 0.0255, 0.9176, 0.1025 |
| simple, third person | 92.39, -82.58, -92.29 | -0.9375, 0.9375, 0.9375 | -0.1942, 1.3437, -0.0910 |

- `t` is for the model's own origin. With the model moved by `c` pixels, the file's translation in pixels is `16 * (t - R * S * (c / 16 - 0.5))`, and must stay within 80.
- The negative x scale is real: the original's third-person view is mirrored, which is why it draws the other side grip.
- The vanilla and Forge parts are from knowledge of 1.4.7, not from an archive in our packs, and the third-person row takes the gun as a "full 3D" item (`initModPart` calls the obfuscated `o()`, read as `setFull3D`). Compare a screenshot in both views with the original before calling it done.
