# MRFS (Modular Rust Forcefield) (`mrfs`)

A modular force field system for Minecraft 26.4.1 on Horizon. The behaviour outline is `planning/mods/mrfs.md`.

- `src/`: the rules, with no engine code
- `hooks/`: the rules wired into Horizon (`mod_api::Hooks`)
- `content/`: data and assets

State: a skeleton. The mod loads and logs; it has no blocks, items or recipes yet.

## Upstream Credits

Built from the behaviour of Modular Force Field System, developed by Thunderdark, later led by Calclavia, with work by
Lightone, mistaqur, samrg472, TheMike, Matchlighter and immibis. The archives checked (for 1.4.7 and 1.2.5) state no
licence and ship no licence file. No code is ported from them.

## Licence

MIT. The full text is in `LICENSE.txt`.
