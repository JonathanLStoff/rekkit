---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# lint_scenarios.py crashes on every invocation

it joins paths wrongly (planning/mods/planning/mods/...), so the scenario linter cannot check rustbm.contract files
