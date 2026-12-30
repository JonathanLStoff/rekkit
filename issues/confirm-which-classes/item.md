---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# Confirm which classes EntityGolemWarrior#a(Class) excludes (qu, ow)

EntityGolemWarrior:219-221. guard.rs spares villagers and bats because qu and ow were read as EntityVillager and EntityBat from the order of the obfuscated names. With a 1.4.7 mapping, check it and correct `creature` in guard.rs if wrong.
