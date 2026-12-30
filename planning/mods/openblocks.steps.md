# OpenBlocks: how scenario steps really work

For every test-writer. Checked in the harness on 2026-12-29. The full list of steps: `planning/harness.md`, "Scenario steps". This page wins where a brief is silent.

## The plot

- The floor is stone at dy -1; dy 0 is air. The player stands at `[0, 0, -1.5]`, looks south (+z), is in creative with an empty inventory. Difficulty is peaceful, time stands still at day.
- `x` from -2 to 3 and `z` from -2 to 3 unless `"area": [w, d]` is larger. `summon` and `tp` add 0.5 to x and z themselves: `[0, 1, 0]` is the middle of block 0,0. Never write 0.5 there.
- Peaceful removes hostile mobs: `{"command": "difficulty easy"}` first when one is needed.

## Items

- `{"hold": X}` gives X and selects it. `{"give": X}` and then `{"hold": X}` gives two. To hold one: only `hold`.
- An item with data: `"openblocks:x[custom_data={key:1}]"`. The state of a held stack: `{"ctl": ["inventory"], "expect": regex}`.
- `expect_item` counts what the player carries. An item on the ground: `{"expect_entity": ["minecraft:item", ">=1"], "radius": 3}`, and which item: `{"command": "execute if entity @e[type=item,distance=..6,nbt={Item:{id:\"minecraft:arrow\"}}]"}` by `ctl` with an `expect`.

## Sneaking

No step has a `sneak` option. Hold the key around the click:

```json
{"hold": "openblocks:devnull"},
{"key": "shift", "action": "down"}, {"wait": 5},
{"use_item": true}, {"wait": 5},
{"key": "shift", "action": "up"}
```

The same with `{"use": item, "on": [..]}` or `{"interact": [..]}` in the middle. Always let the key go.

`{"use_item": true}` is one right click in the air. A number holds the button that many seconds: for eating and drinking only (`2`), because the game repeats the click of any other item every four ticks while the button is down. A click on a block is `{"use": item, "on": [..]}`, never `use_item` with `on`.

## A screen

A screen is open: `{"ctl": ["screen"], "expect": "\"screen\"\\W+(container|station|mod|book)\\b"}`. None is open: `{"ctl": ["screen"], "expect": "\"screen\"\\W+playing\\b"}`. Never `menu` with `slots` for this: with no screen open it answers with the player's own slots, so it cannot fail. `{"ctl": ["close"]}` closes a screen. The block's own slots start at 300; hotbar 0 to 8, inventory 9 to 35.

## Block states: names every file uses

Write the state out in every `setblock` that depends on it (`"openblocks:blockbreaker[facing=up]"`), never rely on a default.

- **Four directions** (`FOUR_DIRECTIONS`): `facing` = `getOrientation().south()`. That is the side turned to the player who places it, or the clicked face for `SURFACE` placement; the wall it hangs on is `north()`, the opposite. Default `facing=south` (metadata 0).
- **Six directions** (`SIX_DIRECTIONS`): `facing` = `getOrientation().up()`, the side that looks at the player, or the clicked face for `SURFACE`. It is the side the block breaker breaks and the placer places on. Default `facing=down` (metadata 0).
- **Two directions** (`TWO_DIRECTIONS`): `axis` = `x` when placed looking east or west, else `z`. Default `axis=x` (metadata 0).
- **Guide** (`THREE_FOUR_DIRECTIONS`): `facing` = `up()` (up, north or west: the original has 12 orientations, no others) and `turn` 0 to 3.
- **Ladder** (a trapdoor in the original): `facing`, `half` (`top` or `bottom`) and `open`, as the game's trapdoors name them.
- **Sky**: `inverted`, `powered`, `active` (= powered XOR inverted); the inverted item is `openblocks:sky[custom_data={inverted:1}]`.
- **Imaginary**: `shape` (`block`, `panel`, `half_panel`, `stairs`), `facing`, `view` (`normal`, `solid_only`, `ghost`; what one player's client is shown).
- **Item dropper** (`NONE`): no direction; it always drops below.
- **Colour**: `color=white` ... `color=black`, as vanilla names them. A flag: the original field's own name in lower case with `_` (`active`, `is_shut`, `is_locked`, `powered`), `true` or `false`.
- The player of a scenario stands at z -1.5 and looks south: what they place has `facing=north`.

## Facts and machine proofs

- Every block's file has the keys `gui` and `energy` (`null` where the original has none; no OpenBlocks block has energy). A `gui` has `size`, `title`, `slots` and `gauges` (`[]` when its screen draws none).
- A block whose `gui.gauges` is not empty needs three proofs. One scenario may give more than one; it names them in `"proves": [...]`:
  - `repeat`: three or more of an input in one stack (`{"insert": [x, y, z, item, 3]}`, or `count:3` in a summoned item), then `expect_container` on what is left or made.
  - `stall`: it runs until its tank or output is full and stops, then goes on by itself when there is room. The steps in this order: a `wait`, a reading (`expect_data`, `expect_container` or a `save`), a `setblock` that makes room (a tank, a chest or a drain beside it), a `wait`, a reading.
  - `gauge`: photos of the open screen at two fills or more: `{"photo": "empty"}` first, then `{"expect_photo": {"name": "full", "diff_from": "empty", "gauge": [x, y, w, h], "fill": 1, "grow": "up"}}` and one at another `fill` (0.5).

## Reading redstone and block states

`expect_block` matches a regex against the block's reply in JSON, so a property is not next to its value. Write `"redstone_lamp.*lit[^a-z]+true"`, `"redstone_wire.*power[^a-z0-9]+15\\b"`, `"facing[^a-z]+south"`. `make contract-check` calls a scenario of level 2 and up a placeholder unless it both acts and reads a change; a `expect_block` counts only when its regex holds a `[`, as those do. That a block appeared somewhere: `{"expect_blocks": [x1,y1,z1,x2,y2,z2, "minecraft:stone", "==1"]}` (never for air).

## A crafting recipe

One vanilla crafter over a chest; grid slots 0 to 8, row by row. It works for shaped and shapeless recipes:

```json
{"setblock": [0, 0, 0, "minecraft:chest"]},
{"setblock": [0, 1, 0, "minecraft:crafter[orientation=down_north]"]},
{"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 1"], "at": [0, 1, 0]},
{"ctl": ["command", "item replace block {x} {y} {z} container.1 with minecraft:apple 1"], "at": [0, 1, 0]},
{"setblock": [1, 1, 0, "minecraft:redstone_block"]}, {"wait": 20},
{"expect_container": [0, 0, 0, "openblocks:devnull", "==1"]}
```

## Data of a block entity

`expect_data` reads `data get block`. The port's own field names do not exist yet: use the original's NBT name (`strength`, `Inventory`) as the contract, and match loosely between name and value (`"active\\W+1"`). The builder makes the save use these names.

## Filling a machine's tank, setting its sides and flags

A machine's work CAN be tested: no click in its side selector is needed. `data merge block` writes a mod block's saved data at once (checked in the engine), and the builder keeps no second copy of it. Never write "no step can fill the tank" or "no step sets a side", and never invent a key such as `setup`: a scenario has only `name`, `for`, `level`, `covers`, `proves` and `steps`.

```json
{"ctl": ["command", "data merge block {x} {y} {z} {xpSides:1b,outputSides:32b,automaticSlots:6b,tank:{FluidName:\"xpjuice\",Amount:160}}"], "at": [0, 1, 0]}
```

- A set of sides is one byte, the sum of: down 1, up 2, north 4, south 8, west 16, east 32 (the block's own sides as the world has them, not turned by its facing, unless the Java turns them).
- `automaticSlots` is one byte, bit by the order of the machine's `AutoSlots`: XP bottler input 1, output 2, xp 4; auto anvil tool 1, modifier 2, output 4, xp 8; auto enchanting table input 1, output 2, xp 4.
- Names: XP bottler `tank`, `glassSides`, `xpBottleSides`, `xpSides`, `progress`; auto anvil `tank`, `toolSides`, `modifierSides`, `outputSides`, `xpSides`; auto enchanting table `tank`, `inputSides`, `outputSides`, `xpSides`, `targetLevel`, `maxLevel`; vacuum hopper `tank`, `xpOutputs`, `itemOutputs`, `vacuumDisabled`; sprinkler `tank`, `flags`.
- A fluid is `FluidName` (`xpjuice` or `water`) and `Amount`, never more than the tank holds: XP bottler 160, vacuum hopper 1700, auto anvil 49800, tank 16000; the others in their Java. Two ways to give a machine XP, test each once: into its own `tank`, or a filled `openblocks:tank` beside it with the machine's `xpSides` and its xp flag set.
- XP juice has NO block of its own (the original registers only the fluid): `openblocks:xpjuice` cannot be placed. The neighbour that gives XP is an `openblocks:tank` with its `tank` data merged; set the machine's sides and flags last, so nothing runs before.
- A button in a screen CAN be pressed: `{"click_at": [x, y], "size": [w, h]}`, a spot from the screen's top left (its position is in the `Gui...` class; click its middle), `size` the whole screen's. For a slider or the tabs of side selectors set the saved value instead (`targetLevel:10`).

- XP orbs: `{"summon": "minecraft:experience_orb", "at": [0, 1, 0], "nbt": "{Value:20s}"}`, with a capital V (the engine reads no other spelling; `value` gives an orb worth nothing).

A plot starts empty: never clear it. A `command` has the world's coordinates, not the plot's, so no `fill` or `setblock` in one unless it is a `ctl` command with `at` and `{x} {y} {z}`.

## What the harness does around a step

- `interact` and `use` EMPTY the inventory first, unless the step has `"keep": true` or `use` names the item just held. A click with a held item on a block: `{"hold": "openblocks:x"}, {"interact": [0, 0, 0], "keep": true}`.
- `reload_chunk` moves the player away and back: whatever follows its player (glider, crane magnet) goes along and is still there. "Not saved" is proved by `{"relog": true}`.
- After every `setblock`, `use` and `interact` the harness waits 5 ticks: a machine that is ready works from its `setblock` on. A `reload_chunk` lasts some 260 ticks, 60 of them with the block loaded again. Never count single ticks across such steps: check an end state, or a range.
- `area` is `[width, depth]` or `[width, depth, height]`; a scenario that builds higher than 4 needs the height, else its blocks stay for the next one. x runs from -2 to width - 3, z from -2 to depth - 3.
- `insert` takes a plain item id; an item with components goes in by `item replace block` in a `ctl` command.
- Game rules have today's names: `keep_inventory`, `immediate_respawn`, `mob_griefing`, `random_tick_speed`, `spawn_mobs`. A death: `{"command": "gamemode survival"}`, `gamerule immediate_respawn true`, `kill @s`, a `wait` of 40, then `{"tp": [0, 0, -2]}`: the player respawns far from the plot.
- Saved numbers carry a letter (`1b`, `20s`, `2.0f`), so a check never ends in `\\b` after a digit: write `size[^0-9]+1(?![0-9])`. A player moved into the air falls about a block before the next step: `{"command": "attribute @s minecraft:gravity base set 0"}` holds them there (put 0.08 back). Below the plot is ordinary ground, not air: clear the cells a test needs.
- Keys are named by the key, not by what they do: `w`, `a`, `s`, `d`, `space`, `shift`, `ctrl`, `e`, `esc`, a digit; there is no `forward`, `jump` or `attack`. A left click (a swing, an item's left-click action): `{"ctl": ["mouse", "left", "click"]}` (or `"down"` ... `"up"`), after a `look` at the target; it works only while no screen is open. `break` is no left click: it moves the player beside the block, mines it and moves them back.
- Positions the game answers are WORLD positions (the floor is at y 100, x and z far away). Never compare one with a plot number: save the player's start first (`{"state": "position.1", "save": "sy"}`; it stands at plot x 0.5, y 0, z -1.5) and compare the difference: `($y - $sy) < 0.5`, `($x - $sx + 0.5) > 1`, `($z - $sz - 1.5) > 1`. A message that names a position: `-?\\d+, -?\\d+, -?\\d+`. No selector with `x=`, `y=`, `z=`: `execute positioned {x} {y} {z}` in a `ctl` command with `at`.
- The check of all this, without a game: `py -3 target/fleet/check_steps.py <name>...`; it must print only the number of scenarios.

## Worn things, loot, a fresh player

- The player from outside: `{"key": "f5"}` once shows the back, twice the face, three times is first person again; then `photo` / `expect_photo` against a photo taken before.
- `wait 100` is at least 100 ticks, often some more. For an exact count: `tick freeze`, then `tick step 100` (it waits until they are done), then `tick unfreeze`. After a hit wait 10 before reading the health.
- `ctl` knows only the game's own commands (`command`, `inventory`, `screen`, `menu`, `mouse`, `state`, `block`...): there is no `creative_tabs` or `block_state_destroy_speed`. Hardness and sounds are facts of the contract, no step.
- The plot's floor begins 2 blocks before its corner: stand no farther than z -2, or the player falls off and the picture shows a hole.
- A reply in which the game refuses the command counts as a failure, also when it is expected.
- `facing` of a trapdoor-like block names the side it leans on.
- `{"damage": n}` (and `fall`) only measures: right after the hit it heals the player and puts them back in creative. Use it for wear or with `save` for the health lost. When the scenario looks at the player afterwards, hit with `{"command": "damage @s 10 minecraft:generic"}` in survival.
- Commands are not moved to the scenario's plot: a position in `fill`, `setblock` or `summon` text is the world's. Use `build`, `setblock` and `summon` steps, or `ctl` with `at` and `{x} {y} {z}`.
- A click on a block (`use`, `interact`) comes from the player's side, z -1.5: it hits the north side, so the new block stands in front of the stone. For a block on top: `"face": "up"`, or click the floor, `"on": [0, -1, 0]`.
- `summon` is `{"summon": "minecraft:cow", "at": [x, y, z]}`, never one list. `{x} {y} {z}` in a `ctl` command is already the middle of the block.
- A comparator reads the block on its `facing` side. Wire, comparators and torches above the floor need a stone under them.
- What lasts 10 ticks or less is over before the next step reads it (each step costs 5 ticks and more): `tick freeze`, act, `tick step n`, read, `tick unfreeze`.
- The player at z -1.5 picks up what drops within a block or two: count dropped items with the player in spectator mode, and only near them (`@e[type=item,distance=..6]`).
- `place structure` builds on the ground, some 35 blocks under the plot. A village: a bed, a villager and 400 ticks on the plot.
- The right button held for 4 ticks clicks again. The runner slows the game to 3 ticks a second for each right click, so a busy computer has 1.3 s; `try.py` says so at the failure when a click still took longer. A frozen game is not slowed. Where the click is not what is tested, set the state with `data merge`.
- Tests run at 60 ticks a second: a stone button is let go again before the next step reads it. Prove a short pulse with something that keeps it: a `minecraft:copper_bulb` under or behind the button, then its `lit`.
- A container screen without a click, key or `expect_photo` in the scenario is played without a window: `screen` then hangs 60 s and ends the run. Give it an `expect_photo` (a plain `photo` does not count).
- The player picks up what drops beside them at once: read the inventory, not the item entity. After `kill @s`, look with `execute at @s if entity ...`, then `{"ctl": ["respawn"]}`.
- `try.py` says NOT A PASS when fewer scenarios were played than match. Read that line; a 170 s limit fits about 12.
- `expect_photo` takes a NEW picture under its `name`. So it stands at the moment it judges, before the next change to the world. Take the first with `photo`, change the world, then `expect_photo` with another name and `diff_from` or `same_as` the first, always with a `region`: water, terrain that still loads and the hand change by themselves (clouds, chat and the tutorial box are off in test games; `expect_message` still reads the chat). Play it once without the feature: it must fail.
- `use` and `interact` turn the player to the block first, so a `look` before them is lost. A block that takes the player's direction: `tp` the player to that side, then click.
- A `NoAI` mob never moves, whatever pushes it. One that stands still but can be pushed or carried: `"nbt": "{attributes:[{id:\"minecraft:movement_speed\",base:0.0d}]}"`.
- A `data get` reply writes `components` before `id`, and leaves out a component at its default (damage 0). Look for both in any order: `^(?=[\\s\\S]*openblocks:x\\W)(?=[\\s\\S]*floats\\W+2(?![0-9]))`. A yaw of 180 is written -180.
- A block's data: `{"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0]}`; plain numbers are the world's.
- An item's kind (elevator, flag, stencil, height map) is `[custom_model_data={floats:[2.0f]}]`, see decision 19.
- Breaking in creative drops nothing: `{"command": "gamemode survival @s"}` first.
- An entity of ours that is no mob (orb, projectile, golden eye, mounted block): `summon` needs a UUID, `"nbt": "{UUID:[I;77,1,2,4101]}"`, a new one for each, and its own state stands under `"horizon:attachments"`; NBT the engine does not know is dropped.
- `py -3 target/fleet/lint_steps.py` finds most of these mistakes in every contract.
- A block without properties is reported as plain `openblocks:heal`: `openblocks:heal[^a-z]` or `air[^a-z]` never matches; end the pattern with `(?![a-z_])`.
- Wear on a worn item: `{"equip": "openblocks:x", "slot": "head"}`, `{"damage": 4, "type": "minecraft:mob_attack"}`, then `{"command": "data get entity @s equipment.head"}` as `ctl` with an `expect` on `damage`.
- Chest loot: `{"command": "loot give @s loot minecraft:chests/simple_dungeon"}` in a repeated step, many times, then `expect_item` with `">=1"`; choose the count so that chance fails less than once in 1000 runs, and write the sum in the name.
- What a player keeps between sessions (given once): `{"relog": true}`. The first join of the test world happened before the scenario.

## What no step can check

- Sound: `status` counts under `heard` every sound the player has heard since the world was opened, and under `particles` the particles made by type. Save the count at the start and the end and compare: `{"ctl": ["status"], "save": {"name": "heard0", "regex": "(?:openblocks:x\\.y\\W+|(?![\\s\\S]*openblocks:x\\.y)[\\s\\S]*?\\"user\\"\\W+)(\\d+)"}}` (0 when it was never heard), the same as `heard1`, then `{"expect_value": "$heard1 - $heard0 >= 1"}`. Particles of the game are counted without `minecraft:` (`"smoke"`), those of a mod not at all: compare photos. Volume, pitch and how it sounds go into the contract's `use` text for a person.
- Something only `null` or a fake caller reaches: leave it out, say so in the report.
- An attribute that has several parts, one of them such a part: cover the parts that can be tested. The attribute then counts as covered.

## Texts

Display names, chat lines and tooltips are in the original's `lang/en_US.lang`:
`unzip -p D:/Programming/rekkit/assets/agrarian/mods/OpenBlocks-1.7.10-1.6.jar assets/openblocks/lang/en_US.lang | grep -i <name>`

## `covers`

The attribute's text exactly as in `planning/mods/openblocks.features.json`, without the leading `L3: `.

## A report's status

`done` when the file is written, every attribute that a step can test has a scenario, and `make contract-check` names no scenario problem in your file. "in the contract, not in the port" is normal now: no code exists yet. `partial` only when something is left that a fresh agent should do.

## The contract file

- A texture is its path in the jar without `assets/`: `"openblocks/textures/items/devnull.png"`, `"openblocks/textures/models/target.png"`; no `#0`, not `openblocks:devnull`. Several icons: a list.
- Pixels, 0 to 16, in `shape`; `hardness` a number. Facts with no field of their own (opacity, step sound, burn time, tab) go into the text of `java` or `use`; no new keys.
- A setting of the mod: the step `{"settings": {"group.key": value}}`, with the names of the settings table in `planning/mods/openblocks.parts/base.md`. Random ticks: `{"command": "gamerule random_tick_speed 1000"}`, with `"area"` and a `wait`.

## Rules for every test-writer

- You own only the files your prompt names. A second writer does the same names in another folder: never open, list or search another contract folder of this mod, and ignore what a check says about files that are not yours. Nobody else's report is yours to comment on.
- Every number, face and rule comes from the Java, with the spec as the guide: from which cell a box starts, which side does it, which call reschedules, what happens at the limit. Where they differ the Java wins.
- The Java: `D:/Programming/rekkit/assets/decompiled/OpenBlocks-1.7.10-1.6`, the library `OpenModsLib-1.7.10-0.10.1` beside it. Look up a name like `field_1234_a` or `func_1234_a` in `planning/mods/openblocks.names.md` by grep; never guess it.
- Every scenario must be able to fail, with the exact value the Java gives.
- No code of the mod exists: play no scenario, build nothing, start no game. The check: writer A (folder `openblocks.contract`) `make contract-check MOD=openblocks VERBOSE=1 2>&1 | grep "openblocks:<name>:"`; writer B (folder `openblocks.contract_b`) `py -3 target/fleet/check_b.py <name> ...`, because the first one does not read that folder.
- `follow_ups` are only for a mistake in the outline, with the Java line that shows it. A wish for the harness, a sound nobody can test, or a part left out goes into the report's `notes`, never into `follow_ups`.
- Several beads in one prompt: one after the other, each with its brief, file, check and report before the next one starts. Short of budget: report the bead you are on as `partial` with what is missing, and the ones not begun as `partial`, "not started".
- Never commit, never use the issue tracker, never edit `horizon/` or `scripts/`.
- `expect_slot`, `expect_container` and `expect_item` compare the whole id: always `openblocks:<name>` or `minecraft:<name>`, never the short name (seen in the first game run).
- A count of item entities within a large radius (over about 14) also finds what earlier scenarios left on their plots: `kill @e[type=item]` and `wait 5` first.
- `Item`, `PickupDelay` and `Age` of a mod's own entity stand under `horizon:attachments` in its data, not at the top.
- Two scenarios must not share a name, not even in two contracts: the runner counts them as one.
- A cooldown of 10 ticks is over before the next step looks: set a longer one by data, or freeze the game and `tick step`.
- Water carries a dropped item off the test platform within a second: wall the cell in with stone before water flows.
- The crafter puts remainders into the chest under it, beside the result: read them there, not in the crafter's slots.
- `use_item` lets go of a held shift: two sneak uses in a row need mouse clicks.
- `tp` takes a place only: a yaw and pitch in it are ignored and the camera looks straight ahead. Aim with a `look` step after it.
- A photo comparison can pass on something else that moves (a falling leaf, a flame, smoke). Look at both pictures the first time a comparison passes, and choose a side from which only the tested thing moves.
- A tooltip: put the item into `inventory.4` (`item replace entity @s inventory.4 with ...`), then in survival `{"key": "e"}`, `wait` 10 and a photo: the mouse rests in the middle of the screen, over that slot.
- "The game did not start" with `render pipeline ... refused` in `latest.log`: one wrong shader anywhere in the mod stops the whole game, also for the other agent. Read the log's first "failed to load" line; it names the file.
- The `drops` of a `break` reply count stacks that merge twice: count what lies there (`execute positioned {x} {y} {z} run tp @e[type=item,distance=..8] @s`, wait 60, `expect_item`).
- `interact_entity`, `attack` and `entities` do not see an entity a mod declares: aim with `look` and click with the mouse.
- Purple particles (portal) set off the missing-texture alarm: `"no_magenta": false` in that `expect_photo`.
