# Wireless Redstone CBE: outline and port design

This file: the binding design (D), then the original's behaviour, part A (core, transmitter, receiver, jammer) and part B (add-ons). Where D differs from A or B, D wins.

## D. Port design and decisions (binding for every worker)

Mod id while it is built `wireless_redstone_cbe` (renamed at the end by `make rename-mod`), licence MIT for our own work, credit ChickenBones (Wireless Redstone CBE) as the original's author.

Blocks: `wireless_transmitter` "Wireless Transmitter", `wireless_receiver` "Wireless Receiver", `wireless_jammer` "Wireless Jammer".
Items: `obsidian_stick` "Obsidian Stick", `stone_bowl` "Stone Bowl", `rether_pearl` "REther Pearl", `wireless_transceiver` "Wireless Transceiver", `blaze_transceiver` "Blaze Transceiver", `receiver_dish` "Receiver Dish", `blaze_receiver_dish` "Blaze Receiver Dish", `triangulator` "Wireless Triangulator" (stack 1), `remote` "Wireless Remote" (stack 1), `sniffer` "Wireless Sniffer" (stack 1), `private_sniffer` "Private Sniffer" (stack 1), `wireless_map` "Wireless Map" (stack 1), `tracker` "Wireless Tracker" (stack 64), `rep` "REP" (stack 16, tooltip "Returning Ether Pulse"). One creative tab `wireless_redstone_cbe` "Wireless Redstone", in this order, blocks first.

### Blocks
- A 2 px plate on any of the six faces, hardness 1.0, sound of stone, any tool, always drops itself (without its frequency), pops off when the block it sits on goes. States: `attached` (down, up, north, south, west, east: the side of the cell it sits on), `rotation` (0-3: where its FRONT points, as RustPower 2's logic gates turn: same property names, values and blockstate angles as mods/rustpower_2's gates, so copy those), and `lit` (`true`/`false`: transmitter sending, receiver giving power, jammer jamming). Placed on the clicked face, front away from the player.
- Look: plate with a stone rim and red traces, a 2 px post 10 px tall 5 px off the centre toward the rear, on the transmitter and receiver a small dish that opens to the front, on the jammer no dish. The pearl (a 20-sided ball, radius 0.06 block, receiver 0.04) is drawn by the block entity: position, bob and spin as in part A 1.3, colour of its frequency (grey-white without one), bright when `lit`, dim when not.
- Redstone: only the REAR edge (opposite the front) connects. Transmitter: any power there turns it on. Receiver: 15, weak and strong, out of the rear edge. Jammer: power there switches it OFF.
- Right click with an empty hand or any item that is not a screwdriver opens the frequency screen. RustPower 2's screwdriver (tag or id as the gates accept it) turns `rotation` by one.
- Owner = the player who placed it (name in the block entity). Only needed for the frequency rights of part A 3.2.

### The ether (server, in memory, one per dimension)
- Nodes: transmitters, receivers, jammers by position, and devices (remote of a player, tracker entity) by id. A frequency is on in a dimension while one unjammed transmitter or device sends on it. Receivers change in the same tick.
- Nodes register in their first block entity tick after load and leave when unloaded or removed. A transmitter in an unloaded chunk does not send. This replaces the original's sector files.
- Global data, saved with the world as one file (the way another Rekkit mod saves world data): public limit P (1000), shared limit S (5000), private quota (50), per frequency name (up to 20 letters, unique), colour (0-13 or none), owner; per player the jammed ranges.
- Who may use a frequency: part A 3.2. `/freq` with every subcommand of part A 3.9, for operators only; names and ranges as there.
- Config (`common`): `jammer_range` 10, `jammer_timeout` 60, `jammer_entity_delay` 5, `jammer_entity_retry` 10, `jammer_block_delay` 10, `bolt_damage_entity` 5.0, `bolt_damage_player` 3.0, and part B 12's sniffer colours as `sniffer_*` hex strings.

### Jammer and bolts
- Every 600 ticks each working jammer picks the transmitters and receivers within its range (own focal point to theirs); each is jammed after a random 0-10 s by a bolt, for 60 s +- 20 s. Every 10 ticks it looks at living entities within range: jammed after 0-5 s, again every 10 s while in range. A jammed player: remote and tracker cannot be switched on, the sniffer shows everything jammed, the map shows no markers, the triangulator shows no signal.
- A bolt is no entity: the server decides start, end and a seed, checks the line for solid blocks (cut short there: nothing is jammed), sends it to players within 64 blocks and does its damage once when it lands (living entities within 0.5 block of the line, config damage, death message "%1$s was hit by REther Lightning."). Clients draw it from the seed as part A 7.1 describes (3 ticks a block to grow, 10-29 ticks to fade), two glowing layers: yellow-white core, red halo.

### Items
- The frequency is in the item's `minecraft:custom_data` as `freq` (int). Its colour for the picture is `minecraft:custom_model_data` `colors: [rgb]`, and `flags: [on]` for the remote; both are written whenever the frequency or its colour is set. Names as part B 3.
- `wireless_transceiver`, `blaze_transceiver`, `triangulator`, `remote`, `tracker`: sneak + right click opens the frequency screen for the stack in hand.
- Remote: sends while the use button is held (an item use with a very long duration, bow-like; stops on release, on switching the slot, when jammed, on logout). Right click on a transmitter or receiver gives it the remote's frequency instead. It can be dropped: dropping ends the sending.
- Triangulator: the needle points to the weighted sum of unit vectors from the player to every transmitter and device on its frequency in the dimension, weight 1 / distance (the original's sum of world positions is a bug). States: no signal = fixed at -57.3 degrees; the player is the source = random; otherwise the bearing. Needle spring as part B 6. Picture: the ring in the frequency's colour as the item model, the needle as 32 item models by angle (`minecraft:range_dispatch` on `custom_model_data` floats[0], set by the client's own hook if there is one, else by the server at most twice a second while held).
- Sniffer and private sniffer: screens of part B 8, exact places and colours; the server sends the 5000 bits on opening and changes after that.
- Wireless map: a map item with a `minecraft:map_id` of its own, made on the first use like an empty map (scale 0); markers of part B 7 (transmitters and devices that are on and that the player may use) as map decorations or, if those cannot be coloured, drawn over the held map; sent when they change, at most twice a second.
- Tracker: thrown (1.3 blocks a tick, gravity 0.05), sticks to the first living entity it meets, sends on its frequency all the time, also while lying on the ground; right click with an empty hand on the tracker entity, or walking over one that lies still, gives it back with its frequency (the original loses it after 5 minutes: here it stays until picked up). It falls off when its carrier dies or enters water. Killed only by the void and `/kill`. If its carrier is a player who logs out it drops there.
- REP: thrown pearl (1.5 blocks a tick, gravity 0.03, drag 0.99), 40 ticks between throws, one in flight per player; on hitting something, or on a second use, it bursts: bolts to every living entity within 10 blocks (2 each), to every transmitter and receiver in jammer range (1 each: they are jammed), 16 random ones, at most 50 in all. The REP is used up (part B 10); no teleport.

### Frequency screen
- One screen, 176 x 166 for "Simple" and 237 x 190 for "Advanced", switched by its button (remembered by the client). Places of part A 6.2 / 6.3 (given from the centre). Opened for a block or for the stack in hand; it is drawn by the client from what the server sent (frequency, name, colour, P, S, list of names the player may use) and sends its actions to the server, which checks reach, ownership and rights each time.
- Colour: instead of RedPower's lumar the vanilla dyes: red, green, brown, blue, purple, cyan, light gray, gray, pink, lime, yellow, light blue, magenta, orange = colour 0-13; white dye = no colour. The screen shows a swatch chosen with the arrows; "Phase Shift" takes one matching dye out of the player's inventory (none taken in creative) and is off when the player has none.
- Typing over 5000 or a name in use leaves the button off.

### Recipes
- Part A 2 and part B 2. S of the stone bowl = `minecraft:stone`. Wafer `rustpower_2:stone_wafer` and wire `rustpower_2:wire_part` when rustpower_2 is there; a second recipe without it: wafer = `minecraft:stone_slab`, wire = `minecraft:redstone`.
- `B` in the remote and the sniffers = `minecraft:stone_button`, `S` = `minecraft:stone`. Wireless map = 8 paper round any triangulator. REP = ` Ot` / `OpO` / `tO `, O obsidian, p rether pearl, t blaze transceiver.

### Pictures (all from scratch, 16 x 16 unless said)
`textures/block/`: `wireless_plate` (top of the transmitter's and receiver's plate), `jammer_plate`, `plate_side`, `plate_bottom`, `post`, `dish`. `textures/item/`: one per item above; `triangulator_ring` (white-grey, tinted) + `triangulator_needle_00` ... `_31`; `remote` + `remote_on` + `remote_tint` (tinted overlay). `textures/entity/`: `pearl` (16x16, white, tinted), `bolt` (16x16 soft white glow). `textures/gui/`: `frequency_small` (176x166 in 256x256), `frequency_large` (237x190 in 256x256), `sniffer` (256x200 in 256x256).

### Code
Rules crate `mods/wireless_redstone_cbe/src` (edition 2021, no engine types, pure): `lib.rs` (`pub const ID`, modules), `freq.rs` (ranges, rights, names, colours, private quota, command parsing and its answers), `ether.rs` (nodes, on/off counts, jam timers with a passed-in random and tick, who changed), `bolt.rs` (jagged line from a seed, growth, fade), `needle.rs` (bearing, spring), `sniffer.rs` (cells, colours, brightness, tooltips), `screen.rs` (controls of both frequency screens with their places and which are on).
Hooks crate `mods/wireless_redstone_cbe/hooks/src` (edition 2024): `lib.rs`, `options.rs`, `plates.rs` (the three blocks), `plate_look.rs` (pearls), `world.rs` (the ether's server state, saving, `/freq`), `jam.rs`, `bolts.rs` (server bolts, packets, drawing), `screen.rs` (frequency screen, both sides), `items.rs` (transceivers, remote, triangulator, names), `sniffer.rs`, `map.rs`, `tracker.rs`, `rep.rs`.

# Part A: Wireless Redstone CBE: Core and logic-tile integration (part A)

Scope: what a player sees, touches and can measure in the Wireless Redstone CBE Core (1.3.3, 1.4.7 era) and in its RedPower logic-tile add-on (transmitter, receiver, jammer). Written in our own words for a clean-room rebuild. No source is reproduced. Where a value could not be confirmed from the parts read, it is marked **unverified**.

Conventions: 1 block = 16 px. Ticks: 20 per second. Coordinates in blocks unless marked px.

---

## 1. Blocks and items

### 1.1 Core items (no block)

| Name shown | Kind | Config id key (default id) | Notes |
|---|---|---|---|
| Obsidian Stick | item, plain texture | `core.item.obsidianStick.id` (6150) | Crafting material. Registered to ore-dictionary name `obsidianRod`. |
| Stone Bowl | item | `core.item.stoneBowl.id` (6151) | Crafting material for dishes. |
| REther Pearl | item | `core.item.retherPearl.id` (6152) | Shown as "REther Pearl". |
| Wireless Transceiver | item | `core.item.wirelessTransceiver.id` (6153) | Also a frequency tool (see 3.6). |
| Blaze Transceiver | item | `core.item.blazeTransceiver.id` (6154) | Also a frequency tool. Required for the jammer. |
| Receiver Dish | item | `core.item.recieverDish.id` (6155) | Required for the transmitter and receiver. Spelling "recieverDish" is the code name; shown name is "Receiver Dish". |
| Blaze Receiver Dish | item | `core.item.blazeRecieverDish.id` (6156) | Needed for the jammer recipe path through the RedPower block. |

- Item textures: all seven come from one 256x256 sheet (see section 9), cells 0 to 6 in the top row, one icon each, in the order above.
- Sub-item order on the sheet is the same order as the list above.
- Stack size: 64 (the mod sets no max stack size; the item base default). Durability: none (no damage is written).
- Hardness, mining tool, harvest level: not applicable (plain items, nothing set).
- Creative tab: none set by the mod (verified: no tab call in the core source). Port decision: put all seven in one wireless tab.
- Server-side debug/death key: the death message for a bolt kill is "%1$s was hit by REther Lightning." (damage type "bolt").

### 1.2 RedPower logic blocks (one block id, three subtypes)

- One block class (BlockLogic-style, RedPower logic base), id from config `rpwireless.block.id`, default = first free block id from 240 upward.
- Item class: the logic item (subtype-aware placement, see 5.1).
- Three tile entities: "Wireless Transmitter", "Wireless Receiver", "Wireless Jammer".
- Item subtype keys and item names (as registered):
  - Receiver: subtype key 0, item name `rprecv`, shown name "Wireless Receiver".
  - Transmitter: subtype key 256 (tile slot 1), item name `rptran`, shown name "Wireless Transmitter".
  - Jammer: subtype key 512 (tile slot 2), item name `rpjamm`, shown name "Wireless Jammer".
  - Note the odd keys: the item keys are 0, 256 and 512 while the tile slots are 0, 1, 2. Port with three plain blocks or three item variants; do not copy the key scheme.
- Stack size: 64 (no max stack size set in the wireless or RedPower logic sources read). Durability: none. Hardness and mining tool: not set in the sources read (the RedPower logic base is not in the wireless folders); port decision: stone-class hardness, pickaxe-mined.
- Block registration (verified): one block class with the item class `ItemWirelessTile`, registered as "rpwireless"; default block id = first free id from 240 (config `rpwireless.block.id`).
- Breaking a logic tile: the tile removes itself from the frequency map (see 4.7) and drops the item of its own subtype.
- Only one owner name is stored per tile (the player who placed it), saved with the tile (see 3.8).

### 1.3 Shape (RedPower logic tiles)

Common parts for all three tiles, in pixels, before rotation:

- **Wafer (base plate):** a full 16 x 2 x 16 px slab (1 x 0.125 x 1 block), sitting on the placed face. Its texture is the top-left 1/16th cell region of the tile sheet selected per tile (see 9).
- **Stand (post):** a four-sided post 2 px wide (0.125 block) and 10 px tall (0.625 block), placed 5 px off the centre along the local x axis (offset 0.3125). It tapers to a tip with a small cap at 0.525 height (0.0 horizontal). Texture: the same wafer sheet, a torch-like cell.
- **Pearl ("the REther pearl" on top):** an icosahedron (20-face sphere) that floats above the wafer. Its scale and position differ per tile (see below). Its faces are coloured by the frequency colour.
- **Dish (transmitter and receiver):** the dish is a 3-ring parabolic bowl built from 18 points on a shell, plus two 4-vertex posts at x 0.25 to 0.375, y 0.125 to 0.563 (blocks). Dish texture: a sub-region of the sheet (1/16 cell, 2 px steps).
- Rotation: the whole tile turns with its placement. Front = the face the tile is placed to face; spin = which way it points (4 values per face, 24 orientations total).

Per tile:

| Tile | Pearl centre (blocks, local) | Pearl scale (icosahedron) | Pearl idle motion | Focal point (bolt origin) |
|---|---|---|---|---|
| Transmitter | x 0.3125, y 0.74 | 0.06 | vertical bob, amplitude 0.04, speed 7 | x 0.3125, y 0.24 |
| Receiver | x 0.08, y 0.755 (rotated 45 deg about the vertical) | 0.04 | vertical bob, amplitude 0.02, speed 7 | x 0.0755, y 0.255 |
| Jammer | x 0.3125, y 0.74 | 0.06 | vertical bob, amplitude 0.02, speed 7 | x 0.3125, y 0.24 |

- Transmitter and receiver: the dish stands on the wafer with the bowl facing the front face; its pearl spins about its vertical axis. The jammer has no dish.
- Pearl spin: the spin rate depends on the frequency, speed = 0.02 + (freq - 1) x (2.96 / 4999) turns per second (linear from 0.02 at freq 1 to 2.98 at freq 5000). Freq 0 uses the same formula with freq 0 (**unverified** what 0 displays; treat as the slowest). A powered or jammed-off pearl stops spinning and holds its angle.
- Jammer pearl: spin is random. Every 100 ticks on average it picks a new speed between 1 and 5000 (same formula). While the jammer is powered (its redstone input is on) it does not spin.
- Pearl light (brightness 0 to 1): base light of the block, then
  - transmitter: x0.5 + 0.5 when on and not jammed and freq != 0; otherwise x0.25 + 0.25 (dim).
  - receiver: same rule as the transmitter.
  - jammer: half-bright (x0.5 + 0.5) when unpowered; x0.75 of base light when powered.
- Colour: the pearl and the bolt colour are the frequency colour (section 3.4). Freq with no colour uses white-grey.

Placement and turning:

- A logic tile is placed on the clicked face. Placement sets the front to the face the player is facing (RedPower standard for logic blocks); tiles are placed on a face of a neighbour block, and the placed tile's owner is the placing player's name.
- Turning: with a RedPower screwdriver held, right-click does nothing except swallow the click (no GUI). With the RedPower Control mod present and the player sneaking with a screwdriver, the tile is rotated the Control way (optional integration; port may skip).
- The GUI opens only when the player right-clicks the **front** face (the face the dish points out of). Right-click on any other face does nothing (click not consumed).
- The item-wireless frequency tool (section 1.1 and 3.6) does not open on the logic block.

### 1.4 Colour dye items

- The colour setters are fifteen RedPower "lumar" dye items (lumar metadata 14 down to 0). Index 0 = red, 1 = green, 2 = brown, 3 = blue, 4 = purple, 5 = cyan, 6 = light gray, 7 = gray, 8 = pink, 9 = lime, 10 = yellow, 11 = light blue, 12 = magenta, 13 = orange, 14 = "no colour" (clear). The list must have exactly 15 entries or loading fails (fatal error "Not 15 colours in setter!").
- Colour RGB (hex) per index 0..13: red b3312c, green 336600, brown 51301a, blue 253192, purple 7b2fbe, cyan 287697, light gray 848484, gray 434343, pink d88198, lime 41cd34, yellow decf2a, light blue 6689d3, magenta c354cd, orange eb8844.
- Colour names (lowercase local key): red, green, brown, blue, purple, cyan, silver, gray, pink, lime, yellow, lightBlue, magenta, orange. Display names: Red, Green, Brown, Blue, Purple, Cyan, Light Gray, Gray, Pink, Lime, Yellow, Light Blue, Magenta, Orange.
- Without RedPower lumar, the colour dye slot is absent; colour setting is unavailable (the whole list is empty).

---

## 2. Recipes

Vanilla items below are named by the ingredient that the code uses. Where the exact vanilla type could not be confirmed, it is marked **inferred**.

| # | Result (count) | Grid (rows) | Ingredients |
|---|---|---|---|
| R1 | Obsidian Stick (2) | `O` / `O` (shaped, 1 wide, 2 tall) | O = obsidian block (verified: the vanilla obsidian block field) |
| R2 | Wireless Transceiver (1) | `r` / `o` (1 wide, 2 tall) | r = REther Pearl, o = any "obsidianRod" (Obsidian Stick) |
| R3 | Stone Bowl (1) | `S S` / ` S ` | S = a vanilla stone-class block (verified field; exact block is cobblestone-family, not confirmed by name) |
| R4 | REther Pearl (1) | `r g r` / `g p g` / `r g r` | r = redstone dust, g = glowstone dust, p = ender pearl (verified: the vanilla item fields for these three; names by field identity) |
| R5 | REther Pearl (1) | `g r g` / `r p r` / `g r g` | same ingredients as R4, with g and r swapped |
| R6 | Blaze Transceiver (1) | `r` / `b` | r = REther Pearl, b = blaze powder (verified) |
| R7 | Receiver Dish (1) | `t` / `b` | t = Wireless Transceiver, b = Stone Bowl |
| R8 | Blaze Receiver Dish (1) | `t` / `b` | t = Blaze Transceiver, b = Stone Bowl |
| R9 | Wireless Receiver (1, subtype 0) | `d` / `s` / `f w w` (3 rows, top-left column plus the bottom row) | d = Receiver Dish, s = obsidianRod, f = RedPower wafer, w = RedPower wire (verified) |
| R10 | Wireless Transmitter (1, subtype 256) | `t` / `s` / `f w w` | t = Wireless Transceiver, s = obsidianRod, f = wafer, w = wire (verified) |
| R11 | Wireless Jammer (1, subtype 512) | `p` / `s` / `f w w` | p = Blaze Transceiver, s = blaze powder (verified), f = wafer, w = wire |

Layout notes for R9 to R11: the grids are 3 rows by 3 columns with only the left column and the bottom row used. Port them as the same pattern and the same 1-row-wide top ingredient in the top-left cell, the obsidian rod below it, and the wafer and two wires along the bottom.

Note: R2, R6 and R9 to R11 use an obsidian rod ingredient that matches any "obsidianRod" entry, so an alternative source of rods works.

---

## 3. Frequency system

### 3.1 Numbers

- Frequencies run **1 to 5000**. Frequency 0 means "no frequency": a tile on freq 0 transmits nothing and a receiver on freq 0 is off.
- Frequencies are per dimension for the signal (see 4.8); names, colours and ownership are global.
- Freq field in the GUI: at most 4 digits, digits only. A "set" is allowed only when the typed value parses and is 0 to 5000.
- Public range: 1 to P. Shared range: P+1 to S. Private range: S+1 to 5000. P and S are saved in the general save data under "PublicFrequencies" and "SharedFrequencies". Defaults (verified, server load): P = 1000, S = 5000 (so by default there is no private range).
- Private quota per player: "PrivateFrequencies" in the general save data. Default (verified): 50 private frequencies per player. The quota is checked when a player claims a private freq (count of freqs they own must be below the quota).

### 3.2 Who may broadcast on a frequency

Rule (applied in order):

1. Freq 0 is always allowed (it simply means off).
2. Freq outside 1 to 5000 is never allowed.
3. Freq in public range is allowed to everybody.
4. If the player has that freq jammed for themselves (section 3.7), it is refused.
5. If the freq is owned by someone (any freq above P that has an owner, whatever range it sits in), only the owner may use it (owner name matched ignoring case).
6. Otherwise (shared, or unowned above P) it is allowed.

### 3.3 Names

- Each freq may have a name, up to 20 characters. Names are unique: a name already used on another freq cannot be set again (the GUI refuses).
- The name list in the GUI shows only names of frequencies the player can broadcast on (rule 3.2), sorted alphabetically, filtered by a typed prefix (case-insensitive).
- Setting a name on a freq from the GUI: type the name, press "Set Name". "Remove" clears the name of the selected freq.
- When a name is picked from the list, the freq field fills with that freq.

### 3.4 Colours

- Each freq may have one colour (index 0 to 13, or none). Changing colour: pick the colour dye from the dye slot (see GUI), press "Phase Shift". The button is enabled only when a colour is selected, the freq is not 0, and the chosen colour differs from the freq's current colour.
- Colour "none" is index 14 in the dye slot and maps to "no colour" for the freq.
- Dye is consumed from the slot per change (one item per "Phase Shift" press).

### 3.5 Ownership and private frequencies

- A private freq is owned by a player name; ownership is stored per freq (name). Owner list is synced to clients.
- A player's private count is limited to the server's private quota (3.1).
- Changing P or S clears ownership of any private freq that falls into the public or beyond-shared range.
- Owners are set and cleared with the `freq private` command (section 3.9). The shared-range setter that would clear owners on a P/S change was not traced (remaining gap).

### 3.6 Frequency tools (items)

- Wireless Transceiver and Blaze Transceiver also open the frequency GUI when used: **sneak + right-click in air or on a block** opens the GUI in "item mode". Without sneaking nothing happens.
- Item mode edits the frequency stored on the stack (not a tile). The freq is stored on the stack's data and is shown in the GUI from it.
- Changing the freq on an item is a server action; the client sends the new value and the server writes it into the stack in the player's inventory slot.
- The first GUI screen for an item is the same as for a tile (3.6, GUI section 6).

### 3.7 Jamming on players (per-player freq jam)

- Each player has a 5000-entry jammed set (one flag per freq, 1 to 5000). A jammed freq is refused for that player (3.2 rule 4). Jam and open set this per player.
- The server keeps the set per username and saves it (see 3.8). Ranges can be set in one step (first to last, on or off).
- The jammed set is re-sent to the client when the player logs in, changes dimension or respawns.
- When the shared range is moved, jam ranges that ran to "shared end + 1 .. 5000" are moved to the new end (automatic re-range).

### 3.8 Saved data

- Save folder per dimension: the ether store (frequency sectors and transmitter/receiver node lists) and a dimension hash file.
- Freq map file layout: sectors of 64 bytes holding 5 nodes (small) and 256 bytes holding 21 nodes (large). Large sector offset 32767. Maximum 5 nodes per small sector.
- Cleanup of unused sectors runs at most every 300000 ms (5 minutes).
- General properties (save): "PublicFrequencies", "SharedFrequencies", "PrivateFrequencies", plus per-frequency name, colour, owner. Frequency names and colours are in a separate frequency properties store.
- Player jammed sets: stored by username.
- Config file: `WirelessRedstone.cfg` in the game config folder. Keys and defaults:
  - `core.jammer.range` = 10 (blocks, in the jammer's sphere)
  - `core.jammer.timeout` = 60 (seconds; applies to blocks and players)
  - `core.jammer.entitydelay` = 5 (seconds, first jam of an entity)
  - `core.jammer.entityretry` = 10 (seconds, re-jam an entity)
  - `core.jammer.blockdelay` = 10 (seconds, first jam of a block)
  - `core.boltEffect.damage.entity` = 5 (half-hearts)
  - `core.boltEffect.damage.player` = 3 (half-hearts)
  - `AdvancedGui` = false (client: large GUI on or off)
  - `core` item ids and `rpwireless.block.id` (above)

### 3.9 Commands: `/freq`

- Name: `freq`. OP only, for the whole command (verified: no per-sub-command rule). Minimum 1 argument. Plain players get nothing.
- Sub-commands (verified): `scan`, `jam`, `open`, `get`, `set`, `private`, plus `help`. `help <sub>` prints that sub's usage; `help` alone lists the sub-commands. Unknown sub-command: "No such parameter."
- `set public <n>`: n in 1..5000 (else "Invalid Frequency."); sets P. Ops get a chat line.
- `set shared <n>`: n in 1..5000 (else "Invalid Frequency."); sets S. The command does not refuse n below P (the setter's handling not traced).
- `set private <n>`: n in 0..5000 (else "Invalid Quantity."); sets the private quota for every player. Ops get a chat line.
- `get public` (prints 1..P), `get shared` (prints P+1..S or "There are no shared frequencies."), `get private` (prints the quota). Any other word: "Invalid param".
- `jam [player] <range|all|default>` and `open [player] <range|all|default>`: `open` is the same code with the opposite flag. Without a player name the target is the issuer (a single argument with an unknown issuer gives "No such Player."). `all` = 1..5000. `default` = S+1..5000 (the private range). Range is `n` or `a-b`. The range is clipped so it never covers public freqs (if the whole range is public: "You can't jam someone from public frequencies."). Valid only if 1 <= start <= end <= 5000, else "Invalid Frequency Range.". Result is sent to ops and to the target player: "jammed from frequency(ies) a-b." or "granted frequency(ies) a-b." (open = granted).
- `scan [player]`: lists the ranges the player can broadcast on (public is excluded, so the list is only above P). Without any owned or shared range: "<name> can only broadcast on public frequencies."
- `private`: `private <name|all>` lists freqs owned by that name (or "There are no private frequencies."); `private <name> <freq>` sets the owner; `private <freq>` shows the owner; `private clear <freq|name|all>` removes ownership (freq must be above P; "is public anyway." / "isn't private." messages).
- `help` with a sub-command name prints its usage; `help` alone lists sub-commands.
- Frequency ranges are typed as `n` or `a-b` (both ends inclusive). Anything else is invalid (returns -1,-1).
- Errors: "Invalid number of parameters.", "Invalid Value.", "Invalid Frequency.", "Invalid Quantity.", "Invalid param", "No such parameter.", "No such Player.", "Invalid Frequency Range.".

### 3.10 Multiple transmitters on one frequency

- A freq is **on** when at least one transmitter on that freq (in that dimension) is powered and not jammed. The state is "active count > 0" (OR logic). Each transmitter keeps its own on/off record, so removing one of several keeps the freq on while others remain powered.
- Receivers on that freq are told "on" or "off" when the count changes from or to zero.

---

## 4. Transmitter, receiver and jammer behaviour

### 4.1 Transmitter: turning a freq on

- Input: the redstone input on the **rear face** (the face opposite the front, i.e. relative side 2 from the facing). Any redstone power (>0) on that face turns the transmitter on; zero turns it off. Strength is not measured beyond >0 (**unverified** if weak vs strong matters; the code treats any power as on).
- Turning on: sets the freq's transmitter record on, updates the freq's on-count, and refreshes all receivers on that freq at once (4.3). Turning off reverses this.
- Delay: none beyond the tick the input changes. Updates are immediate on the server.
- If the transmitter is jammed, it cannot be turned on (4.5).
- Changing its freq while on: the old record is removed and the new one is added with the current on state.

### 4.2 Transmitter output

- The transmitter emits no redstone power itself (its power mask is always 0). It only sends the freq state to the ether.
- Its pearl spins while on and stops when off or jammed (spin offset becomes negative, holding the angle). The spin resumes from where it stopped.

### 4.3 Receiver: giving power

- Each receiver sits on a freq and is refreshed when that freq's state changes.
- When active, it outputs redstone power **only from its rear face** (verified: the powering mask is set on the rear connection only, for side 0 of the tile; all other sides give 0). Inactive, it outputs nothing. Strength: the RedPower powering mask is the full output on that face; no weak-only output is written, so port as strong power on the rear face only. Weak on the other sides: none.
- Delay: none in code. Port: update immediately on the freq change, same tick.
- Freq 0 forces the receiver inactive.
- Jammed receiver: forced inactive (4.5).
- Load delay after chunk load: 6 ticks for a newly placed receiver, 1 tick for one reloaded from save (4.7).

### 4.4 Several receivers, one freq

- Any number of receivers may be on one freq; each is updated on the same change.

### 4.5 Jammer: what it does

- A jammer is on or off from its own rear-face redstone input: powered = not jamming (it removes itself from the ether), unpowered = jamming (it adds itself).
- Jamming range: sphere of radius `core.jammer.range` (10 blocks) around the jammer, measured from the jammer's bolt origin point (3.4 focal point).
- Blocks (verified): a random sweep every 600 ticks (30 s) takes every transmitter and receiver on every frequency 1..5000 that lies within `core.jammer.range` (10 blocks) of a jammer (distance measured from the jammer's bolt origin). A node first found in range is given a random delay of 0 to `core.jammer.blockdelay` (0 to 10 s) before it is jammed. A jammed node is removed from its frequency (it stops broadcasting and receiving), and it stays jammed for 60 s plus or minus 20 s (random, 40 to 80 s). Jam rolls are per node, with the timeout re-rolled on each jam. A node that leaves range is released on the next sweep.
- Jam on a block: the transmitter or receiver gets the jammed flag: its output and state turn off (4.2, 4.3), its pearl stops, and a flicker runs (the pearl light flickers for a few ticks after the change). Each jam or un-jam starts a short flicker (about 8 steps of 3 ticks).
- Each block jam fires a **bolt** (section 7) from the jammer's focal point to the target's focal point.
- A random sweep runs every 600 ticks (30 s), jamming all nodes in range of every jammer. A jammed block that stops being in range of a jammer is un-jammed the next sweep.
- Entities and players (verified): every 10 ticks each jammer checks a 20 x 20 x 20 box around itself for living entities. Each entity not already in the jammed state gets a random start delay of 0 to `core.jammer.entitydelay` (0 to 5 s), then is jammed: the jam state lasts 60 s plus or minus 20 s, and is refreshed every `core.jammer.entityretry` (10 s) while the entity stays in range. Players are jammed the same way (players are not exempt). The "player-jammed" flag (below) is true while the entity jam state is active for that player; the jammer's sweep skips players whose flag is already true. Entity jam fires a bolt from the jammer to the entity (7.1). Entities that leave range or die are released.
- Player-jammed flag (verified): a server-to-client packet (the "jam player" packet) sends true or false to the player. True means the entity jam state is active on that player. It does not change frequency access: frequency access is only the per-player set (3.7), so being entity-jammed does not by itself stop broadcasting.
- Jammer does not interact with frequency ownership or names.

### 4.6 Jammer and other jammers

- Jammers do not stack: a node is jammed by the closest jammer (the nearest jammer in the same dimension). Removing the nearest jammer falls back to the next nearest.

### 4.7 Chunk loading and unloading

- A logic tile adds itself to the ether when it is loaded (its ether load happens after a delay in ticks, which then calls its add routine):
  - Transmitter: 4 ticks if newly created, else 1.
  - Receiver: 6 ticks if newly created, else 1.
  - Jammer: 2 ticks.
- On chunk unload, a tile removes itself from the ether (transmitter off, receiver off, jammer removed). Its state is kept in the save for the reload.
- A tile's frequency state (on/off per transmitter node) is saved in the frequency sectors and restored on load.
- Jammed state of a node: stored with the node; resumes its timeout on reload.

### 4.8 Dimensions

- Each dimension has its own ether (node lists, jammer set, jammed nodes, active transmitter counts). Signals do not cross dimensions.
- Frequency names, colours and ownership are global (shared by all dimensions).
- Player jam sets are global (shared by all dimensions).

### 4.9 Server events

- Player login, respawn, dimension change and logout re-send frequency info and owner lists to the player.
- World load, unload and save drive the ether load and unload; the server ticks the ether each world tick.

---

## 5. Placing and removing logic tiles

### 5.1 Placement

- Placing a logic tile from the item places the tile on the clicked face of the neighbour block. The new tile records the placing player's name as its owner.
- Freq on a new tile: 0 (no frequency). Set one through the GUI.
- Breaking a tile: removes it from the ether (transmitter off, receiver off, jammer removed) and drops its item. Its frequency is not stored on the item (**unverified** whether the frequency survives a break; the code writes the freq to the tile save only; port: keep freq on the dropped item? choose: drop without freq, and document).

---

## 6. GUIs

Both GUIs share one screen class. Clicks open the GUI in tile mode (tile is the target) or item mode (item in the player's inventory slot is the target). Frequencies in item mode are written to the stack.

### 6.1 Frame

- Small GUI texture: 256 x 256 file, drawn panel 176 x 166 px at texture origin (0,0), centred on screen (origin at screen centre minus 88 px and 83 px).
- Large GUI texture: 256 x 256 file, drawn panel 237 x 190 px at texture origin (0,0), centred (origin at centre minus 118 px and 106 px).
- Panel look: a plain light-gray rounded panel with a dark edge (both files are visually the same style; the large one is wider and taller).

### 6.2 Small GUI (default, `AdvancedGui` = false)

Coordinates are offsets from the screen centre (x right, y down), size w x h, in px:

| Control | Offset (x, y) | Size | Label / action |
|---|---|---|---|
| Close "x" | +69, -77 | 14 x 15 | closes |
| Increment +1 | +13, -50 | 20 x 20 | freq + 1 |
| Decrement -1 | -33, -50 | 20 x 20 | freq - 1 |
| +10 | +35, -50 | 20 x 20 | freq + 10 |
| -10 | -55, -50 | 20 x 20 | freq - 10 |
| +100 | +57, -50 | 26 x 20 | freq + 100 |
| -100 | -83, -50 | 26 x 20 | freq - 100 |
| +1000 | +39, -28 | 32 x 20 | freq + 1000 |
| -1000 | -70, -28 | 32 x 20 | freq - 1000 |
| Advanced | -27, -15 | 54 x 16 | switch to large GUI |

- The current freq is shown on the panel (its number display is drawn by the screen).
- Small GUI has **no** text field, **no** name list, **no** colour slot. Freq changes apply immediately when a button is pressed (the arrows change the value and apply it; the apply rule is the same as in the large GUI, 6.3).
- Ranges: clamp to 0 to 5000 (**unverified** clamp behaviour; the large GUI rejects out-of-range set).

### 6.3 Large GUI (`AdvancedGui` = true)

Offsets from screen centre (x right, y down), size in px:

| Control | Offset (x, y) | Size | Label / action |
|---|---|---|---|
| Close "x" | +100, -101 | 14 x 15 | closes; switches back to small via its shorter button |
| +1 | +17, -85 | 20 x 20 | freq + 1 |
| -1 | -37, -85 | 20 x 20 | freq - 1 |
| +10 | +40, -85 | 20 x 20 | freq + 10 |
| -10 | -60, -85 | 20 x 20 | freq - 10 |
| +100 | +62, -85 | 26 x 20 | freq + 100 |
| -100 | -89, -85 | 26 x 20 | freq - 100 |
| +1000 | +56, -63 | 32 x 20 | freq + 1000 |
| -1000 | -89, -63 | 32 x 20 | freq - 1000 |
| Simple | +63, +62 | 50 x 16 | switch to small GUI |
| set (freq) | +25, -60 | 26 x 20 | apply typed freq |
| Set Name | +53, -22 | 50 x 20 | apply typed name (replaced by "Remove" when the name is set) |
| Remove | +53, -22 | 50 x 20 | clear name of the selected freq |
| Phase Shift (colour) | +53, +35 | 61 x 20 | apply selected colour |
| Prev colour arrow | +64, +17 | 12 x 12 | previous colour slot |
| Next colour arrow | +90, +17 | 12 x 12 | next colour slot |
| Freq text field | -20, -59 | 40 x 18 | digits only, max 4 characters, Enter = "set" |
| Name text field | -100, -20 | 150 x 16 | any text, max 20 characters, Enter = "Set Name" |
| Name list (scroll) | -100, -1 | list area (name rows) | click a name to select, double action picks it into the freq field |
| Dye slot | +75, +15 | one item slot | only one item (a colour dye); shows the item, cycles with the arrows |

- The name text field starts with the text "Initial" (see oddities).
- The "set" button is enabled only when the freq field parses to 0 to 5000.
- The "Phase Shift" button is enabled when the dye slot has a colour (not "none"), the freq is not 0, and the colour differs from the freq's current colour.
- Name text field: the "Set Name" button is enabled only when the name is not used by another freq.
- Keyboard: typing goes to the focused field (freq or name). Enter presses the field's attached button. Tab moves focus to the next field (the code has a "select next field" routine; the exact key is **unverified**, port: Tab).
- The name list filters by the name text (prefix, case-insensitive).
- Arrow keys step the name list selection (**unverified**: port: up/down move the selection).

### 6.4 Synced data

- Client to server packets: set tile freq (position, freq); set item freq (slot, freq); decrement the dye slot; set frequency info (freq, name, colour id); set frequency owner (freq, owner name).
- Server to client packets: frequency info list, frequency owner list, last frequency info update, public/shared range update, jam-range update, set one slot's stack, wireless bolt spawn, jam-player flag.
- The GUI reads the tile's freq and the freq's name and colour from the client copy of the ether. Changes are sent to the server, which applies and re-broadcasts.

---

## 7. Ether bolts (lightning entities)

### 7.1 What a bolt is

- A bolt is a temporary entity created by the jammer each time it jams a block (the bolt origin is the jammer's focal point; the target is the block's focal point, 3.4). It is also created when an entity is jammed (target is the entity's position vector), so entity jams show a bolt too (verified).
- Bolts are created only when the jammer is powered off (unpowered jammer, the jam state). Bolts are made on the server and sent to clients.
- Shape: a jagged lightning line made of segments. It starts as one straight segment and is split by a set of fractal passes (7 passes with length-scaled offsets and split chances 0.7, 0.5, 0.5, 0.5 and 0 for the last three; splitting angles 45, 50, 55, 60 deg for the first four). Offset amount for pass one is one-third of the bolt length; later passes use 1/4, 1/15, 1/30, 1/60, 1/100 and 1/400 of the length.
- Bolt speed and life (verified): age starts at -(length x 3) ticks (the bolt travels; 3 ticks per block), the jam applies when age reaches 0, then the bolt lives `particleMaxAge` ticks after that, where particleMaxAge = 20 + random(0..19) - 10, i.e. 10 to 29 ticks, and is then removed. Total life = 3 ticks per block of length + 10 to 29 ticks.
- A bolt that is blocked by blocks is cut short: segments past the blocking point are removed (resistance accumulates on rays through solid blocks). If the path does not reach the target, the target is not jammed (it is un-jammed instead).
- The jam fires once, at age 0 (when the bolt "hits").

### 7.2 Look

- Rendered as two glowing layers of lightning: a glowstone-tinted layer and a redstone-tinted layer (the two textures are `lightning_glowstone.png` and `lightning_redstone.png` under the core texture folder; **not in the decompiled folder**, so the look must be redrawn). Both layers use additive blending and full-bright light, depth write off.
- No sound is tied to the bolt (verified: no sound call in either folder).

### 7.3 Damage

- Damage (verified): each tick a bolt is alive, every entity whose bounding box contains an endpoint of one of the bolt's segments takes damage: 5 half-hearts (2.5 hearts) for a mob, 3 half-hearts (1.5 hearts) for a player (config keys in 3.8). Every such hit also sets that entity's entity-jam state (so it re-jams on the bolt's life).
- A player or mob can be hit more than once if knocked into another bolt.
- Death message: "%1$s was hit by REther Lightning." (damage type "bolt", registered as a damage source named "bolt").
- Bolt damage applies only to entities whose bounding box holds a segment endpoint during the bolt's life.

### 7.4 Entities in the world

- The bolt is a non-saved world entity. It is not stored with the chunk. On reload no bolt remains.

---

## 8. Sounds and particles

- No sound events (verified: no sound call in the core or RedPower folders). Treat "no sound" as the rule.
- No particle emitters (verified: no particle spawn call in the core folder; the RedPower folder has none either). The only visible effects are the bolts (7), the pearl spin and bob (3.4), and the flicker on jam/unjam (4.5).

---

## 9. Textures

The texture files used by the code, as they sit in the jar. Sprite sheets are 256 x 256 px, and the cell size on the item sheet is 16 px (16 cells per row).

| File (in jar) | Size | What the used sprites show |
|---|---|---|
| `codechicken/wirelessredstone/core/wireless1.png` | 256 x 256 | Top row, cells 0 to 6 (x 0 to 112, y 0 to 16): a stick (cell 0), a stone bowl (cell 1), a glowing pearl (cell 2), a small aerial/transceiver (cell 3), a blaze-tinted transceiver (cell 4), a dish (cell 5), a blaze dish (cell 6). Rest of the sheet is a placeholder checker pattern (unused cells). |
| `codechicken/wirelessredstone/redpower/wireless1.png` | 256 x 256 | Top-left cells only (x 0 to 48, y 0 to 16): a plain grey wafer (cell 0), a thin post (cell 1), a post with a cap (cell 2). Rest of the sheet is the same placeholder checker pattern. Wafer, stand and dish use sub-cells of these. |
| `codechicken/wirelessredstone/core/guiWirelessLarge.png` | 256 x 256 | Large GUI panel: a plain light-grey rounded panel with a dark edge, drawn at 237 x 190 px in the top-left corner; rest empty. |
| `codechicken/wirelessredstone/core/guiWirelessSmall.png` | 256 x 256 | Small GUI panel: a plain light-grey rounded panel with a dark edge, drawn at 176 x 166 px in the top-left corner; rest empty. |
| `codechicken/wirelessredstone/core/lightning_glowstone.png` | not in folder | Bolt layer, glowstone-tinted (referenced, not supplied). |
| `codechicken/wirelessredstone/core/lightning_redstone.png` | not in folder | Bolt layer, redstone-tinted (referenced, not supplied). |

Notes on the table: the item sheet has seven used cells; the RedPower sheet has three used cells. The checker background in unused cells is the missing-texture pattern (magenta and cyan), so anything drawn from an unused cell shows that pattern.

---

## 10. Oddities and bugs (with recommendations)

1. **Subtype keys vs tile slots.** The logic item keys are 0, 256 and 512, while the tile slots are 0, 1 and 2. Recommendation: three separate block items (receiver, transmitter, jammer) or three item variants; never reuse the scheme.
2. **Hard-coded item ids.** Items use fixed ids 6150 to 6156, and the logic block uses the first free id from 240. Recommendation: use registry names only; no numeric ids.
3. **Missing lightning textures.** `lightning_glowstone.png` and `lightning_redstone.png` are referenced but not shipped in the decompiled folder. Recommendation: redraw the bolt.
4. **Frequency range of 5000 is hard-coded in many places** (loops, checks, GUI limit, command limits). Recommendation: one constant `FREQ_MAX = 5000` in the shared core, used everywhere.
5. **Frequency 0 means three things**: off, unset, and always-broadcastable. Recommendation: keep 0 as "off" and make it always refused for receivers and always allowed for transmitters; document it in the ticket.
6. **Name and range checks use string comparison.** The shared-range move compares a jam range string ("N-5000") to detect ranges that ran to the end. Recommendation: store ranges as numbers (start, end), not strings.
7. **Name box starts with "Initial".** The large GUI's name field is created with "Initial" as its text, so it reads as a value. Recommendation: start empty with a placeholder hint.
8. **Colour setter count is a fatal error.** Loading fails unless exactly 15 setters are registered. Recommendation: a fixed table of 15 entries in the port; no runtime check needed.
9. **Jammer scans are heavy.** Every 10 ticks each jammer checks a 20-block box; every tick the server walks all jammed nodes and entities. Recommendation: use a chunk-indexed set of jammers and nodes; check only on change or every N ticks.
10. **Jam state is not clearly saved.** Jammed nodes and entities are rebuilt from the sweep after reload. Recommendation: rebuild after reload (matches the original), and document it.
11. **Player jam rule (resolved).** Players are entity-jammed like mobs (bolt, bolt damage at 3 half-hearts, jam state). The "player-jammed" flag is only the active entity-jam state, sent to the client; the sweep skips a player whose flag is already true. Frequency access is separate, from the per-player set (3.7). Recommendation: port exactly this.
12. **Bolt damage config comment** says damage is in half-hearts, and that a player can be hit more than once. Recommendation: keep the two config keys and the stated units.
13. **Receiver and transmitter have no tick delay.** Power changes are instant on the server. Recommendation: keep instant, unless a delay is wanted for playability (record in the ticket).
14. **Transmitter and jammer pearl spin is random for jammers.** The jammer's spin speed changes at random (1 in 100 chance per tick). Recommendation: keep the random spin, but seed it from the tile position so saves are stable.
15. **Chat message for shared range** has a branch that is always true after a set (the "removed" message path can never fire). Recommendation: write the chat text from the final state in the port.
16. **`/freq` is OP-only as a whole.** There are no per-sub-command permissions. Recommendation: keep OP-only for set/private/jam; allow `get` and `scan` to normal players if the server owner wants (record as a QoL choice).
17. **Owner is stored on the tile, not on the freq, for logic tiles.** Recommendation: keep the owner on the tile only for display, and use the freq owner for all rules.
18. **Dye slot is a plain item slot**, not a filter slot. A non-colour item is refused, but the slot still shows it until removed. Recommendation: use a filter slot that only accepts the 15 colour setters.
19. **Remaining gaps (small).** Hardness and the RedPower logic base's own stack size and tab sit in the RedPower base mod, not in these folders (not read). The shared-range setter's handling of a value below P and its owner clearing were not traced. Everything else in the earlier list is now verified (defaults P=1000, S=5000, private quota 50; command set; stack 64; no tab; no sound or particle).
20. **Item-mode GUI and tile-mode GUI share one class.** Keep them separate in the port (one screen for tiles, one for items) so the item does not depend on a tile.

---

## Unclear after this pass (for the next slice)

- Closed in this pass: P/S/private-quota defaults (1000, 5000, 50); the `/freq` sub-commands and who may use them (OP only); the player-jammed flag; receiver output (rear face only, strong-style mask); jammer behaviour (range 10, block delay 0-10 s, timeout 60 s plus or minus 20 s, entity delay 0-5 s, entity jam including players); bolt life and damage; no sounds or particles; recipe ingredients.
- Still open: hardness and the RedPower logic base's stack size and tab (RedPower base not in these folders); the shared-range setter's handling of a value below P and owner clearing on a P/S change.


# Part B: Wireless Redstone CBE Addons: player-visible behaviour (part B)

Scope: what a player sees, holds, clicks and measures in the addon layer of Wireless Redstone CBE. Written from observed behaviour of the Minecraft 1.4.7 build (primary) with the 1.2.5 build used only where it differs (save and load handling). Core systems (frequency colours, the transmitter registry, jamming, the 14-colour table, bolts, rotation curves, the base item classes) live outside this addon and are named here only where the addon depends on them. Anything that depends on the core is marked CORE.

Units: blocks for distances (1 block = 16 pixels of a texture), ticks at 20 per second, angles in radians unless marked degrees. Colours are ARGB hex (AARRGGBB). Frequencies are integers 1 to 5000. Frequency 0 means "unset".

---

## 1. Items

All seven items share one frequency rule (section 3). None has a durability bar. Stacks merge only when the stored value (damage) matches, so two triangulators on different frequencies never stack.

| Internal key (config id key) | Shown name | Default id (config) | Stack | Durability | Creative tab | Texture source |
|---|---|---|---|---|---|---|
| triangulator (`addon.triangulator.id`) | "Wireless Triangulator" as GUI name; item name by section 3 rule with "Triangulator" | 6101 | 1 | none | not set by addon (CORE default) | triang sheet, own 16x16 texture per frequency |
| remote (`addon.remote.id`) | "Wireless Remote" as GUI name; item name by section 3 rule with "Remote" | 6102 | not set (default 64, merges by value) | none | not set by addon | addons sheet, generated icon |
| sniffer (`addon.sniffer.id`) | "Wireless Sniffer" | 6103 | not set (default) | none | not set by addon | addons sheet |
| wirelessMap (`addon.wirelessMap.id`) | "Wireless Map" | 6104 | not set (default) | none | not set by addon | addons sheet |
| tracker (`addon.tracker.id`) | "Wireless Tracker" as GUI name; item name by section 3 rule with "Wireless Tracker" | 6105 | not set (default) | none | not set by addon | CORE base (not in addon folder) |
| rep (`addon.rep.id`) | "REP" (or "Redstone Ether Pulse" if `addon.item.rep.useFullName` is true) | 6106 | 7 (UNVERIFIED: the addon calls the base item setter with 7; see Oddities) | none | not set by addon | addons sheet |
| private sniffer (`addon.private-sniffer.id`) | "Private Sniffer" | 6107 | 8 (UNVERIFIED, same caveat as REP) | none | not set by addon | addons sheet |

Tooltip: no lore lines. The only text is the item name. Frequency and state are shown only through the name.

Creative tab: the addon never sets one. Whatever the base item class defaults to applies. Port default: put all seven in the same tab as the other wireless items (the core's wireless tab).

---

## 2. Recipes (shaped, all output count 1 unless noted)

Letters: `t` = wireless transceiver (core), `B`/`S`/`O`/`p`/`i`/`r`/`s`/`d` as listed. Blank = empty slot. Grid is 3x3.

| Result | Grid (rows top to bottom) | Ingredient notes |
|---|---|---|
| Triangulator | ` i ` / `iti` / ` i ` | `i` = iron ingot (inferred), `t` = transceiver |
| Remote | `t` / `B` | 1 wide, 2 tall. `t` = transceiver, `B` = block (UNCONFIRMED name, see Unknowns) |
| Sniffer | `dtd` / `rBr` / `SSS` | `d` = receiver dish (core), `t` = transceiver, `r` = redstone dust (inferred), `B` = same block as Remote, `S` = block (UNCONFIRMED) |
| Wireless Map | `ppp` / `ptp` / `ppp` | `p` = paper (inferred), `t` = any triangulator (any frequency, damage wildcard). Triangulator is consumed, one map is made. |
| REP | ` Ot` / `OpO` / `tO ` | `O` = obsidian (inferred from tracker texture), `p` = core ender-style pearl ("rether pearl"), `t` = blaze transceiver (core). Result count 1. |
| Tracker | ` p ` / `OOO` / ` s ` | `p` = rether pearl (core), `O` = obsidian, `s` = stick (inferred) |
| Private Sniffer | `dtd` / `rBr` / `SSS` | `d` = blaze receiver dish (core), `t` = blaze transceiver (core), `r`, `B`, `S` as the Sniffer |

Note: the REP recipe declares a redstone letter and a glowstone-or-similar letter that the shape never uses. Those two are dead entries; port the shape only.

---

## 3. Frequency storage and naming (all items)

- Frequency lives in the item's damage value. The Remote uses the low 13 bits (mask 8191) for the frequency and bit 13 (value 8192) as its ON flag. The triangulator and the tracker use the whole damage value as the frequency.
- Valid frequency: 1 to 5000. Value 0 or above 5000 counts as "no frequency".
- A new item with no frequency is made by the crafting recipe with damage 0. Setting a frequency happens by using a wireless block with the remote (section 5). The other items get a frequency from the core's frequency-set path (CORE; the triangulator and tracker inherit it from the base class).
- Name rule (triangulator, remote): frequency 0 or above 5000 gives the bare name ("Triangulator", "Remote" with the GUI prefix). A frequency with a player-given name shows that name. A frequency with no name but a colour shows "<Colour name> Triangulator N" (or "<Colour name> Remote N"). A frequency with neither shows "Triangulator N" (or "Remote N"). The colour name comes from the core colour table.
- Name rule (tracker): 0 or above 5000 gives "Wireless Tracker". A named frequency shows its name. Otherwise "Wireless Tracker N". No colour form.
- Rule for the remote's GUI name: "Wireless Remote". Triangulator GUI name: "Wireless Triangulator". Tracker GUI name: "Wireless Tracker".

---

## 4. Click behaviour

Rows are the input; columns are what happens. "Use" = right-click.

| Input | Result |
|---|---|
| Use in air, not sneaking, item is triangulator | Nothing from the addon (base behaviour). |
| Use in air, not sneaking, remote with frequency 1 to 5000 and ON flag clear | Remote turns ON (section 5). |
| Use in air, not sneaking, remote with frequency 0 or ON flag set | Nothing. |
| Use in air, sneaking, remote or tracker | Nothing (base behaviour). |
| Use in air, sneaking, sniffer, private sniffer, wireless map, REP | Same as not sneaking (sneaking does not gate these). |
| Use on a block that is a wireless tile, not sneaking, remote with valid frequency, player may broadcast on that frequency | The tile's frequency is set to the remote's frequency. The click is consumed (returns success). The remote does not turn on. |
| Use on a block that is a wireless tile, remote frequency invalid or player cannot broadcast on it | Falls through to the remote's use-in-air action (remote may turn ON), then the block's normal right-click runs. |
| Use on any other block, not sneaking, remote with valid frequency | Same as air: remote turns ON. The block's normal right-click still runs (chest, lever, etc.). |
| Use on an entity | No addon behaviour. |
| Use in air, not sneaking, sniffer or private sniffer | Opens the sniffer GUI (section 8) on the client and registers the player as a sniffer on the server. |
| Use in air, not sneaking, wireless map | Map use: the server sends the map's centre and scale for that map id to this player once (section 7). |
| Use in air, not sneaking, tracker with frequency 0 | Nothing. The tracker is not consumed. |
| Use in air, not sneaking, tracker with frequency 1 to 5000 | One tracker is consumed (unless creative), the tracker entity is thrown (section 9). |
| Use in air, not sneaking, REP, no active REP | One REP consumed (unless creative), a REP entity is thrown (section 10). |
| Use in air, not sneaking, REP, an active REP exists | Detonates the active REP (section 10). Not consumed. |
| Drop an active remote (ON flag set) | Refused: the remote cannot be dropped while ON. |

---

## 5. Remote

- Turning on: a server action when the player uses the remote (not sneaking, frequency valid, ON clear). The server creates a transmitter record for this player on the remote's frequency and sets bit 13 in the stack. It is refused if the player is jammed (CORE state).
- Turning off, two ways: (a) the player releases the button (client side, below) or (b) the stack is no longer held in the same slot, or it is held but the player's remote state no longer matches. When the item is seen in an inventory tick with ON set and not being held, the ON bit is cleared even if no server record exists.
- Holding it: a client hold check runs every client tick. The client holds a remote on only while the use button (right mouse, button index 1) is down. Remote stays on while the button is held and any open screen is either none or a screen that declares itself "remote-useable". The remote turns off when the button goes up or a non-remote-useable screen opens.
- Activation needs: the remote is the held item, the player is not sneaking, the player is not jammed, the button went down this tick, and the GUI tick counter is above 0 (the first tick after a GUI opens does not activate). A remote with the ON bit already set does not re-activate.
- Transmitting: while ON it is a transmitter on its frequency in the player's dimension. It follows the player (position = player's centre). Range: the addon imposes no range. Who receives is CORE (the core decides what hears a transmitter).
- Duration: as long as the button is held or until the item leaves the hand. No timeout.
- Redstone effect: while ON the frequency is "on" in the core, so receivers on that frequency see a signal (CORE behaviour). Receivers are the core's wireless receivers; the addon does not change their output.
- Consumption: none. The remote is never used up.
- Tooltip and name: section 3.

---

## 6. Triangulator

Purpose: shows the bearing to the transmitters on its frequency.

- States the client can be in (per tick, per held triangulator):
  - Not held or no triangulator "on": the needle holds its current angle and decays to rest (see spring below).
  - Held, on, server reports "no signal" (value -1): the needle goes to the fixed angle -1 radian (about -57.3 degrees, in the needle's own frame), not a spin. This is what it shows with no signal at all: a steady needle at -57.3 degrees, never random. Before the first server update the target is -1, so a new triangulator shows the same pose.
  - Held, on, server reports "source" (value -2): the player is the source (own remote on that frequency, or the player's own transmitting device is on that frequency), or the vector sums to zero. Then the needle picks a new uniform random target angle every tick and spins chaotically.
  - Held, on, server gives a bearing angle: the needle turns toward that angle.
- Spring: velocity += clamp(difference, -1, 1) x 0.1, then velocity x 0.8, then angle += velocity. Difference is the shortest signed difference wrapped to [-pi, pi). Steady-state top speed is 0.4 radians per tick (about 23 degrees).
- Server bearing (per server tick, per player, per frequency the player has a triangulator for):
  - Frequency not on (no active signal): -1.
  - Player is a source on that frequency: -2.
  - Otherwise sum over active transmitters on the frequency in the player's dimension, plus transmitting devices on the frequency in the player's dimension, each weighted by 1 / (squared distance) and multiplied by its position vector; if a device is the player itself, the result is -2. If the summed vector is zero, -2.
  - Angle = (player yaw + 180 degrees in radians) minus atan2(-x, z) of the summed vector.
  - Number of transmitters needed: one is enough to get a bearing. None gives "no signal" (-1) if the frequency is off, or -2 if the vector is zero.
  - Range: none in the addon. Any transmitter in the same dimension counts. Distance only sets the weight.
  - Refresh: every server tick, one packet per tracked frequency per player (no change check).
- Needle and texture: the triangulator's 16x16 icon is generated from the triang texture for each frequency colour. The needle is a 14-pixel pointer with a front palette and a side palette.
  - Front palette by pixel index 0 to 13: blue (FF0000FF) at 0, 8, 12, 13; red (FFFF0000) at 1 to 7 and 9 to 11.
  - Side palette: grey (FF808080) at 0 to 5, 7, 12, 13; dark grey (FF404040) at 6, 8, 9, 10, 11.
  - The icon index is the frequency's colour index shifted by one, so the same colour always gets the same icon.
- Keys the player sees: while a triangulator is held and on, the client asks the server to send bearings (one "required" packet on pick-up, one "not required" on drop). Holding two triangulators on two frequencies gives two needles from the same client loop.

---

## 7. Wireless Map

A map item (the vanilla map item with extra overlay) that also shows transmitters and devices on the map.

- Base map: 128x128 pixels. Map centre is pixel 64.
- Scale: the map's scale value s gives 2^s blocks per map pixel (s from the vanilla map). Map covers a square of 128 pixels, i.e. 64 x 2^s blocks in each direction from the centre.
- Overlay only draws when the player holds a wireless map and the client has centre and scale info for that map id (ClientMapInfo: centre x, centre z, scale, dimension). Map info is sent by the server once per player per map id (when the map is used).
- What is drawn:
  - Transmitters (active, "on") inside the map square whose frequency the player may broadcast on. Stored relative to the map's own centre.
  - Transmitting devices (remotes, trackers and the like) inside the map square on frequencies the player may broadcast on. Stored with absolute coordinates; the renderer subtracts the centre.
- Shape: each marker is a rotating square (four vertices). Rotation is per frequency and per render time (the core's rotation function, CORE). Half-diagonal 0.6 map pixels for the core pass; 0.75 for the halo pass.
- Colour: frequency colour from the core's colour table. No colour = red (FFFF0000). Core pass at full brightness (light 1.0), halo pass at 0.5 brightness (light 0.5). Both at alpha 1.0.
- Draw order: halo pass first (the larger square, dimmer), then the core pass.
- Blending: normal alpha blend. Texturing and depth are off during the overlay, restored after.
- Updating:
  - Each world tick the server recomputes node and device lists for every player holding a wireless map in the same dimension who is not jammed.
  - The server sends an update packet when nodes were added or removed, or when any device exists in the dimension and the previous device count was above zero. (Note the second clause: with any device in the dimension an update is sent every tick; see Oddities.)
  - Switching the held slot clears the client's node list. Dropping the map (not held) clears it too. A client "reset" packet (id 58) clears it on the server.
- Crafting: paper and a triangulator (any frequency) give one map (section 2).

---

## 8. Wireless Sniffer GUI (and Private Sniffer)

### 8.1 Layout (GUI-relative pixels, GUI size 256 x 200, centred on screen)

| Element | Position (x, y) | Size | Notes |
|---|---|---|---|
| Background | (0, 0) | 256 x 200 | texture `guiSniffer.png` |
| Title | centred horizontally, y = 10 | text | "Wireless Sniffer" (private shows the same title). Colour 404040. |
| Grid origin | (8, 24) | 240 x 150 | 40 columns x 25 rows |
| Cell pitch | 6 px horizontal, 6 px vertical | | |
| Cell | outer 6 x 6 (border colour), inner 4 x 4 at +1,+1 (state colour) | | |
| Range label | centred horizontally, y = 181 | text | "start - end", colour 404040 |
| Button "Prev" (id 1) | (38, 175) | 50 x 20 | |
| Button "Next" (id 0) | (168, 175) | 50 x 20 | |
| Tooltip | above mouse, 12 px up | | text white, background 0xC0000000, text at mouse + (2, -10) |

- Frequency under a cell: page x 1000 + 1 + row x 40 + column. Pages 0 to 4. Page 4 shows 4001 to 5000; cells beyond 5000 are not drawn.
- Paging: Next adds 1, Prev subtracts 1. Wraps: Next on page 4 goes to 0; Prev on page 0 goes to 4.
- Background does not pause the game. Tooltip text: frequency number, plus " name" if named.

### 8.2 Colours (ARGB)

Defaults in the config (section 12). Colour of a cell:
- Player is jammed, or cannot broadcast on the frequency: jammed colour FF707070 for the fill and FF505050 for the border.
- Otherwise fill = linear blend of off (FF700000) to on (FFFF0000) by brightness / 64. Border = the frequency's own colour (solid) if the frequency has a colour; else blend of border off (FF500000) to border on (FFEE0000) by brightness / 64.

Brightness:
- Set to 64 when the frequency becomes on (from the server update or from the full copy).
- Each client GUI tick with the frequency off: brightness = floor(brightness x 0.9). From 64 to 0 takes about 42 ticks (2.1 s).
- A frequency that is on stays at 64 on every tick.

### 8.3 Private Sniffer differences

- Fill when player owns a private frequency: blend private off (FF40A000) to private on (FF40F000) by brightness / 64. Border: blend private border off (FF209000) to private border on (FF20E000).
- Fill for a public frequency (at or below the last public frequency): the normal fill, then mixed 50 percent toward the jammed fill colour. Border: mixed 70 percent toward the jammed border colour.
- Tooltip texts: "Jammed N" (jammed or not broadcastable), "Owned N" (private and owned by this player), "Private N" (private, someone else's), "Public N" (at or below the last public frequency), "Shared N" (at or below the last shared frequency), otherwise just "N".
- Click on a cell: if the player may broadcast on it, the frequency is above the last public frequency and at or below the last shared frequency, the client sends a set-owner packet. Name is empty if the frequency is already private, else the player's name (so a click toggles ownership). Other cells: no action. Clicks on empty space: the default GUI click.

### 8.4 Sync and paging data

- On open: the client sends "open sniffer" (packet 50, true). The server registers the sniffer and sends the full bit copy: 5000 bits, bit i-1 = frequency i, sent as 625 bytes.
- During open: the server sends one update packet per frequency whose on-state changes (CORE decides what counts as a change). The client sets the bit and brightness 64.
- On close: "close sniffer" (packet 50, false). The server removes the registration.
- Paging is client only. Nothing is sent when the page changes.

---

## 9. Wireless Tracker

### 9.1 Item

- Use in air (not sneaking) with frequency 1 to 5000: consumes one (unless creative), plays the throw sound, spawns the tracker entity at the player's position with the player's look direction at speed 1.3 blocks per tick, registers it as a transmitter on its frequency, and sends the throw packet to clients.
- Frequency 0: does nothing.

### 9.2 Entity: size and body

- Hitbox 0.25 x 0.25 blocks. Not affected by a player's pickup unless it is "item" (section 9.5).
- Model (1 px = 1/16 block):
  - Two flat crossed plates at two heights: one 0.25 wide x 0.375 long (4 x 6 px), one 0.375 wide x 0.25 long (6 x 4 px), the second one flipped and lowered by 0.1875 (3 px).
  - Four vertical side rails, 0.0625 block high (1 px), at the plate edges.
  - A small icosahedron of radius 0.04 blocks (about 0.6 px) sitting 0.44 blocks above the base, orbiting. The orbit rises and falls by a sine wave of amplitude 0.02 blocks (about 0.3 px), period 7 (CORE rotation function for the spin).
  - Pearl colour: white (FFFFFFFF). Pearl scale 0.75 when frequency is 0, else 1.0.
  - Base texture: the obsidian tile from the terrain sheet (see Textures).
- Rendering offset: the whole model is drawn 0.2 blocks above the entity's position.

### 9.3 Physics (free flight and on ground)

- Gravity: vertical speed reduced by 0.05 blocks per tick each tick (applied as a y-offset in the body's movement).
- On ground: horizontal speed x 0.8 each tick.
- Bounce: horizontal collision reverses the axis speed with factor 1.0 (elastic) and nudges the position 0.1 blocks away from the wall. Vertical collision has no bounce.
- Ticks in flight: unlimited until it attaches, expires, or is killed.

### 9.4 Attaching to entities

- Tick condition: it can only attach when it is not "item" and its life counter is 0 or below. The counter starts at 2, so the first attach check is about 2 ticks after spawn.
- Search: every entity inside a cube of half-size 10 blocks around the tracker, with width at least 0.3 blocks (smaller entities such as dropped items are skipped).
- Hit test: the tracker's path from last tick to now is stepped in 0.05 block increments and checked against each entity's box, grown by 0.4 blocks in width and 0.2 blocks in height. First hit attaches.
- Attached point: stored as an offset relative to the entity's centre, pushed out to the entity's surface along the line from its centre. Rotation follows the entity's yaw (for players, the body's facing angle; for others, the entity's yaw). The tracker then follows the entity every tick at that offset.
- Player attachment: the player's name is stored. If the player logs out, the tracker is detached from the body but keeps the name and waits (CORE "logout" state, not transmitting while the player is away).
- Update rate to clients: positions sent to a player every 5 server ticks while free, every 100 ticks while attached. Only to players whose loaded chunks do not contain the tracker's chunk (see Oddities).

### 9.5 Detaching and the "item" form

- Detach when: the attached entity dies (with the player-name case above), the attached entity is in water, or a retracting sticky-piston moving piece sits exactly 2 blocks from the tracker's block along any of the six axes.
- Detach sets: attached off, counter to 5, random velocity components in [-0.5, 0.5) on each axis.
- Item form: when the tracker is in water it becomes "item": pickable, rests as a bobbing item, counter 1200. When the counter reaches 0 it stops being an item.
- Pick-up: when a player walks into an item-form tracker and their inventory can take a tracker of the same frequency, the tracker is added to the stack and removed from the world. Sound: pop.
- Bob and spin for the item form: vertical offset = sin((time + partial) / 10) x 0.1 blocks (period about 63 ticks), plus 0.2 blocks; yaw = (time + partial) / 20 rad, so one full turn per 125.7 ticks (about 2.86 degrees per tick).

### 9.6 Lifetime and damage

- Life counter: starts at 2 and drops by 1 each tick (except while the player-logout state holds). Entity removes itself when the counter is below -6000 and it is not attached. Attached trackers never expire.
- Not attached and expired: removed, no item drop (see Oddities).
- Damage: only two specific damage types have an effect and they kill it at once. Every other damage is ignored. (The type names are not in this addon folder; CORE.)

### 9.7 Sounds

- Throw: "random.bow", volume 0.5, pitch 0.4 / (random x 0.4 + 0.8).
- Pick-up: "random.pop", volume 0.2, pitch ((random - random) x 0.7 + 1) x 2.

---

## 10. REP (Redstone Ether Pulse, a thrown projectile)

### 10.1 Throw

- Use: consumes one REP (unless creative), spawns the projectile at the player's position with its own offset (x -= 0.16 cos(yaw), y -= 0.1, z -= 0.16 sin(yaw) in the body frame, with the eye height added), velocity from the look direction times 1.5 blocks per tick, with a Gaussian jitter of 0.0075 per component. Sound "random.bow", volume 0.5.
- Cooldown: 40 ticks (2 seconds) after a throw before the next throw. The cooldown runs on the server, per player.
- Only one active REP per player. A new throw is refused while one is active.

### 10.2 Flight

- Hitbox 0.25 x 0.25.
- Each tick: sweep from the old to the new position against blocks and living entities. Entities inside the path are checked with a box grown by 0.3 blocks. The shooter is ignored for the first 5 ticks in the air.
- Drag: velocity x 0.99 in air, x 0.8 in water (4 bubble particles per tick in water). Gravity: 0.03 blocks per tick per tick, applied to vertical speed.
- Facing: follows its velocity (yaw and pitch smoothed by 0.2).
- Stuck in ground: the code has a stuck branch with a 1200-tick timer, but a block hit always detonates first, so the branch is never reached (see Oddities).

### 10.3 Detonation

- Triggered by: a block hit, a living-entity hit, or a second use while active.
- Effects (server, all with a shared bolt budget that stops at about 50):
  1. Every living entity (players included) inside a cube of half-size 10 blocks and within 10 blocks of the REP: 2 bolts each, aimed at the entity (budget +2 each).
  2. Every transmitter (ITileWireless) in the core's jammer range from the REP: 1 bolt each (budget +1 each). The bolt's effect on the node (jamming) is CORE.
  3. 16 random bolts to points in a 20-block cube around the REP's position (budget +1 each).
- The REP is removed after detonation. Detonation does no direct damage in the addon.

### 10.4 Render

- Billboard sprite: the REP item icon from the addons sheet, drawn 1 x 1 blocks, scaled by 0.5 (so 0.5 blocks on screen), facing the camera. Texture cell is one 16-pixel cell of the addons sheet.

---

## 11. GUIs

| GUI | Opened by | Size | Controls | Keys |
|---|---|---|---|---|
| Wireless Sniffer | use of Sniffer | 256 x 200 | Prev, Next, 40 x 25 cell grid | Mouse only; game does not pause |
| Private Sniffer | use of Private Sniffer | 256 x 200 | same as Sniffer, plus click-to-toggle ownership | Mouse only |
| Remote | (no own GUI; remote uses the held-button rule) | n/a | n/a | Right-button hold |
| Triangulator | (no own GUI) | n/a | n/a | n/a |
| Tracker, REP, Map | (no GUI) | n/a | n/a | n/a |

---

## 12. Config keys and defaults (`addon` section)

Item ids:
- `addon.triangulator.id` = 6101
- `addon.remote.id` = 6102
- `addon.sniffer.id` = 6103
- `addon.wirelessMap.id` = 6104
- `addon.tracker.id` = 6105
- `addon.rep.id` = 6106
- `addon.private-sniffer.id` = 6107

Name switch:
- `addon.item.rep.useFullName` = false (true gives "Redstone Ether Pulse")

Sniffer colours (ARGB; written as hex with alpha FF):
- `addon.sniffer.gui.colour.on` = FFFF0000
- `addon.sniffer.gui.colour.off` = FF700000
- `addon.sniffer.gui.colour.jammed` = FF707070
- `addon.sniffer.gui.colour.private.on` = FF40F000
- `addon.sniffer.gui.colour.private.off` = FF40A000
- `addon.sniffer.gui.border.on` = FFEE0000
- `addon.sniffer.gui.border.off` = FF500000
- `addon.sniffer.gui.border.jammed` = FF505050
- `addon.sniffer.gui.border.private.on` = FF20E000
- `addon.sniffer.gui.border.private.off` = FF209000

Note: the 1.4.7 config tree is `addon` then `sniffer.gui` (a dotted key); keep the same dotted names so an existing config file still loads.

---

## 13. Saved data

- Trackers: saved with their entity data (frequency, attachment state, player name, item flag, counter). Saved and loaded through the chunk; a tracker that was attached to a logged-out player keeps the name.
- REP: saved with block position (xTile, yTile, zTile as shorts), in-tile id (byte), shake (byte), in-ground (byte 0 or 1). Saved so a loaded REP keeps its state, but the in-ground path is never reached (see Oddities).
- Player state (held remote, sniffer registration, triangulator list, REP cooldown, map nodes): in memory only. Rebuilt on login and cleared on logout.
- 1.2.5 only: on world load the addon manager reloads the frequency and addon state. In 1.4.7 the same is done by world-load events (server and client load separately). Port: follow the 1.4.7 flow.
- No addon-owned world file. Frequency data (names, colours, owners) is core data.

---

## 14. Sounds and particles

| Event | Sound / particle | Volume | Pitch |
|---|---|---|---|
| Tracker throw (item use) | `random.bow` | 0.5 | 0.4 / (rand x 0.4 + 0.8) |
| REP throw | `random.bow` | 0.5 | 0.4 / (rand x 0.4 + 0.8) |
| Tracker pick-up | `random.pop` | 0.2 | ((rand - rand) x 0.7 + 1) x 2 |
| REP in water | particle `bubble` x 4 per tick, at the REP's position minus a 0.25 x velocity offset | | |
| REP detonation | bolts (core visuals; no addon sound) | | |

---

## 15. Permissions and state checks

- Right-to-broadcast: a player may set or use a frequency only when the core says they may broadcast on it (CORE). The addon checks this for: setting a wireless tile's frequency (remote), the sniffer's private toggle, the map's visible nodes, and the triangulator's bearing (through the transmitter list).
- Jamming: a jammed player cannot turn a remote on, sees all frequencies as jammed in the sniffer, gets no map overlay content, and cannot set ownership (CORE state, checked each use).
- Creative: throwing a REP or tracker does not consume the item.
- Sneaking: blocks the remote's and tracker's use actions only. Sniffer, private sniffer, wireless map and REP are not gated by sneaking.

---

## 16. Textures (original art, redraw from scratch; description only)

| File (addon folder) | Size | Used sprites and what they show |
|---|---|---|
| `addons1.png` | at least 256 x 160 (16-pixel cells; 16 cells per row) | Cell row 0, column 1 (x 16): tinting template for remote icons (alpha 0 where tint applies). Column 2 (x 32): remote OFF base image. Column 3 (x 48): remote ON base image. Rows 8 and 9 hold the generated remote icons (off in row 8, on in row 9, one per frequency colour, colour index -1 to 13). The REP, sniffer, private sniffer, and wireless map items use one cell each (exact cell not in this folder; port it from the redrawn sheet). |
| `triang.png` | 16 x 16 (1024 bytes ARGB) | Triangulator base ring. Processed per frequency: the ring is tinted with the frequency colour and the 14-pixel needle is written over it (palette in section 6). |
| `guiSniffer.png` | 256 x 200 | Sniffer GUI background: panel with title area and grid area. |
| `terrain.png` (vanilla) | 256 x 256 | Tracker base uses the obsidian tile (index from the block, see Unknowns). |

Note: the tracker item and the REP's billboard reuse cells of `addons1.png` (see table). Items not listed use the core base texture.

---

## 17. Packet list (for the port's network layer)

Client to server:
- 50: sniffer open (bool true) / close (false)
- 51: remote set on (true) / off (false)
- 52: triangulator frequency "required" (frequency as unsigned short, bool)
- 58: reset map nodes

Server to client:
- Map update (with nodes and devices), map info (centre, scale, dimension), spawn REP, kill REP, tracker update, tracker remove, throw tracker, sniffer frequency update, sniffer full copy (625 bytes), triangulator bearing (frequency, angle as float).

Packet channel name: "WRCBE" (server handler registered with type range 50 to 99).

---

## 18. Oddities and bugs (with a recommendation for the port)

1. Triangulator bearing uses absolute coordinates. The weighted sum uses each transmitter's world position (not the vector from the player to it), so the needle depends on where transmitters sit relative to world origin. Recommendation: weight the unit vector from the player to each transmitter by 1 / distance, then take the bearing of the sum.
2. Map update condition sends every tick when any device exists in the dimension (the "devices non-empty" clause in the update rule). Recommendation: send only when the node or device set actually changes.
3. Tracker update sends to players whose loaded chunks do NOT contain the tracker's chunk, and removes it for the ones that do. Recommendation: send to everyone who can see the tracker by distance, or keep the inverse rule and document it as intentional.
4. REP never sticks. The in-ground state and its 1200-tick timer are unreachable because any block hit detonates first. Recommendation: either remove the state or make a block hit stick (keep the entity, keep the timer) as the original design evidently meant. Pick one and log it in the ticket.
5. REP stack value. The addon sets 7 for REP and 8 for the Private Sniffer through the base item setter whose meaning (stack size or durability) is not visible here. Recommendation: stack size 7 for REP and 8 for the Private Sniffer, and confirm against the base item shape in `rekkit_core`.
6. Tracker lost on expiry. A tracker that is not attached and not in water ends after about 6000 ticks and drops nothing. Recommendation: on expiry, drop it as an item-form tracker at its position (its frequency kept), so a player can recover it.
7. Tracker damage types. Only two damage types kill the tracker; everything else is ignored, including explosions. Recommendation: keep the two-type rule, but map them to the port's out-of-world and generic damage types and document the list.
8. Packet 52 falls through into the no-op cases. Harmless, but the port must not copy the fall-through. Recommendation: explicit break.
9. Sniffer colour dead entries. The private sniffer's colour fallback for "public" frequencies is blended by a fixed 50 and 70 percent. Keep these numbers exactly (visible to players).
10. Bearing "-1" (no signal) is a fixed needle angle, not a spin. The "-2" state spins randomly. Keep both: a player reads the difference as "dead" versus "searching".
11. Brightness decay uses truncation (floor) in the integer sum; the same integer result in the port needs the same rounding or the fade looks different.
12. Remote frequency is masked to 13 bits, so the ON flag shares the damage value. A port with a separate on field must still read frequency as the low 13 bits for stacking and for the old world data.
13. Map node coordinates are relative to the map item's own centre while devices are absolute; the renderer subtracts the map info centre for devices only. They line up only while the map info centre equals the item's centre. Recommendation: store all node coordinates absolute and subtract one centre in the renderer.

---

## 19. Unknowns (resolve in the core or contract, do not guess in code)

- Base item setter meaning for REP (7) and Private Sniffer (8): stack size or durability.
- Ingredient items for the block letters `B` (remote and sniffer) and `S` (sniffer), and the inferred ones (iron ingot, redstone dust, paper, stick, obsidian).
- Creative tab and the base item's default texture for the tracker.
- Core rotation curves (map markers and tracker pearl), the 14-colour table, jammer range, bolt effects, what counts as a sniffer "change".
- Exact damage-type names for the tracker's two killing damage types.
- Exact NBT keys for the tracker's saved attachment data (the save function is not read here).
- Triangulator's own use action on a wireless block (inherited from the base class).
- Exact cell of each item icon in `addons1.png`.
