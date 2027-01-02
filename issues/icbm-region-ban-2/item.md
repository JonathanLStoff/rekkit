---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: region ban is not read by the railgun

railgun.rs line 221 is a shortcut: no protection region is read, so 'railgun: a block in a railgun ban region is skipped' fails (stone destroyed under 'rustbm ban ... global'). The Java checks isProtected (ban_global or ban_railgun) before any break or explosion. Upgrade when regions are stored.
