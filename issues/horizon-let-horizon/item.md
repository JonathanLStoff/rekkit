---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# horizon: let horizon-ctl report the sounds played (event id, volume, pitch, position)

No sound report was found in the harness docs or other contracts (horizon-ctl --help could not be run to confirm). Without one, the gravity_gun sounds scenarios cannot fail when a sound is missing, wrong or played on a failed pick up. If a command already exists, send sounds.json back to the test-smith to use it.
