---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Pickaxe of the Core calls glue::items::worn_draw::found

The drawing for the pickaxe is ready but nothing calls it. On the client, after its search finds an aspect: worn_draw::found(pos, face, aspects), aspects being the single highest one (ItemElementalPickaxe:62-112). What blocks drop is known on the server only, so the result has to be sent to that player.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-wire-5.
