# Balkon's Weapon Mod (`balkons_weaponmod`)

Rust port of Balkon's WeaponMod 8.6.0 (Tekkit Classic, Minecraft 1.2.5) for the Horizon engine: 48 items and 12 entities, no blocks.

**Status:** skeleton only. No items, entities or weapon rules are in yet.

- `src/`: the mod's rules, without the engine.
- `hooks/`: the hooks crate (`mod_api::Hooks`) that wires them into the game.
- `content/`: the manifest, data and assets.
- `asset-map.json`: where each texture and sound comes from.

The outline is `planning/mods/balkons_weaponmod.md`; the item contracts are in `planning/mods/balkons_weaponmod.contract/`.

```bash
make check-mods MOD=balkons_weaponmod
make package-mod MOD=balkons_weaponmod
```
