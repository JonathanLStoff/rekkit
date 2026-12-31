# RustBM (`rustbm`)

Rekkit port of ICBM 1.0.6.168 for Minecraft 1.4.7 (original author Calclavia) to the Horizon engine (26.4.1).

- `Cargo.toml`, `src/`: pure Rust domain crate (single package, `rekkit_core` shared code).
- `hooks/`: `mod_api::Hooks` implementation against `horizon/`; glue per block kind in `hooks/src/glue/`.
- `content/`: content manifest (`horizon-mod.toml`, game 26.4.1), assets and data.
- `asset-map.json`, `horizon-registry.toml`: texture mapping and registry page metadata.

Check: `make check-mods MOD=rustbm`, `cargo test -q --manifest-path mods/rustbm/Cargo.toml`.
