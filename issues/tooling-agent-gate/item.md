---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# tooling: agent-gate/check-mods should catch includes the packager cannot inline

Both check the repo's tree, so neither sees that the packed bundle cannot build. package_hooks.py should fail on an include_str!/include_bytes! outside tests that it could not spell out (e.g. concat! paths), or the gate should cargo check the packed crate.
