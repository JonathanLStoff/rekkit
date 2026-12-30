# Charging RustBench (`charging_rustbench`)

Three tiers of bench that charge electric items from EU, for Minecraft 26.4.1 on Horizon. It needs
`inrustrialcraft_2`. The behaviour outline is `planning/mods/charging_rustbench.md`.

- `src/`: the rules, with no engine code
- `hooks/`: the rules wired into Horizon (`mod_api::Hooks`)
- `content/`: data and assets

The three benches (`charging_bench_mk1`, `_mk2`, `_mk3`) are in.

The upstream mod names no licence and is treated as All Rights Reserved: this is an independent implementation of
its gameplay behaviour under the MIT licence, with no upstream code and with all art drawn new.
