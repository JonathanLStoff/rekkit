---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# harness: let a scenario set a mod's settings (gravity_gun graviGunFuel 1)

Three scenarios in fuel.json need fuel on. No documented step sets a mod's config, so I put "settings": {"gravigun.graviGunFuel": 1} on them, a key I made up; contract-check accepts it but nothing documented reads it. Until the harness writes it to the Common config (and restores the default after), these three fail. Each contains a check that fails if fuel is off.
