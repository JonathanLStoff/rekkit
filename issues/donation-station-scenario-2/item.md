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

# donation_station scenario 'Donate button does nothing ...' needs a wait after setblock

Same as the slot's scenario: only a wait of 10 is added. Paste: [{"setblock": [0, 1, 0, "openblocks:donation_station[facing=north]"]}, {"wait": 10}, {"insert": [0, 1, 0, "openblocks:flag", 1]}, {"interact": [0, 1, 0]}, {"wait": 10}, {"click_at": [88, 66], "size": [176, 172]}, {"wait": 10}, {"ctl": ["screen"], "expect": "\"screen\"\\W+(container|station|mod|book)\\b"}, {"expect_container": [0, 1, 0, "openblocks:flag", "==1"]}]

## Resolution

### 2026-12-30T09:25:26Z · @conductor

Wait added, played in a window; passes (da2).
