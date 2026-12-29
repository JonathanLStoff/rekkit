---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: soul-shards-9
closed: 2026-12-29
closed_by: conductor
commits:
- hash: 1246c001
  summary: say where a mod's code is packed
---

# tooling: pack-mods should say when and why it makes no .hnmod

It validated 11 native sources, made no .hnmod and exited 0 without a word, so a missing native package looks like success.

## Resolution

### 2026-12-29T06:22:47Z · @conductor

pack-mods now says that the .hmod holds only the content and names make package-mod, which packs the hooks/ code. The release-clerk role and the release guide no longer ask for an .hnmod. On chore/port-tooling.
