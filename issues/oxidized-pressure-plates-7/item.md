---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: obsidian-pressure-plates
labels:
- mod:oxidized_pressure_plates
- role:hook-engineer
closed: 2026-12-29
closed_by: conductor
commits:
- hash: '00735029'
  summary: make the shrouded sprites at load time from the active packs
---

# oxidized_pressure_plates: make shrouded sprites from active packs

The user, 2026-12-28 (relayed): "Make them at load time"; and "if a player is using a resource pack, the pressure plates use the texture from it."

Hooks: register_sprite_sources adds `oxidized_pressure_plates:faded`; sprite_source_read answers each atlas entry of that type with the texture's first frame from the active packs, every pixel's alpha multiplied by the entry's alpha.

## Acceptance Criteria
- [ ] Without a pack: vanilla's exact colours at alpha 28 (world) and 128 (item): unit test and live photo
- [ ] With a pack: that pack's textures, faded the same way, at start and when switched on while playing
- [ ] Unit tests: 32x32 kept; own transparency multiplied; animated strip gives its first frame, unsquashed; an unreadable texture falls back to the next pack; no panic

## Comments

### 2026-12-29T00:03:30Z · @hook-engineer

[hook-engineer] partial: The shrouded sprites are made at load time from the player's resource packs, tested in unit tests only; the package cannot compile yet, because scripts/package_hooks.py silently leaves the png crate out.
Files: mods/oxidized_pressure_plates/hooks/src/shroud.rs, mods/oxidized_pressure_plates/hooks/src/lib.rs, mods/oxidized_pressure_plates/hooks/Cargo.toml, mods/oxidized_pressure_plates/hooks/Cargo.lock
STATUS: partial. HOOKS: register_sprite_sources -> registers oxidized_pressure_plates:faded; sprite_source_read -> decodes the highest readable pack's PNG, cuts the first shown frame, multiplies the alpha, pushes Pixels. GAPS: ResourceReader does not say which pack a file is from. CHECK: hooks-cargo test pass (20, 13 of them new); clippy -D warnings pass; fmt pass; package_hooks.py 050b304 exits 0 but FAILS its purpose: the packaged Cargo.toml and Cargo.lock have no png, while the packaged src/shroud.rs uses it. make check-mods not run (not in the brief). Not tried in a game. Choices: a texture decoding to over 64 MiB of RGBA (more than 4096x4096) counts as unusable; an unreadable .mcmeta or a non-numeric width/height keeps the whole image; one of width/height given alone takes the other from the image, as vanilla. hooks/Cargo.lock: flate2 set to 1.1.11, Horizon's version (cargo had picked 1.2.0). Different from the brief: the lock file in horizon/ is Cargo.lock, not Horizon.lock.

## Resolution

### 2026-12-29T06:26:42Z · @conductor

Done in hooks/src/shroud.rs, 13 unit tests; played in the full isolated run on 6b593804 (6932 actions, 0 skipped, 88/88 neighbour checks; errors only Horizon's own warnings). The one known gap is Horizon's: horizon-resourcereader-cannot.
