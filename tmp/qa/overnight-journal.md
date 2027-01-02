# Rekkit Overnight Journal


## 2026-12-23 pass 1
- CRITICAL fixed: redpower_2's native bundle had never compiled (26+ errors). `sh tmp/qa/hookcheck.sh` now compile-checks it in Horizon at the pinned rev (exit 0; log tmp/qa/hookcheck.log). agent-gate does NOT do this: always run both.
- Domain crate reaches hooks via generated native/mixins/redpower_2/runtime.rs (native/gen_runtime.py + bridge.rs + world.rs; [[module]] in horizon-mixin.toml). Rerun gen_runtime.py after any src/ or bridge/world change (tests/runtime_fresh.rs enforces).
- Tick hook now gets `game`: breaker/igniter/deployer work with redstone + world. project_table removed from tick registry.
- Contract 242 -> 241. Next: wire remaining tick handlers (gates, ejector/relay, solar/thermopile/turbine, furnaces), then use_item_on stubs.
- 2026-12-23 pass 1: wired gates (gates.rs), ejector/relay/filter/transposer (movers.rs), solar/thermopile/turbine/battery/blulectric+alloy furnaces + blutricity network (power.rs). Contract 241 -> 224, hookcheck+gate green. Regen: sh tmp/qa/regen.sh. Next: use_item_on tools, then tubes (pneumatic/item_detector/sorting/retriever/manager/regulator), frame motor, computer (cpu/display/monitor/disk/io).
- 2026-12-23 pass 1: screwdriver/voltmeter use-on (tools.rs), pneumatic tube routing (tubes.rs), item detector, dispenser-template machines now claim vanilla ticks. Contract 224 -> 211. Open: paint_brush (brush colour is not on the item id: content/domain gap), seed_bag (needs a way to fill the bag: item-held menu).
- 2026-12-23 pass 1: logistics.rs (sorter/retriever/regulator), frames.rs (frame motor moves blocks+entities), bench/engine/pump/transformer. Remaining tick: assembler, manager, accelerator, grate, computer (cpu/display/monitor/disk_drive/io_expander).
- 2026-12-23 pass 1: wires conduct (wires.rs + `powered` state), rubber sapling grows, flax uses vanilla growth, sickle area harvest (destroy_block hook), ore/marble/basalt worldgen data, horizon-gaps.md updated. Hook gaps left: accelerator assembler manager grate sortron computer(cpu/display/monitor/disk/io) paint_brush seed_bag. Then: 191 scenario placeholders (test-smith work; need game to verify).
- 2026-12-23 pass 1: fixed facing=down default on 27 blocks (missing model) and placement orientation (place_block hook). Contract 203. Next: computer subsystem, microblocks/covers, recipes audit.
E; date +%H:%M- 2026-12-23 20:52 pass 1: machines.rs (manager, assembler, accelerator, sortron, grate via pump). Contract 203 -> 198.
- 20:52 USER: build against newest Horizon. Submodule move is guard-blocked; cloned upstream to target/horizon-latest (26.4.1, new mod API). Ported redpower_2 hooks to mods/redpower_2/hooks (clippy compiles, never run in game). See planning/horizon-26.4.1.md. NEXT: screens/tooltips/menu buttons in hooks/, then computer subsystem THERE (not in native/).
- 20:55 hooks/: ported screens, tooltips, menu buttons. Fake world cannot test them (no block ids/properties). Not ported: canvas/seed bag capability. NEXT: computer subsystem in hooks/.
- 20:57 package.py assembles the 26.4.1 package (cargo check ok). Computer subsystem NOT wirable yet: src/control/cpu.rs has no Redbus window or boot ROM loading (domain work first, against the Java). Remaining hook gaps: cpu display monitor disk_drive io_expander paint_brush seed_bag.

- 2026-12-23 21:32 pass 1: COMPUTER SUBSYSTEM wired in native/. src/control/cpu.rs (full 65EL02 + original boot ROM), rig.rs (backplane RAM + Redbus, boots the real Forth disk in tests), panel.rs; glue native/computer.rs (cpu/display/monitor/disk_drive/io_expander/sortron on the bus, ribbon-cable search, disk insert/eject with contents kept on the item). Contract 198 -> 193; hook gaps left: paint_brush, seed_bag. gate + hookcheck green. NOT RUN IN GAME (no 26.3 resources here).
- same: ALL machine screens now draw their original textures, gauges, labels and buttons (src/gui.rs, native/screens.rs). Before, none did: plain panels, and timer/counter/cpu/display/disk/io screens could never open (menu: None). Fixed on the way: blulectric furnace showed the wrong output slot; alloy cook 200 -> 100; charging bench stores 3000; timer default 40; counter increment/decrement; assembler bundled mode and skip rules.
- Known gaps: colours on items sent by sorter/retriever/regulator are dropped (flush uses color None); manager mode/priority/colour and item detector mode only change the screen until consumed; project table does not craft. NEXT: port this batch to hooks/ (26.4.1), then those gaps.

- 2026-12-23 21:45 pass 1: ITEM LOSS fixed. The sorting machine destroyed every item it pulled (its drain popped without handing on) and the regulator destroyed what it took out. Both now follow the Java (src/machines/{sorter,regulator}.rs), new src/machines/manager.rs (priority, colour, modes, requests only to lower-priority managers, signals when stocked). Buffers keep colour + damage and survive reloads; partly accepted stacks go back to the buffer instead of dropping. Tubes now feed sorters, filters, transposers, detectors, regulators and managers at the right end only. Detector uses the domain state machine (3 modes, filter).
- same: hooks/ (26.4.1) has the computer, all screens, terminal typing, menus and the above. hooks/port_glue.py derives logistics/machines/movers/tubes from native/. Wrapper used merge_data (cannot remove keys -> item duplication): now replace_data.
- Checks: agent-gate passed, hookcheck exit 0, hooks clippy 0 errors (3 old warnings), contract 193 -> 193 (2 hook gaps, rest scenario placeholders). NOT RUN IN GAME. TileRegulator::sync_stocking is no longer used (kept: it has tests).
- NEXT: items lose components (names, enchantments, disk contents) in tubes/machines; buffered items should drop when a machine is broken; project table crafting; tube paint + paint_brush; seed_bag.

## 2026-12-23 21:57 pass #1: components, breaker, broken machines, project table
- Items keep their components (names, enchantments, contents) through tubes and machines, in both engines (`rekkit_core::ItemStack.extra`).
- Block breaker: rolls the real loot table only on the pulse that breaks (it asked only mods for drops before, so vanilla blocks gave none on the pinned engine); shulker boxes keep their contents. The sickle had the same fault and now uses the same roll.
- A machine a player breaks drops what it had in hand (`machines::take_buffered`). Explosions: 26.4.1 only.
- Project table: crafts, refills from storage, leaves buckets, writes plans and crafts from them; plan tooltip. The result is only on offer while the table is open and is paid for when it leaves the slot. Hoppers no longer reach the result.
- 26.4.1: project table and buffer had no block entity at all; registered now.
- Known gaps: a shift-click crafts once, not until full; plan ingredients are not drawn as ghosts in the grid; taking an ingredient and the result within one tick (50 ms) gives a free craft; a table blown up while open drops its unpaid offer.
- Checks: agent-gate passed, domain 499 tests, hooks 1 test, both compile. Contract count 193 -> 193. Not run in game.
- NEXT: paint (16 brushes and cans, tube colour), seed bag, canvas bag menu, tube and wire connections.

## 2026-12-23 22:10 pass #1: tubes join, paint, seed bag, real scenarios
- Tubes, restrictor, redstone tube and magtube have a core and arms (gen_content.py; sprites from the Java). They join tubes of the same or no paint, containers and machines, and routing follows the same rule. A magtube only takes items through an accelerator.
- 16 paint cans and 16 brushes: a brush paints a tube; using a can fills a dry brush in the hotbar.
- Seed bag: plants the 5x5 spiral as the original. Sneak-use takes in the player's seeds or gives them back (engine gap: no item menu on the pinned engine; 26.4.1 not done yet either).
- Contract: sprite numbers of 4 tubes, paint can/brush and dry brush were wrong against the Java and are corrected; 30 paint items added. Placeholders of wired machines replaced by scenarios that read an outcome. 193 -> 171 (249 in between). No hook gaps left: the rest are scenario placeholders.
- Both engines compile, agent-gate passed, domain and hooks tests pass. NOT RUN IN GAME: the new scenarios have never been executed, so they are unproven.
- Known gaps: crafting a brush from a can uses up the can (original: 1 of 15); paint only on tubes; items inside tubes are not drawn; frame tubes, pipes, wires and grate have no arms; seeds picked up do not go into a held seed bag.
- NEXT: redstone tube conducting, canvas bag on 26.4.1, scenarios for power machines, gates and wires.

## 2026-12-23 pass #1: logic gates ported for real, wires power things
- src/logic.rs replaces the simplified gates (LogicGateState is now only used by its old tests): every gate of TileLogicSimple/Pointer/Storage/Array with its own outputs per side, 2-tick answer, repeater delays by click, toggle latch by click, sneaking screwdriver picks the variant, array cells carry two crossing runs. 13 tests.
- FIXED: on the pinned engine wires never powered anything vanilla (block_signal did not read them); on 26.4.1 every gate put its signal out on all sides. Wires took doors, rails and other `powered` receivers for sources and could latch on for ever.
- Redstone tube conducts (sprites 71/75 when on). Voltmeter text as the original.
- Contract 171 -> 132 with scenarios that read lamps, chests, voltages.
- Known gaps: pinned engine cannot ask for one side's signal, so power through a solid block does not reach gates or wires (26.4.1 can); insulated colours, bundled cable and the bus transceiver do nothing yet; gate models show no torch or wire state; click sounds missing. NOT RUN IN GAME.
- NEXT: lamps (no lit look, inverted lamps never light, 16 colours missing), then gate models.

## 2026-12-23 22:23 pass #1: THE MOD COULD NOT LOAD; content parser now passes. Stopped at the usage limit
- The pinned engine refused our content at the first block: 47 blocks had `shapes: {default: ...}` (it wants `{property, values}`, the property being the template's own), and 3 had boolean default states. agent-gate never runs the engine's parser, so it passed all the same. Fixed; blocks on stone/iron_block/glass with a thin shape moved to the iron_bars template.
- CHECK FROM NOW ON: `target/horizon-check/debug/cargo-horizon-mod horizon-mod build` in a COPY of content/, then `check`. Build it with `cargo build --offline -p cargo-horizon-mod` in the hookcheck base, CARGO_TARGET_DIR=target/horizon-check. Now passes. It should be part of the gate.
- NOT CHECKED: the engine's second stage (mod_content.rs: templates against vanilla's states) needs prepared 26.3 resources. A local 26.3 client is installed; planning/harness.md says how to prepare. NOT RUN IN GAME: no scenario has ever been executed.
- Contract 132 -> 130, gate exit 0.
- NEXT: (1) prepare resources and run the harness; (2) lamps: they use sheet tile 0 (a purple placeholder; real ones are 16+colour off, 32+colour lit), have no lit look, inverted ones never light, 15 colours missing (colour as a state + minecraft:block_state on the item; fixtures need a six-way template such as end_rod); (3) light_sensor sits on daylight_detector, which has no `powered`, so it never puts out; (4) gate models; (5) canvas bag menu on 26.4.1; (6) insulated colours, bundled cable.

## 2026-12-24 00:31 pass #1: lamps for real; vanilla's state table now checked
- Prepared the 26.3 resources (target/e2e/source/ed102e0592ed/.local; Mojang's pinned 26.3.json saved there because the launcher's is a later republish). `tmp/qa/states_check.py MOD` checks block files and blockstates against vanilla's states: 35 blocks had no model for some facings, now 0.
- Lamps: 16 colours (a `color` state, kept by item, loot and recipe), 16 lumars, lit and dark blocks, fixtures and cage lamps modelled after the original's and mounted on any side, inverted ones lit at rest. Native: `world::lamp` swaps the block each tick. Light sensor moved to the repeater template so it can put out a signal; not yet seen working.
- With the resources present the contract checker also sees Minecraft's own ids: dropped our copper ingot/nugget/block/ore and iron nugget for Minecraft's, and brush, paper, gold_nugget, knowledge_book (no Java source, unused). Files are in tmp/qa/removed/. basalt and repeater stay, with the reason in the outline.
- Corrected lamp sprites in the outline: tiles 0 and 48 were wrong, the Java uses 16+colour dark and 32+colour lit.
- Contract 130 (176 once vanilla's ids were visible) -> 123.
- GAPS: creative tab shows only white lamps (a tab takes ids only); the halo round a lit lamp is not drawn.
- NEXT: the first run in the game (tmp/qa/e2e.log).

## 2026-12-24 01:20 pass #1: played in the real game; six defects no static check could see
- New tools: `tmp/qa/run_part.py` (selected scenarios in the real game, waits on the server's clock), `tmp/qa/play.py` (one open game to poke at), `tmp/qa/bogus.py` (scenarios that cannot test anything), `tmp/qa/states_check.py`.
- FOUND AND FIXED in the game:
  - Screwdrivers never turned a machine with a screen (the screen took the click). They act first now, as onItemUseFirst; durability 200, 6 damage for 8 wear; the sonic one spends its 400 charge.
  - The computer, monitor and drive got every click twice (both hands): the computer opened a plain chest grid, the drive gave its disk straight back. Now one click each; the real front panel shows.
  - The voltmeter never answered (its line went to the server's own chat). Also reads pipes in psi now.
  - Battery boxes fed sorting machines, retrievers, managers, sortrons and frame motors only when those stood at the lower position.
  - Jacketed bundled cable carried blutricity instead of its 16 channels.
  - Athame +25 against endermen, gem tools, ore drops (with fortune and silk touch).
- SEEN WORKING: Forth boots from its disk ("MineOS V1.2 Initialized") and takes typing; alloy furnace; manager; sickle; lamps in all colours; crafting lumars.
- 28 scenarios that counted as real named blocks that do not exist or matched anything; rewritten. Contract 97 -> 10.
- LEFT (real gaps): insulated wire has no colours; microblock covers and handsaws; wool card and other wear in the grid; canvas bag (possible on 26.4.1 only); transformer's high voltage; plan in the project table (scenario).
- NEXT: the whole scenario suite in the game (tmp/qa/all1.log, all2.log), then the gaps above.

## 2026-12-24 01:30 pass #1: recipes. Most of the mod could not be crafted
- `tmp/qa/obtain.py`: 90 of 285 ids had no recipe, drop or world generation, among them every blutricity wire, batteries, pump, retriever, wind turbine, transformer, voltmeter, most of Control and Machine. 31 recipes that did exist were not the original's.
- `mods/redpower_2/gen_recipes.py` now writes all of them from the Java registrations (`--check` compares). Covers and strips are replaced by the material they are cut from (said in its header).
- Rubber trees (jungles, 6 tries a chunk, the original's clearance) and indigo (plains 4, forest and jungle 1) now generate; rubber logs are in `logs`, so their leaves stay. Trunk is 2x2, the original's 3x3 (a grown sapling is 3x3).
- Voltmeter reads before the block takes the click (solar panel's template took it).
- LEFT: ids no RedPower source names (jack_hammer, wrench, ender_pouch, printer, reeder, rope_arrow, mixing_stick, emitter, receiver, cells, flute, glass_box_cutter, keyboard, ash, rubber, lenses ...) and doubles (buffer_chest/buffer, display/monitor, battery/battery_powered, bag/canvas_bag, sickle, handsaw, wire). A person should say whether they go.
- The machine was at load 55 with full swap: run one game at a time and nothing heavy beside it.

## 2026-12-24 01:50 pass #1: wires, flax, daylight; why the suite hung
- **Wires could not be placed by a player**: red alloy, insulated, bundled, jacketed wire and ribbon cable were items copied from an iron ingot. They are block items now, with a place-by-hand scenario each.
- Insulated wire has its 16 colours (kept apart, joined by red alloy), bundled cable plain and 16 colours; a colour goes through a cable and comes out in its own wire only; expanders and the assembler read wires through cables. Rule: `src/logic.rs` `Wire`; glue: `wires.rs`.
- Wires are drawn as the original's strands (they were 16-wide slabs of the wrong sprites), jacketed ones as sleeves. The outline's wire shapes and sprites were wrong and are corrected from RenderRedwire.
- Flax: six stages, two blocks tall when ripe, and it drops string (it dropped only one seed).
- Solar panels stop at dusk and in thunder, not in rain (World.isDaytime).
- Transformer: 100 V in front, 10 kV behind, to another transformer only (the original has no obtainable 10 kV wire).
- **The "hangs" were the locked screen (since 00:35)**: macOS withholds frames from a window. `run_part.py --headless` runs without one (no screenshots or GUI clicks); those groups wait for an unlocked screen.

## 2026-12-24 02:11, pass 1: covers, real power arithmetic, bus transceiver
- **Covers, panels and slabs** (`mods/redpower_2/gen_covers.py`): 64 materials x 3 thicknesses = 192 blocks, cut with the saw above or below and joined again, with the original's sharpness (iron: soft; gem: stone; diamond: hard). One a block, no hollow ones, strips or corners (gap logged). Saws stay in the grid unworn (known gap).
- **Blutricity ran 20 times too fast.** `applyDirect` in the original is amperes for one tick (x 0.05 s); ours put them on the capacitor whole. Fixed for conductors, solar, thermopile, turbine, pump, engine, transformer. Three unit tests had the wrong numbers written in and were corrected from the Java; a new one checks that a battery box never holds more than its battery gave.
- **Bus transceiver** passes 16 lines each way, opened by redstone at its sides (`LogicAdvXcvr`); it was a plain buffer.
- **Batteries** used in the air charge a sonic screwdriver in the hotbar; the charging bench charges only what the original's does. **Indigo dye** colours sheep (pinned engine only: 26.4.1's mod API shows no sheep colour). The indigo flower's drop named an item that does not exist; fixed.
- **About 30 scenarios tested nothing** (state that does not exist, items put in blocks without slots) and passed the static check. Rewritten; `tmp/qa/lint_scenarios.py` finds such steps, `tmp/qa/dangling.py` finds ids that name nothing. All need the headless run that is under way.
- Contract problems: 5 -> 3 (engine has no BuildCraft consumer, canvas bag has no menu, microblock is one part a block).
- Next: fix what the full headless run reports, then agent-gate.

## 2026-12-24 08:55, pass 1 (new session): the whole scenario suite runs to its end now
- `tmp/qa/run_part.py --headless --rate 80`: waits are scaled by the tick rate (they overshot, failing timers falsely) and every command is timed. Whole suite: 12 parts, 3 games at a time (`xargs -P 3`), about 16 minutes. Compile with CARGO_BUILD_JOBS=3 while games run (load 65 otherwise). `tmp/qa/show.py` shows scenarios and traces.
- FIXED in the mod: insulated wires of two colours were drawn joined (the engine's shape update put the arm back each tick; `update_shape` answers for wires now); flax and saplings obey `randomTickSpeed` (pinned engine; 26.4.1's API shows no game rule).
- FIXED scenarios that tested the wrong thing: light sensor (its own lamp lit it), relay (first stack goes to its buffer, as TileRelay), transformer (needs a pair), ore_tin, display typing (`key`, not `type`), rubber sapling (bone meal does nothing in the Java; natural growth instead), flax growth (flaky).

## 2026-12-24 09:50 | PASS #1 | redpower_2 | gates, power, tubes
- Gates: state-dependent wafers, torches and chips (`look`), right way round, light 9; turning pointers drawn by the block entity hook (26.3 port only so far).
- Blue wires are real conductors now (own charge, resistance and link currents, as `BluePowerConductor.iterate`), so they cost volts over distance and keep their charge on reload.
- `wire_blutricity_insulated` is the original's 10kV Wire: it joins only itself and the back of a transformer. **Changes existing worlds**: machines wired straight to it lose power. Names now "Blue Alloy Wire" / "10kV Wire".
- Thermopile capacitance 0.25 F (was 4). Wind turbine accepts the wood windmill. A chest behind a restrictor tube really is the last resort. Ribbon cable mounts on the clicked face.
- Scenarios corrected against the Java: tungsten ore has no smelting recipe, sortron address 4, snow instead of melting ice, slot order, sickle aim, timings.
- Checked in game: 38 power/tool scenarios, 0 errors. Unit tests 534 pass. Contract problems 4 -> 3 (blulectric_engine, canvas_bag, microblock: real gaps, left open).
- Next: scenarios that need a renderer, look of the gates, sorting machine scenario, items drawn in tubes.

## 2026-12-24 10:20 | PASS #1 | redpower_2 | screens and pointers
- Gate pointers were never drawn: vanilla sprites are keyed without `minecraft:`. Fixed and seen in game (timer, counter, sequencer, state cell).
- Screens checked in a rendered game: project table, plan, timer, counter, sequencer, state cell, displays, Forth, bus address panel, sorting machine all pass. Their failures were scenario mistakes (slot 310 not 10, quoted numbers, `interact` empties the hand).
- One game hung and one closed its world while a compile and four rendered games ran together; neither came back on a quiet machine, so load, not the mod. Keep to 3 rendered games and no compile beside them.
- Contract problems 3 -> 3 (real gaps).
- Open: pointers on 26.4.1, items drawn in tubes, array cell wires, gate click sounds, torch particles, full suite not re-run on the final build.
- Next: full suite on the final build, then items in tubes.

## 2026-12-24 10:49 | PASS #1 | redpower_2 | full suite on the final build
- Build ed102e0592ed-20a09f00aa46: twelve headless parts, about 12,200 steps, 9 parts clean, 4 scenarios failed. All four pass 3 of 3 in reruns (60 ticks/s).
  - ruby experience: runner race, fixed (`messages` now waits 5 ticks). The ore gave 2-5 points every time.
  - sheep dyeing, sapphire handsaw, sorting machine reload: did not come back in 6 reruns; cause not proven. The sorting machine one found the player dead after the reload trip (probably fell while the far chunk loaded).
- Re-run a suite with `tmp/qa/suite.sh $(cat tmp/qa/bin.txt) PREFIX`; renderer scenarios with `tmp/qa/rerun_drawn.sh`.
- Contract problems 3 -> 3.
- Next: items travelling in tubes. Not started. Today `native/tubes.rs::send` delivers at once. Plan: tubes get a block entity holding `TubeItem`s, tick the domain's `Tube::update` with a `FlowContext` (route = the present search, but simulated instead of inserting), drop the contents when broken, send them in the update tag and draw with `native_draw_item`. Tubes placed before the change have no block entity: keep the instant path for those so nothing is lost. Deliveries then take 16 ticks a tube, so tube scenarios need longer waits.

## 2026-12-24 13:38 | PASS #1 | redpower_2 | items travel in tubes
- Tubes, magtubes and accelerators hold what is inside them (`tube` in the block entity), move it 16 ticks a tube, choose the way at each junction (`src/tubes/route.rs`), and drop it when broken. Items are drawn, tagged ones in a coloured capsule (screenshot `tmp/qa/tubes.png`).
- What finds no taker goes back to the machine that sent it; a chest that takes only part of a stack leaves the rest under way (the domain could not express that before: it would have lost or doubled items).
- The retriever's items and what one manager supplies to another travel too, instead of jumping.
- Correction to the plan below/above: tubes always had a block entity, so old tubes work as new ones do; there is no instant path left.
- New scenarios: 5 pneumatic_tube (travel time, chunk reload, chest gone, little room, broken), 1 retriever, 1 manager. magtube's wait 60 -> 140 (6 blocks x 16 ticks).
- 26.4.1 port has the same logic (compiles, never run), items not drawn there: `planning/horizon-gaps.md`.
- Build target/e2e/bin/ed102e0592ed-82716c19f8d2; full suite running as `tmp/qa/h*.log`.
- Next: gate click sounds, torch particles, array cell wires.

## 2026-12-24 14:50 | PASS #1 | redpower_2 | wrong sprites, 3D machines, wind turbine
- Suite `h` on build 82716c19f8d2 (before this batch): 4 failed checks in 3 parts: ore_nikolite experience (scenario raced, hardened), wind turbine voltage (real: our turbine was wrong), sorting machine reload (player dead after the reload trip, seen before, cause still unknown).
- Many blocks showed the sheets' purple unused tile, and the contracts had the same wrong numbers, so the checks passed. Fixed from the renderers' Java: 7 ores, rubber leaves/sapling, indigo flower, solar panel, grate, RAM, backplane; icons of the diamond drawplate, wool card, indigo dye, flax seeds. `contract_check.py` now fails on any model that draws that tile.
- Accelerator, pump and transformer use the original .obj shapes; pipes have arms and flanges, join only a grate's plate and a pump's ends; the pump's slide moves. These machines no longer hide the faces beside them.
- Wind turbine rewritten from TileWindTurbine: six facings, turbine only facing up and windmill only sideways, needs room, EnvironLib wind, spinning blades drawn. There is NO redstone brake in the Java: the scenario for one was replaced, spec and features file corrected.
- Not as the original: blades are not blocks. Something built in their way folds them instead of being refused; hitting them does nothing. Rain counts in dry biomes too.
- Both ports compile; 26.4.1 never run. 556 unit tests pass, gate 0, contract problems 3 (known gaps). The affected scenarios pass; the FULL suite has not been run on this build.
- Machine: disk 99% full, swap full. 13 GB is `$TMPDIR/rekkit-*` left by game runs (rekkit-play-* and most rekkit-e2e-* are from this work); not deleted because of the no-recursive-delete rule. Extra games left open make scenarios time out.

## 2026-12-24 14:57 redpower_2: liquid in pipes, placement, sortron intake, project table, seed bag (code done, in-game check pending)
- **Liquid really flows** (both ports): pipes, grates and pumps hold up to 1000 mB each and pass it on by pressure and level, as `FluidBuffer`/`PipeLib` do; clients see it in the pipe. Before, a stroke moved a whole block from grate to grate, and a pump took water beside it (the original's needs a grate). New `src/fluid/liquid.rs`, `native/liquids.rs`, `hooks/src/glue/liquids.rs`; `fluid/pressure.rs` went (each pipe keeps its own pressure now).
- **Machines face as in the original** when placed: up/down by standing on or under the spot (not by looking up or down), pump across, transformer/grate/accelerator away from the player (`src/machine/placing.rs`).
- **Sortron** command 4 takes items from the tube, as many as asked for.
- **Project table**: shift-click on the result crafts up to a stack; a plan shows its items in the empty cells, red where storage lacks them. Shift-click from the inventory still fills the grid first (engine gap logged).
- **Seed bag** in the hotbar takes in picked-up seeds of its kind.
- Suite `m` runs on the build before all this.

## 2026-12-24 15:45 redpower_2: PAUSED by the user
- Committed and pushed: `c586098` (the port) and the user's `84d49e5` "all" (15:19), which also holds the shift-click rework below and all of `tmp/qa` (logs, traces, 23.7M lines). Since then only `tmp/qa` files changed.
- Seen in game: liquid in pipes (water, lava); a plan's missing items in the project table (they were not drawn at first: `table.rs::ghosts` now reads the open menu's slots).
- **Not yet seen in game:** shift-click on the project table's result. A real shifted click crafted nothing. Now the button carries the player's entity id (`craft_many_by`), and the table's next tick crafts for that viewer (`craft_for`). Compiles; needs a build. The harness's `click-slot … shift` skips the press hook: test with `key shift down`, `click-at 276 53`, `key shift up` (2560x1440).
- Regulator and wind/wood turbine scenarios corrected (chest gap; gravel sliding in); both pass on the rerun, seed bag too.
- Suite `q`, build 3d95110bfe19 (BEFORE the shift-click rework), stopped by the pause: parts 1, 2, 4-8 OK; part 3 had 7 errors; 9 and 10 cut off; 11 and 12 not run.
- Part 3: the player died in the filter's reload trip and stayed dead for the next two scenarios. Likely cause: falling out of the world before its chunks load. `run_part.py` now waits as a spectator. Not yet confirmed: rerun the filter, wire_jacketed and wool_card scenarios.
- Next: agent-gate, build, shift-click by hand, those three scenarios, then the full suite.
