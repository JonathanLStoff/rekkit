---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# computercraft: the help program never pauses on long topics

mods/computercraft/rom/rom/programs/help calls textutils.pagedPrint(line, height - 3) for each line, so the count of free lines starts again every line and it never waits for a key. On the checker `help ccSensors` (65 lines) runs straight to the end and only the last 18 lines can be read. Subtract the lines already printed (pagedPrint returns the count), or print the whole text in one call. Affects every topic longer than a screen.
