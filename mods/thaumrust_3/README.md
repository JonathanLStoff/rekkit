# ThaumRust 3 (`thaumrust_3`)

A Rust port of Thaumcraft 3 (Minecraft 1.4.7) for the Horizon engine. Only the skeleton exists so far.

- `src/`: the rules, testable without the engine
- `hooks/`: the engine hooks (`mod_api::Hooks`)
- `content/`: data and assets, packed as `thaumrust_3.hmod`
- `native/`: the native bundle, packed as `thaumrust_3.hnmod`

```bash
cargo test --manifest-path mods/thaumrust_3/Cargo.toml
make check-mods MOD=thaumrust_3
```
