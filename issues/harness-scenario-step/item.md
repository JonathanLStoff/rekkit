---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun
closed: 2026-12-28
closed_by: conductor
---

# harness: a scenario step that sets a mod's setting

The fuel-on attributes of gravity_gun (and grab modes later) need graviGunFuel 1; planning/harness.md lists no step for settings.

## Comments

### 2026-12-28T17:03:41Z · @conductor

In progress in the gravity_gun worktree: steps relog, settings, block_tag in scripts/e2e_harness.py. gravity_gun's contracts then use {"settings": {..}} in place of ctl config, and block_tag in place of ctl data-pack; the scenarios tagged with harness_config_step / harness_data_pack_step lose the tag.

## Resolution

### 2026-12-28T18:27:00Z · @conductor

relog, settings and block_tag steps: 2c9dc084 on feat/gravity_gun. settings still to be proved live.
