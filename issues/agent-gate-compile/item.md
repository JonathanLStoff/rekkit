---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# agent-gate: compile the packed bundle, not only the repo

agent-gate and check-mods passed while the packed bundle failed with 12 errors, because an include of content/ with a path that is not a plain literal (concat!) resolves in the repo but not in the bundle. Packing the mod and running cargo check on the result, or refusing content/ includes outside cfg(test), would catch it.
