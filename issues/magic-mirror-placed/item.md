---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# magic_mirror: placed linked mirror needs sprite 114 over the moving portal field

TileMirrorRenderer#a:562-614 draws 114 over tunnel.png/particlefield.png inset 3 pixels. The placed linked state uses magic_mirror_linked.png (112 with 115, the item's look) as a stand-in; it needs the texture and a renderer.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-a.
