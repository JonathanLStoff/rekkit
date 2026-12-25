---
created: 2026-11-19
updated: 2026-11-19
type: task
status: open
priority: normal
epic: horizon-api-migration
---

# Check rekkit_core and mod crates for old hook types

## Description

Grep crates/rekkit_core and mods/*/src for imports of the old native hook types or mixin out-parameter shapes. Fix any that break; otherwise record it as unaffected.
