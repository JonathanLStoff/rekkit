---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: icbm-3-code
closed: 2026-12-28
---

# blasts: a multi-call blast loses its state on reload

After a reload the saved call starts over with a new struct, so the nuclear crater list collected in earlier calls is gone and the crater is partial. Save the crater (or recast the earlier calls) in the blast's saved form.
