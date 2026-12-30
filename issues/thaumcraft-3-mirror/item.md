---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a mirror makes 6 motes on full particles, not 3

Severity low. Owner: hook-engineer. Port: mods/thaumrust_3/src/magic_mirror/transport.rs MOTES = 3, sent by effects() in hooks/src/glue/blocks/magic_mirror_transport.rs. Java: TileMirror:250 uses particleCount(3), and ClientProxy:566-572 gives twice the base on All, the base on Decreased, none on Minimal. The port's own version of that function is in hooks/src/glue/client/particles.rs:73. Fix: send 6, or make the motes on the client by its setting.

## Resolution

### 2026-12-28T21:52:24Z · @conductor

In tc3-blocks-points.
