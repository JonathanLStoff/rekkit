---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# bigbutton: a press in progress is not counted after a chunk reload in the Java

The pressed flag is saved (SyncableFlags) but tickCounter is not, so after a reload mid-hold tickCounter is 0 and the button never releases (it stays pressed until the next click). The contract follows the policy (a stall is fixed): after a reload the button releases after the rest of its hold. The port must count the release from the saved state, not keep it pressed.

## Resolution

### 2026-12-30T00:42:40Z · @conductor

Decided: the time left is saved too, so a reloaded button is released. Decision 12.
