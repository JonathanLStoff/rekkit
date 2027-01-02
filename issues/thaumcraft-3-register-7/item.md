---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: register the world tint of the 16 warded stones

The model has tintindex 0, but a placed block gets its colour only from register_block_tint_sources. hooks/src/lib.rs:527 calls infused_stone::tints only, so placed stones are drawn without their colour. Add a tints function to glue/blocks/warded_stone.rs with VanillaTint::Constant of each contract colour, as infused_stone.rs:31 does. Belongs with thaumcraft-3-warded-14.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-wire-4.
