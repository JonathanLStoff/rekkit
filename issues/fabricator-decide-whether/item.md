---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# Fabricator: decide whether heat and craft run without ingredients or molten glass

Java hasWork returns true whenever a plan's recipe matches the ghost grid, so heat rises and energy is spent while inputs or glass are missing; the port must choose the behaviour explicitly.
