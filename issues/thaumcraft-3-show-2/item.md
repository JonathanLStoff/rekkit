---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: show the tin, silver and lead native clusters in the creative tab when their metal is present

ItemNugget:30-43 adds each only when Config.foundTin/foundSilver/foundLead. Horizon's creative_tab JSON has no condition field, so they are left out of it. Native code can add them with CreativeTabEdit (InsertAfter native_copper_cluster) when c:ingots/<metal> has an item; I did not check that tags are readable at that point.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-wire-3.
