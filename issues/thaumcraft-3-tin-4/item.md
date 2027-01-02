---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: tin, silver and lead clusters must not smelt or show in the creative tab without the metal

The original adds their smelting recipe and creative entry only when another mod registers the ingot (Config 2894-2911, 2922-2939, 3035-3055; ItemNugget#a). Scenarios cannot require a mod's absence, so this needs a unit test or a check in the thaumcraft_3-only session.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-java-config.
