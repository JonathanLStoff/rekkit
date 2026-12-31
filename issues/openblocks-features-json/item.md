---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks features.json: scaffolding tick attribute says 'random or scheduled', the original never schedules one

Decision 14 in planning/mods/openblocks.groups.md says scaffolding ticks at random only; BlockScaffolding.java lines 25-30 (func_149674_a) is the only tick and nothing in the original schedules a tick for it. The outline text should say 'random'. Covered here by the random part.

## Resolution

### 2026-12-30T01:04:10Z · @conductor

Corrected in the features file: random tick only (decision 14).
