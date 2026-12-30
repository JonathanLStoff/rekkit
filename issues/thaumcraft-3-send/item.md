---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: send the server's config values to clients

Config#initialize:407-453 keeps a second, C-prefixed copy of allow_cheat_sheet, allow_warded_stone and the five research chances, which looks like the client's copy of the server's values. I did not see the Java that uses them; check it, and if so the net glue must send them, as a client otherwise shows its own file's values on a dedicated server.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-java-config.
