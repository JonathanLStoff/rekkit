---
name: horizon-hooks
description: How a Rekkit mod's hooks crate (mods/<id>/hooks, on Horizon's mod_api) wires the mod into the game. Use when writing or reviewing mods/<id>/hooks/src/*.rs, choosing which hook or part a feature needs, or logging an engine gap.
---

# horizon-hooks

## How hooks work

A mod's native side is one crate, `mods/<id>/hooks/`, that implements `mod_api::Hooks` for Horizon 26.4.1. The launcher builds it into the game; there is no wasm and no mixin. Copy the shape of `mods/rusty_nether_ores/hooks/` (small, complete, tested): `Cargo.toml` with `mod_api`, `rekkit_hooks`, `rekkit_core` and the mod's own crate by path, and `src/lib.rs`:

```rust
#[derive(Default)]
pub struct NetherOres;

#[mod_api::horizon_mod]
impl mod_api::Hooks for NetherOres {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) { /* each module's register(r, ctx) */ }
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow { drops::block_drops(level, event) }
}
```

Another crates.io crate (in the hooks crate or the mod's own) must be one the game has: name it in `[dependencies]` with the version of `horizon/Cargo.lock` (`png = "0.18"`); `scripts/package_hooks.py` pins it, and stops on a crate or a version the game lacks.

`lib.rs` only forwards; the behaviour is in one module per system, its rules in plain functions that unit tests can call without a game. The macro subscribes the mod to just the methods it implements.

`mods/<id>/native/mixins/` (NATIVE_HOOKS_API 40, `native_hooks.rs`) is the format of Minecraft 26.3. `rustpower_2` and `example_mod` still carry one. Never write a new one.

## Finding a hook

Do not read or grep `horizon/`. About 970 hooks and 1,800 host methods are indexed:

- `make hook-find TEXT="explosion block"`: the ones whose name or first sentence has every word, with their kind.
- `make hook-show NAME=block_drops`: the declaration, the whole doc, and where our mods use it. Read that use before writing your own. `NAME=<Type>` (`ClipHit`) prints a type the declaration names: never search `horizon/` for one.

The kind says what a hook may do: `listen` hears of it, `cancel` returns `Flow`, `collect` adds to a list, `replace` answers instead of the game. `... part` means it is a method of a part (below), not of `Hooks`.

## Hook or part

| The feature | Use |
|---|---|
| belongs to a block or item of yours | a part attached in `register`: `r.block_part(r.block_key("<id>:x"), X)`, `ItemPart`, `MenuPart`, `FluidPart`. A part given to a block entity type (`block_entity_part`) is its blocks' `BlockPart` too: attaching it to the block as well stops the game at start ("Mod parts refused"). Copy `mods/example_mod/hooks`' test `nothing_the_mod_registers_is_refused`, which finds this without the game |
| is an entity of yours | an `EntityPart`; its type comes from `content/data/<id>/horizon/entity_type/<name>.json` with a vanilla `template`; a mob also needs `r.declare_entity_attributes("<name>", "<template>", vec![...])` in `register`, with the file's own attribute values (they are replaced), or it has no live attributes and logs an error each tick |
| is a recipe `type` of your own | `r.register_recipe_type("<id>:x")` and `r.register_raw_recipe_serializer("<id>:x", "<id>:x")`, or the game skips the files; the machine reads them with `recipes_of_type` |
| touches vanilla's or another mod's things | a method of `Hooks`, returning early for whatever it does not own |
| generates in the world | `r.register_feature_type(name, ...)` and the configured and placed feature files in `content/` |
| needs state on an entity | an `AttachmentType` with a codec (saved with the entity) and `EntityPartState::edit_state` |

## Rules

- **Own namespace.** Return early unless the id starts with `<id>:`, or is in a tag of yours. Never undo what another mod set.
- **Read-only hooks.** Some hooks get a level they may only read (`&dyn LevelHost`): note the position, bounded, and do the work in `server_tick`. Clear the notes in `server_stopped`, or they leak into the next world. `mods/rusty_nether_ores/hooks/src/hazards.rs` does this.
- **Another mod's item or block may be missing.** Ask `ctx.mods().ids()` once in `register` and keep the answer (`settings.rs` there).
- **Registries.** Take keys (`r.block_key`, `r.item_key`) in `register`, never by name each tick.
- **Text colours carry their opacity in the top byte, then blue, green, red**: `0xFFAA_AAAA` is grey, `0xFF55_FFFF` yellow, `0xFF00_00AA` red, and `0xAA_AAAA` draws nothing (`u32::MAX` keeps a tooltip line's own colour). `check-mods` fails on a see-through line, and `contract-check` on a mod that adds tooltip lines with no `expect_tooltip` scenario.
- **No panics and no log lines in normal play**: any WARN or ERROR fails the live harness.
- **A mod's `log::` lines are lost** unless it calls `rekkit_hooks::logging::register()` first in `register` and `logging::write_down(host)` at the end of `server_tick` and `server_stopping`, as `mods/example_mod` does. A line that a tick would repeat is written once.
- Settings are the original's config defaults as constants; one that is off by default is not written.

## Checking

- `make hooks-cargo MOD=<id>` (its unit tests; `CMD="clippy --all-targets -- -D warnings"` to lint; plain `cargo` on hooks/ finds no `horizon/` in a worktree), then `make check-mods MOD=<id>`.
- A passing unit test does not show that a hook fires. `scripts/qa/native_build.sh <id> <nightly tag>` builds the game and `scripts/qa/run_part.py` plays the contract's scenarios in it (the port-mod skill, "Live test").

## Logging an engine gap

Never edit `horizon/`. First look twice with `make hook-find`: most of what looks missing has another name. A gap is a follow_up in your report; the conductor files it as a bug labelled `horizon`:

```json
{"title": "horizon: <feature> for <id>", "type": "bug",
 "why": "Needed for: spec section / registry entry. Missing: what the engine lacks. Proposed hook: fn <name>(...). Workaround: what the mod does meanwhile, or deferred."}
```
