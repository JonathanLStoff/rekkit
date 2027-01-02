---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-age-provider
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-instability-score', '@mystcraft-contracts-age', '@mystcraft-contracts-b-13']
---

# mystcraft: Age dimension: provider, creation from a book, time and weather

Build the age record created on first use (name, seed, no spawn, instability off), the book fields (dimension id, name, Generate Platform), the age's own world time with the sunrise skip, the save folder and the age build from its symbols. Done: levels 3 and 4 pass for both features.

Size: ~180k tokens.
Covers: age_dimension_provider, age_creation_from_book
Read first: spec Ages
Java: AgeData#getAge, ItemAgebook#initializeCompound, WorldProviderMyst#getWorldTime, WorldProviderMyst#updateWeather, AgeController#getTimeToSunrise, AgeController#reconstruct
Files: mods/mystcraft/src/world/age.rs, mods/mystcraft/src/world/provider.rs
