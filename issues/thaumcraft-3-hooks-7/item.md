---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: hooks crate has about 90 clippy errors with -D warnings, many of them unused code

cargo clippy --all-targets -- -D warnings gives 91 errors for the lib. Those seen are dead code, such as AspectIcon::draw (client/aspect_icon.rs:49), Side.tint_index (client/particle_bore.rs:197) and marker.rs:32 (marker::around): possibly features that nothing calls yet.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
