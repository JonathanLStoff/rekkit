---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the iron guardian's Players switch must stay off when PvP is off

Medium. Owner: hook-engineer (with domain-builder-pro for the rule). src/golems/state.rs:640 flip_target and the glue's menu_button_click (hooks/src/glue/blocks/golem_screens.rs) flip Players without asking PvP; a grep for pvp in the golem code finds nothing. Java EntityGolemWarrior#setAttackPlayers:93-100 sets it only when the server allows PvP, otherwise clears it; the spec's correction says so too. Fix: refuse turning it on when PvP is off (Horizon has a pvp gamerule, see horizon-client-core/src/gamerules.rs; whether mod_api can read it was not checked). Turning it off always works.

## Resolution

### 2026-12-28T21:41:47Z · @conductor

In tc3-golem-looks.
