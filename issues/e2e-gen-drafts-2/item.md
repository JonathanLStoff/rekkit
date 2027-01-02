---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-2-2
---

# e2e_gen drafts vanilla item_frame and painting interactions for gravity_gun

Every make e2e-gen MOD=gravity_gun adds minecraft:item_frame and minecraft:painting on bedrock/stone as drafts to mods/gravity_gun/tests/e2e_actions.json. They are not the mod's items; someone must decide whether to keep them or stop the generator drafting them.
