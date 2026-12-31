---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: pressed-state checks rejected by the linter (glass plate, glass button)

scripts/qa/lint_scenarios.py flags scenarios whose only check is expect_block powered=true/false as placeholders. The press is real behaviour, so the linter rule needs a step that reads the powered state (or a rule that accepts it).
