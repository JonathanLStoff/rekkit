---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: content file horizon/menu/arcane_bore.json is missing

The bore's container names the menu thaumrust_3:arcane_bore, but content/data/thaumrust_3/horizon/menu has no arcane_bore.json. It needs {"slots": 2}, like hungry_chest.json. Without it the screen is not expected to open, so 'arcane bore opens its screen' and '[b] bore screen' would fail; what the engine does with an undeclared menu was not checked. Content is not a path of the domain-builder.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
