---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm contract a: red matter scenarios leave an endless blast running

writer a's red_matter_explosives blast scenarios light it, wait 330 ticks and end without a ban or rustbm lag, and its priming scenarios leave it lit; the original's red matter never ends by itself, so it eats later plots. Stop it before the first check, as contract_b does. red_matter_missile's launcher scenario also ends without a stop. Not checked: whether the harness clears blasts between scenarios
