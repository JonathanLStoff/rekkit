---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks: read the settings file with the toml crate

mods/openblocks/Cargo.toml has no toml dependency (gravrust_gun has toml = 1). With it the small reader in config.rs can go.

## Resolution

### 2026-12-30T03:10:16Z · @conductor

Done: config.rs reads with the toml crate.
