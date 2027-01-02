---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# Spec: number keys on the infusion altar's output and wand slot

The spec says number keys do not swap with these slots. ContainerInfusionWorkbench#a:121-127 only sets the button to 0 for slots 0 and 1, which for a number key looks like it makes keys 2-9 act as key 1 rather than do nothing. The vanilla container code was not read, so this needs a check before the builder follows the spec.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
