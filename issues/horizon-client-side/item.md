---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: client-side tooltip cannot read a per-world server value (soul network LP line)

The item tooltip runs on the client (ClientHost) and the LP line needs the owner's currentEssence from the world's SoulNetwork table, which lives server-side in the overworld attachment blood_magic:soul_network. Horizon needs a way to sync a per-world or per-owner value to the client (or a tooltip-readable attachment) so the LP line can be drawn. Without it the orb tooltip shows only the owner name.
