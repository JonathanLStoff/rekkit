# Compact SolRust (`compact_solrust`)

Three solar arrays that make 8, 64 or 512 EU a tick and three solar hats that charge worn electric armour, for
Minecraft 26.4.1 on Horizon. It needs `inrustrialcraft_2`. The behaviour outline is
`planning/mods/compact_solrust.md`.

- `src/`: the rules, with no engine code
- `hooks/`: the rules wired into Horizon (`mod_api::Hooks`)
- `content/`: data and assets

State: a skeleton. The six blocks and items are registered; they do nothing yet and have no art or recipes.

## Licence

GPL v3, as the original: [Compact SolRust](https://github.com/cpw/compactsolars) by cpw, after an idea by Zippinus,
later kept by ProgWML6. The full text is in [LICENSE.txt](LICENSE.txt). All art is drawn new.
