# ThaumRust 3 (`thaumrust_3`)

A magic mod for the Horizon engine: break items down into aspects, cast with wands, do research, craft by infusion and draw on the aura. Its gameplay is based on Thaumcraft 3 by Azanor (Minecraft 1.4.7).

- `src/`: the rules, testable without the engine
- `hooks/`: the engine hooks (`mod_api::Hooks`)
- `content/`: data and assets, packed as `thaumrust_3.hmod`
- `native/`: the native bundle, packed as `thaumrust_3.hnmod`

```bash
cargo test --manifest-path mods/thaumrust_3/Cargo.toml
make check-mods MOD=thaumrust_3
```
