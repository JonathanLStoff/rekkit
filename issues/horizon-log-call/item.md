---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: a log call for mods on the client host

Messages::console_log is server side only, and a mod's own `log` lines reach no logger. A player who only joins servers never sees gravrust_gun's warnings about config/gravrust_gun-client.toml.
