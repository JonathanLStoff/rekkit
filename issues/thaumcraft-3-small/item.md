---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: small differences in glow (Fast graphics rays, altar inside, trade wand sparkle)

RenderSpecialItem.java:23 draws 5 rays with Fast graphics, ours 10; BlockRenderer.java:115-139 draws the altar's inward glow only at hidden sides, ours at all; GUITicker.java:303 blends the sparkle additively, ours draws a plain sprite. Look at the last two in the game before changing them.
