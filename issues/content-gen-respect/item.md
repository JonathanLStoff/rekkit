---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# content-gen: respect in_creative_tab false

make content-gen added research_notes and discovery to horizon/creative_tab/thaumrust_3.json although their contract facts say in_creative_tab: false. Removed by hand; another run for these names will probably add them again.
