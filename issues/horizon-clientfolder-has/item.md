---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: ClientFolder has no saves folder

The info book's 'Save folder' button (GuiInfoBook line 93, getSavePath) opens the world's save folder. ClientHost::open_folder knows only Config, Data and Screenshots, so the button opens horizon-mod-data/openblocks. The backups of /ob_inventory should then be stored there, or the button misleads.

## Comments

### 2026-12-30T23:05:23Z · @conductor

Checked in the source: ClientFolder (horizon-mod-vocab/src/client/client_folder.rs:8) has only Config, Data and Screenshots. The gap is real.
