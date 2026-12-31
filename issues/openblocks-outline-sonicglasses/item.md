---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: sonicglasses has no level-2 attribute for its durability

ItemSonicGlasses is an ItemArmor with the iron material (ItemSonicGlasses.java:22-25, super(ArmorMaterial.IRON, 2, 0)), so it has durability (165) and takes damage when its wearer is hurt; the outline lists no L2 attribute for it, so make contract-check asks for a level-2 scenario that has no attribute to cover.

## Resolution

### 2026-12-30T00:47:18Z · @conductor

Added to the outline as a level 2 attribute (iron helmet, 165 uses, 2 armour points).
