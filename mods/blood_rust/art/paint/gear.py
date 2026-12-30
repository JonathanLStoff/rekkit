"""Blood Magic gear, reagents, foci and tools: hand-typed stamps, light from the top left."""
from lib import tex


def icon(name, rows, pal, size=16, ink="#1c141a"):
    """Register item/<name>: an ASCII stamp centred on the canvas, then outlined."""
    rows = rows.split()

    @tex("item/" + name, size)
    def f(c):
        x = (size - max(map(len, rows))) // 2
        c.stamp(rows, x, (size - len(rows)) // 2, pal)
        c.outline(ink)


# ---- bound gear: blood-red crystal metal, glowing edges; k = dark haft, o = gold
B = {"h": "#e8403c", "g": "#ff9a80", "m": "#c42a2e", "r": "#8c1a20", "d": "#5a1016",
     "k": "#423e48", "K": "#2c2a30", "o": "#d0a040", "O": "#8a6420"}

icon("bound_axe", """
.....gg.......
....ghhg......
...ghmmmg.....
..ghmmmmrg.gg.
.ghmmmmmrrghmd
.ghmmmrrrookd.
.ghmmrd.okK...
.ghmrd..kK....
..grd..kK.....
...d..kK......
.....kK.......
....kK........
..ooK.........
..OO..........
""", B)

icon("bound_blade", """
............gg
...........ghg
..........ghmd
.........ghmd.
........ghmd..
.......ghmd...
......ghmd....
..d..ghmd.....
..od.hmd......
...ohgd.......
....oo........
...kKoo.......
..kK..od......
.oO...........
.OO...........
""", B)

icon("bound_pickaxe", """
....gggggg....
..gghhhmmmgg..
.....ddrrmmhg.
.........ohmhg
........okrmmg
.......kKd.rmg
......kK...rmg
.....kK....drg
....kK......dg
...kK.......d.
..kK..........
.oK...........
OO............
""", B)

icon("bound_shovel", """
.........ggg..
........ghhmg.
.......ghhmmrg
.......ghmmrrg
........hmrrg.
.......o.rrg..
........od....
.......kKo....
......kK......
.....kK.......
....kK........
.ookK.........
.O.O..........
.OOO..........
""", B)

# the passive bound tools: one dull blade bundled in cloth, buckled with two leather straps, a red bead on the grip
icon("sheathed_item", """
...........hh.
..........hccd
.........hccfd
........SsScd.
.......hcSsS..
......hcfcSd..
.....SsScfd...
....hcSsSd....
...hccfSd.....
..Lohccd......
...LooO.......
...kKoLO......
..kKk.........
.rRk..........
""", {"h": "#8a7f78", "c": "#665c59", "f": "#544a49", "d": "#3c3336", "s": "#7a5236", "S": "#4e3224",
      "L": "#8c8894", "o": "#6a6e78", "O": "#423e48", "k": "#423e48", "K": "#2c2a30", "r": "#c42a2e", "R": "#8c1a20"})

icon("bound_helmet", """
......gg......
.d...ghhg...d.
.dd.ghmmrg.dd.
..dghmmmmrrd..
..ghmmoommrr..
.ghmmmoommmrr.
.ghmrrrrrrmrr.
.gmKKKooKKKmd.
.gmKKKrmKKKmd.
.gmrKKrmKKrrd.
.drrKKrdKKrdd.
..ddK....Kdd..
""", B)

icon("bound_plate", """
.gg........gg.
ghhg......ghhr
ghmmgK..Kgmmrd
dhmmmhggghmmrd
.ddhmmmmmmrdd.
...hmmooomr...
...hmogggor...
...hmmooomr...
...rhmmgmrr...
...hrhmmrrd...
...hmrrrrrd...
...oOooooOO...
....dddddd....
""", B)

icon("bound_leggings", """
..oooogooooO..
..OOOOgOOOOO..
..ghmmmgmmrr..
..ghmmrrrmrr..
..ghmrd..hmr..
..gggrd..ggg..
..ghmrd..hmr..
..hmmrd..hmr..
..hmrrd..hrr..
..omrOd..omO..
..hmrrd..hrd..
..dddd....dd..
""", B)

icon("bound_boots", """
..gggg..gggg..
..oooO..oooO..
..hmrd..hmrd..
..hmrd..hmrd..
..ggrd..ggrd..
..hmrd..hmrd..
.ghmrd..hmmrg.
ghmmrd..hmmmrg
ghmmrd..hmmmrg
ddddKd..ddKddd
""", B)

icon("dynamic_mace", """
.......g..g...
.......gh.gh..
.....g.hhmm...
.....ghhhmmrgg
......hhgmmrr.
....gghmggmrg.
......hmmmrrg.
.....ookmrrd..
.....kKo.g.d..
....kK...g....
...kK.........
..kK..........
.oo...........
.oO...........
""", B)

A = {"h": "#c8ccd4", "m": "#6a6e78", "k": "#423e48", "K": "#2c2a30", "v": "#6a3aa8", "g": "#b080f0",
     "w": "#f0e0ff", "o": "#d0a040", "O": "#8a6420", "r": "#c42a2e"}

# small arcane pistol: one crystal, one short barrel
icon("energy_blaster", """
.....vg.......
....vwgv......
..hhhvvhhhhoo.
.hmmmmmmmmmoOg
.kkkgggkkkkoOw
.Kmmkkkkkk.oOg
..rmKo.o...oo.
..rmK..o......
.kmKooo.......
.kmK..........
.oOO..........
""", A)

# the bazooka: fat tube across the whole icon, flared muzzle, rings and tank
icon("energy_bazooka", """
.........oooo.
........ohhhvo
.......ohwwvvO
......ohmwgvvO
.....vhmmmvvO.
....hhmmmmkO..
...ohmmmmkO...
..vgvmmmkOo...
.hgwgvmkrKmo..
ohvgvmkk.rKm..
ohmvmkk...oO..
ohmmkk........
.OOOO.........
""", A)

S = {"h": "#e8ecf4", "m": "#a8acb4", "d": "#6a6e78", "k": "#423e48", "r": "#8c1a20", "R": "#e8403c",
     "o": "#d0a040", "O": "#8a6420", "y": "#f4dc80", "w": "#ffffff"}

icon("sacrificial_knife", """
............hh
..........hhmd
.........hmmd.
........hmmd..
.......hmRd...
......hmRd....
.....hmrd.....
..k..hmd......
...kkmd.......
....kkk.......
...rrk.k......
..rrk...k.....
.rrk..........
.kk...........
""", S)

icon("creative_sacrificial_knife", """
..w.........yy
.www......yyoO
..w......yooO.
........yooO..
.......yowO...
......yooO..w.
..O..yooO..www
..OO.yoO....w.
...OyRO.......
....oRO.......
...kvoOOO.....
..kvk...w.....
.yoO..........
.OO...........
""", {**S, "v": "#6a3aa8", "k": "#30204a"})

# curved, hooked blade dripping blood, bone grip
icon("dagger_of_sacrifice", """
......hhhhh...
....hhmmmmmh..
...hmmddddmmh.
..hmdR....dmh.
..hmR......dh.
..hmd.......d.
..hmmd........
...hmmd.....R.
..OOooOO...RRr
....byr....rr.
....ybr.......
...byr........
...ooO........
....O.........
""", {**S, "b": "#d8c49a"})

# ---- omega armour: each element has its own plating
FIRE = {"h": "#ffd060", "m": "#f08020", "r": "#c42a2e", "d": "#5a1016", "K": "#2c2a30", "w": "#fff0a0"}
WATER = {"h": "#a0d8f0", "m": "#3070d8", "r": "#20489a", "d": "#182858", "K": "#141c30", "w": "#f0f8ff", "s": "#f0c8b0"}
EARTH = {"h": "#b09060", "m": "#7a5a30", "r": "#5c5664", "d": "#3a2c1c", "K": "#2c2a30", "g": "#58903a", "G": "#90c060", "s": "#8c8894"}
WIND = {"h": "#f0fcff", "m": "#c8e8f0", "r": "#80c8c0", "d": "#487880", "K": "#2c3a44", "o": "#d0a040", "w": "#ffffff"}

# fire: flame tongues and licks
icon("fire_omega_helmet", """
.....w....w...
..w..h...hh...
..hh.hm.hmm..w
..mmhmmhmmr.hh
.hmrmrmmrmrhm.
.hmmmmwwmmmmr.
.hmmmmmmmmmmr.
.rKKKKhmKKKKr.
.rmKKKmrKKKmr.
.rmmKKmrKKmmr.
.drmKK..KKmrd.
..dd......dd..
""", FIRE)

icon("fire_omega_plate", """
w............w
hw..........wh
mhh.w....w.hhm
rmmhhK..Khhmmr
drmmmhwwhmmmrd
..rmmmwwmmmr..
...mmrwwrmm...
...mrmhhmrm...
...mmmmmmmm...
...rwmwrwmr...
...hmhmhmhm...
...mrmrmrmr...
...d.d..d.d...
""", FIRE)

icon("fire_omega_leggings", """
..dddddddddd..
..rmhmwwmhmr..
..hmmmmmmmmr..
..hmwmrrmwmr..
w.hmhmr.hmhm.w
hhmmmmr.hmmmhh
.rhmwrr.hwmrr.
..hmhmr.hmhm..
..hmmmr.hmmr..
..mrmrr.mrmr..
..wmwmr.wmwm..
..dddd...dddd.
""", FIRE)

icon("fire_omega_boots", """
..w.w....w.w..
..hwh....hwh..
..hmh....hmh..
..mrm....mrm..
w.hmr....hmr.w
hhmmr....hmmhh
.mmwr....hwmm.
hmmmr....hmmmr
hmwmrr..rhmwmr
ddddddd.dddddd
""", FIRE)

# water: scallop shells and rolling waves
icon("water_omega_helmet", """
......ww......
....wswswsw...
...swsswsswss.
...sswsssssss.
..hhhsssssshh.
.hwwmhhhhhwwm.
.hmmmwwmwwmmr.
.mKKKKmmKKKKr.
.mKKKKhmKKKKr.
.wwKKKmrKKKww.
.hmwKK..KKwmr.
..rmd....dmr..
""", WATER)

icon("water_omega_plate", """
.sws......sws.
swwss....sswws
ssssmK..Kmssss
.hhmmmwwmmmhh.
..hmmmmmmmmr..
...wwmsswwm...
...mmswwswm...
...hmsswssm...
...mmmsssmm...
...wwmmmwwm...
...mmwwwmmr...
...hmmmmmmr...
....rrrrrr....
""", WATER)

icon("water_omega_leggings", """
..ssssssssss..
..rrrswwsrrr..
..hmmmsshmmr..
..hwwmmmwwmr..
..wmmwrrmmwm..
..hmmmr.hmmr..
..hwwmr.hwwr..
..wmmwr.wmmw..
..hmmmr.hmmr..
..hwwmr.hwwr..
..wmmww.wmmww.
..rrrr...rrrr.
""", WATER)

icon("water_omega_boots", """
..hwwm..hwwm..
..wmmw..wmmw..
..hmmr..hmmr..
..hmmr..hmmr..
..wwmr..wwmr..
.smmwr..wmmms.
swsmmr..hmmsws
ssssmr..hmssss
wwmmww..wwmmww
.rr..r..r..rr.
""", WATER)

# earth: stacked rock slabs, mortar seams, moss
icon("earth_omega_helmet", """
....gGg.......
...gGGggssg...
..sssGgsssGg..
.shhhsdshhssr.
.shhmmdhhhmmr.
.hmmmrdhmmmrr.
.ddddddddddddd
.sKKKKshKKKKr.
.shKKKsrKKKsr.
.gsrKKsrKKsrr.
.ggrKK..KKrrg.
..gd......dg..
""", EARTH)

icon("earth_omega_plate", """
.gGg......gG..
shssg....ssGsg
shhsrK..Kshhsr
ssrrrdsshsrrrr
.ddshhhdhhhdd.
...shmmdhmmr..
...hmmrdhmrr..
...ddddddddd..
...shhhhdhh...
...hmmmrdmm...
...dddddddd...
...shdshhdg...
...gggrdrgg...
""", EARTH)

icon("earth_omega_leggings", """
..gGgggGggGg..
..shhhssshhr..
..ddddddddddd.
..shhmrrshhr..
..hmmmr.hmmr..
..dddd...ddd..
.sssssr.sssss.
.shhmgr.shmgg.
..ddgd...dddg.
..shhmr.shhr..
..hmmmr.hmmr..
..rrrr...rrr..
""", EARTH)

icon("earth_omega_boots", """
..gGg....gGg..
..shhr...shhr.
..dddd...dddd.
..shmr...shmr.
..hmmr...hmmr.
..dgdd...ddgd.
.sshmr...shmss
sshhmrr.sshhmr
hhmmmrr.hhmmmr
rrdrrdr.rdrrdr
""", EARTH)

# wind: feathered wing crests and swept vanes
icon("wind_omega_helmet", """
w............w
hw....oo....wh
mhw..hhhm..whm
rmhwhhmmmmwhmr
.rmhhmmommhmr.
w.rhmmoommmr.w
hmhmmmmmmmmrmh
.rhKKKhmKKKmr.
..hKKKmrKKKr..
..hmKKmrKKmr..
..dmrK..Krmd..
...dd....dd...
""", WIND)

icon("wind_omega_plate", """
w............w
hw..........wh
whw.h....h.whw
hhwhmK..Kmhwhh
mwhmmhoohmmhwm
rmrhmmoommhrmr
.r.rhmrrmmr.r.
....hhmmhh....
...hmhhhhmr...
...mhmmmmhm...
....mhmmhm....
.....mhhm.....
......dd......
""", WIND)

icon("wind_omega_leggings", """
..oooooooooo..
..hhhmoomhhr..
..hmmmmmmmmr..
.whmhmrrhmhmw.
whwmhmr.hmhwhw
mhhhmmr.hmhhhm
.rmhmr...hmmr.
..hmhr...hhr..
..hhmr...hmr..
...hmr...hmr..
...hmr...hmr..
...dd.....dd..
""", WIND)

icon("wind_omega_boots", """
....hm....hm..
w...hm....hm.w
hw..oo....oo.h
whw.hm....hmwh
hwhwmm....mmhw
mhhhmr....hmhm
.rrhmr....hmr.
..hmmr....hmm.
.hmmmr....hmmm
.dddd.....dddd
""", WIND)

# ---- braces: two uprights and a tie, each material built differently
icon("wooden_brace", """
.hm........hm.
.hmm......hmm.
.hmmm....hmmm.
.hm.mm..hm.hm.
.hm..mmhm..hm.
.hm...hm...hm.
.hm..hmmm..hm.
.hm.hm..mm.hm.
.hmhm....mmhm.
.hmm......mmm.
.hm........hm.
.dd........dd.
""", {"h": "#c89858", "m": "#8a6030", "d": "#4a3018"})

icon("stone_brace", """
hhhm......hhhm
hmmd......hmmd
dddd......dddd
.hmhhhhhhhhmd.
.hmmmmddmmmmd.
.ddddddddddd..
.hm........hm.
.dd........dd.
.hm........hm.
hhhm......hhhm
hmmd......hmmd
dddd......dddd
""", {"h": "#b0acb8", "m": "#7c7886", "d": "#45414c"})

icon("obsidian_brace", """
h............h
hm..........hm
.hmm......hmm.
.dhmm....hmmd.
..dhmmhhmmmd..
...dhmppmmd...
...hmmppmmm...
..hmmddddmmm..
.hmmd....dhmm.
.hmd......dhm.
hmd........dhm
d............d
""", {"h": "#8a6ab8", "m": "#342448", "d": "#1c1228", "p": "#d090ff"})

icon("living_brace", """
.Gg........gG.
GGhm......hmGG
.ghm......hmg.
..hm.G..G.hm..
..hmgggggghm..
..hm..gr..hm..
..hmg.rr..hm..
..hm.grrg.hm..
..hmgg..gghm..
.ghm......hmg.
.hmd......hmd.
hm.d......d.hm
""", {"h": "#a07848", "m": "#6a4a28", "d": "#3a2818", "g": "#58903a", "G": "#90c060", "r": "#e8403c"})

# ---- runic plates: stone tablets; the plate's state reads in its shape and mark
P = {"h": "#8c8894", "m": "#5c5664", "d": "#35323c", "r": "#e8403c", "R": "#8c1a20", "v": "#b080f0",
     "w": "#f4f0ff", "o": "#d0a040", "y": "#f4dc80", "c": "#80e0f0"}

icon("runic_plate", """
.hhhhhhhhhhh..
hmmmmmmmmmmmd.
hmdmmmmmmmdmd.
hmmmmrrrmmmmd.
hmmmrmmmrmmmd.
hmmmmmrmmmmmd.
hmmmmrrrmmmmd.
hmmmrmrmrmmmd.
hmmmmmrmmmmmd.
hmdmmmmmmmdmd.
hmmmmmmmmmmmd.
.ddddddddddd..
""", P)

icon("cracked_runic_plate", """
.hhhhh...hhh..
hmmmmmd.dmmmd.
hmdmmmd.dmdmd.
hmmmmRd.dmmmd.
hmmmRmmd.dmmd.
hmmmmmd.dmmmd.
hmmmmRd.dRmmd.
hmmmRm.hmmmmd.
.ddmmd.hmmdd..
.hddd..hmmmmd.
hmmmd.hmmmdmd.
.ddd...ddddd..
""", P)

icon("imbued_runic_plate", """
.oooooooooooo.
oyhhhhhhhhhhyo
ohmmmmrrmmmmdo
ohmmrrmmrrmmdo
ohmrmmrrmmrmdo
ohrmmrwwrmmrdo
ohrmmrwwrmmrdo
ohmrmmrrmmrmdo
ohmmrrmmrrmmdo
ohmmmmrrmmmmdo
oyddddddddddyo
.OOOOOOOOOOOO.
""", {**P, "O": "#8a6420"})

icon("soul_runic_plate", """
..hhhhhhhhhh..
.hmmmmmmmmmmd.
hmmmmccccmmmmd
hmmmcwwwwcmmmd
hmmcwddwddwcmd
hmmcwddwddwcmd
hmmmcwwwwwcmmd
hmmmmcwcwcmmmd
hmmcmmmmmmcmmd
hmcmmmmmmmmcmd
.hmmmmmmmmmmd.
..dddddddddd..
""", {**P, "h": "#a89478", "m": "#5a4a3c", "d": "#30241c"})

# the paradigm: an octagon in gold with a violet eye and four corner gems
icon("paradigm_plate", """
....yyyyyy....
...yoooooooy..
..yovmmmmvooy.
.yomvmwwmvmooO
yomvvwvvwvvmoO
yommwvrrvwmmoO
yommwvrrvwmmoO
yomvvwvvwvvmoO
.yomvmwwmvmoO.
..yovmmmmvoO..
...yooooooO...
....OOOOOO....
""", {**P, "m": "#30204a", "v": "#6a3aa8", "O": "#8a6420"})

icon("quartz_rod", """
...........hh.
..........hwmd
.........hwmmd
........hwmmd.
.......hwmmd..
......oOoOd...
.....hwmmd....
....hwmmd.....
...oOoOd......
..hwmmd.......
.hwmmd........
.hmmd.........
..dd..........
""", {"w": "#ffffff", "h": "#f4ece8", "m": "#d0bcc0", "d": "#8a7480", "o": "#d0a040", "O": "#8a6420"})

# iron collar with a violet ward seal and dangling chain
icon("armour_inhibitor", """
....hhhhhh....
..hhmmmmmmmm..
.hmmd....dmmm.
.hmd......dmd.
.hm........md.
.hmd..oo..dmd.
.hmmdovvodmmd.
..ddovwwvodd..
....ovwwvo....
.....ovvo.....
......oo......
......hm......
.....h..m.....
......hm......
""", {"h": "#c8ccd4", "m": "#6a6e78", "d": "#423e48", "o": "#d0a040", "v": "#6a3aa8", "w": "#e0c0ff"})

# ---- activation crystals: one shard, a cluster, a crowned star
icon("weak_activation_crystal", """
......h.......
.....hwm......
.....hwm......
....hwmmd.....
....hwmmd.....
....hwmmd.....
....hmmdd.....
....hmmdd.....
.....hmd......
.....hmd......
......d.......
""", {"w": "#ffd0c8", "h": "#f08078", "m": "#c42a2e", "d": "#8c1a20"})

icon("awakened_activation_crystal", """
......h.......
.....hwm...y..
.....hwm..yyy.
..h.hwwmd..y..
.hwmhwmmd.h...
.hwmhwmmdhwd..
.hwmhwmmdhmd..
..hmhwmmdmd...
..hmhmmdhmd...
..ohmmmdmdo...
.ooooooooooO..
...OOOOOOO....
""", {"w": "#ffe0d0", "h": "#ff6a5a", "m": "#d02028", "d": "#70101c", "o": "#d0a040", "O": "#8a6420", "y": "#fff0a0"})

icon("creative_activation_crystal", """
......w.......
..y..wcw...y..
.....wcv......
....wccvv.....
...wcccvvv....
.wwccyyvvpppp.
wccccyyyypppp.
.ooccyyvvppO..
...occvvpO....
....ocvpO.....
..y..ovO...y..
......O.......
""", {"w": "#ffffff", "c": "#80e0f0", "v": "#6a3aa8", "p": "#e060c0", "y": "#f4dc80", "o": "#d0a040", "O": "#8a6420"})

# loose twin crystals floating apart around a spark
icon("unbound_crystal", """
..h...........
.hwm.......h..
.hwmd.....hwd.
..hmd......d..
...d..y.......
.....yyy......
......y...h...
.........hwm..
..h.....hwmmd.
.hwd....hmmdd.
..d......hdd..
..........d...
""", {"w": "#ffffff", "h": "#e0b8ff", "m": "#9858d0", "d": "#502888", "y": "#fff0a0"})

# a cut prism bound in a spiral of rune wire
icon("complex_spell_crystal", """
......hh......
....hhwmmd....
..hhwwwmmmdd..
..hwooommmmd..
..hwmmmoooom..
..hwmmmmmmod..
..ooommmmddd..
..hwmoooommd..
..hwmmmmmood..
..hhmmmmmddd..
....hmmmdd....
......dd......
""", {"w": "#d0f8ff", "h": "#80d8e8", "m": "#3070d8", "d": "#20407a", "o": "#f4dc80"})

icon("demon_crystal", """
.k..........k.
.kk........kk.
..kk..rr..kk..
...k.rhrd.k...
....rhwrrd....
...rhwryrrd...
...rhryyyrd...
...rhrryrdd...
....rhrrdd....
..kk.rrdd.kk..
..k...rd...k..
.......d......
""", {"k": "#423e48", "w": "#ffb0a0", "h": "#e8403c", "r": "#8c1a20", "d": "#5a1016", "y": "#f4dc80"})

# a glowing lump of molten crystal in a basalt crust
icon("lava_crystal", """
.....kk.......
....kyyk..kk..
...kyoook.yok.
...kyoorkkyok.
..kkyorrkyork.
.kyokorrkorkk.
.kyookkkkkkok.
kyoorryyoorrk.
kyorkyyoorkrk.
.korrkoorrkk..
..kkrrrkkkk...
....kkkk......
""", {"k": "#35323c", "y": "#fff0a0", "o": "#f08020", "r": "#c42a2e"})

icon("weak_blood_shard", """
.........h....
........hm....
.......hmd....
......hwmd....
.....hwmmd....
....hwmmd.....
....hmmd......
...hmmd.......
...hmd........
..hd..........
""", {"w": "#f08078", "h": "#c42a2e", "m": "#8c1a20", "d": "#5a1016"})

icon("demon_blood_shard", """
..........h..h
.........hm.hd
....h...hmmhd.
....hm.hwmmd..
....hmhwymd...
..h.hwwymdd...
..hmhwymmddhh.
...hwymmdhmd..
...hwmmdhmd...
..hwmmddddd...
..hmddkk......
.hdk..........
.k............
""", {"w": "#ff9a80", "h": "#e8403c", "m": "#8c1a20", "d": "#3a0810", "y": "#f4dc80", "k": "#2c2a30"})

# wisp-shaped pale shard with a face in it
icon("soul_shard", """
........h.....
.......hh.....
......hwm.....
.....hwwmm....
....hwwwmmm...
...hwkwwkmmd..
...hwkwwkmmd..
...hwwwwmmmd..
...hwwkkmmdd..
....hwwmmmd...
.....hmd.md...
....hd...d....
...d..........
""", {"w": "#f0ffff", "h": "#a0d8f0", "m": "#70a8c8", "d": "#406080", "k": "#204058"})

icon("life_shard", """
.........Gg...
........Gg....
..hh...g......
.hwmm.hmm.....
hwwmmhmmmd....
hwmmmmmmmd....
hmmmymmmdd....
.hmyyymmd.....
..hmymmd......
...hmmd.......
....hd........
.....d........
""", {"w": "#e0ffd0", "h": "#90e070", "m": "#40a040", "d": "#206028", "y": "#fff0a0", "g": "#58903a", "G": "#90c060"})

icon("ender_shard", """
..hhh.........
..hwmmm.......
...hwmmmm.....
...hwkkkmmd...
....hkgykkmd..
....hmkkkmmd..
.....hmmmmd...
......hmmmd...
.......hmd....
........md....
.........d....
..p........p..
""", {"w": "#c0f0d8", "h": "#60c0a0", "m": "#206858", "d": "#10382c", "k": "#081810", "g": "#90ffb0", "y": "#f0fff0", "p": "#c060e0"})

icon("fractured_bone", """
..ww..........
.whhm.........
.whmmm........
..mmhhm.......
.....hhd......
......dr......
....r.........
.......rh.....
........whd...
.........whm..
..........whww
..........mhhm
............mm
""", {"w": "#f8f0d8", "h": "#d8c49a", "m": "#a89470", "d": "#6a5840", "r": "#8c1a20"})

# ---- teleposition foci: ornament grows with the tier
T = {"h": "#c8ccd4", "m": "#6a6e78", "d": "#423e48", "o": "#d0a040", "y": "#f4dc80", "O": "#8a6420",
     "c": "#80e0c0", "t": "#208870", "w": "#f0fff8", "r": "#c42a2e", "k": "#2c2a30", "p": "#b080f0"}

icon("teleposition_focus", """
....hhhh....
..hhmmmmmm..
..hmttttmd..
.hmtccccthd.
.hmtcwcctmd.
.hmtccccttd.
.hmtcccttmd.
..hmttttmd..
..mmmmmmdd..
....dddd....
""", T)

icon("enhanced_teleposition_focus", """
......oo......
.....oyyO.....
...hhhmmmmm...
...hmttttmd...
.ohmtccccthdo.
oyhmtcwwctmdyO
oyhmtccwctmdyO
.ohmtccccttdO.
...hmttttmd...
...mmmmmmdd...
.....oyOO.....
......OO......
""", T)

icon("reinforced_teleposition_focus", """
.yo...oo...oy.
.yoo.oyyO.ooO.
..oohhmmmmoO..
...hmttttmd...
..hmtccccthd..
oyhmtcwwctmdyO
oyhmtcwwctmdyO
..hmtccccttd..
...hmttttmd...
..oommmmddOO..
.yoO.oyOO.oOO.
.yO...OO...OO.
""", T)

icon("demonic_teleposition_focus", """
r............r
rk..........kr
.kk..oyyO..kk.
.rkkkrrrrkkkr.
..krkttttkrk..
..rktpppptkr..
oykrtpwwptrkyO
..rktpwwptkr..
..krtpppptrk..
.rkkkttttkkkr.
.kk..rrrr..kk.
kk....yO....kk
r.....O......r
""", T)

# ---- routing foci: round/square lens plates; arrow in or out plus an own mark
F = {"h": "#c8ccd4", "m": "#6a6e78", "d": "#423e48", "g": "#2c2a30", "o": "#d0a040", "O": "#8a6420",
     "c": "#80e0f0", "G": "#70d060", "r": "#e8403c", "y": "#f4dc80", "p": "#b080f0", "w": "#ffffff"}

# square bronze plate, green arrow pointing in
icon("input_routing_focus", """
.oooooooooooo.
oyggggggggggOo
oggggGGggggggO
oggggGGggggggO
oggggGGggggggO
ogGGGGGGGGgggO
oggGGGGGGggggO
ogggGGGGgggggO
oggggGGggggggO
oggggggggggggO
oogggggggggggO
.OOOOOOOOOOOO.
""", F)

# square iron plate with notched corners, red arrow pointing out
icon("default_output_routing_focus", """
..hhhhhhhhhh..
.hggggggggggm.
hggggggrgggggm
hggggggrrggggm
hggrrrrrrrgggm
hggrrrrrrrrggm
hggrrrrrrrgggm
hggggggrrggggm
hggggggrgggggm
hggggggggggggm
.hggggggggggm.
..mmmmmmmmmm..
""", F)

# round lens, out arrow and a globe
icon("output_routing_focus_global", """
....oooooo....
..ooggggggoo..
.oggggrggggggO
.ogggrrrgggggO
oggggggrggcccO
oggggggrgcGccO
oggggggggGGcGO
ogggggggcccccO
.oggggggcGGcO.
.ogggggggcccO.
..OOggggggOO..
....OOOOOO....
""", F)

# hexagonal lens, out arrow and a "not equal" meta mark
icon("output_routing_focus_ignore_meta", """
...hhhhhhhh...
..hggggggggm..
.hggggrgggggm.
.hgggrrrggggm.
hggggggrgggggm
hggggggrggwggm
hggggggyyyyyym
.hggggggwggym.
.hggggyyyyyym.
..hgggwgggggm.
...hggggggm...
....mmmmmm....
""", {**F, "y": "#f4dc80", "w": "#e8403c"})

# diamond lens, out arrow and a price-tag mark
icon("output_routing_focus_matchnbt", """
......oo......
.....oggO.....
....ogrggO....
...ogrrrggO...
..ogggrggggO..
.ogggyyyyyggO.
.oggyygyyyyyO.
..ogyyyyyyyO..
...ogyyyyyO...
....ogggggO...
.....oggO.....
......OO......
""", F)

# shield-shaped lens, out arrow and a stack of blocks
icon("output_routing_focus_moditem", """
.pppppppppppp.
pggggggggggggp
pggrggggggggdp
pgrrrgggccggdp
pgggrgggcpggdp
pgggrggggggggp
pgggggccgccggp
.pggggcpgcpgp.
.pggggggggggd.
..pggggggggd..
...ppggggdd...
.....pppd.....
""", F)

# ---- alchemy machines: router = three ports, segmenter = cleaver gate, cleanser = filter flask
M = {"h": "#c8ccd4", "m": "#6a6e78", "d": "#423e48", "o": "#d0a040", "y": "#f4dc80", "O": "#8a6420",
     "r": "#c42a2e", "R": "#8c1a20", "b": "#3070d8", "G": "#58903a", "w": "#ffffff", "c": "#a0d8f0", "k": "#2c2a30"}

icon("alchemic_router", """
.....oooo.....
.....OrrO.....
......hm......
....hhhmmm....
....hmkkmd....
ooohmkyykmhooo
ObbhmkyykmhGGO
ooohmmkkmdmooo
....hmmmmd....
....dddddd....
...hm....hm...
..hmmmmmmmmm..
..dddddddddd..
""", M)

icon("alchemic_segmenter", """
.oooooooooooo.
.OOOOOhmOOOOO.
.hm...hm...hm.
.hm.hhhmmm.hm.
.hm.hmmmmd.hm.
.hm..dddd..hm.
.hm........hm.
.hmrr.kk.bbhm.
.hmrr.kk.bbhm.
.hmRR.kk.ddhm.
oooooooooooooo
OOOOOOOOOOOOOO
""", M)

icon("alchemic_cleanser", """
....oooooo....
....OOOOOO....
.....hccd.....
.....hccd.....
...hhccccdd...
..hcwccccccd..
..hwyOyOyOyd..
..hcOyOyOyOd..
..hccccccccd..
..hcbbbbbbcd..
...hbbbbbbd...
.oooooooooooO.
.OO........OO.
""", M)


# layer1 of the router and segmenter icons: the lens and the middle slot, near white so the reagent colour tints them
def label(name, rows, x, y):
    @tex("item/" + name)
    def f(c):
        c.stamp(rows.split(), x, y, {"w": "#fafafc", "l": "#e6e8ec", "d": "#ccd0d8"})


label("alchemic_router_label", ".wl. wwll wlld .ld.", 6, 6)
label("alchemic_segmenter_label", "wl ll ld", 7, 9)

# ---- 32x32
@tex("item/bucket_of_life", 32)
def bucket_of_life(c):
    # bail handle
    c.disc(15.5, 12, 11, "#6a6e78", r_in=9.6)
    c.rect(0, 13, 32, 32, None)
    # tapered iron body
    for y in range(12, 29):
        inset = 5 + (y - 12) // 4
        c.tube(inset, y, 32 - inset, y + 1, "#8c909a")
    for y in (16, 25):
        inset = 5 + (y - 12) // 4
        c.tube(inset, y, 32 - inset, y + 2, "#62666f")
    # rim ellipse and blood surface
    for y in range(8, 17):
        for x in range(32):
            d = ((x - 15.5) / 11.5) ** 2 + ((y - 12) / 4) ** 2
            if d <= 1:
                c.px(x, y, "#c8ccd4" if d > 0.68 and y <= 12 else "#a8acb4" if d > 0.68 else "#8c1a20" if y < 11 else "#c42a2e")
    c.line(9, 12, 14, 11, "#e8403c"); c.px(18, 13, "#ff9a80"); c.px(19, 13, "#e8403c")
    # overflow drip
    c.rect(19, 15, 22, 21, "#c42a2e"); c.rect(20, 21, 22, 24, "#8c1a20"); c.px(19, 16, "#e8403c"); c.px(19, 17, "#e8403c")
    for x in (4, 26):
        c.rect(x, 11, x + 2, 14, "#423e48")
    c.outline("#1c141a")


def stylus(name, gem, lit, dark, head, mark):
    """Shared scribing shaft bottom-left; head (gem setting) and element mark are each tool's own."""
    pal = {"g": gem, "l": lit, "d": dark, "o": "#d0a040", "y": "#f4dc80", "O": "#8a6420", "w": "#ffffff"}

    @tex("item/elemental_inscription_tool_" + name, 32)
    def f(c):
        for i in range(13):  # shaft with nib
            x, y = 5 + i, 26 - i
            c.rect(x, y, x + 1, y + 1, "#8a8490"); c.rect(x + 1, y, x + 3, y + 1, "#423e48")
        c.line(2, 29, 5, 26, "#e8ecf4", 2); c.px(2, 30, "#c42a2e")
        for i in (3, 6):  # grip wraps in element colour
            c.line(4 + i, 25 - i, 7 + i, 28 - i, gem, 2)
        c.stamp(head.split(), 13, 2, pal)
        c.stamp(mark.split(), 22, 21, pal)
        c.outline("#1c141a")


stylus("air", "#80c8c0", "#f0fcff", "#487880", """
..........ll.....
.......llllgg....
.....llgg........
....lg...llllll..
....lg..lggggg...
.....ygwlg.......
....oyggggo......
...oO.ggOO.......
..oO..oO.........
.oyyoO...........
.oO..............
""", """
.llll..
.....l.
llll.l.
.....g.
ggggg..
...g...
""")

stylus("water", "#3070d8", "#a0d8f0", "#182858", """
.........l.......
........lg.......
.......lggg......
......lwgggd.....
.....lwggggdd....
.....lggggddd....
....oygggddO.....
...oy.yOOOO......
..oyooO..........
..oOO............
.oO..............
""", """
...l...
..lg...
..lgg..
.lwggd.
.lgggd.
..gdd..
""")

stylus("fire", "#f08020", "#ffd060", "#c42a2e", """
..........l......
.........ll...l..
.....l..lgl..ll..
.....ll.lggllgl..
.....lgllwlgggd..
.....lggwwlggdd..
.....oggwwggddO..
....oyoggggddOO..
...oO..yOOOO.....
..oyoOO..........
.oO..............
""", """
...d...
..dg...
.dggd.d
.dglggd
dgllwgd
.dgggd.
""")

stylus("earth", "#58903a", "#90c060", "#4a3418", """
....dddddddd.....
...dllllggdd.....
...dlggggggdd....
...dlgwwgggdd....
...dlgwggggdd....
...dgggggddd.....
....ddgdddOd.....
....oOOOOOO......
...oyO...........
..oyO............
.oO..............
""", """
...l...
..lgd..
..lgd..
.lgggd.
.lgggdd
ddddddd
""")

stylus("dusk", "#6a3aa8", "#b080f0", "#30204a", """
......lllg.......
....llgggd.......
...lggdd......d..
...lgd.......dd..
..lggd...w...dd..
..lggd..wlg..dd..
...lggd..g..gdd..
...ylgggdddggd...
..oy.ylggggdd....
.oyO...yOOOO.....
.oO..............
""", """
..lgg..
.lg....
lgd....
lgd...w
.lgd..d
..lgggd
""")

stylus("dawn", "#f8e0a0", "#fff8d8", "#d0a040", """
........l........
....l...g...l....
.....g..g..g.....
......dddddd.....
.....dlwwwgd.....
..lggdwwwwgdggl..
.....dwwwggd.....
.....dgggggd.....
....oyddddd......
...oO..g..g......
..oO.......l.....
.oO..............
""", """
...l...
l..g..l
.dgggd.
dglwlgd
ggggggg
ddddddd
""")
