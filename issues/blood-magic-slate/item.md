---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# Blood Magic slate textures are near copies of the original art but recorded as origin 'generated'

Over opaque pixels, blank_slate differs from BlankSlate.png by at most 5/255 per channel and demonic_slate by at most 6 (mean 2.6); ethereal max 17, mean 3.3; reinforced and imbued means 9.2 and 6.8. asset-map.json lists them as generated / procedural-quantized, and 295 entries in the mod carry that label. Only the five slates were compared. A person should decide whether they need real replacement art before release.
