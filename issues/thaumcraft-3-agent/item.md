---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: agent-gate fails on formatting of arcane_ear.rs, arcane_levitator.rs and warding.rs

cargo fmt --check reports mods/thaumrust_3/src/arcane_ear.rs:215, src/arcane_levitator.rs:81 and :88, and hooks/src/glue/blocks/warding.rs:13 and :495. Other tickets own them; the gate stops there for everyone.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-format.
