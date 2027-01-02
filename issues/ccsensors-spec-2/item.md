---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# ccrustsensors spec 2.3.2: getSensorReading and getSensorReading2 argument wording contradicts 2.4.2

2.3.2 says the module reads with all the arguments, 2.4.2's Port column says fields start after the name (4th argument for getSensorReading2). The code follows 2.4.2; 2.3.2 should say so.
