---
created: 2026-12-24
updated: 2026-12-24
type: improvement
status: done
priority: high
epic: self-improvement
labels: [swarm, 26.4.1]
closed: 2026-12-24
---

# Align swarm-prompt.txt with 26.4.1 hooks/ and drop dead 26.3 native/mixins

## Description

scripts/qa/swarm-prompt.txt still directs Opus to wire mods/<id>/native/mixins/<id>/ (tick.rs, use_item_on.rs), causing 108,991-line churn in dead 26.3 runtime.rs while Opus simultaneously built 26.4.1 crates/rekkit_hooks + mods/<id>/hooks/. Update swarm-prompt.txt (and agent docs as needed) to standardize on 26.4.1 mod_api::Hooks, crates/rekkit_hooks, and scripts/package_hooks.py.

## Comments

### 2026-12-24T23:23:23Z · @agent

Rewrote scripts/qa/swarm-prompt.txt around 26.4.1 mod_api::Hooks, crates/rekkit_hooks, mods/<id>/hooks/, and scripts/package_hooks.py, explicitly dropping legacy 26.3 native/mixins/ and runtime.rs churn.
