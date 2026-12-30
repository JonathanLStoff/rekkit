---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: anvil_cost of Haste, Potency and Treasure is 4, probably 0 in the original

Severity low. Owner: content-author. Port: enchantment/haste.json, potency.json and wandfortune.json have anvil_cost 4. Java: Config.java:458, 470 and 474 give them weights 4, 3 and 3. From memory, the 1.4.7 anvil prices only weights 1, 2, 5 and 10 (8, 4, 2, 1 a level) and leaves any other weight at 0, or 1 from a book; the vanilla source is not in assets/decompiled, so this is not confirmed. Charging, Frugal and Repair (weights 2, 5, 2) have 4, 2 and 4, which fits that table. Fix: confirm, then set 0, or note 4 as a deliberate choice.

## Resolution

### 2026-12-28T21:43:21Z · @conductor

In tc3-haste-air / tc3-axe-shovel; guests who open doors stay as a deliberate difference (spec).
