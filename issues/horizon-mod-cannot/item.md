---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: a mod cannot ask for the creative tabs to be built again

The client keeps its built creative catalog until a reload, a reconnect or a similar change (creative_screen.rs update_creative_catalog, refreshed from client_tick.rs), and I found no mod call that invalidates it. If it is built before thaumrust_3's config message arrives at login, or the config is changed by command later, the cheat sheet and warded stones keep showing by the old values. The original reads the option each time the tab is filled. Not seen in a game; first check on a dedicated server whether the login case happens.
