---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: grenade per-tick smoke of its kind is not in the pure flight

EShouLiuDan.java:174 calls ZhaPin.list[id].onYinZha every tick until the fuse (smoke at +0.5 y). Needs a kind-specific Act or a Blast hook; grenade.rs emits none.
