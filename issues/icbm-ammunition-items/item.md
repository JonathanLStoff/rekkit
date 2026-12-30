---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:sentry_turrets-ammo
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-contracts-sentry', '@icbm-contracts-sentry-2', '@icbm-turret-platform', '@icbm-platform-screens']
---

# rustbm: Ammunition items: four metas

Register the four ammo metas as one item (no durability, creative list of four, icon = base + meta, stack size 64, names ammo.<meta>). Done: make contract-check clean for the four ids; their level 2 and 7 scenarios pass.

Size: ~80k tokens.
Covers: bullet_shell, bullet, railgun_bullet, antimatter_bullet
Read first: spec Sentry turrets: ammunition
Java: ItemAmmo#d, ItemAmmo#b, ItemAmmo#a
Files: mods/icbm/src/sentry/ammo.rs, mods/icbm/hooks/src/glue/sentry/ammo.rs
