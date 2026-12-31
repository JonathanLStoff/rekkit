# Compact SolRust: outline of the original

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 4.0.3.29 | Direwolf20 | 1.4.7 | `assets/direwolf20/mods/compactsolars.zip` | `assets/decompiled/compactsolars` |
| 2.3.2.10 (client build) | Tekkit Classic | 1.2.5 | `assets/tekkit/client/mods/mod_compactsolars-client-2.3.2.10.zip` | `assets/decompiled/mod_compactsolars-client-2.3.2.10` |
| 2.3.2.10 (server port) | Tekkit Classic server | 1.2.5 | `assets/tekkit/mods/mod_compactsolars-server-2.3.2.10-bukkit-mcpc-1.2.5.zip` | `assets/decompiled/mod_compactsolars-server-2.3.2.10-bukkit-mcpc-1.2.5` |

| Feature | In | Version used |
|---|---|---|
| Three solar arrays, their screen, recipes and setting | all | 4.0.3.29; same numbers, slot, recipes and block art in 2.3.2.10 |
| Three solar hats | 4.0.3.29 only | 4.0.3.29 |

Author cpw, after an idea by Zippinus; later kept by ProgWML6. Licence: GPL v3, from the readme of the author's repository (`https://github.com/cpw/compactsolars`); the archives carry no licence file. All art is drawn new.

An add-on of IndustrialCraft 2: it does nothing without it, so the port depends on `inrustrialcraft_2`. The archives also hold a copy of IC2's interface classes; they are not part of the mod. Port name from `planning/mod-names.json`: Compact SolRust (`compact_solrust`); until the rename step the namespace is `compact_solrust`.

Three blocks (one block id, damage 0 to 2), three items, no entities, no worldgen, no machine recipe type. One array stands for 8, 64 or 512 IC2 solar panels.

## 2. Systems

### 2.1 When the sun counts

The same rule for the arrays (`TileEntityCompactSolar`) and the hats (`ItemSolarHat`). The sun counts when all of these hold:

1. **The dimension has a sky.** Never in the Nether or the End.
2. **It is daylight**: the sky is darkened by less than 4 of its 11 steps. From the time of day (0 = sunrise, 24000 a day):

| Weather | Daylight |
|---|---|
| clear | 23460 to 12540 |
| rain | 23992 to 12008 |
| thunderstorm | never |

   As a rule: height = 2 x cos(sun angle) + 0.5, held between 0 and 1; times (1 - rain x 5/16); times (1 - thunder x 5/16); daylight while (1 - that) x 11 is under 4. The weather darkens a dry biome too, so a thunderstorm stops everything everywhere.
3. **No rain here**: it does not rain (rain level over 0.2) or thunder (thunder level over 0.9), or the biome at this place never has rain. The biomes without rain today: `desert`, `savanna`, `savanna_plateau`, `windswept_savanna`, `badlands`, `wooded_badlands`, `eroded_badlands`. A snowy biome counts as rain.
4. **The place above sees the sky**: for an array the block above it; for a hat the block of the wearer's head (one above the feet). Glass, cables and other blocks that let all light through do not matter; leaves, water and full blocks do.

The port looks at all four every tick (2.8).

### 2.2 Tick

`TileEntityCompactSolar`, server only, every tick the sun counts:

1. With the setting (2.6) at 1 it makes one whole packet every tick: 8, 64 or 512 EU. At n it makes one with a chance of 1 in n, else nothing this tick.
2. The item in the slot is charged first: it takes the least of the packet, its own transfer limit and its free room. Nothing if its tier is above the array's.
3. What is left goes out at once as one packet (2.3).

There is no buffer. What no one takes is lost. Nothing is made without the sun, so nothing is charged then either.

Worked numbers a tick:

| In the slot | LV | MV | HV |
|---|---|---|---|
| empty, or a full item | 0 in, 8 out | 0 in, 64 out | 0 in, 512 out |
| RE battery (tier 1, limit 100) | 8 in, 0 out | 64 in, 0 out | 100 in, 412 out |
| energy crystal (tier 2, limit 250) | not charged | 64 in, 0 out | 250 in, 262 out |
| lapotron crystal (tier 3, limit 600) | not charged | not charged | 512 in, 0 out |

### 2.3 On the EU network

- Gives by all six sides, never takes. Cables join it on every side. Nothing in it can blow it up.
- One packet a tick, shared: a neighbour or cable that takes only part leaves the rest for the next side. The total never goes over the packet.
- A packet is as big as the array says: 8 EU is safe for every machine, 64 needs MV (128), 512 needs HV (512). A machine that stands less blows up and a cable that stands less burns, by the receiver's own rule in `inrustrialcraft_2`.
- A receiver right on top hides the sky; energy leaves by the top only through something that lets light through, such as a cable.
- EU only, never RF.

### 2.4 Screen

One screen for the three (`GUISolar`, `ContainerCompactSolar`), 176 x 166, text in `#404040`: the block's name at (8, 6), "Inventory" at (8, 72). The original draws it on IC2's solar panel screen (`ic2/sprites/GUISolarGenerator.png` in IC2's archive).

- Opens by a right-click. A sneaking click never opens it: the held item is used instead.
- Slot 0, the charge slot: (80, 26).
- Player inventory at (8, 84), hotbar at (8, 142).
- The sun: a 14 x 14 picture from (176, 0) of the sheet, drawn whole at (80, 45), just under the slot, while the sun counts; else the empty socket of the background shows there. It needs one yes/no value on the client. There is no bar and no number.

Shift-click: from the slot to the player; an electric item the slot takes into the slot; anything else between the inventory and the hotbar.

### 2.5 Automation and saving

One slot, the same from every side: hoppers and pipes put in what the slot takes and take the item out by any side, charged or not.

Saved: the item in the slot. No energy, no facing. Whether the sun counts is looked up again.

### 2.6 Settings

| Original | Port | Default | What it does |
|---|---|---|---|
| `scaleFactor` in `general` | `scale_factor` in `[general]` | 1 | the average number of ticks for one packet; the packet keeps its size. 1 is every tick, 2 every other tick. Holds for arrays and hats. A whole number from 1 up |

The rest of the original's file is block and item ids: not ported.

### 2.7 Solar hats

`ItemSolarHat` [4.0.3.29]. Worn on the head, server only, every tick the sun counts over the wearer (2.1) and the setting allows it:

1. The hat has 8, 64 or 512 EU to give. It offers it to the other worn pieces in the order boots, leggings, chest piece; each takes the least of what is left, its transfer limit and its free room, if its tier is no higher than the hat's (1, 2, 3). What is over is lost.
2. **Nausea.** A counter for each player. In a tick in which the pieces took all of it, the counter goes up by 1 (LV), 2 (MV) or 4 (HV). In any other sunny tick it goes down by the ticks since the last sunny one, not under 0. When it goes over the dose, the player gets nausea (level 1) and the dose is taken off.

| Hat | Dose | Every | Nausea lasts |
|---|---|---|---|
| LV | 5 | 5 ticks | 1 tick |
| MV | 50 | 25 ticks | 12 ticks |
| HV | 500 | 125 ticks | 125 ticks: without a break |

The first time takes one tick more. The counter is one a player, whichever hat, and is not saved.

A hat gives no armour points, takes no wear and never breaks. It charges nothing in the inventory or the hands.

### 2.8 Where the port differs from the original

| Original | Port | Why |
|---|---|---|
| an array looks for the sun once in 65 ticks, so it makes EU up to 3 seconds into the night, the rain or under a new roof | every tick | `planning/classic-bug-policy.md` 14 |
| whether it can rain is looked up once, when the array loads | every tick with the rest | same rule for all |
| the slot takes anything, up to 64, and ignores what it cannot charge | one electric item of the array's tier or below | hoppers would bury items there |
| shift-click never reaches the charge slot, and skips the last inventory place | it does, and skips none | plain play |
| the hat's recipe wants an iron helmet without wear | any iron helmet | today's recipes do not look at wear |

Kept as it was: works under glass by day; no buffer; rain does not stop it in a dry biome; a hopper takes a half-charged item; the nausea of the hats, also the one tick of the LV hat.

## 3. Machines / devices

| | LV | MV | HV |
|---|---|---|---|
| Name | Low Voltage Solar Array | Medium Voltage Solar Array | High Voltage Solar Array |
| Class | `TileEntityCompactSolar` | `TileEntityCompactSolarMV` | `TileEntityCompactSolarHV` |
| EU a tick, and its packet | 8 | 64 | 512 |
| Tier it gives and charges at | 1 (LV) | 2 (MV) | 3 (HV) |
| Side, top, bottom on `block_textures.png` | 0, 1, 2 | 16, 17, 18 | 32, 33, 34 |

`BlockCompactSolar`: a full, solid cube of metal, hardness 3, blast resistance 3, stone sounds, no light, no facing, no active look. Any pickaxe mines it; without one it drops only what is in its slot. It drops itself and the item in its slot, charge kept.

IC2's wrench and electric wrench take it away whole from any side: always the array itself, never a lesser block, and the item in its slot. A wrench never turns it.

The look, for the new art. Top, all three: a dark blue panel in four fields with thin lines, in a pale frame. Side: pale metal, lit at the top, with the voltage at the foot: wood brown for LV, plain with faint red marks for MV, red stripes for HV. Bottom, as IC2's transformers: three copper contacts in a triangle, on wood for LV, on pale metal for MV, on pale metal with red stripes for HV.

## 4. Tools, armor, items

| Item | Class | EU a tick | Tier | Sprite on `item_textures.png` | Worn texture |
|---|---|---|---|---|---|
| LV Solar Hat | `ItemSolarHat` | 8 | 1 | 0 | `solar_hat_LV.png` |
| MV Solar Hat | `ItemSolarHat` | 64 | 2 | 1 | `solar_hat_MV.png` |
| HV Solar Hat | `ItemSolarHat` | 512 | 3 | 2 | `solar_hat_HV.png` |

Head slot, stacks to 1, no armour, no toughness, no durability, enchantability 1. What it does: 2.7.

The look: a helmet with a blue panel on top and a band in the voltage's colours: wood brown, pale metal, pale metal with red. The worn texture (64 x 32) paints only the panel on the top of the head, a narrow band round it and one copper contact at the back.

The arrays' block items stack to 64.

## 5. World generation & resources

None.

## 6. Complete registry

| Rekkit id | Name | Original |
|---|---|---|
| `compact_solrust:low_voltage_solar_array` | Low Voltage Solar Array | block 650 by default (183 in 1.2.5), damage 0 |
| `compact_solrust:medium_voltage_solar_array` | Medium Voltage Solar Array | same, damage 1 |
| `compact_solrust:high_voltage_solar_array` | High Voltage Solar Array | same, damage 2 |
| `compact_solrust:lv_solar_hat` | LV Solar Hat | item 19551 in the settings by default [4.0.3.29] |
| `compact_solrust:mv_solar_hat` | MV Solar Hat | item 19552 [4.0.3.29] |
| `compact_solrust:hv_solar_hat` | HV Solar Hat | item 19553 [4.0.3.29] |

All six are in the creative tab. Block entity data: `Items` (`Slot` 0).

## 7. Recipes

`CompactSolarType#generateRecipes` and `#generateHatRecipes`. Six, all in the crafting table.

Shaped `SSS` / `SXS` / `SSS`, one array each:

| Result | S | X |
|---|---|---|
| `low_voltage_solar_array` | `inrustrialcraft_2:solar_panel` | `inrustrialcraft_2:lv_transformer` |
| `medium_voltage_solar_array` | `compact_solrust:low_voltage_solar_array` | `inrustrialcraft_2:mv_transformer` |
| `high_voltage_solar_array` | `compact_solrust:medium_voltage_solar_array` | `inrustrialcraft_2:hv_transformer` |

Shapeless, one hat each: the array of the same voltage and one `minecraft:iron_helmet`.

No way back from an array to panels.

## 8. Hazards

- A 64 EU packet destroys an LV machine and copper cable, a 512 EU packet an MV machine and gold cable: the receiver's rule in `inrustrialcraft_2`.
- Many arrays on one network: each sends every tick. Keep the tick to one sky lookup and one offer a side.

## 9. Hooks needed

| API | Entry point | For |
|---|---|---|
| `Registrar::block_entity_type`, `block_entity_part`, `block_container` | `block_entity_tick` | the tick, one slot, access by all sides |
| `BlockEntityPart` | `can_place_item` | what the slot takes |
| `BlockEntityPart` | `screen`, `screen_draw_v2` | the screen and its sun (one value as menu data) |
| `BlockPart` | `use_item_on` | the IC2 wrench takes it away |
| `register_configs` | `RegisterConfigsEvent` | `scale_factor` |
| player tick | as `inrustrialcraft_2`'s worn armour | the hats and their nausea |
| level reads | `native_day_time`, `native_weather`, `can_see_sky`, `biome_at`, `dimension` | 2.1; `inrustrialcraft_2`'s solar panel reads the same |
| `rekkit_hooks::eu::EU` | capability on six sides | cables join it; takes nothing |
| `rekkit_hooks::eu::give` | from the tick | sends the packet |
| `rekkit_hooks::eu::EU_ITEM` | item capability | charges the slot and the worn pieces |

## 10. Uses from rekkit_core

| | Arrays | Hats |
|---|---|---|
| `rekkit_hooks::eu::EuTile` | `takes` no, `demand` 0, `inject` gives all back | |
| `rekkit_hooks::eu::give` | yes | |
| `rekkit_hooks::eu::EuItem::charge` (`EU_ITEM`) at tier 1, 2, 3 | the slot | the three worn slots |
| `rekkit_core::side::Direction` | the six sides | |
| `rekkit_hooks::eu_machine::wrench` | taking it away | |

`eu::give` offers the packet to the first side that wants some and stops there. To share a packet, call it once a side with what is left: `left -= give(game, pos, &[side], left)`.

The slot rule needs no table of items: a simulated `charge` at the array's tier says whether an item without full charge fits; a full one is known by `rekkit_core::eu::electric_item::spec`, or by a simulated `discharge`.

Nothing is missing in the shared crates. Mods beside it in a play: `inrustrialcraft_2`.

## 11. Open questions

- `inrustrialcraft_2`'s own solar panel counts daylight from 0 to 12541 only, and only the plain desert as dry. The arrays follow 2.1, which is Compact SolRust' own rule; IC2's Java was not compared.
- What the server's `EU_ITEM` answers for a piece in an armour slot was not looked at.
