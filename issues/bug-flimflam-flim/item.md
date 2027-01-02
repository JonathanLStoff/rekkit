---
created: 2026-12-29
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-31
closed_by: conductor
---

# bug: /flimflam with the flim flam enchantment off dereferences an empty registry

CommandFlimFlam takes a random registry entry with no effect given; with the enchantment off the registry is empty and meta is null (crash). Port must answer with an error.

## Resolution

### 2026-12-31T14:26:11Z · @conductor

Done: with the enchantment off /flimflam answers 'Invalid flim-flam name' (openblocks.differences.md).
