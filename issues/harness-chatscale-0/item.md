---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
---

# harness: chatScale:0.0 (scripts/e2e_harness.py:72) hides the chat, so the pedometer's data lines and

harness: chatScale:0.0 (scripts/e2e_harness.py:72) hides the chat, so the pedometer's data lines and the grave's death message cannot be seen in any picture; a scenario step that turns the chat on would let them be photographed

## Comments

### 2027-01-01T01:55:48Z · @lead

No harness change needed: ctl options-set chatScale shows the chat for a photo. The pedometer and grave scenarios do so and hide it again.
