---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: soul-shards-8
---

# Give mods/example_mod and the other mods' hooks the registration refusal test

A refusal at registration stops the game, and here no check before the game start had seen it. The test is a few lines in lib.rs plus a dev-dependency on mod_api with features = ["testing"]; see mods/oxidized_shards/hooks. The other mods were not checked for double attachments.
