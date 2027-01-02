---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a mod's villager profession is named under entity.minecraft.villager

trading.rs 53, lan_trading.rs 166 and villager_identity.rs 18 build entity.minecraft.villager.<whole id>. From my knowledge vanilla uses entity.<namespace>.villager.<path>. en_us.json carries both keys.
