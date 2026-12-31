---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
labels: [horizon]
---

# horizon: the world data preload logs tag errors for a mod's enchantments

horizon-client/src/game/world/world_loading.rs (preload_world_data, preload_launch_world) and network/lan/sync.rs read the enchantment tags on a warm-up thread without the mods' enchantments: "Couldn't load tag minecraft:non_treasure as it is missing following references: thaumrust_3:potency ..." (6 ERROR lines), though the world itself has them. Seen 2026-12-28 on 241c96ae, with content only. Worked round with optional entries.
