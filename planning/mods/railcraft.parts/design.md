# RustyRails: how we build it (decisions)

Facts are in the other files here; this file says what our mod does with them. Layout, crates and generators as `mods/applied_energistics` (`src` pure rules, `hooks` glue, `content`, `gen_*.py`).

## Tracks

- One block per `EnumTrack` entry, `rustyrails:<tag with _>_track`, template `minecraft:rail`, in the tag `minecraft:rails`, so the game's own carts, rail laying and placing work. Own properties next to `shape`: `powered`, `reversed`, `mode` (what the sprite shows), `switched`.
- `rail_flexible` is false for all but slow, speed and reinforced; `rail_valid_shape` refuses curves for the rest; `rail_can_make_slopes` is false where the table says "no slope".
- `rail_direction` answers switches, wyes and junctions, from the block state alone (asked on both sides, no host writes).
- `minecart_pass` is `onMinecartPass`. Velocity is per tick as in the original (`x`/`z` = `w`/`y` of the Java).
- Redstone: own propagation along rails of the same block, 8 or 16 long (0 = only itself), run on placing and on a neighbour change, queued to the next server tick.
- Data that is not a property (lock timers, launch force, area, filter) sits in the shared block entity `rustyrails:device`; only the tracks that need it have one.

## Speed

- The game clamps a cart at 0.4 a tick and no hook raises it. Slower limits (0.12, 0.3, 0.39): the velocity is cut in `entity_tick_pre`. Faster ones (0.499 reinforced, high speed): a cart flagged by its track keeps its own speed in its data; `entity_tick_post` moves it the rest of the way along the straight track, tile by tile, and stops at a curve, a gap or a block. `shortcut: above 0.4 the client sees the extra step as a correction, until the engine has a per-rail speed hook` (planning/horizon-gaps.md).
- The high-speed rules (explode off high-speed track, on a hit, on a slow curve) are decided in the pure crate from speed, track kind and what was hit.

## Carts

- Every RustyRails cart is one of the game's minecarts with our data attached and a shown block (`minecart_set_custom_display_block`): rail physics, riding, breaking, saving and sync are the game's. Rideable base for those without a container; the item placed is ours and the cart drops ours (`entity_drop_item`).
- Blocks shown in a cart (`rustyrails:cart_<name>`) are display blocks without an item. The locomotive's and the bore's models cover the hull.
- Links: two ids per cart in its data, the pull of `LinkageHandler` each tick from one server-wide pass (each pair twice, once from each cart, as the original), trains from the links, nothing global saved.
- Menus of carts: opened with `open_mod_menu` on `entity_interact`; the slots live in the cart's data as the chest of a device does.
- The tunnel bore is one cart; its 3x3 head is drawn by its shown block, and its digging works from the cart's position and facing.

## Build order (each step ends playable, with scenarios)

1. Content of all blocks and items, recipes, ores, worldgen.
2. Tracks without switches, slow and reinforced included; crowbar.
3. Machines: coke oven, blast furnace, rolling machine, rock crusher, steam oven, water tank; then iron tank, boiler, engines, turbine.
4. Carts: simple ones, links, loaders and unloaders, dispensers, detectors.
5. Signals, boxes, switches, wyes; then high speed, locomotive, bore, anchors.

## Machines (hooks/src/glue)

- `structures.rs` owns every multiblock: coke oven, blast furnace, steam oven, rock crusher, water tank, turbine, iron tank, boiler. The other files never search for a structure themselves.
- Each block of a structure keeps `Link { kind, master, origin, part }` in its block entity under `link`; none without a structure. A block that changed (placed, broken, neighbour) is queued as `tracks.rs` queues its tracks and looked at once, at the end of its level's tick. The search itself is `rail::structure::find`.
- The master alone has items, tanks and state, and alone runs. `structures::master(game, pos) -> Option<Link>` is the one way to it.
- Hoppers and pipes on any other block reach the master: `block_entity_capability_before_game` for `ITEMS` and `FLUIDS`, answered with the master's own handler, limited to the slots and tanks of that side.
- A click on any block opens the master's screen, only while the structure is whole. When it breaks, the items drop at the master and the tanks and the state are lost, as in the original.
- Sprites: `structures.rs` writes `part` when a structure forms or breaks; a machine writes `lit` (or its gauge) through `structures::show(game, link, property, value)`, which sets it on the window blocks only.
- One file per family: `ovens.rs` (coke, blast, steam), `mills.rs` (crusher, rolling machine), `tanks.rs` (water, iron), `boilers.rs`, `engines.rs` (engines, turbine). Rules are in `rail::factory`, `rail::boiler`, `rail::engine`.
- `screens.rs` holds one table with a row per machine: menu, texture, size, slot places, gauges, bars, title. Drawing is written once. A machine's tick gives the numbers through `entity.data` (12 of them), in the order its row names.
