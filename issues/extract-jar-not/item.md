---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-5
closed: 2026-12-28
closed_by: conductor
---

# extract-jar does not find the main checkout's archives from a worktree

make extract-jar with the JAR=assets/... path fails in a worktree with 'No .jar or .zip mod archives found', while fleet-context finds the same archive in the main checkout.

## Resolution

### 2026-12-28T17:30:33Z · @conductor

Fixed: extract-jar uses checkout.shared.
