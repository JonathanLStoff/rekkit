---
created: 2026-11-19
updated: 2026-11-19
type: task
status: open
priority: high
epic: horizon-api-migration
---

# Map redpower_2 hooks onto Hooks, Parts and attachments

## Description

List every native_* hook redpower_2 uses (native/mixins/redpower_2) and map each to a Hooks method, Part method, attachment, [[inject]] or [[native.mixin]]. Anything with no match becomes a hook request on horizon-rust/horizon (issue labelled horizon). Output: a table in planning/.
