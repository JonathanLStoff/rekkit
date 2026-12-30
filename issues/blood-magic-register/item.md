---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: blood-magic-5
---

# blood_magic: register the options with register_configs, so a player can edit them live

glue/config.rs reads its own blood_magic.json once a server start. The harness's settings step edits only a registered TOML file with group.key names, so the new blacklist scenario cannot pass yet. It needs the key teleposer_blacklist.blacklist (string list, empty by default). See mods/gravrust_gun/hooks/src/settings.rs.
