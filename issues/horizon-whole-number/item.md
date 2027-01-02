---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a whole number in the components of a recipe result becomes an int, not the smallest number type

horizon-items/src/item_json.rs:1125 json_value_to_nbt makes Tag::Int; horizon-core/src/json_nbt.rs:43 json_to_tag (JsonOps to NbtOps) makes a byte for the creative tab. Equal data then does not stack.
