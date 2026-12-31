---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: make explosive.rs lit_of pub(super) so handheld.rs does not copy KIND_TAG

handheld.rs needs the lit explosive's kind for its drop; lit_of is private in mods/icbm/hooks/src/glue/explosive.rs.
