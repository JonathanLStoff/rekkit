---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks: confirm rekkit_core has the config reader with online-modifiable marks

base-config marks the online-modifiable keys; rekkit_core's reader was not checked.

## Resolution

### 2026-12-29T23:07:58Z · @issuectl

Settings go through the engine: register_configs, config_loading, config_reloading (base.md).
