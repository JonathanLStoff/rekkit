---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: alumentum-3 must not attach a second dispenser part

lib.rs already attaches the part Dispenses to thaumrust_3:alumentum, calling projectiles::dispense_alumentum. The ticket for use_items.rs also covers dispensers: it should leave dispense_item out, or move the part there.

## Resolution

### 2026-12-28T04:56:52Z · @conductor

Now in the text of the tickets it-alumentum and it-wand-frost-hellrod.
