---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: nether-ores-3-2
---

# pack_mod.py: allow data/<id>/horizon/entity_type/

check-mods and agent-gate refuse hellfish.json: 'data/rusty_nether_ores/horizon/ holds block/, item/, mob_effect/, creative_tab/, menu/ and fluid/*.json only'. Horizon documents entity_type/ files in content-mods.md ('A living type'). Until this is fixed rusty_nether_ores cannot be packed.
