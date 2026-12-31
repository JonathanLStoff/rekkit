"""Reagents, catalysts, spell cores and projectiles: each one its own hand-typed stamp; light from the top left."""
from lib import tex

OUT = "#1c1418"


def icon(name, art, pal, outline=OUT):
    """art: rows separated by spaces; the picture is centred, then outlined."""
    rows = art.split()

    @tex("item/" + name)
    def draw(c):
        w = max(map(len, rows))
        c.stamp(rows, (16 - w) // 2, (16 - len(rows)) // 2, pal)
        if outline:
            c.outline(outline)


def P(*cols, **extra):
    """a, b, c, d = dark to light; extras by letter."""
    return {**dict(zip("abcd", cols)), **extra}


# ---- reagents
# wind swirl
icon("aether", """
....bcccccb... ..bcddbbbccb.. .bcb......bcb. ......ccc...cb .....cdbbc..cc ....cb...bc.cb
....cb..dbc.cb ....cc.....cb. bc...cb...ccb. .bcc..bcccb... ..bbccccb..... ....bbb.......
""", P("#4a8880", "#80c8c0", "#c8e8f0", "#ffffff"), "#24505a")
# water droplet with ripple
icon("aquasalus", """
......d...... ......cc..... .....cdcb.... .....cdcb.... ....cdccbb... ...cddcccbb.. ...cdccccbba.
...cccccbbba. ...bcccbbbaa. ....bbbbbaa.. .....aaaaa... ............. .cc.......cc. ..ccbbbbbcc..
""", P("#1c3c80", "#3070d8", "#68a8f0", "#d8f0ff"))
# red-brown root
icon("byrrus", """
........dc.d.. .......ddcdc.. ........cdc... .......bcb.... ......bccb.... .....bcccba... ....bccbbaa...
...bcbbcba.... ..bcb.bccba... .bcb..bc.bba.. .ab...bc..ab.. ..a..bc....ab. .....ab.....a. .....a........
""", P("#4a1810", "#8c3018", "#c05830", "#6aa848", d="#58903a"))
# bursting powder pile with sparks
icon("crepitous", """
..e.......e... .......e...... .e...........e ......f....... ...e..........  ......cc......
.....cdcb..... ....cdccbb.... ...ccdcbcbb... ..ccccccbbba.. .cdccbcbbbbaa. ccccbbbbbbaaaa
""", P("#242428", "#484850", "#70707c", "#a8a8b4", e="#f4dc80", f="#f08020"))
# crystal cluster
icon("crystallos", """
......d....... .....ddc...... .....dcb...... .....dcb...d.. .d...dcb..dcb. .dc..dcb..dcb.
.dcb.dcb.dcb.. ..dcbdcbdcb... ..dcbdcbdcb... ...dcdcbcb.... ..aaaaaaaaaa.. .aaaaaaaaaaaa.
""", P("#4c5870", "#70b0e0", "#a0d8f0", "#f0fcff"))
# flame
icon("incendium", """
.......a...... ......aa...... ......ab...... .....abba..a.. ..a..abba.aa.. ..aa.abcbaaa..
..abaabcbbba.. ..abbbccbcba.. .abbcbcdccbba. .abccccddccba. .abccdddddcba. ..abcdddddcb..
...abccdccb... ....aaaaaa....
""", P("#8c1a20", "#e04818", "#f89020", "#fff0a0"))
# green life sprout on seed
icon("livens", """
............... .dcc.......... .dccc....ccd.. ..cccb..ccccd. ...bbbb.cccb.. ......bbbbb...
.......ba..... .......ba..... .....eeeee.... ....efffee e.. ...effeeeeee.. ...eeeeeeee...
....eeeeee....
""".replace("efffee e..", "efffeee..."), P("#28501c", "#3c7830", "#58b848", "#b0f080", e="#7a5a30", f="#b08850"))
# enchanted violet powder in pouch
icon("magicales", """
..d........... ........d..d.. ..........d... ....eeeee..... ...ecccce..... ....fffff.....
....abbba..... ...abccbba.... ..abcdcbbba... .abccccbbbaa.. .abcccbbbbaa.. .abbbbbbbaaa..
..aaaaaaaaa...
""", P("#3a2050", "#6a3aa8", "#9a68d8", "#f0d8ff", e="#d8a8ff", f="#d0a040"))
# blood-tipped thorn shard
icon("offensa", """
............d. ...........dc. ..........dcb. .........dcba. ........dcba.. .c.....dcba...
.cc...dcba.... ..bc.dcba..... ...bdcba...... ....ecb....... ...ee.bc...... ..ee...bc.....
.ee.....b..... .e............
""", P("#5a1016", "#8c1a20", "#c42a2e", "#ff8070", e="#423e48"))
# globe of earth and grass
icon("orbis_terrae", """
.....aaaa..... ...aaccbbaa... ..accddcbbba.. .acdcccbbffba. .accccbbfffba. accbbbbbbffbba
abbbeebbbbbbba abbeeeebbbbbba .aeeeeeebbeea. .aaeeeeebbeea. ..aaeeeaaaaa.. ...aaaaaaaa...
.....aaaa.....
""", P("#1c3c80", "#3070d8", "#68a8f0", "#d8f0ff", e="#58903a", f="#90c860"))
# lightning-charged bead
icon("potentia", """
.......ddd.... ......ddd..... .....ddc...... ....ddc....... ...ddcccccc... ..dccccccbb...
......ccbb.... .....ccbb..... ....cbb....... ...cbb........ ...bb......... ..b...........
""", P("#8a6420", "#d0a040", "#f4dc80", "#ffffe0"), "#4a3008")
# warding feather
icon("praesidium", """
............dd ..........ddcc ........ddcccb .......dccecb. ......dcceccb. .....dccecbb..
....dcceccb... ....cceccbb... ...ccecbbb.... ...cecbb...... ..febb........ ..f...........
.f............ f.............
""", P("#607898", "#98b0c8", "#d0e0f0", "#ffffff", e="#d0a040", f="#8a6420"))
# purple mushroom-like bloom
icon("purpura", """
.....dd....... ...ddcccbb.... ..dccdccbbb... .dcccccdcbbb.. .ccdccccbbbba. abbbbbbbbbbaa.
..aaeeeeaaa... ....effe...... ....effe...... ....effe...... ...eefffe..... ..eeeeeeee....
""", P("#3a1450", "#70288c", "#a848b8", "#f0b0f8", e="#a89878", f="#e8dcc0"))
# iron-grey reducer: broken ring stone with down chevron
icon("reductus", """
....ccccc..... ..ccdcccbb.... .cdccccbbbb... .ccceccebbba.. cccceecebbbaa. ccccceeebbbaa.
cbbbbbebbbaaa. .bbbbbbbbaaa.. .bbbbbbbaaa... ..aaaaaaaa.... ....aaaa......
""", P("#3c4048", "#6a6e78", "#a8acb4", "#e0e4ec", e="#e8403c"))
# golden holy-water vial with halo
icon("sanctus", """
....eeeeee.... ...e......e... ....eeeeee.... .............. ......ff...... ......gg......
.....g..g..... .....g..g..... ....g....g.... ...gccccccg... ...gcdccbbg... ...gcdccbbg...
...gccbbbbg... ....gggggg....
""", P("#8a6420", "#d0a040", "#f4dc80", "#ffffff", e="#fff0a0", f="#7a5a30", g="#c8e8f0"))
# dusk shadow orb with tendrils
icon("tenebrae", """
.....aaaa..... ...aabbbbaa... ..abccbbbbba.. ..acdcbbbbba.. .abccbbbbbbba. .abbbbbeebbba.
..abbbbeebbaa. ..abbbbbbbaa.. ...aabbbbaa... ..a.aaaaaa.a.. .a..a..a...a.. a...a..aa...a.
....a.....a...
""", P("#181028", "#30204a", "#584080", "#b8a0e0", e="#0c0814"), "#0c0814")
# rough earth stone
icon("terrae", """
.....cccc..... ...ccddcccb... ..cddcccacbb.. .cdccccaccbbb. .ccccccacbbbb. cccceecabbbbba
cbceeeebbbbbaa bbbbeebbbbeeaa .bbbbbbbbeeaa. ..abbbbaaaaa.. ....aaaaaa....
""", P("#3c2c18", "#7a5a30", "#a88048", "#d8b878", e="#58903a"))
# amber strength: fang/claw cluster in gold
icon("virtus", """
..d........... ..dc.....d.... ..dcb....dc... ...dcb...dcb.. ...dccb..dccb. ....dcbb..dcb.
....dccb..dccb .....dcbb.dccb .....dccbdccb. ...eeeeeeeeee. ..effffffffee. ..eeeeeeeeee..
""", P("#8a6420", "#c89858", "#ece0c0", "#ffffff", e="#5a1016", f="#c42a2e"))
# leaf
icon("viridis", """
..........cccc ......ccccccdc ....ccddccdcb. ...cddcccdccb. ..cdccccdccbb. ..cccccdccbbb.
.ccccbdccbbbb. .cccbdbbbbbb.. .cbbdbbbbbba.. .bbdbbbbbaa... ..dbbbbaaa.... .d.aaaaa......
d............. e.............
""", P("#1c4018", "#3c7830", "#58a840", "#b8e878", e="#7a5a30"))
# wood ash pile with charred twig
icon("wood_ash", """
.......ee..... ......ee...... .....ee..f.... .....ee....... ....cddc...... ...cddccc.....
..cdccfccbb... .ccccccccbbb.. cdccbcccbfbbaa ccbbbbbbbbbaaa .aaaaaaaaaaaa.
""", P("#4c4a48", "#807c78", "#b0aca4", "#e0dcd4", e="#3c2818", f="#f08020"))

# ---- catalysts: tier changes vessel and ornament
G = "#c8e8f0"  # glass
K = P("#5a1016", "#8c1a20", "#c42a2e", "#ff9080", g=G, k="#7a5a30", y="#d0a040", z="#f4dc80", i="#a8acb4", j="#6a6e78")
icon("simple_catalyst", """
....kkkk.... ....kkkk.... .....gg..... .....gg..... ....g..g.... ...g....g...
..g......g.. .g.dccccc.g. .gdccccbbbg. .gccccbbbag. ..gbbbbaag.. ...gggggg...
""", K)
icon("strengthened_catalyst", """
......kk...... .....jiij..... ......gg...... .....g..g..... ...gg....gg... ..g........g..
..gdccccccag.. ..jiiiiiiiij.. ..gccbbbbbag.. ...gbbbbbag... ....gggggg....
""", K)
icon("concentrated_catalyst", """
......zz...... .....zyyz..... ......gg...... ....zyyyyz.... ...gddccccg... ..gddcccccbg..
.zydccccbbbyz. .zyccczzbbbyz. ..gccbzzbbag.. ..gbbbbbbaag.. ...zyyyyyyz... ....yy..yy....
""", K)
icon("combinational_catalyst", """
..kk......kk.. ..gg......gg.. .g..g....g..g. .gdcg....gefg. gdccbg..geffhg gccbbg..gffhhg
.gbbgyzzyghhg. ..ggg.yy.ggg.. ......yy...... .....zyyz..... ....yyyyyy....
""", {**K, "e": "#90d0ff", "f": "#3070d8", "h": "#1c3c80"})

PW = P("#8a3408", "#d05810", "#f08020", "#fff0a0", g=G, k="#7a5a30", y="#d0a040", z="#f4dc80")
icon("mundane_power_catalyst", """
......kk...... ......gg...... .....g..g..... ....gccdcg.... ...gccdccbg... ...gcdddcbg...
...gcccdcbg... ...gccdccbg... ....gbbbbg.... .....gggg.....
""", PW)
icon("average_power_catalyst", """
.....kkkk..... ......gg...... ..y..g..g..y.. ..yyg....gyy.. ...gccccddg... ..gcccdddcbg..
..gccdddcccg.. ..gcccdddcbg.. ..gccddccbbg.. ...gcdbbbbg... ....yyyyyy....
""", PW)
icon("greater_power_catalyst", """
z.....zz.....z .z...zyyz...z. ..y...gg...y.. ..yy.g..g.yy.. ...yg....gy... ..yyccddddyy..
.zygccdddcgyz. ..gccddddccg.. ..gcccdddcbg.. ...gccddcbg... ..yygdcbbgyy.. .yy.yyyyyy.yy.
""", PW)
LN = P("#1c3c80", "#3070d8", "#68a8f0", "#d8f0ff", g=G, k="#7a5a30", y="#d0a040", z="#f4dc80")
icon("mundane_lengthening_catalyst", """
....kkkkkk.... .....g..g..... .....gddg..... .....gccg..... ......gg...... ......gc......
.....g..g..... .....gccg..... .....gbbg..... ....kkkkkk....
""", LN)
icon("average_lengthening_catalyst", """
...yyyyyyyy... ...yg....gy... ...ygddccgy... ...y.gccg.y... ...y..gg..y... ...y..gc..y...
...y.g.c..y... ...ygccbbgy... ...ygcbbbgy... ...yyyyyyyy...
""", LN)
icon("greater_lengthening_catalyst", """
.zz..zzzz..zz. .zyyyyyyyyyyz. ..y.gdccbg.y.. ..y.gdccbg.y.. ..y..gccg..y.. ..y...gg...y..
..z...gc...z.. ..y...gc...y.. ..y..g.c.g.y.. ..y.gccbbg.y.. ..y.gcbbbg.y.. .zyyyyyyyyyyz.
.zz..zzzz..zz. ......zz......
""", LN)
# binding: knotted cord, filling: stoppered jars
BD = P("#3c2410", "#7a5a30", "#b08850", "#e8d0a0", r="#c42a2e", y="#d0a040", z="#f4dc80")
icon("weak_binding_agent", """
...cccc....... ..cd..cb...... ..c....b...... ..cb..bb...... ...bbbba...... .......ba.....
........ba.... .........ba... ..........ba..
""", BD)
icon("standard_binding_agent", """
.ccc......ccc. cd.cb....cd.cb c...b....c...b .cbbbyzzycbba. ......zrry.... ......yrry....
.cbbbyyyycbba. cd..b....c..ab cb.bb....cb.ab .bbb......bbb.
""", BD)
FL = P("#1c4018", "#3c7830", "#58b848", "#d0f8a0", g=G, k="#7a5a30", y="#d0a040", z="#f4dc80")
icon("weak_filling_agent", """
...kkkkkk... ...kkkkkk... ...gggggg... ..g......g.. ..g......g.. ..g......g..
..g......g.. ..gdcccccg.. ..gdccccbg.. ..gcccbbbg.. ..gbbbbbag.. ...gggggg...
""", FL)
icon("standard_filling_agent", """
...kkkkkkkk... ...yyyyyyyy... ..g........g.. .g..........g. .gdcccccccccg. .gdccccccbbbg.
.yyyzzzzzyyyy. .gccccbbbbbag. .gbbbbbbbbaag. ..gggggggggg..
""", FL)
icon("enhanced_filling_agent", """
.....zz....... ....zyyz...... ...kkkkkkkk... ..zyyyyyyyyz.. .zg.d......gz. zy.gdccdccg.yz
zy.gccdddcg.yz .z.gdcccccg.z. ...gccbbbbg... ...gcbbbbag... ..zyyyyyyyyz.. ..yy......yy..
""", FL)
icon("potion_flask", """
.....kkkk..... .....kkkk..... ....gggggg.... .....g..g..... .....g..g..... ...gg....gg...
..g.dd.....g.. .g.dd.......g. .g.d........g. .g..........g. .g.........hg. ..g.......hg..
...gg...hgg... .....gggg.....
""", {"g": G, "k": "#7a5a30", "d": "#ffffff", "h": "#80c8c0"}, "#24505a")


# ---- spell cores: each its own casing silhouette and emblem
def core(name, shape, emblem, pal):
    """shape: m/n = casing metal light/dark, o = gem well; emblem letters are stamped over the middle."""
    rows = [list(r) for r in shape.split()]
    em = emblem.split()
    ox, oy = (len(rows[0]) - len(em[0])) // 2, (len(rows) - len(em)) // 2
    for j, r in enumerate(em):
        for i, ch in enumerate(r):
            if ch != ".":
                rows[oy + j][ox + i] = ch
    icon(name, " ".join("".join(r) for r in rows),
         {"m": "#a8acb4", "n": "#6a6e78", "o": "#2c2a30", "M": "#f4dc80", "N": "#8a6420", **pal})


SQUARE = """mmmmmmmmmmmm mMmmmmmmmmMn mmoooooooonn mmoooooooonn mmoooooooonn mmoooooooonn
mmoooooooonn mmoooooooonn mmoooooooonn mmoooooooonn mNnnnnnnnnNn nnnnnnnnnnnn"""
OCT = """...mmmmmm... ..mmmmmmmm.. .mmoooooonn. mmoooooooonn mmoooooooonn mmoooooooonn
mmoooooooonn mmoooooooonn mmoooooooonn .mmoooooonn. ..nnnnnnnn.. ...nnnnnn..."""
DIAMOND = """......MM...... .....MmmN..... ....mmoonn.... ...mmoooonn... ..mmoooooonn.. .mmoooooooonn.
MmoooooooooonN .mmoooooooonn. ..mmoooooonn.. ...mmoooonn... ....mmoonn.... .....MmmN.....
......NN......"""
SHIELD = """MmmmmmmmmmmN mmoooooooonn mmoooooooonn mmoooooooonn mmoooooooonn mmoooooooonn
mmoooooooonn .mmoooooonn. .mmoooooonn. ..mmoooonn.. ...mmoonn... .....MN....."""
ROUND = """....mmmm.... ..mmmmmmmm.. .mmoooooonn. .moooooooon. mmoooooooonn MooooooooooN
MooooooooooN mmoooooooonn .moooooooon. .mmoooooonn. ..nnnnnnnn.. ....nnnn...."""
TABS = """..MM....MM.. .mmmmmmmmmm. MmoooooooonN Mmoooooooonn .moooooooon. .moooooooon.
.moooooooon. .moooooooon. Mmoooooooonn MmoooooooonN .nnnnnnnnnn. ..NN....NN.."""

core("empty_core", SQUARE, "...... ...... ...... ...... ...... ......", {})
core("unattuned_core", ROUND, ".aaaa. a..baa ...aa. ..aa.. ...... ..aa..", {"a": "#d8c49a", "b": "#d8c49a"})
core("defensive_core", SHIELD, "cccccc cbbbba cbddba cbbbba .cbba. ..aa..", P("#1c3c80", "#3070d8", "#a0d8f0", "#ffffff"))
core("earthen_core", OCT, "...c.... ..cbb... ..cba.c. .cbbacba cbbaabba aaaaaaaa", P("#4a3418", "#a88048", "#d8b878"))
core("environmental_core", ROUND, ".....ccc ...ccbbc ..cbbdbc .cbbdbc. .cbdbc.. .cdcc... d......", P("#1c4018", "#58903a", "#90c860", "#d0f8a0"))
core("fire_core", DIAMOND, "...a.. ..aa.. .abba. abccba abcdba .abba.", P("#c42a2e", "#f08020", "#f8c040", "#fff0a0"))
core("gusty_core", OCT, "ccccc... .....c.. bbbbbbc. ........ ccccccc. ......b. ...ccc..", P("#4a8880", "#80c8c0", "#e0f8ff"))
core("icy_core", OCT, "...dd... d..cc..d .c.cc.c. ..cddc.. ..cddc.. .c.cc.c. d..cc..d ...dd...", P("#3070d8", "#68a8f0", "#a0d8f0", "#ffffff"))
core("melee_core", SHIELD, "......dd .....dcb ....dcb. e..dcb.. .ecb.... .fe..... f..e....", P("#5a1016", "#a8acb4", "#e0e4ec", "#ffffff", e="#d0a040", f="#7a5a30"))
core("offensive_core", DIAMOND, "d.....d .c...c. ..cbc.. ...a... ..cbc.. .c...c. d.....d", P("#8c1a20", "#c42a2e", "#e8403c", "#ffb0a0"))
core("potency_core", TABS, "...dd... ..dccd.. .dc..cd. ...dd... ..dccd.. .dc..cd. ........", P("#8a6420", "#d0a040", "#f4dc80", "#ffffe0"))
core("power_core", TABS, "....ddd. ...ddc.. ..ddc... .dccccc. ...ccb.. ..cb.... .b......", P("#6a3aa8", "#9a68d8", "#d8a8ff", "#ffffff"))
core("projectile_core", DIAMOND, "..ddddd ....ccd ...c.cd ..c..cd .c....d c......", P("#8a6420", "#d0a040", "#d8c49a", "#ffffff"))
core("reduction_core", SQUARE, "cc....cc .cc..cc. ..cccc.. ...cc... bb....bb .bb..bb. ..bbbb.. ...bb...", P("#3a2050", "#7090b0", "#b0d0f0"))
core("self_core", ROUND, "..cc.. ..cc.. bbbbbb b.bb.b ..bb.. .b..b. .a..a.", P("#8a6420", "#d8a878", "#f8d8b0"))
core("tool_core", SQUARE, ".ccccc.. c...fcc. ...f..cc ..f....c .f...... f.......", P("#3c4048", "#a8acb4", "#e0e4ec", f="#b08850"))

# cables: coiled with gold plug (input), socket with red outflow (output), braided violet (magicales)
icon("input_spell_cable", """
MM............ MMN........... .NNbb......... ...bcb........ ....bcb....... .....bbbbbb...
....bccccccb.. ...bcb....bcb. ...bc......cb. ...bcb....bcb. ....bccccccb.. .....bbbbbb...
""", {"b": "#1c3c80", "c": "#68a8f0", "M": "#f4dc80", "N": "#8a6420"})
icon("output_spell_cable", """
.........mmmm. .........moom. .........moom. .........mmmm. ........bc.... .......bc.....
..bbb..bc..... .bcccbbc...... bc...bc....... bc...cc....... .bcccc........ e.............
.ee........... e..e..........
""", {"b": "#5a1016", "c": "#e8403c", "m": "#a8acb4", "o": "#2c2a30", "e": "#f4dc80"})
icon("magicales_cable", """
MM..........d. MMa........... .abb....d..... ..cab......... ...bca........ ....abc.......
.....cab...... ..d...bca..... .......abc.... ........cab... .........bca.. ...d......abMM
...........NMM
""", P("#3a2050", "#6a3aa8", "#b080e8", "#f0d8ff", M="#f4dc80", N="#8a6420"))


# ---- projectiles: diagonal flight (towards top right) or centred burst
icon("projectile_energy_blast", """
......a....... ..a...b...a... ...b..b..b.... ....bcccb..... .....cddc..... abbccdddcccbba
....ccdddc.... .....cddcb.... ....bcccb..... ...b..b..b.... ..a...b...a... ......a.......
""", P("#6a3aa8", "#9a68d8", "#d8a8ff", "#ffffff"), "#30204a")
icon("projectile_explosion", """
..a....aa..... ..aba..aba..a. ...abbabbaabb. ...abccbbccb.. .aabccddccba.. abbccddddccbaa
..abcdddddccba ..abccdddcba.. .abbbccdccbb.. .ab..bcbbcaba. a....ab...a.a. ......a.......
""", P("#5a1016", "#e04818", "#f89020", "#fff0a0"), "#2c2a30")
icon("projectile_fire", """
.......ccccc.. ......ccdddcc. .....ccdddddc. ....bbcddddcc. ...abbccddccc. ..abbbcccccc..
.a.abbbbccb... ..aabbbbbb.... .aab.abb...... aa..a......... a..a..........
""", P("#8c1a20", "#e04818", "#f8a020", "#fff0a0"), "#4a1008")
icon("projectile_holy", """
......bb...... ......cc...... ..a...cc...a.. ...a.cddc.a... ....cddddc.... bccddddddddccb
bccddddddddccb ....cddddc.... ...a.cddc.a... ..a...cc...a.. ......cc...... ......bb......
""", P("#d0a040", "#f4dc80", "#fff0a0", "#ffffff"), "#8a6420")
icon("projectile_ice", """
............dd ..........ddcd .........dccdb ........dccdb. .......dccdbb. ..b...dccdbb..
...c.dccdbb... ....dccdbb.... ....bbbbb..c.. ..b..bb...b... .b............ a.....b.......
""", P("#2860a0", "#68b0e0", "#a0d8f0", "#ffffff"), "#1c3c60")
icon("projectile_lightning", """
..........dddc ........dddc.. .......ddc.... ......ddc..... .....ddddddc.. .........ddc..
.......ddc.... ...c..ddc..... ....cddc...... ....dc........ ...dc......... ..d...........
.d............
""", P("#3070d8", "#68a8f0", "#80c8ff", "#ffffff"), "#1c3c80")
icon("projectile_mud", """
.........cccc. .......bccddcc ......bbccdccb .....abbccccbb ....a.bbbbbbba ...b..abbbbbaa
.......aaaaaa. ..bb..a....... .bbb.....b.... .ba........... a....b........
""", P("#3c2c18", "#6a4a24", "#8c6834", "#c0a068"), "#1c1208")
icon("projectile_water", """
.......cccc... .....cccddcc.. ....bccddcccb. ...bbcdcccbbb. ...bbccccbbba. ..bbbbccbbbaa.
..b.bbbbbbaa.. .bb..aaaaa.... .b..c......... b..c..c....... ..............  c..b.........
""", P("#1c3c80", "#3070d8", "#68a8f0", "#d8f0ff"), "#102450")
icon("projectile_wind_gust", """
......ccccc... ....cc.....cc. ..........ccc. bbccccccccccc. .............. ....bbccccccc.
............cc cccccccc...dcc ........cc.... ..bbbcccccc.cc ..........cccc
""", P("#4a8880", "#80c8c0", "#d8f4f8", "#ffffff"), "#2c5860")
