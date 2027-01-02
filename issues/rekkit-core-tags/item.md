---
created: 2026-12-28
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: rekkit-core-3
labels:
- core
- for:icbm
closed: 2026-12-30
closed_by: conductor
---

# rekkit_core: tags for sulfur dust, bronze plate, uranium ingot, batteries, antimatter gram and strange matter; recipes for incendiary, sonic, nuclear, emp, antimatter and red_matter name these conventional tags and will not match until they exist

RustBM recipes in mods/icbm/gen_carriers.py use dustSulfur, plateBronze, ingotUranium, battery, antimatterGram and strangeMatter oredict names

## Resolution

### 2026-12-30T08:21:06Z · @conductor

Settled 12-30 without a shared-crate change (slice icbm-p14-fix): in suite p13s the only rustbm ingredient tags no mod fills were c:dusts/antimatter, c:dusts/strange_matter and c:plates/bronze. The first two recipes now load only while a mod fills the tag; sonic explosives take bronze ingots. Sulfur dust, uranium ingot and battery tags gave no warning. Policy section 28.
