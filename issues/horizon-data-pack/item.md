---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: a data_pack_files hook or reload listener cannot read a tag merged over all packs

ServerReloadContext::read gives only the winning pack's file and the new tags are not bound yet, so with two mods owning an ingot the cluster's recipe may pick another one than the first of the merged tag.
