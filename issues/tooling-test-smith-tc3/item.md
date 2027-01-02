---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# tooling: test-smith brief for thaumrust_3 items lacks the contract format and most of the item classes

The brief for thaumcraft-3-phials-2 had only ItemEssence#onItemUseFirst and ItemJarFilledItem#onItemUse. Sprite, stack size, name and tint code, ItemWispEssence, EnumTag and the contract format had to be fetched separately.
