---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: impact/mod.rs declares no earth_tool, ice_tool or wind_tool module

The ticket lists impact/{earth,fire,ice,wind}_{proj,self,melee,tool}.rs (16 stubs) but mod.rs declares only fire_tool. Those three stub files and their mod lines need adding by the impact lane, with the quirk pairs in mind.
