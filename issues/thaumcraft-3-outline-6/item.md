---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 outline and spec: the crucible uses up items without aspects, it does not throw them back

TileCrucible#attemptSmelt's throw-back branch needs getBonusTags to return null, which it never does (ThaumcraftCraftingManager:480, :597; ThaumcraftApiHelper#cullTags:12-28). Correct the attribute in thaumrust_3.features.json and the Crucible section of the spec, then have the scenario 'an item without aspects is used up and adds nothing' cover the new text. Left as is, the attribute stays uncovered and a builder following the spec fails that scenario.
