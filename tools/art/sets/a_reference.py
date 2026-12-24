"""Reference pieces: the look every other set follows."""
from kit import *

# ---------------------------------------------------------------------------
# House parts
# ---------------------------------------------------------------------------
def window(p, x, y, w=10, h=11, lit=False, shutters=None, box=None):
    """A window set into the wall: dark top (shade), glass, light sill that sticks out."""
    p.rect(x - 1, y - 1, w + 2, h + 2, "wood0")
    p.rect(x, y, w, h, "wood3")
    for yy in range(y + 1, y + h - 1):
        for xx in range(x + 1, x + w - 1):
            d = (xx - x) + (yy - y)
            if lit:
                p.put(xx, yy, "gold4" if d % 9 < 5 else "gold3")
            else:
                p.put(xx, yy, "water1" if yy == y + 1 else ("water4" if 6 <= d <= 7 else "water3" if yy < y + h // 2 else "water2"))
    p.rect(x + w // 2 - (w % 2 == 0), y + 1, 1 + (w % 2 == 0), h - 2, "wood4")
    p.rect(x + 1, y + h // 2, w - 2, 1, "wood4")
    p.rect(x - 2, y + h, w + 4, 1, "plaster5"); p.rect(x - 2, y + h + 1, w + 4, 1, "plaster2")
    if shutters:
        for sx in (x - 6, x + w + 1):
            p.rect(sx, y - 1, 5, h + 1, shutters + "1")
            p.rect(sx + 1, y, 3, h - 1, shutters + "3")
            for yy in range(y + 1, y + h - 1, 2):
                p.rect(sx + 1, yy, 3, 1, shutters + "2")
            p.rect(sx + 1, y, 1, h - 1, shutters + "4")
    if box:
        p.rect(x - 2, y + h, w + 4, 4, "wood1"); p.rect(x - 1, y + h + 1, w + 2, 2, "wood3"); p.rect(x - 1, y + h + 1, w + 2, 1, "wood4")
        for i in range(w + 4):
            n = noise(i, 3, x)
            p.put(x - 2 + i, y + h - 1, "leaf3" if n < .6 else "leaf4")
            p.put(x - 2 + i, y + h - 2, None if n < .35 else (box + "4" if n > .7 else "leaf4"))
            if n > .7: p.put(x - 2 + i, y + h - 1, box + "3")
            if n < .3: p.put(x - 2 + i, y + h, "leaf2")

def door(p, x, y, w=13, h=19, ramp="wood", arch=True):
    """A door standing back in its stone frame, with a step in front. y is the top."""
    cx = x + w / 2
    for yy in range(y - 3, y + h):
        for xx in range(x - 3, x + w + 3):
            top = y + 5 if arch else y
            if yy < top and arch and ((xx + .5 - cx) / (w / 2 + 3)) ** 2 + ((yy + .5 - top) / 8) ** 2 > 1:
                continue
            ring = (xx - x + yy) // 4
            p.put(xx, yy, tone("warmstone", 3 + noise(ring, 0 if xx < cx else 1, 5) * 1.6 - (1.3 if (yy % 5 == 0 or xx == x + w + 2) else 0)))
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            if arch and yy < y + 5 and ((xx + .5 - cx) / (w / 2)) ** 2 + ((yy + .5 - y - 5) / 5) ** 2 > 1:
                continue
            u = (xx - x) % 4
            c = ramp + ("1" if u == 3 else "3" if u else "4")
            if yy < y + 4 or xx == x: c = ramp + ("0" if yy < y + 2 or xx == x else "2")
            p.put(xx, yy, c)
    for yy in (y + 6, y + h - 5):
        p.rect(x + 1, yy, w - 2, 1, "iron2"); p.put(x + 1, yy, "iron4")
    p.rect(x + w - 4, y + h // 2 + 1, 2, 2, "gold4"); p.put(x + w - 3, y + h // 2 + 2, "gold2")

def steps(p, x, y, w, n=2):
    for i in range(n):
        p.rect(x - i, y + i * 3, w + 2 * i, 1, "warmstone5"); p.rect(x - i, y + 1 + i * 3, w + 2 * i, 1, "warmstone4"); p.rect(x - i, y + 2 + i * 3, w + 2 * i, 1, "warmstone2")

def chimney(p, x, y, w=9, h=15):
    f = bricks("brick", "brick0", 5, 3, seed=x)
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            c = f(xx, yy)
            p.put(xx, yy, darkest(c) if xx == x + w - 1 else c)
    for yy in range(y + 3, y + h):
        for xx in (x + w - 3, x + w - 2): p.put(xx, yy, "brick1" if (yy % 3) else "brick0")
    p.rect(x - 1, y, w + 2, 2, "warmstone4"); p.rect(x - 1, y, w + 2, 1, "warmstone5"); p.rect(x - 1, y + 2, w + 2, 1, "warmstone1")
    p.rect(x + 2, y, w - 4, 1, "dark0")

def hip_roof(p, x0, x1, top, eave, inset, ramp, seed=1, style="round"):
    """Sloped roof seen from the front: short ridge on top, wide eave below, with hips on both sides."""
    mid = (x0 + x1) / 2; half = (x1 - x0) / 2
    f = shingles(ramp, top, eave, seed, rh=5, sw=6, mid=mid, spread=inset / (half - inset), shape=style)
    h = eave - top
    def col(x, y):
        c = f(x, y)
        t = (y - top) / h
        # the right side turns away from the light, the left side catches it
        edge_r = x1 - inset * (1 - t); edge_l = x0 + inset * (1 - t)
        if edge_r - x < 9 - 2 * t:
            i = RAMPS[ramp].index(c); c = RAMPS[ramp][max(0, i - 1)]
        elif x - edge_l < 5:
            i = RAMPS[ramp].index(c); c = RAMPS[ramp][min(5, i + (1 if i > 1 else 0))]
        return c
    p.poly([(x0 + inset, top), (x1 - inset, top), (x1, eave), (x0, eave)], col)
    # hip caps
    for s, a, b in ((1, x0 + inset, x0), (-1, x1 - inset - 1, x1 - 1)):
        for y in range(top, eave):
            x = a + (b - a) * (y - top) / h
            for k in range(3):
                v = 4.6 if s > 0 else 2.4
                p.put(round(x) + s * k, y, tone(ramp, (v - k * .9) - (1.6 if (y - top) % 4 == 3 else 0)))
    # ridge cap
    for x in range(x0 + inset - 2, x1 - inset + 2):
        k = (x - x0) % 6
        p.put(x, top - 2, tone(ramp, 5 - (k == 5) * 2)); p.put(x, top - 1, tone(ramp, 4 - (k == 5) * 2)); p.put(x, top, tone(ramp, 3 - (k == 5) * 2)); p.put(x, top + 1, tone(ramp, 1))
    # eave: a lit lip of tiles, the dark board under it
    for x in range(x0, x1):
        p.put(x, eave, tone(ramp, 1 + (x % 6 != 5) * 1)); p.put(x, eave + 1, "wood1"); p.put(x, eave + 2, "wood0" if x % 8 < 2 else "dark1")

def gable(p, cx, top, eave, half, ramp, wall="plaster", seed=1):
    """A front gable: triangle of wall with thick roof edges that stick out over it."""
    f = plaster(wall, seed)
    h = eave - top
    p.poly([(cx, top + 2), (cx + half - 2, eave + 2), (cx - half + 2, eave + 2)], f)
    for y in range(top, eave + 3):
        t = (y - top) / h
        for s in (-1, 1):
            x = cx + s * half * t
            for k in range(7):
                xx = round(x) - s * k if s < 0 else round(x) - k - 1
                if (s < 0 and xx >= cx) or (s > 0 and xx < cx): continue
                v = (4.6 - k * .55) if s < 0 else (3.2 - k * .5)
                if k == 6: p.put(xx, y, "dark1")
                elif k == 5: p.put(xx, y, "wood2" if s < 0 else "wood1")
                else: p.put(xx, y, tone(ramp, v - (1.4 if (y - top) % 4 == 3 else 0)))
    return p

def timber(p, x, y, w, h):
    """A beam in a wall: lit on top or left, dark on the other side."""
    p.rect(x, y, w, h, "wood2")
    if w > h: p.rect(x, y, w, 1, "wood3"); p.rect(x, y + h - 1, w, 1, "wood1")
    else: p.rect(x, y, 1, h, "wood3"); p.rect(x + w - 1, y, 1, h, "wood1")

def foundation(p, x, y, w, h, seed=1, moss=.35):
    f = fieldstones("warmstone", seed, 5, 1.6, 3.6, moss=moss)
    for yy in range(y, y + h):
        for xx in range(x, x + w): p.put(xx, yy, f(xx, yy))

# ---------------------------------------------------------------------------
def cottage():
    W, H = 96, 96
    p = Pic(W, H)
    wl, wr, wt, wb = 12, 82, 48, 88
    chimney(p, 62, 4)
    f = plaster("plaster", 3)
    for y in range(wt, wb):
        for x in range(wl, wr): p.put(x, y, f(x, y))
    foundation(p, wl, wb - 7, wr - wl, 7, 4)
    for x in (wl, wr - 4, 52): timber(p, x, wt, 4, wb - wt - 7)
    timber(p, wl, wt + 3, wr - wl, 3); timber(p, wl, wb - 10, wr - wl, 3)
    p.line(57, 76, 64, 69, "wood2", 2)
    hip_roof(p, 5, 90, 12, 50, 13, "roofred", 2)
    # a gable over the door breaks the straight roof line
    g = Pic(W, H)
    for y in range(44, wb):
        for x in range(20, 46): g.put(x, y, f(x, y + 9))
    foundation(g, 20, wb - 7, 26, 7, 8)
    for x in (20, 42): timber(g, x, 46, 4, wb - 53)
    gable(g, 33, 24, 50, 19, "roofred", seed=5)
    g.oval(33, 43, 4, 4, "wood1"); g.oval(33, 43, 3, 3, "water3"); g.line(30, 43, 35, 43, "wood3"); g.line(33, 40, 33, 45, "wood3"); g.put(31, 41, "water5")
    g.outline()
    for k in range(5):   # its shadow on the roof and the wall to the right
        p.darken(lambda x, y, k=k: 33 + (y - 24) * 19 / 26 + k < 57 and 26 < y < 88 and x == min(round(33 + (y - 24) * 19 / 26), 46 if y > 52 else 99) + 1 + k, .74)
    p.stamp(g, 0, 0)
    door(p, 27, 64, 13, 22)
    steps(p, 24, 86, 19, 2)
    window(p, 60, 59, 12, 12, shutters="teal", box="red")
    p.darken(lambda x, y: 53 <= y <= 56 and (x < 18 or x > 47) and wl <= x < wr, .68)
    p.darken(lambda x, y: 24 <= x <= 42 and 53 <= y <= 55, .8)
    p.darken(lambda x, y: x >= wr - 2 and y > 52, .8)
    p.outline()
    p.poly_shadow([(82, 66), (94, 74), (94, 92), (14, 92), (10, 86), (82, 86)])
    return p

def oak(seed=1, ramp="leaf"):
    p = Pic(48, 64)
    # trunk with roots
    for y in range(38, 60):
        w = 4.2 + (max(0, y - 53) ** 1.5) * .55
        for x in range(round(24 - w), round(24 + w)):
            t = (x - 24 + w) / (2 * w)
            v = 3.9 - t * 2.9 - (1 if noise(x, y // 5, seed) < .3 else 0)
            p.put(x, y, tone("wood", v))
    for x, y in ((15, 59), (32, 60), (24, 60)): p.put(x, y, "wood1")
    c = Pic(48, 64)
    canopy(c, [(13, 33, 9), (36, 32, 9.5), (25, 37, 9), (9, 23, 8), (39, 21, 8), (25, 27, 11.5), (33, 14, 9.5), (16, 15, 10), (25, 10, 8.5), (20, 22, 8.5)], ramp, seed)
    c.outline()
    p.darken(lambda x, y: y < 49, .62)
    p.stamp(c, 0, 0)
    p.outline()
    p.ground_shadow(27, 58, 19, 5.5)
    return p

def great_oak(seed=3, ramp="leaf", tilt=0):
    """A wide old oak: forked trunk, spreading roots, a broad crown of many clumps."""
    p = Pic(64, 64)
    for y in range(40, 62):
        w = 5.5 + (max(0, y - 54) ** 1.5) * .6 - (y < 46) * .6
        for x in range(round(32 - w), round(32 + w)):
            t = (x - 32 + w) / (2 * w)
            p.put(x, y, tone("wood", 3.9 - t * 2.9 - (1 if noise(x, y // 5, seed) < .32 else 0)))
    p.poly([(28, 48), (14, 36), (18, 33), (33, 42)], "wood2"); p.poly([(35, 48), (50, 35), (47, 32), (32, 42)], "wood1")
    p.oval(33, 52, 2, 2.6, "wood0"); p.put(32, 50, "wood4")
    for x in (19, 26, 37, 43): p.line(32 + (x - 32) // 2, 59, x, 62, "wood1")
    c = Pic(64, 64)
    canopy(c, [(14, 33, 10), (49, 33, 10), (32, 37, 10), (9 + tilt, 24, 8), (55 + tilt, 23, 8), (22, 27, 12), (42, 27, 12), (46, 15, 10), (18, 15, 10.5), (33, 18, 12), (31, 9, 8)], ramp, seed)
    c.outline(); p.darken(lambda x, y: y < 50, .6); p.stamp(c, 0, 0); p.outline()
    p.ground_shadow(35, 59, 25, 5)
    return p

def pine(seed=1, ramp="pine", snow=False):
    p = Pic(32, 64)
    p.tube(13, 48, 6, 11, "wood", 1, 3); p.put(12, 58, "wood2"); p.put(19, 58, "wood1")
    for k, (top, bot, half) in enumerate([(30, 52, 14), (19, 41, 12), (9, 30, 9.5), (2, 19, 6.5)]):
        for y in range(top, bot + 1):
            t = (y - top) / (bot - top)
            hw = half * (t ** .8)
            for x in range(32):
                dx = x + .5 - 16
                jag = (noise(x // 2, k, seed) - .3) * 4.5
                if abs(dx) > hw or y > bot - jag - abs(dx) * -.05 - 1: continue
                v = 3.7 - (dx / half + 1) * 1.15 - t * .5 + (noise(x, y // 2, seed + k) - .5) * 1.5
                if y > bot - jag - 2.6: v = min(v, 1.2)
                if t < .28 and k: v -= 1.2
                c = tone(ramp, max(0.8, v + .6))
                if snow and t > .2 and y < bot - jag - 1.6 and (dx / half) + smooth(x, y, seed + k, 3) * 1.1 < .55 + t * .25: c = tone("snow", 4.6 - (dx / half + 1) * 1.1 + (y % 3 == 0) * .4)
                p.put(x, y, c)
    p.outline()
    p.ground_shadow(18, 58, 12, 4)
    return p

def boulder(seed=1, ramp="stone", moss=True):
    p = Pic(32, 32)
    hull = [(5, 13), (11, 5), (20, 3), (27, 9), (30, 18), (27, 26), (18, 29), (7, 28), (2, 21)]
    p.poly(hull, ramp + "2")
    p.poly([(5, 13), (11, 5), (20, 3), (23, 9), (15, 14), (8, 16)], ramp + "4")          # top, lit
    p.poly([(5, 13), (8, 16), (15, 14), (17, 28), (7, 28), (2, 21)], ramp + "3")          # front left
    p.poly([(20, 3), (27, 9), (30, 18), (25, 16), (23, 9)], ramp + "3")
    p.poly([(23, 9), (25, 16), (30, 18), (27, 26), (21, 28)], ramp + "1")
    p.line(11, 5, 20, 3, ramp + "5"); p.line(8, 15, 15, 13, ramp + "5"); p.line(5, 13, 11, 5, ramp + "5")
    for a in ((16, 15, 17, 20), (17, 20, 15, 24), (10, 19, 7, 22), (24, 18, 26, 22), (13, 8, 16, 10)): p.line(*a, ramp + "1")
    p.line(17, 16, 18, 20, ramp + "3")
    for y in range(32):
        for x in range(32):
            if p.solid(x, y):
                n = noise(x // 2, y // 2, seed)
                c = p.get(x, y)[:3]
                if c in RAMPS[ramp]:
                    i = RAMPS[ramp].index(c)
                    if n < .1 and i > 1: p.put(x, y, RAMPS[ramp][i - 1])
                    if y > 25 and i > 1: p.put(x, y, RAMPS[ramp][i - 1])
                if moss and y < 12 + smooth(x, 0, seed, 4) * 7 - abs(x - 13) * .45 and smooth(x, y, seed + 2, 4) > .3:
                    p.put(x, y, tone("moss", 4.6 - (y - 3) * .16 - noise(x, y, seed) * 1.2))
    p.outline(); p.ground_shadow(18, 27, 14, 4.5)
    return p

# ---------------------------------------------------------------------------
# Ground
# ---------------------------------------------------------------------------
def grass(seed=1, tufts=3, ramp="grass"):
    p = Pic(16, 16)
    for y in range(16):
        for x in range(16):
            p.put(x, y, ramp + "4")
    for k in range(5):          # soft lighter and darker patches of blades, not single dots
        x, y = int(noise(k, 1, seed) * 16), int(noise(k, 2, seed) * 16)
        for dx, dy in ((0, 0), (1, 0), (2, 1)): p.put((x + dx) % 16, (y + dy) % 16, ramp + "3")
    for k in range(tufts):
        x, y = 1 + int(noise(k, 3, seed) * 12), 3 + int(noise(k, 4, seed) * 11)
        p.grid(x, y - 2, ["b.b", "bab", ".a."] if noise(k, 5, seed) > .45 else ["l.", "bl", "a."], {"a": ramp + "2", "b": ramp + "3", "l": ramp + "5"})
    return p

def deep_meadow():
    """Taller, darker grass: rows of bent blades that catch the light at their tips."""
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "grass3")
    for x, y in ((1, 1), (9, 3), (5, 8), (13, 10), (1, 13)):
        for dx, dy, c in ((0, 2, "grass2"), (1, 1, "grass2"), (2, 2, "grass2"), (3, 1, "grass2"), (0, 1, "grass4"), (3, 0, "grass4")):
            p.put((x + dx) % 16, (y + dy) % 16, c)
    return p

def small_rock(moss):
    """One-square stones, cut like the big boulder: a lit top, a left side and a dark right side."""
    p = Pic(16, 16)
    if moss:
        p.poly([(2, 8), (5, 3), (10, 2), (13, 5), (14, 10), (11, 14), (4, 14), (1, 11)], "stone2")
        p.poly([(2, 8), (5, 3), (10, 2), (11, 5), (7, 8)], "stone4"); p.poly([(2, 8), (7, 8), (8, 14), (4, 14), (1, 11)], "stone3"); p.poly([(11, 5), (13, 5), (14, 10), (11, 14), (10, 14)], "stone1")
        p.line(5, 3, 9, 2, "stone5")
        p.grid(3, 2, ["..eedd..", ".edddcd.", "edcdc.c.", ".c.c...."], {"e": "moss5", "d": "moss4", "c": "moss3"})
    else:
        p.poly([(1, 10), (3, 6), (8, 4), (13, 7), (15, 11), (12, 14), (3, 14)], "warmstone2")
        p.poly([(1, 10), (3, 6), (8, 4), (12, 7), (6, 10)], "warmstone4"); p.poly([(1, 10), (6, 10), (7, 14), (3, 14)], "warmstone3"); p.poly([(12, 7), (13, 7), (15, 11), (12, 14), (11, 14)], "warmstone1")
        p.line(3, 6, 7, 4, "warmstone5"); p.line(8, 10, 9, 12, "warmstone1"); p.put(6, 7, "warmstone3")
    p.outline(); p.ground_shadow(9, 13.4, 7, 2.5)
    return p

def seashells():
    p = Pic(16, 16)
    p.grid(1, 2, [".aba..", "bcbcb.", "cbcbc.", ".bcb..", "..d..."], {"a": "pink5", "b": "pink4", "c": "pink3", "d": "pink2"})
    p.grid(9, 8, ["..a..", "..b..", "abbba", ".bcb.", ".b.b."], {"a": "autumn5", "b": "autumn4", "c": "autumn3"})
    p.grid(3, 11, ["ab.", "bbc"], {"a": "bone5", "b": "bone4", "c": "bone2"})
    p.ground_shadow(4.6, 6.4, 3.4, 1.4, 60); p.ground_shadow(12, 13, 3, 1.2, 60)
    return p

def dock_post():
    """A mooring post in the water, with a rope and rings on the water."""
    p = Pic(16, 16)
    p.oval(8, 12.5, 7, 2.8, "water5"); p.oval(8, 12.6, 6, 2.1, "water2")
    p.tube(5, 3, 6, 10, "wood", 1, 4)
    p.oval(8, 3.2, 3.2, 1.7, "wood5"); p.oval(8, 3.3, 2, .9, "wood4")
    for y in (7, 9): p.line(5, y, 10, y, "straw4"); p.line(5, y + 1, 10, y + 1, "straw2")
    p.outline()
    for x in range(5, 11): p.put(x, 13, "water1")
    return p

def cobbles(seed=1):
    p = Pic(16, 16); f = fieldstones("warmstone", seed, 16 / 3, 2.6, 4.1, gap=1, tile=16)
    for y in range(16):
        for x in range(16): p.put(x, y, f(x, y))
    return p

def wall_piece(fill, w=2, h=2, top="warmstone", seed=1):
    """A free-standing wall: you see its top (light) and its front (darker), with a shadow at its foot."""
    p = Pic(w * 16, h * 16)
    for y in range(h * 16):
        for x in range(w * 16): p.put(x, y, fill(x, y))
    for x in range(w * 16):
        k = (x + 3) % 9
        for y in range(7): p.put(x, y, tone(top, 4 + noise((x + 3) // 9, 0, seed) * .9 - (2.4 if k == 8 else 0) + (.8 if y == 0 else 0)))
        p.put(x, 7, tone(top, 2 - (k == 8))); p.put(x, 8, tone(top, 1)); p.put(x, 9, tone(top, 0))
    p.darken(lambda x, y: 10 <= y <= 11, .7); p.darken(lambda x, y: y >= h * 16 - 3, .78)
    return p

add("Cottage", cottage(), "big", "Houses", solid=["^^^^^^", "######", "######", "######", ".####.", ".#.###"], door=(2, 5))
add("Oak", oak(), "big", "Trees", solid=["^^^", "^^^", "^^^", ".#."])
add("Autumn Oak", oak(5, "autumn"), "big", "Trees", solid=["^^^", "^^^", "^^^", ".#."])
add("Great Oak", great_oak(), "big", "Trees", solid=["^^^^", "^^^^", "^^^^", ".##."])
add("Pine", pine(), "big", "Trees", solid=["^^", "^^", "^^", "##"])
add("Snowy Pine", pine(4, "pine", True), "big", "Trees", solid=["^^", "^^", "^^", "##"])
add("Mossy Boulder", boulder(), "big", "Rocks", foot=2)
add("Seashells", seashells(), "deco", "Plants")
add("Dock Post", dock_post(), "big", "Village")
add("Mossy Stone", small_rock(True), "big", "Rocks")
add("Field Stone", small_rock(False), "big", "Rocks")
add("Deep Meadow", deep_meadow(), "ground", "Ground", blend=8)
for i in range(1, 5): add(f"Grass {i}", grass(i, i % 4), "ground", "Ground", blend=7)
add("Cobbles", cobbles(), "ground", "Ground")
add("Brick Wall", wall_piece(bricks("brick", None, 8, 4, 3)), "wall", "Walls")
add("Old Brick Wall", wall_piece(bricks("brick", None, 8, 4, 9, worn=.16, moss=.36), seed=4), "wall", "Walls")
add("Field Stone Wall", wall_piece(fieldstones("stone", 3, 7, moss=.25), top="stone"), "wall", "Walls")

# ---------------------------------------------------------------------------
# People and monsters: how big they are, how they are lit, how much detail fits
# ---------------------------------------------------------------------------
person("Young Adventurer", "copper skin teal bone wood",
 (3, 2, ["..344332..", ".45543322.", "4554433221", "4543332221", "43dd43dd21", "3d#dddd#c1", ".e#dddd#c.", ".bddddddb.", ".ntttsrml.", "nnnmtsmmll", "dvwwttwvuc"]),
 (3, 2, ["..344332..", ".45543322.", "4554433221", "4544333221", "4443332221", "3433322211", "3332322211", ".22212111.", ".nnsssrml.", "nnnmmmmmll", "dvwwwwwvuc"]),
 (3, 2, ["..344332..", ".45543322.", "4554433221", "4443333221", "dd43322221", "d#d3322211", "dddc322211", ".cdb.2211.", "..sstml...", "..nnmml...", "..wvduu..."]),
 pants="purple", boots="wood")

person("Master Blacksmith", "dark skin brick iron wood",
 (1, 1, ["...eeddddcc...", "..eedddddccb..", "..edddddddcb..", "..dddddddccb..", "..d#1dd1#dcb..", "..dd#dd#ddcb..", "..4edddddd3b..", "..343c11c332..", ".ed33444332cb.", "ddw3443322vcbb", "dcwx3322xxvucb", "dc.wxxwxxwv.cb", "...wxttrxwv...", "...wxwwwwvu..."]),
 (1, 1, ["...eeddddcc...", "..eedddddccb..", "..edddddddcb..", "..dddddddccb..", "..ddddddcccb..", "..ddddddcccb..", "..cdddddccbb..", "..bcccccccbb..", ".edvccccccvcb.", "ddnnvnmmlvlcbb", "dcnnnvvmllkucb", "dc.nnvvmllk.cb", "...vvwwvvvu...", "...nnnmmlk...."]),
 (2, 1, ["..eeddddcc..", ".eedddddccb.", ".edddddddcb.", ".dddddddccb.", "1#ddddddccb.", "d#dddcbdcbb.", "dddd3322cb..", "c1133322....", "3443322cb...", ".3332dddvl..", ".xx2dddcvl..", ".xxxeddcvl..", ".wxxwcbvvl..", ".wwwwvvml..."]),
 pants="dark", boots="oldwood")

def _slime(squash):
    p = Pic(16, 16); h = 4.6 if squash else 5.6; w = 6.4 if squash else 5.6; cy = 14.6 - h
    p.ball(8, cy + .4, w, h, "green", 1, 5)
    p.oval(8, 14.2 - .6, w - .4, 1.4, "green2")
    top = int(cy - h)
    for x, y, c in ((5, top + 3, "green5"), (6, top + 2, "green5"), (5, top + 4, "green5"), (10, 12, "green4"), (11, 11, "green3")): p.put(x, y, c)
    e = top + (5 if squash else 6)
    for x in (5, 10): p.put(x, e, "ink"); p.put(x, e + 1, "ink")
    for x in (7, 8): p.put(x, e + 2, "green0")
    p.outline(); return p.ground_shadow(8.6, 14.4, w + .6, 1.6)
monster("Meadow Slime", [_slime(False), _slime(True)])
