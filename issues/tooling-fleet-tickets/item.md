---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
---

# tooling: fleet-tickets leaves tickets without their order after a failed write, and a rerun does not repair it

On Windows, `make fleet-tickets MOD=<id>` stopped partway with `issuectl update ...: io: cannot persist tempfile ... Access is denied. (os error 5)`, most likely because another process was reading issues/ at that moment.

- It does not retry the write.
- All 408 tickets existed afterwards, but 777 `blocked_by` links on 177 of them were missing, so builders showed as ready before their contracts.
- Running it again says "0 new ticket(s) filed" and exits 0 without restoring the links or updating changed descriptions.

Repaired by hand for thaumrust_3 (every ticket compared with planning/mods/thaumrust_3.tickets/). The tool should retry a failed write and, on a rerun, compare links and text.
