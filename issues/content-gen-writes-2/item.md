---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# content-gen writes 'Gravity Gun (Supercharged)' although the contract's name is 'Gravity Gun'

planning/mods/gravity_gun.contract/supercharged_gravity_gun.json line 3 says 'Gravity Gun'; the outline entry's name is 'Gravity Gun (Supercharged)', which is probably where the generator takes it from. Regenerating the key would bring the wrong name back.

## Resolution

### 2026-12-28T17:32:02Z · @conductor

The outline's name is corrected to Gravity Gun, so content-gen writes the right one.
