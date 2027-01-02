---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# harness: the config step (harness_config_step) is needed for gravity_gun's four fuel-on scenarios

They set gravigun.graviGunFuel to 1 with {"ctl": ["config", "gravity_gun", ...]}. They are marked "with": ["harness_config_step"], so they are skipped in a session without it and fuel stays unproven until it exists.
