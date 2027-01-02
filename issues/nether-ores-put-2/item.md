---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: put blocks2-hazards after entities-armed-ore and entities-hellfish

It spawns rusty_nether_ores:armed_ore and rusty_nether_ores:hellfish, and its level 4 scenarios need both to exist. It should call armed_ore.rs's arm().
