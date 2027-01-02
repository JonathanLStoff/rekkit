---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: add the 26 sound subtitles to lang/en_us.json (content-author)

sounds.json uses the keys subtitles.thaumrust_3.<event>; the lang file is not an asset-smith path, so with subtitles on the raw key shows until they are added. The 1.4.7 original has no subtitles, so these texts are suggestions: spill=Liquid spills; bubble=Bubbling; golemwood=Wooden golem clatters; golemstone=Stone golem grinds; golemiron=Iron golem clanks; golemironshoot=Golem shoots; jar=Jar clinks; key=Key turns; doorfail=Door stays locked; page=Page turns; learn=Knowledge gained; brain=Brain murmurs; crystal=Crystal chimes; wispdead=Wisp dies; wisplive=Wisp hums; wand=Wand hums; wandfail=Wand fizzles; rumble=Rumbling; ice=Ice crackles; shock=Shock crackles; fireloop=Fire roars; zap=Zap; dw=Eerie whisper; swing=Weapon swings; wind=Wind blows; tool=Tool rings. They were written from the event names, without listening to the files.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of tc3-content-loose-ends.
