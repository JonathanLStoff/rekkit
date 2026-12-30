---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: additive blend for GUI sprites (DrawContext::sprite)

GUITicker#renderWandTradeHud:303 draws the glow behind the picked block with glBlendFunc(770, 1). The engine reference (screens.md section 3) lists no additive GUI blend, so ours is alpha blended and looks less bright over the world.
