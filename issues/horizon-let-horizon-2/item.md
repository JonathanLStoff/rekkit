---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# horizon: let horizon-ctl report the sounds played (id, volume, pitch, position), also with HORIZON_NO_AUDIO=1

No way to read played sounds was found, so the gravity_gun sounds scenarios cannot fail when a sound is missing, wrong or played on a failed pick up. First check horizon-ctl --help, which I could not run. Once it exists, add expectations to both contracts' sounds.json.
