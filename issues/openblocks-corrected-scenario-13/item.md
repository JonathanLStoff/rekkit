---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: corrected scenario: the names of pencil and crayon

The inventory step prints no names, so the original steps can never pass; the names are read from the give message. Passed in img5. Paste: {"name": "a crayon with Color is named Magic Crayon, a pencil Magic Pencil", "level": 1, "covers": ["name item.openblocks.crayon when Color is set, else item.openblocks.pencil"], "steps": [{"ctl": ["command", "give @s openblocks:imaginary"], "expect": "Magic Pencil"}, {"ctl": ["command", "give @s openblocks:imaginary[custom_data={Color:16711680,Uses:10.0f}]"], "expect": "Magic Crayon"}]}

## Resolution

### 2026-12-30T12:20:42Z · @conductor

The names are read from the give message; passes in im1/im2.
