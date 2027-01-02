---
created: 2026-11-19
updated: 2026-11-19
type: task
status: open
priority: high
epic: horizon-api-migration
---

# Rewrite rustpower_2 glue as Hooks and Part impls

## Description

Replace native/mixins/rustpower_2/*.rs with Hooks/Part code per the hook map; flatten the layout, write horizon-mod.toml, move content into assets/ and data/. Keep mods/rustpower_2/src domain code unchanged. Depends on migrate-redpower-hook-map and migrate-example-mod.
