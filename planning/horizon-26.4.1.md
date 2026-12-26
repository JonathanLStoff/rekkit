# Moving to the newest Horizon (Minecraft 26.4.1)

Checked 2026-12-23 against upstream `504e629dd3ae6df05644cea6d19436d626473097`
(separate clone in `target/horizon-latest`; the `horizon/` submodule is still pinned at
`ed102e0592eded5585c610c205488f771f52ac40`, 26.3, native hooks API 40).

## What changed upstream

- Game version 26.3 -> 26.4.1.
- `native/`, `horizon-native.json` and `horizon-mixin.toml` are gone. A native mod is one
  crate implementing `mod_api::Hooks` with a flat `horizon-mod.toml` package; mixins are
  `[[native.mixin]]` rows in that manifest. `game/native_hooks.rs` is now a directory.
  See upstream `docs/modding/src/how-to/native-mods/`.

## Done for rustpower_2: `mods/rustpower_2/hooks/`

Type-checks against the newest `mod_api` (no mixins): block entity ticks for every machine
in the old registry, container slots, redstone signals, tick/random-tick suppression,
facing on placement, screwdriver/voltmeter, sickle.

    cd mods/rustpower_2/hooks && CARGO_TARGET_DIR=../../../target/hooks-latest cargo clippy

Also ported: screens, screen clicks and hover text, menu buttons, item tooltips.
Never run in game, and no tests: upstream's `mod_api::testing` fake world has no block ids or
state properties, which these machines need. Not yet ported from the old bundle:
the item-capability side of canvas/seed bags.

Since then: the computer blocks, every machine's drawn screen, terminal typing, menus and
clicks (`glue/computer.rs`, `screens.rs`). `python3 mods/rustpower_2/hooks/port_glue.py`
derives `glue/{logistics,machines,movers,tubes}.rs` from `native/`; edit them there.

`python3 scripts/package_hooks.py rustpower_2` assembles the flat 26.4.1 package in
`target/package/rustpower_2` (content, hooks, domain and core crates). It passed `cargo check`
with `.horizon/sdk/api` linked to the clone; the launcher has not built it. Remove that link
before packing it.

## For a person

1. Move the submodule pin (agents may not):
   `git -C horizon fetch && git -C horizon checkout 504e629dd3ae6df05644cea6d19436d626473097`.
2. Then the repo needs: the harness, `check-mods`, the contract checker, `setup.sh`
   (26.4.1 resources: play 26.4.1 once in the official launcher), the release workflow,
   every mod's package layout, and `rekkit_core` docs that name API 40.
3. Decide how the package is assembled: the new format wants `horizon-mod.toml`,
   `assets/`, `data/`, `Cargo.toml` and `src/` in one flat crate. Today content, domain
   crate and hooks are three folders; `scripts/package_hooks.py <id>` is a stopgap that vendors them.
4. Check `content/` data against 26.4.1's formats (not verified).
