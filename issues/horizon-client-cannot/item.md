---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: a client cannot tell what another player is using

LivingRef::used_item_hand answers on a client for the local player only, so the smoke spiral of the Sword of the Zephyr is seen by its holder alone; in the original every player near sees it (ItemElementalSword:59-71 runs for each player on each client). Without the engine, a message of our own in src/net.rs would do.
