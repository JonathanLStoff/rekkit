"""Sentry gun, railgun, rocket launcher, cannon and sentry parts."""
from lib import tex, shade, Canvas

GUN, STEEL, LIGHT, DARK, OLIVE = "#4a4f58", "#8b929c", "#b9c0c8", "#26282e", "#5d6644"
YELLOW, RED, GREEN, CYAN, COPPER, AMBER = "#e0b020", "#c03028", "#40d060", "#40c8e8", "#b8703c", "#e89820"


def span(a, b, c, d):
    x0, y0, x1, y1 = Canvas.norm(a, b, c, d)
    return x0, y0, x1 - x0, y1 - y0


def lamp(c, x, y, col, s=4):
    c.rect(x, y, x + s, y + s, DARK)
    c.rect(x + 1, y + 1, x + s - 1, y + s - 1, col)
    c.px(x + 1, y + 1, shade(col, 1.6))


def lens(c, cx, cy, r, col):
    c.disc(cx, cy, r, DARK)
    c.disc(cx, cy, r - 1, STEEL)
    c.disc(cx, cy, r - 2, DARK)
    c.disc(cx, cy, r - 3, col)
    c.disc(cx, cy, max(r - 5, 0), shade(col, 0.55))
    c.rect(cx - r // 3, cy - r // 3, cx - r // 3 + 2, cy - r // 3 + 2, "#ffffff")


# ---- gun turret ----
BASE = [(0,504,52,512), (112,504,164,512), (52,504,112,512), (164,504,224,512)]
ROOF = [(0,440,52,448), (112,440,164,448), (52,440,112,448), (164,440,224,448)]
BAR_SIDE = [(0,280,44,288), (52,280,96,288), (104,280,148,288), (156,280,200,288)]
BAR_END = [(44,280,52,288), (96,280,104,288), (148,280,156,288), (200,280,208,288)]
BAR_TOP = [(52,236,60,280), (44,236,52,280), (156,236,164,280), (148,236,156,280)]
WALL = [(0,344,52,380), (60,344,112,380), (124,344,176,380), (184,344,236,380)]
WALL_END = [(52,344,60,380), (112,344,120,380), (176,344,184,380), (236,344,244,380)]
WALL_TOP = [(52,292,60,344), (60,292,68,344), (176,292,184,344), (184,292,192,344)]


def turret(body, trim, glow, stripe):
    def draw(c):
        c.rect(0, 0, 512, 512, "#33363d")
        for r in BASE + ROOF:
            x, y, w, h = span(*r)
            c.plate(x, y, x + w, y + h, body)
            for i in range(x + 6, x + w - 4, 12):
                c.px(i, y + 3, LIGHT); c.px(i + 1, y + 4, DARK)
        for r in (BASE[2], ROOF[2]):  # front faces carry the sensor strip
            x, y, w, h = span(*r)
            c.rect(x + 20, y + 1, x + 40, y + 7, DARK)
            c.rect(x + 22, y + 3, x + 38, y + 5, glow)
            c.rect(x + 23, y + 3, x + 27, y + 4, "#ffffff")
            lamp(c, x + 6, y + 2, stripe or body); lamp(c, x + 50, y + 2, stripe or body)
        for r in [(52,452,112,504), (112,452,172,504), (52,388,112,440), (112,388,172,440)]:
            x, y, w, h = span(*r)
            c.plate(x, y, x + w, y + h, body, 2)
            c.frame(x + 8, y + 8, x + w - 8, y + h - 8, shade(body, 0.6))
            c.rivets(x, y, x + w, y + h, body, 3)
        # roof top: hatch and stripe; roof underside: turntable
        c.disc(82, 414, 14, DARK); c.disc(82, 414, 12, trim); c.disc(82, 414, 7, shade(trim, 0.8))
        c.rect(76, 413, 89, 416, DARK)
        if stripe:
            c.rect(58, 388, 64, 440, stripe); c.rect(100, 388, 106, 440, stripe)
        c.vent(122, 398, 162, 414, body)
        c.plate(126, 420, 158, 434, shade(body, 0.9)); lamp(c, 148, 424, glow, 6)
        c.hazard(122, 462, 162, 468)
        for k in (482, 492):
            c.tube(120, k, 164, k + 5, DARK, True)
        c.disc(82, 478, 20, DARK); c.disc(82, 478, 17, STEEL, 12)
        for r in BAR_SIDE:
            x, y, w, h = span(*r)
            c.tube(x, y, x + w, y + h, STEEL, True)
            for i in (4, 9, 14):
                c.rect(x + i, y, x + i + 2, y + h, DARK)
            c.rect(x + w - 10, y, x + w - 6, y + h, stripe or LIGHT)
        for r in BAR_TOP:
            x, y, w, h = span(*r)
            c.tube(x, y, x + w, y + h, STEEL)
            for i in range(4, 20, 5):
                c.rect(x + 2, y + i, x + w - 2, y + i + 2, DARK)
        for r in BAR_END:
            x, y, w, h = span(*r)
            c.plate(x, y, x + w, y + h, GUN)
            c.disc(x + 3.5, y + 3.5, 3.6, LIGHT); c.disc(x + 3.5, y + 3.5, 2.2, "#08080a")
        for i, r in enumerate(WALL):
            x, y, w, h = span(*r)
            c.plate(x, y, x + w, y + h, body, 2)
            c.rivets(x, y, x + w, y + h, body, 3)
            if stripe:
                c.rect(x + 2, y + 5, x + w - 2, y + 8, stripe)
            if i % 2:  # ammo drum with brass rounds
                c.disc(x + 20, y + 22, 12, DARK); c.disc(x + 20, y + 22, 10, GUN)
                for dx, dy in ((0,-7), (6,-3), (6,4), (0,7), (-6,4), (-6,-3)):
                    c.disc(x + 20 + dx, y + 22 + dy, 2, YELLOW)
                c.disc(x + 20, y + 22, 3, STEEL)
                for k in range(32, 48, 4):
                    c.rect(x + k, y + 20, x + k + 3, y + 27, "#c89830"); c.rect(x + k, y + 20, x + k + 3, y + 22, COPPER)
            else:  # hinged armour hatch
                c.plate(x + 8, y + 11, x + 34, y + 31, shade(body, 0.92))
                c.rect(x + 10, y + 13, x + 13, y + 17, DARK); c.rect(x + 10, y + 25, x + 13, y + 29, DARK)
                c.vent(x + 38, y + 14, x + 47, y + 29, body)
                lamp(c, x + 27, y + 14, glow, 5)
        for r in WALL_END:
            x, y, w, h = span(*r)
            c.plate(x, y, x + w, y + h, body)
            lens(c, x + 4, y + 9, 4, glow)
            lamp(c, x + 2, y + 18, stripe or STEEL)
            c.vent(x + 1, y + 25, x + w - 1, y + 33, body, 2)
        for r in WALL_TOP:
            x, y, w, h = span(*r)
            c.plate(x, y, x + w, y + h, trim)
            for k in range(8, h - 4, 10):
                c.rect(x + 2, y + k, x + w - 2, y + k + 3, DARK)
    return draw


tex("block/gun_turret", 512)(turret(STEEL, LIGHT, "#dfe6ee", None))
for _n, _col in (("neutral", AMBER), ("friendly", GREEN), ("hostile", RED)):
    tex(f"entity/gun_turret_{_n}", 512)(turret(GUN, STEEL, _col, _col))


# ---- railgun ----
def railgun(c):
    for r in [(0,10,10,14), (20,10,30,14), (10,10,20,14), (30,10,40,14)]:
        x, y, w, h = span(*r)
        c.rect(x, y, x + w, y + h, DARK); c.rect(x, y, x + w, y + 1, STEEL)
        for i in range(x + 1, x + w - 1, 2):
            c.rect(i, y + 1, i + 1, y + 3, COPPER); c.px(i, y + 1, shade(COPPER, 1.4))
    c.rect(13, 13, 17, 14, CYAN); c.rect(3, 13, 7, 14, CYAN)
    c.plate(10, 0, 20, 10, GUN); c.disc(14.5, 4.5, 4, COPPER, 2.3); c.disc(14.5, 4.5, 1.6, CYAN); c.px(14, 4, "#e0ffff")
    for x, y in ((11,1), (18,1), (11,8), (18,8)):
        c.px(x, y, LIGHT)
    c.plate(20, 0, 30, 10, DARK); c.frame(22, 2, 28, 8, GUN)
    for r in [(0,25,6,27), (12,25,18,27), (6,25,12,27), (18,25,24,27)]:
        x, y, w, h = span(*r)
        c.rect(x, y, x + w, y + 2, COPPER)
        for i in range(x, x + w, 2):
            c.rect(i, y, i + 1, y + 2, shade(COPPER, 0.6))
        c.rect(x + 2, y + 1, x + 4, y + 2, CYAN)
    c.plate(6, 19, 12, 25, STEEL); c.disc(8.5, 21.5, 2, CYAN); c.px(8, 21, "#ffffff")
    c.plate(12, 19, 18, 25, DARK)


tex("block/railgun", 128)(railgun)
tex("entity/railgun", 128)(railgun)

# ---- rocket launcher ----
# per box: u0, u1 (top), u2 (bottom end); v0, v1, v2 (top edge, side start, side end); side column edges
ROCKET = [  # u, v, w, h, d in box-unwrap texels
    (0,0,4,4,34), (0,7,1,3,2), (7,6,1,4,2), (14,3,2,4,0), (0,0,2,1,4), (14,0,4,2,0), (0,40,3,1,12),
    (0,53,3,1,8), (31,40,2,1,12), (23,53,2,1,8), (47,0,2,2,6), (47,10,2,3,1), (0,14,3,1,4), (0,21,1,2,4)]


def rocket(c):
    for n, (u, v, w, h, d) in enumerate(ROCKET):
        top = (u + d, v, u + d + w, v + d)
        bottom = (u + d + w, v, u + d + 2 * w, v + d)
        sides = [(u, v + d, d), (u + d, v + d, w), (u + d + w, v + d, d), (u + 2 * d + w, v + d, w)]
        col = OLIVE if n in (0, 6, 7, 10) else STEEL if n in (4, 8, 9, 12) else GUN
        for r in (top, bottom):
            if d:
                c.plate(*r, col)
        for x, y, sw in sides:
            if sw and h:
                c.rect(x, y, x + sw, y + h, col)
                if h > 1:
                    c.rect(x, y, x + sw, y + 1, shade(col, 1.3)); c.rect(x, y + h - 1, x + sw, y + h, shade(col, 0.65))
    # pod casing: seams and warning labels
    for x in (0, 38):
        for i in (6, 26):
            c.rect(x + i, 34, x + i + 1, 38, DARK)
        c.hazard(x + 12, 35, x + 21, 37, step=2)
    c.rect(36, 2, 37, 32, shade(OLIVE, 0.7)); c.hazard(34, 6, 38, 10, step=2); c.rect(35, 22, 37, 26, YELLOW)
    # tube mouths (both ends): dark bore, white ring, red tip
    for x in (34, 72):
        c.rect(x, 34, x + 4, 38, "#0c0c10")
        c.rect(x + 1, 34, x + 3, 38, "#e8e8e8"); c.rect(x, 35, x + 4, 37, "#e8e8e8")
        c.rect(x + 1, 35, x + 3, 37, RED)
    # sight and sensor panels (flat boxes)
    for x in (14, 18):
        c.rect(x, 0, x + 4, 2, DARK); c.rect(x + 1, 0, x + 3, 2, CYAN)
    for x in (14, 16):
        c.rect(x, 3, x + 2, 7, DARK); c.px(x, 4, RED)


tex("block/rocket_launcher", 128)(rocket)
tex("entity/rocket_launcher", 128)(rocket)

# ---- cannon and sentry parts ----
def parse(s):
    """"y0-y1:a-b,c-d;..." -> rects of the sheet's opaque area."""
    out = []
    for row in s.split(";"):
        ys, xs = row.split(":")
        y0, y1 = map(int, ys.split("-"))
        for part in xs.split(","):
            a, b = map(int, part.split("-"))
            out.append((a, y0, b, y1))
    return out


CANNON_MASK = parse(
    "0-8:27-43,68-78;8-13:19-51,68-78;13-22:54-91;22-26:4-18;26-33:0-22;34-38:12-28,47-59,70-74;"
    "38-41:12-28,43-63,66-78,95-105;41-42:12-28,43-63,66-78,92-108;42-43:12-28,43-63,92-108;43-44:12-28,43-63;"
    "44-45:12-28,92-96,104-108;45-46:12-28,61-71,92-96,104-108;46-47:0-40,61-71,92-96,104-108;"
    "47-52:0-40,61-71,89-99,101-111;52-53:0-40,61-71;53-55:0-40,53-79,95-105;55-56:53-79,95-105;"
    "56-58:53-79,92-108;59-61:11-15,37-41;61-70:11-15,37-41,76-80;70-72:0-52,76-80;72-73:76-80;"
    "73-74:13-17,44-48,76-80;74-76:13-17,44-48,63-93;76-82:13-17,44-48;82-84:13-17,44-48,98-104,114-118;"
    "84-86:13-17,44-48,98-104,112-120;86-89:0-30,31-61,98-104;89-92:0-30,31-61,91-111;92-93:0-30,31-61;"
    "93-94:0-30,31-61,97-117;94-95:0-30,31-61,96-118;95-97:96-118;97-98:13-43;98-99:13-43,92-98,115-121;"
    "99-104:13-43,91-99,114-122;104-105:13-43;105-110:13-43,105-115;110-112:0-56,105-115;112-113:105-115;"
    "113-119:13-43,105-115;119-126:13-43,91-128;126-128:0-56,91-128")
SENTRY_MASK = parse(
    "0-3:4-12,22-28;3-4:4-12,19-31;4-8:0-16,19-31;8-9:0-16;20-24:6-10,24-32;24-26:6-10,20-36;26-27:0-16,20-36;"
    "27-29:0-16;36-38:2-10;38-41:0-12;42-44:2-6;44-46:0-8;47-49:2-8;49-52:0-10;55-63:8-20;63-67:0-28;"
    "69-75:6-10,23-27;75-77:0-16,17-33")

# u, v, w, h, d, kind
CANNON = [
    (19,0,8,5,8,"breech"), (55,0,5,9,13,"ammo"), (0,22,7,7,4,"breech"), (0,34,8,9,12,"ammo"), (43,34,6,7,4,"breech"),
    (66,34,2,5,4,"rod"), (92,38,5,3,3,"breech"), (89,44,2,6,3,"rod"), (101,44,2,6,3,"rod"), (53,45,5,6,8,"breech"),
    (92,53,5,3,3,"muzzle"), (0,59,2,2,11,"rod"), (26,59,2,2,11,"rod"), (63,61,2,2,13,"barrel"), (0,73,2,9,13,"rod"),
    (31,73,2,9,13,"rod"), (91,82,3,4,7,"barrel"), (112,82,2,2,2,"muzzle"), (91,98,3,5,1,"muzzle"),
    (114,98,3,5,1,"muzzle"), (0,97,15,2,13,"base"), (0,113,15,2,13,"base"), (91,105,5,7,14,"barrel")]
SENTRY = [
    (0,0,4,5,4,"breech"), (19,0,3,5,3,"muzzle"), (0,20,2,3,6,"barrel"), (20,20,4,3,4,"ammo"), (0,36,4,3,2,"base"),
    (0,42,2,2,2,"muzzle"), (0,47,3,3,2,"rod"), (0,55,6,4,8,"ammo"), (0,69,2,2,6,"barrel"), (17,69,2,2,6,"barrel")]


def parts(mask, boxes, body, team):
    def draw(c):
        for r in mask:
            c.rect(*r, GUN)
        for u, v, w, h, d, kind in boxes:
            col = {"base": GUN, "barrel": STEEL, "rod": STEEL, "muzzle": GUN, "breech": body, "ammo": body}[kind]
            faces = [(u + d, v, w, d), (u + d + w, v, w, d), (u, v + d, d, h), (u + d, v + d, w, h),
                     (u + d + w, v + d, d, h), (u + 2 * d + w, v + d, w, h)]
            for i, (x, y, fw, fh) in enumerate(faces):
                c.plate(x, y, x + fw, y + fh, shade(col, 0.75) if i == 1 else col)
                if kind == "base":
                    c.rivets(x, y, x + fw, y + fh, col, 1) if fh > 4 else c.hazard(x, y, x + fw, y + fh, team, DARK, 2)
                elif kind == "barrel":
                    if i in (0, 1):
                        for k in range(y + 2, y + fh - 1, 4):
                            c.rect(x, k, x + fw, k + 1, DARK)
                    elif i in (2, 4):
                        for k in range(x + 2, x + fw - 1, 4):
                            c.rect(k, y, k + 1, y + fh, DARK)
                elif kind == "ammo" and fw >= 4 and fh >= 3:
                    c.rect(x + 1, y + fh // 2, x + fw - 1, y + fh // 2 + 1, team)
                    for k in range(x + 1, x + fw - 1, 2):
                        c.px(k, y + 1, YELLOW)
                elif kind == "breech" and fw >= 4 and fh >= 4:
                    c.rect(x + 1, y + 1, x + fw - 1, y + 3, team)
                    c.px(x + fw - 2, y + fh - 2, LIGHT); c.px(x + 1, y + fh - 2, DARK)
                elif kind == "rod" and fh > 2 and fw > 1:
                    c.rect(x, y + fh // 2, x + fw, y + fh // 2 + 1, DARK)
            if kind in ("muzzle", "barrel"):  # bore on the front face
                x, y, fw, fh = faces[3]
                c.rect(x + fw // 4, y + fh // 4, x + fw - fw // 4, y + fh - fh // 4, "#0a0a0c")
        keep = {(x, y) for a, b, e, f in mask for x in range(a, e) for y in range(b, f)}
        for p in list(c.p):
            if p not in keep:
                c.px(*p, None)
    return draw


for _n, _col, _body in (("neutral", AMBER, "#6a604a"), ("friendly", GREEN, "#4c6350"), ("hostile", RED, "#6a4648")):
    tex(f"entity/cannon_{_n}", 128)(parts(CANNON_MASK, CANNON, _body, _col))
tex("entity/sentry_med", 128)(parts(SENTRY_MASK, SENTRY, STEEL, LIGHT))
