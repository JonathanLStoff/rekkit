---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: conduit model uses Blood Altar textures with the Conduit.png layout

RenderConduit.java:20 binds textures/models/Conduit.png. The port puts 32x32 spell_conduit_top/side/bottom (contract faces: BloodAltar_*) on a model whose UVs look like an entity-sheet layout. Not seen in game: check it in a photo; likely needs a replacement conduit sheet and a contract faces correction.
