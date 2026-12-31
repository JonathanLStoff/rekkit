---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane bore renderer: head swing, emitter, vortex and jar core

render_arcane_bore.rs is an empty stub. The block models already draw the stand and the head at rest, so a renderer that also draws the head would show it twice while turning: it must hide or replace the static model. The emitter (ModelBoreEmit, only with a wand), three vortex quads and jar core (TileArcaneBoreRenderer:33-77) are in no model.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket be1-render-bore (its text names this issue).
