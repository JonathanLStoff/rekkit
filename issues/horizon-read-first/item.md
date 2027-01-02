---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: read the first-person main hand's equip height from a client tick

Only render_hand's HandRender.equip carries it, and only while the hand is drawn. gravity_gun plays its equip sound when the gun is fully up, in any camera view, so held_pose.rs has to model the height from local_attack_strength_scale and the re-equip answer.
