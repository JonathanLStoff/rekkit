---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: soul-shards-9
closed: 2026-12-29
---

# oxidized_shards: build the .hnmod, with CMAKE and PATH set, or establish that pack-mods does not make one for this mod

pack-mods made only the .hmod although the mod has a hooks crate and 11 native sources. First step: run it with the ticket's CMAKE and PATH settings from a session where that command can be approved. If there is still no .hnmod, someone allowed to read scripts/pack_mod.py should find the condition.

## Resolution

### 2026-12-29T06:11:34Z · @issuectl

Not a fault: pack-mods makes an .hnmod only for a mod with a native/ folder (example_mod, rustpower_2). This one has a hooks crate; its code is packaged by scripts/package_hooks.py into target/package/oxidized_shards, checked file by file against the source and played live.
