---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: obsidian-pressure-plates
labels:
- step:7
- mod:oxidized_pressure_plates
closed: 2026-12-28
---

# oxidized_pressure_plates: cleanups after the rename (struct name, description, MOD_ID)

From parity-critic (Recheck: pass), three minor cleanups. Do them after the live run, with whatever it finds.

1. hooks/src/lib.rs: rename the struct `ObsidianPressurePlates` to `OxidizedPressurePlates`, and the names in its doc comment.
2. content/horizon-mod.toml description says only "Pressure plates made of obsidian." Use: "Pressure plates that only players or only mobs can press, with silent and shrouded variants." Also in horizon-registry.toml if it repeats it.
3. hooks/Cargo.toml: the dependency `plates` is unused; use `plates::MOD_ID` for the namespace, as rusty_nether_ores does.

## Comments

### 2026-12-28T16:58:33Z · @hook-engineer

[hook-engineer] done: Renamed the hooks struct to OxidizedPressurePlates, replaced the old description, and took the hooks' namespace from plates::MOD_ID.
Files: mods/oxidized_pressure_plates/hooks/src/lib.rs, mods/oxidized_pressure_plates/hooks/src/plate.rs, mods/oxidized_pressure_plates/hooks/Cargo.lock, mods/oxidized_pressure_plates/content/horizon-mod.toml, mods/oxidized_pressure_plates/horizon-registry.toml
STATUS: done. HOOKS: unchanged; plate_of still accepts only ids in oxidized_pressure_plates:. The struct had no doc comment to change. In horizon-registry.toml the old sentence was in `summary`, not `description`, so `summary` got the new one. Cargo.lock: cargo updated the mod's own version 0.1.3 -> 0.1.4 to match its Cargo.toml. GAPS: none. CHECK: make hooks-cargo tests pass (7); clippy --all-targets -D warnings pass; rustfmt --check pass; cargo test on the mod's own crate pass (11). make check-mods and the game were not run.

### 2026-12-28T16:58:33Z · @conductor

Report filed, status not changed to done: issuectl close oxidized-pressure-plates-3: Error: validation: issue oxidized-pressure-plates-3 already has a closing status (fixed); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).
