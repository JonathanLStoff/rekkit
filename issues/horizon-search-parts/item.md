---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: low
epic: soul-shards
labels: [horizon]
---

# horizon: the creative search leaves out an item part's tooltip lines

The creative search indexes the tooltip with the mods' lines only when tooltip_text_hooks_listened() (crates/horizon-client/src/game/blocks/stations/tooltip.rs, about line 365) finds a listener of ItemTooltip, RenderTooltipGatherComponents, AddAttributeTooltips, GatherSkippedAttributeTooltips or FluidTooltip. Lines an item's own ItemPart::tooltip adds are not counted, so with only such a part the search uses the exported lines. In the game: oxidized_shards' soul shards show "Tier: 1" and "Killed: 64" in the tooltip, but the search "oxidized_shards:Tier: 1" finds nothing. 1.4.7's search read the item's tooltip.

Wanted: an ItemPart with a tooltip counts too.
