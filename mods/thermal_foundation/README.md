# Thermal Foundation

Machines and power for Rekkit, built for the Horizon engine (26.4.1).

## Layout

- `Cargo.toml`, `src/lib.rs`: the domain crate (`thermal_foundation`).
- `hooks/`: the Horizon hooks crate that registers the mod with the game.
- `content/`: the content mod (`horizon-mod.toml`, assets, data). It holds no code.
- `rekkit-release.json`: release metadata.

## Building

```bash
make hooks-cargo MOD=thermal_foundation ARGS="check"
python scripts/package_hooks.py thermal_foundation
```
