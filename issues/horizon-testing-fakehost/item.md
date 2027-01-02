---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: testing::FakeHost has no dimension()

FakeHost leaves the config area at its default, so host.dimension() panics ('mod API dimension is unavailable during Packages'), also inside a World phase scope. Mod tests of code that asks which level ticks cannot run through the fake host.
