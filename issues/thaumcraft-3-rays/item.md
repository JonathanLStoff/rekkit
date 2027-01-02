---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: rays of the magic item should add light

RenderSpecialItem:33 blends the rays additively; hooks/src/glue/client/ray_texture.rs:61 uses entity_translucent. Minor: look at it in the game first. Other users of RayTexture need their own Java checked before the shared type changes.
