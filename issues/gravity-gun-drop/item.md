---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: drop #![allow(dead_code)] in hooks/src/lib.rs once the last module is wired

Its comment says to remove it with the last of the hooks. thrown.rs is now wired; I did not check whether other tickets still leave unused code.

## Resolution

### 2026-12-28T19:44:39Z · @conductor

Removed in the lightning ticket; clippy is clean.
