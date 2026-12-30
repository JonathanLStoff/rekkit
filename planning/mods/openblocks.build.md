# OpenBlocks: rules for the agents that write the code

Read this once, before your first bead. It holds for every coding ticket of this mod (step 3).

## How to work

- One bead after the other, each finished before the next: data, then code, then its scenarios played, then its report. For each bead run the `make fleet-task` line your prompt gives; read only what the brief names and what a failure points at.
- Your budget is 500k tokens of context, 3M billed and 250 turns. Finish a bead completely, played in the game, before the next; leave no broken build behind. Write each file whole, build once, fix what fails.
- You own the files your tickets name: your group's folders `mods/openblocks/src/<group>/`, `mods/openblocks/hooks/src/<group>/` and your names' files under `mods/openblocks/content/`. `hooks/src/lib.rs` calls every module's `register` already; when an engine hook you need is not forwarded there, add only that forward, in one small edit, and name it in your report. Another agent works at the same time in another group: never touch its files, never tidy up `lib.rs`.
- Shared files (`en_us.json`, tags, `asset-map.json`, the creative tab) belong to the base group. What you need there goes in the report, unless your prompt says you may write it.
- Do not commit, do not use the tracker.

## What wins

1. The decisions 1 to 19 in `planning/mods/openblocks.groups.md`, and its part "Screens".
2. The "Conductor's answers" at the end of your group's page `planning/mods/openblocks.parts/<group>.md`.
3. The contract `planning/mods/openblocks.contract/<name>.json`: facts and scenarios, already checked against the Java. Never edit one. Where the Java says otherwise, follow the Java and report the line as a follow_up.
4. The outline.

Vanilla names (`func_...`) and "Engine features already found": `planning/mods/openblocks.names.md`. Block-state names and how scenario steps work: `planning/mods/openblocks.steps.md` (read the parts you need). An engine gap is one only after `make hook-find TEXT="..."` finds nothing.

## The code

- Do what the Java does, with its numbers, each from a line you read. Bugs that crash, freeze, lose or double items are fixed, and the report says so.
- Pure rules (numbers, choices, state) go in the domain crate with unit tests; the hooks only read the world, ask the rule and write the world. Every hook checks the `openblocks:` name first.
- What a block entity saves goes through one place, so that it survives a chunk reload; bad saved data is clamped or ignored, never a panic.
- Settings are read through `src/base/config.rs` (its head says how); a setting may change while the game runs.
- Copy the shapes that exist: items and recipes like the eleven materials (`content/data/openblocks/horizon/item/beam.json`, `recipe/beam.json`), models and item files by `make content-gen`, machines and screens like `mods/thermal_expansion/hooks/src` and `mods/oxidized_shards`. Use `rekkit_core` and `rekkit_hooks::game::Game` instead of writing your own.
- Burn time needs no code: in the block's or item's file `"components": {"minecraft:cooking_fuel": {"burn_time": 300, "speed_multiplier": 1.0}}`. Every Material.wood block needs it.
- A block hook cannot drop items: `hooks/src/simple/later.rs` keeps drops, chains and fire until the end of the same tick. A block that needs its support drops as in `hooks/src/redstone/`.
- The engine keeps ONE set of collision exclusions for each player, and `simple::ropeladder::player_tick_pre` sets it: whoever else needs it (imaginary blocks) adds its boxes there.
- The library's grey panel and slots (`openblocks:gui/components`): as in `hooks/src/redstone/bigbutton_screen.rs`; the second screen that needs them moves that part to `hooks/src/base/panel.rs` and both use it.
- Comments say why, not what. No `todo!`, no stub that looks finished: what you leave out stands in the report.

## Building and playing

- Only through `bash scripts/qa/native_build.sh openblocks`, `py -3 scripts/qa/try.py openblocks <run name> '<regex of names>'` (no `^`; scenario names have spaces where ids have underscores, so compare its "scenarios match" count with your contracts; `--drawn` for clicks, keys, photos), `suite.sh` and `make hooks-cargo MOD=openblocks`; `cargo test` and `cargo clippy` for the domain crate as the brief says. A tool that takes a mod gets `openblocks` named (`scripts/qa/contracts_visual.py` without one rewrote another mod's contracts). Never set `REKKIT_GAMES`, never go round the locks, never run the full suites.
- Format each of your files when you write it (`rustfmt --edition 2021` under `src/`, `--edition 2024` under `hooks/src/`). If the stop gate refuses your report because of another agent's unformatted file, format exactly that file, say so and hand in; never wait for its owner.
- A build takes about a minute. If it fails in a file that is not yours, wait two minutes, try once more, then report it.
- Play every scenario of your names before the report. For each failure read `py -3 scripts/qa/try.py --why <run name>` and say which it is: your code (fix it), the scenario (a follow_up with the reason), or something another group still has to write (name it).
- A scenario that passes proves little if the feature could be missing: look at one drawn picture of each new block and screen beside the original's texture.

## The report

`target/fleet/inbox/<bead>.json`, one for each bead as soon as it is finished. `notes`: what was played (passed of total, each failure with its cause), what is left out and why, what only a person can judge (sounds, particles, looks), what you need in shared files. follow_ups: one for each mistake in the outline, a contract or the engine.
