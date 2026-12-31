---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: enchantment, gear and potion aspects join by the larger amount, not by adding

ThaumcraftCraftingManager:407-598 uses ObjectTags#merge throughout: Sharpness II on an iron sword leaves Weapon at 8, Sharpness V makes it 10. The sections 'Bonus aspects of gear' and 'Aspects worked out from recipes' do not say so, and a port that adds would be wrong.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
