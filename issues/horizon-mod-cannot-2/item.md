---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a mod cannot turn a Text into JSON

text_from_json exists, but the way back (to_json_value in horizon-mod-vocab/src/text/json.rs) is crate-private. hooks/src/death/message.rs writes its own and loses what a click or the pointer on the text does.
