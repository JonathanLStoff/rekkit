---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: confirm the rocket launcher's energy NBT key and max joules from ItFaSheQi, then fix the launch scenario's give line

The launch scenario assumes custom_data={energy:100000}; a wrong key makes the launch test fail for the wrong reason
