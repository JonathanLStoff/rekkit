---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: nether-ores-8
---

# rusty_nether_ores: new-chunk worldgen scenarios could miss a freed hellfish

Both 'new Nether chunk(s)' scenarios in hellfish_worldgen.json wait 400 ticks before asserting no hellfish. One freed during generation could hide in the netherrack around it by then (1 in 18 or better per free tick). Not caused by stone, so left alone; the 'placed' scenarios count after 5 ticks and do cover the feature itself.
