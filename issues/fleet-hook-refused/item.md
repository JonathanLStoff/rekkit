---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# Fleet hook: a refused command is recorded as already run

make java-show for TileMarker and EntityGolemStone sat in Bash calls refused for a shell variable, so they never ran; the retry was then refused as 'already ran, still in your context'. I had to ask for single methods instead.
