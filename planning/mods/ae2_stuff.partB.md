# AE2 Stuff (rv3-0.5.1.9, MC 1.7.10): part B, wireless and visualiser

Slice: Wireless Connector, Wireless Setup Kit, Network Visualisation Tool with its overlay, wrench, security, grid and idle power, Waila, creative tab, config values, recipes, English names. Behaviour written in our own words. Source: decompiled tree `assets/decompiled/ae2stuff-rv3-0.5.1.9-mc1.7.10` and the jar's `assets/ae2stuff/config/*` and `assets/ae2stuff/lang/en_US.lang`.

## Names and English strings (en_US.lang)

| Key | English |
|---|---|
| tile.ae2stuff.Wireless.name | Wireless Connector |
| item.ae2stuff.WirelessKit.name | Wireless Setup Kit |
| item.ae2stuff.Visualiser.name | Network Visualisation Tool |
| itemGroup.bdew.ae2stuff | AE2 Stuff (creative tab) |
| ae2stuff.error.not_connected | Network not connected |
| ae2stuff.waila.wireless.connected | Connected to %s,%s,%s |
| ae2stuff.waila.wireless.notconnected | Not Connected |
| ae2stuff.waila.wireless.channels | Channels: %s |
| ae2stuff.waila.wireless.power | Power Used: %s AE/t |
| ae2stuff.wireless.tool.empty | Click Wireless Connector to bind |
| ae2stuff.wireless.tool.bound1 | Bound to %s,%s,%s |
| ae2stuff.wireless.tool.bound2 | Click other Wireless Connector to connect |
| ae2stuff.wireless.tool.connected | Connected to %s,%s,%s |
| ae2stuff.wireless.tool.failed | Connection failed |
| ae2stuff.wireless.tool.dimension | Both connectors must be in the same dimension |
| ae2stuff.wireless.tool.noexist | Bound connector does not exist |
| ae2stuff.wireless.tool.security.player | Security violation - you are not allowed to modify this network |
| ae2stuff.visualiser.bound | Visualising network at %s,%s,%s |
| ae2stuff.visualiser.mode | Mode: |
| ae2stuff.visualiser.set | Mode changed to %s |
| ae2stuff.visualiser.mode.full | Show Everything |
| ae2stuff.visualiser.mode.nodes | Show Nodes |
| ae2stuff.visualiser.mode.channels | Show Channels |
| ae2stuff.visualiser.mode.nonum | Show Channels and Nodes |
| ae2stuff.visualiser.mode.p2p | Show P2P Links |

Chat and tooltip text is green for success, red for failure, yellow for mode messages.

## Wireless Connector (block)

- Registry: block name `Wireless`; the block class calls the base with `MachineMaterial` (a `Material` with map colour field 151668_h; the colour's name unverified). Hardness, resistance, light, opacity, step sound and harvest tool are NOT set in the decompiled tree: they come from the bdew lib `Machine` base, which is not in this tree. Unverified values; port uses the machine-block defaults and records them.
- Creative tab: not set on the block class; it comes from the machine registry (see Creative tab).
- Stack size 1 as an item in its block form (block item default). No durability, no GUI, no sound or particle overrides in this slice.
- Shape: full cube, one model. The block is not a multipart, has no facing, and does not rotate when placed. Textures per face (see texture table): on the two vertical faces (down and up, sides 0 and 1) it uses the "top" pair, on the four horizontal faces it uses the "side" pair. Metadata 1 = linked (the "_on" sprites), metadata 0 = not linked (the "_off" sprites). Metadata is set by the tile itself, not by the player.
- Placement: when a player places it, the tile remembers that player as the placing player; on its first server tick the grid node's owner id is set to that player.
- Right-click without sneak: no action (the block never opens a GUI; the handler returns false so the click falls through).
- Wrench (shift + right-click with a wrench held): any registered wrench type works (the mod's wrench registry holds the AE2 wrench handler and the BuildCraft wrench handler; the wrench first calls its own handler, then the block is removed). The drop is one new Wireless Connector item with no saved link (no keep-data). Dismantle without a wrench also drops one block item. Dismantle is allowed unconditionally (`canDismantle` returns true).
- Breaking the block (any cause) first unlinks: the connection is destroyed, both ends' idle power is set to 0 and both ends are set to metadata 0, then the normal break runs.
- Security break (the grid says the owner lost permission): the block drops one item at its position and is removed. Any inventory is dropped too if it had one (it has none here).
- Grid: uses the AE2 grid node API. Connectable on all six sides. Cable connection type is "covered". Grid colour is transparent (no colour matching). Flags: dense capacity (`DENSE_CAPACITY`). Idle power is the only power: there is no energy buffer, no power input, no tier, no redstone input or output. It does not use the sleep system.
- Ticks: each server tick, if the tile is linked but has no live connection (e.g. after a reload), it calls the setup routine. If the setup throws, it logs a warning (format: "Failed setting up wireless link %s <-> %s: %s") and unlinks both ends.
- Saved data: the link position (a world-position data slot, saved and synced to clients), the grid node (saved under the AE node key), and the current idle power under a power-use key that is restored on load.

### Link and power rules

- A link pairs two connectors. A link needs both connectors in the same dimension and both connectors' grids must allow the player (see security). Linking first unlinks both ends, then creates one AE grid connection between the two grid nodes, then sets both ends' link positions and metadata to 1.
- Each end's idle power is set to the same value: `PowerBase + PowerDistanceMultiplier * (dx^2 + dy^2 + dz^2)` in AE/t, where dx, dy, dz are the integer block differences of the two connectors. Defaults: PowerBase 10, PowerDistanceMultiplier 1. Example: connectors 10 blocks apart on one axis = 10 + 100 = 110 AE/t per end.
- Both ends each post an idle-power change to their grid, so a link adds 2 × formula to the grid's idle draw (see Oddities).
- If the other end is already linked to a third connector, `doLink` refuses (returns false): the kit reports "Connection failed".
- Unlinking a connector (kit re-bind, break, or failed setup) sets the other end's link to empty, destroys the connection, sets both ends to 0 AE/t and metadata 0.
- Waila: see the Waila section.

## Wireless Setup Kit (item)

- Name: Wireless Setup Kit. Stack size 1. No durability (no max damage is set). Creative tab: AE2 Stuff (the tab is set in the mod's item registration; the exact tab object was not read: unverified).
- Icon: 16 × 16 RGBA PNG `items/wirelesskit.png`.
- The kit is registered only when the Wireless Connector machine is enabled in config.
- Tooltip: while empty, one line "Click Wireless Connector to bind". While bound, two lines: "Bound to x,y,z" and "Click other Wireless Connector to connect". Coordinates are the first connector's block position.
- Stores (per stack, in the item's NBT): the bound position (x, y, z) and the dimension id. The item stores no owner.

### Use on a Wireless Connector (right-click on the block, server side does the work; the client returns true so the click is consumed)

1. Kit empty, clicked connector grid allows BUILD for the player: store position and dimension, chat "Bound to x,y,z" (green).
   Kit empty and no BUILD permission: chat "Security violation..." (red), nothing stored.
2. Kit bound, clicked connector is the same position as stored: clear the kit silently (no message).
3. Kit bound, dimensions differ: chat "Both connectors must be in the same dimension" (red). The kit keeps its binding (it is NOT cleared; see Oddities).
4. Kit bound, the other connector no longer exists at the stored position: chat "Bound connector does not exist" (red), clear the kit.
5. Kit bound, other connector exists but the player lacks BUILD on the other connector's grid: chat "Security violation..." (red), clear the kit.
6. Kit bound, both checks pass: unlink both connectors, then try to link. Success: chat "Connected to x,y,z" with the first connector's stored position (green). Failure (already linked elsewhere): chat "Connection failed" (red). An exception during linking: action-bar message "Connection failed: <reason>" (red) and the clicked connector is unlinked. Then the kit is cleared (cases 5 and 6 both clear after the attempt).
7. The player must hold BUILD on the clicked connector's grid for any of the above; otherwise "Security violation..." and nothing changes.

Security check for linking: a player is allowed when the grid is null (no network yet) or the grid's security service is unavailable, or the player has BUILD permission on the grid. Both connectors must pass.

## Network Visualisation Tool (item and overlay)

- Name: Network Visualisation Tool. Stack size 1. No durability. Creative tab: AE2 Stuff (same caveat as the kit). Registered unconditionally.
- Icon: 16 × 16 palette PNG `items/visualiser.png`.
- No recipe-linked config. No tuning values in the config file for this item.
- Binding: use on any block that is an AE2 grid host (not only connectors). Chat "Visualising network at x,y,z" (green). Stores position and dimension in the item's NBT. The use always returns true, so non-host blocks are simply ignored (no chat).
- Mode: stored as a byte in the item's NBT under the mode key. Default when the tag is missing: FULL (Show Everything). Mode order: FULL (0), NODES (1), CHANNELS (2), NONUM (3), P2P (4).
- Mode change (verified, client `MouseEventHandler`): hold the visualiser, SNEAK, and scroll the mouse wheel with no GUI open. Wheel up moves to the next mode in the list (wrapping), wheel down to the previous. The client sets the mode on the stack at once, refreshes the overlay list, sends `MsgVisualisationMode` (the new mode) to the server, and cancels the scroll event. No keybind and no GUI are involved. The server side stores the mode on the held stack. Chat "Mode changed to <mode name>" (yellow): the lang key exists; the code that sends it was not read (unverified).
- Tooltip: "Mode: " (yellow) followed by the mode name in yellow.

### Server data feed

- Each server tick the held item is checked for a stored binding. The server sends a network snapshot to the player when the binding is in the same dimension and either (a) the player has no record yet, (b) the bound position or dimension changed, or (c) the last snapshot was 100 ticks (5 s) or more ago.
- Snapshot content: every grid node whose block is world-accessible and in the bound dimension, as nodes with (x, y, z) and flags (dense, missing channels). Connections between those nodes as links with (node index 1, node index 2), channels used (a byte), and flags (dense, compressed).
- Dense node flag: the grid node has dense capacity. Missing flag: the node does not meet its channel requirement.
- Dense link flag: both ends have dense capacity. Compressed link flag: both ends cannot carry compressed channels.
- The snapshot is reset on logout, dimension change and respawn for that player.
- The snapshot carries a version number 1. A version mismatch logs a warning and the client keeps an empty network.

### Overlay drawing (client, every frame while the held item is a visualiser)

- Nothing is drawn unless the held item is the visualiser.
- Node markers, drawn when the mode is NODES, FULL or NONUM: a cube of half-size 0.2 blocks centred on the node's block centre (a 0.4-block box). Colours: red (1, 0, 0) if channels are missing, yellow (1, 1, 0) if dense, otherwise blue (0, 0, 1). Shading by face: top face at full colour, bottom face at 50%, the +Z face at 80%, the ±X faces at 60%. The -Z face is not drawn (see Oddities).
- Link lines, drawn when the mode is CHANNELS, FULL, NONUM or P2P. Lines run from one block centre to the other, drawn with no depth test (visible through walls). Colour: magenta (1, 0, 1) if compressed, yellow (1, 1, 0) if dense, otherwise blue (0, 0, 1). Width: 16 px for dense links, 4 px for others.
- P2P mode draws only compressed links (both ends cannot carry compressed channels), at the same widths.
- Channel count text: FULL mode only. Each link with at least one channel gets its channel count (white) at the link midpoint, offset by +0.5 blocks on each axis.
- Snapshot is cached in a display list; the list is rebuilt only when new data arrives.

## Wireless overlay (client)

- While the player looks at a Wireless Connector that has a link, draw a line from the connector's block centre to its partner's block centre. Blue (0, 0, 1), width 4 px, no depth test.
- Nothing is drawn for an unlinked connector or when looking at another block.

## Waila

- Body lines only (no header or tail). Data is sent by the server as a NBT tag (key "wireless_waila") holding: connected (bool), target position (the partner's block position, linked case only), channels (the connection's used channel count, or 0 if no connection), power (the tile's idle power).
- Linked: "Connected to x,y,z", "Channels: N", "Power Used: P AE/t" (power is shown with the mod's short decimal format; exact rounding unverified).
- Not linked: "Not Connected". No data at all: no lines.
- The Waila provider is registered for the wireless tile only.

## Creative tab

- Both the connector (block) and the kit and visualiser (items) sit in the single "AE2 Stuff" tab, name key itemGroup.bdew.ae2stuff. Assignment for the block is through the machine registry (unverified which tab object the machine registry uses; assume the same tab).

## Config (assets/ae2stuff/config/tuning.cfg)

Section Machines, sub-section Wireless:

| Key | Default | Meaning |
|---|---|---|
| Enabled | Y | Turns on the Wireless Connector, its recipe, and the Wireless Setup Kit. Off means neither item is registered. |
| PowerBase | 10 | Base idle AE/t per end. |
| PowerDistanceMultiplier | 1 | Multiplied by the squared integer block distance (dx^2 + dy^2 + dz^2). |

No config keys exist for the visualiser, overlays, refresh interval (5 s fixed), or security. The tuning file's other sections (Encoder, Grower, Inscriber) are outside this slice.

## Recipes (assets/ae2stuff/config/recipes.cfg)

Ingredient names: "M:" is an AE2 material, "OD:" an ore dictionary name, "B:" a block, "I:" an item. Result count is 1 for all (none given).

1. Wireless Connector (shaped), rows:
   - row 1: F, P, F
   - row 2: I, W, I
   - row 3: F, P, F
   - F = AE2 material "purifiedFluixCrystal"; P = AE2 material "engProcessor" (Engineering Processor); I = ore dictionary "ingotIron"; W = AE2 material "wireless" (Wireless Receiver).
   - Result: the Wireless Connector block.

2. Wireless Setup Kit (shapeless): 1 × Engineering Processor (AE2 material "engProcessor"), 1 × Wireless material (AE2 "wireless"), 1 × AE2 Network Tool (AE2 item "ToolNetworkTool").
   - Result: Wireless Setup Kit.

3. Network Visualisation Tool (shaped), rows:
   - row 1: W, (empty), W
   - row 2: P, A, P
   - row 3: F, F, F
   - W = AE2 "wireless" material; P = AE2 "engProcessor"; A = ore dictionary "itemIlluminatedPanel"; F = AE2 "purifiedFluixCrystal".
   - Result: Network Visualisation Tool.

## Per-tick behaviour

- Connector: server tick only does the reconnect check described above; no other per-tick work. The sleep system is not used.
- Kit: no per-tick work; the item has no update hook beyond the default.
- Visualiser: server tick per held item (described in Server data feed). Client draws every frame.

## Sounds, particles, commands, computer methods

- Sounds: none set in this slice (unverified; base defaults).
- Particles: none.
- Commands: none.
- Computer methods: none (no computer integration in this slice).

## Texture table

| File in the jar | Size | Used for | What it shows (by name and code path) |
|---|---|---|---|
| assets/ae2stuff/textures/blocks/wireless/side_off.png | 32 × 32 RGB | Connector horizontal faces, not linked | Side face of the connector when it has no link. Art not viewed: unverified. |
| assets/ae2stuff/textures/blocks/wireless/side_on.png | 32 × 32 RGB | Connector horizontal faces, linked | Side face when linked. Art not viewed: unverified. |
| assets/ae2stuff/textures/blocks/wireless/top_off.png | 32 × 32 RGB | Connector top and bottom faces, not linked | Top/bottom face when not linked. Art not viewed: unverified. |
| assets/ae2stuff/textures/blocks/wireless/top_on.png | 32 × 32 RGB | Connector top and bottom faces, linked | Top/bottom face when linked. Art not viewed: unverified. |
| assets/ae2stuff/textures/items/wirelesskit.png | 16 × 16 RGBA | Wireless Setup Kit icon | Item icon. Art not viewed: unverified. |
| assets/ae2stuff/textures/items/visualiser.png | 16 × 16 palette | Network Visualisation Tool icon | Item icon. Art not viewed: unverified. |

The port must draw its own replacement art (the rules forbid tracing the originals). Use the same sizes and the linked/unlinked split.

## Oddities and bugs

1. Power is counted twice per link. Both connectors set their idle power to the full formula, so a link costs 2 × (PowerBase + PowerDistanceMultiplier × d²) AE/t on the grid, not the single value the config name suggests. Recommendation: keep the observed 2× (both ends carry the formula) and document it in the port's config comment-free notes, since changing it changes balance. Record the decision in planning/classic-bug-policy.md.
2. Dimension-mismatch on the second click leaves the kit bound, while every other failure clears it. Recommendation: keep the observed behaviour (the player can click a connector in the right dimension next) and note it in the ticket.
3. Clicking the bound connector a second time clears the kit with no message. Recommendation: keep it silent, or add a one-line "Binding cleared" message; either is cheap. Pick one and record it.
4. Wrench dismantle and break drop a fresh item with no link. The link is lost. Recommendation: keep (the code drops a bare item); the port may store the link on the item, but that is a design change, so record it as a follow-up.
5. The node overlay draws five faces, not six: the -Z face of each node box is never emitted. With depth test off and culling off, the missing face shows as a hole when viewed from the -Z side. Recommendation: draw all six faces in the port (clean cube) and note the change.
6. Connector base properties (resistance, light, material) are not set in this slice. Recommendation: use the machine-block defaults and record them; check the machine material's values in the core shared code.
7. Mode change is sneak + mouse wheel (verified). Port: keep the wheel gesture; record the decision in planning/classic-bug-policy.md. The chat text's sender is still unverified.
8. A link is set up only when the server tick runs and no connection exists, so a link can be briefly absent after load. This is harmless (the tick reconnects it) but should not be relied on by the port's save format.
9. The visualiser's snapshot sends only nodes in world-accessible blocks, so nodes inside a non-world-accessible part (e.g. a crafting-only block) are hidden from the overlay. Recommendation: keep the rule.
10. Security is checked only for BUILD. Recommendation: keep BUILD for both link and bind.

## Confirmed versus unverified

- Confirmed from code: all values, formulas, messages, recipes, snapshot rules and overlay colours and widths above.
- Unverified: block hardness, resistance, light, opacity and sound (they live in the bdew lib Machine base, not in this tree); the material's map colour name; creative-tab object; the Waila "Power Used" rounding (the wireless body-strings provider is not in this tree; the generic `BaseDataProvider` only adds the body lines and logs errors in red brackets); the wrench registry's full list beyond the AE2 and BuildCraft handlers named in code; the art of all textures.

## Port notes (for the implementer)

- Use the shared grid helpers in the core crate for nodes, security and idle power; do not redefine them.
- Keep the two-end power sum (oddity 1) unless the human decides otherwise.
- Overlay values to copy exactly: node half-size 0.2; dense/compressed link widths 16/4 px; node face shades 1.0/0.5/0.8/0.6; snapshot refresh 100 ticks; wireless line 4 px blue.
