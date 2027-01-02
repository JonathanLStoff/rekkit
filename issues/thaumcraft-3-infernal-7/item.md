---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the infernal furnace's sparks should fly out of its front

ClientProxy#furnaceLavaFx:575-588 gives each of the five lava sparks a speed of up to 0.15 a tick away from the heart. The port sends vanilla lava particles from the server without a speed, so they only pop up in the bars. It needs a particle of our own on the client that takes a speed.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
