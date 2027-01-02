---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: 'drops itself' scenarios of the seven supplied ores fail when the supplier mods are loaded

These have no 'with' and expect the ore block without Silk Touch, but with the supplier installed the Java drops the item (BlockNetherOres.java:67-68). They need a way to skip when a mod is present, or a session without the suppliers: uranium: an iron pickaxe gets the drop, a stone one nothing; uranium: drops itself, once, with Fortune III too, and gives no experience; uranium: a stone pickaxe gets nothing, an iron one the drop [b]; uranium: drops exactly one of itself, with Fortune III and Silk Touch too, and no experience [b]; nikolite: an iron pickaxe gets the drop, a stone one nothing; nikolite: drops itself, once, with Fortune III too, and gives no experience; nikolite: a stone pickaxe gets nothing, an iron one the drop [b]; nikolite: drops exactly one of itself, with Fortune III and Silk Touch too, and no experience [b]; ruby: an iron pickaxe gets the drop, a stone one nothing; ruby: drops itself, once, with Fortune III too, and gives no experience; ruby: a stone pickaxe gets nothing, an iron one the drop [b]; ruby: drops exactly one of itself, with Fortune III and Silk Touch too, and no experience [b]; peridot: an iron pickaxe gets the drop, a stone one nothing; peridot: drops itself, once, with Fortune III too, and gives no experience; peridot: a stone pickaxe gets nothing, an iron one the drop [b]; peridot: drops exactly one of itself, with Fortune III and Silk Touch too, and no experience [b]; sapphire: an iron pickaxe gets the drop, a stone one nothing; sapphire: drops itself, once, with Fortune III too, and gives no experience; sapphire: a stone pickaxe gets nothing, an iron one the drop [b]; sapphire: drops exactly one of itself, with Fortune III and Silk Touch too, and no experience [b]; sulfur: an iron pickaxe gets the drop, a stone one nothing; sulfur: drops itself, once, with Fortune III too, and gives no experience; sulfur: a stone pickaxe gets nothing, an iron one the drop [b]; sulfur: drops exactly one of itself, with Fortune III and Silk Touch too, and no experience [b]; saltpeter: an iron pickaxe gets the drop, a stone one nothing; saltpeter: drops itself, once, with Fortune III too, and gives no experience; saltpeter: a stone pickaxe gets nothing, an iron one the drop [b]; saltpeter: drops exactly one of itself, with Fortune III and Silk Touch too, and no experience [b]

## Resolution

### 2026-12-28T01:49:38Z · @conductor

The scenarios carry "without" for the seven suppliers and were skipped in the five-mod run.
