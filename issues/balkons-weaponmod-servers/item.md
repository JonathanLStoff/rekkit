---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# ferris_weaponry: the server's can-throw settings do not reach a joined client

items::settings reads each side's own common config, so on a dedicated server with different settings the client shows a throw where the server blocks, or the reverse. The server's answer is right; only the prediction and the raised pose are wrong. Needs a config sync for this mod's settings.
