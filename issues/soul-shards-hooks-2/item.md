---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: hooks Cargo.lock version changes to 0.1.4 when the checks run

After make check-mods and make agent-gate, mods/soul_shards/hooks/Cargo.lock says soul_shards 0.1.4 (committed: 0.1.3), while hooks/Cargo.toml says 0.1.0 and check-mods reports the mod as v0.1.3. The cause was not traced (a check, or another process in this worktree). Decide whether to commit or restore the lock, and use make version-sync if the versions should agree.

## Comments

### 2026-12-28T17:26:45Z · @conductor

Covered: the texture tickets make asset-map.json (the archive is read from the main checkout); scenarios are played in step 8; Cargo.lock follows version-sync and is committed with the port.
