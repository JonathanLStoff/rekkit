---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# short() joules formatter is duplicated in glue/emp.rs and glue/launcher.rs

Both copies must stay identical; move it to glue/field.rs or glue/machine.rs and make emp.rs and launcher.rs use it. Not done here because emp.rs is not owned by this bead.
