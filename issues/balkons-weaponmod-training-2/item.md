---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# balkons_weaponmod: training dummy scenarios with /damage cannot pass on Horizon as it is

'50 damage without an attacker breaks the dummy' and 'keeps its wear after a chunk reload' hurt it without an attacker; if they use /damage, the engine does not tell a mod's entity of it. Use blasts or falls, or wait for the engine gap.
