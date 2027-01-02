---
created: 2026-11-19
updated: 2026-11-19
type: task
status: open
priority: high
epic: horizon-api-migration
---

# Rebuild example_mod as a new-API native template

## Description

Regenerate mods/example_mod from cargo horizon-mod new --template native: flat layout, horizon-mod.toml, impl Hooks with #[mod_api::horizon_mod]. Remove native/ and horizon-native.json, drop the .hnmod artifact. It is the shape every agent copies.
