---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: other users of the runes shader may also draw texels the original's alpha test leaves out

In the mod's Java a search for glDisable(3008) finds only GUITicker, BlockRenderer, RenderSpecialItem, TileCrystalCoreRenderer:85-119 (its rays, not the beams), RenderEventHandler:182-245 (the overlay) and UtilsFX:587-601, so the sparkle, beams, bolts and runes seem to be drawn with the test on. Share of texels with alpha 1 to 25: sparkle 31 percent, beam 17, runes 8, beam1 6, bolt_core 3. Not changed: the ticket asked for the node sheets only, and what vanilla sets while it draws particles has to be known first. Those that fade by the quad's alpha would also vanish at 0.1.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
