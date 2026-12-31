---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_platform-screens
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-turret-platform', '@icbm-platform-terminal', '@icbm-platform-access']
---

# rustbm: Platform screens: tabs, ammunition, terminal, access (hooks)

The 26.4.1 hooks for the three screens and the tab bar: tab buttons at x-22 and y+0/22/44/66 (Terminal GUI 1, Access GUI 2, Protection and Ammunition GUI 0, Protection kept as in the Java), screen closes when no turret, ammunition screen title, energy text in green or red, 15-line consoles at (25,16) and (15,25), command field 135x11 at (12,165) max 30, arrows at (151,21) and (151,152), wheel +/-2, keys, Escape, Enter sends the command, access row click steps the level and Enter adds or removes. Each screen sends its own namespace events only (sentry is rustbm:). Done: contract-check clean for the platform features; the level 4 scenarios pass.

Size: ~170k tokens.
Covers: platform_terminal, platform_access
Read first: spec sentry_platform: screens
Java: GuiPlatformBase:14-87, GuiPlatformSlots:10-48, GuiPlatformTerminal:12-128, GuiPlatformAccess:18-184
Files: mods/icbm/hooks/src/glue/sentry/terminal.rs, mods/icbm/hooks/src/glue/sentry/access.rs, mods/icbm/hooks/src/glue/sentry/ammo.rs
