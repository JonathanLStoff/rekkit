---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# content-gen writes creative-tab entries for items not yet registered, which breaks check-mods

On a ticket that does not own the items, the brief still says to run make content-gen MOD=gravity_gun; it writes horizon/creative_tab/gravity_gun.json naming gravity_gun:gravity_gun before data/gravity_gun/horizon/item/gravity_gun.json exists, and check-mods then fails with 'is not one of this mod's items or block items'. Skip unregistered items in the tab, or leave content-gen out of tag-only briefs.
