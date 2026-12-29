---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: log lines of a native mod are lost

logging.rs of the client says native mods reach the log through the log facade, but a mod's dll built against the prebuilt game has its own copy of the log crate, whose logger is never set. The host should set it when it loads the library, or mod_api should re-export log.

## Comments

### 2026-12-29T06:27:54Z · @conductor

Also means the harness's game log check (stage 8) cannot fail on an error a mod reports itself: no saved latest.log of the three ports has a line from a mod. Once gravrust_gun's logging.rs is proven live it moves to crates/rekkit_hooks.

### 2026-12-29T08:44:43Z · @conductor

Worked around in rekkit_hooks::logging on chore/port-tooling e928501d: proven live with two mods. The log crate is shared by all mods of a game (horizon_registry_deps.dll), so one logger serves all and names the mod by its module path. Ten mods do not call it yet (check-mods warns). The engine could still give that log crate its own logger.
