---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: NearestTarget with must_see false still needs a line of sight to find its prey

mobs/goals.rs:1992 follows today's vanilla. zombies.rs asks for villagers with must_see false, meant to hunt them unseen within 24 blocks; ours only starts on one it sees.
