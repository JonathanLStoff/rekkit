---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# horizon: a general entity's own /summon data reaches its mod, for ferris_weaponry

Needed for: the cannon_ball contract's powered-cannon scenario, which summons {Powered:1b}. Missing: unknown keys are dropped when the row loads. Until then that scenario cannot pass as written; the saved attachment form {"horizon:attachments":{ferris_weaponry:{cannon:{value:{load:-1,powered:1b}}}}} may work with /summon, not tried.
