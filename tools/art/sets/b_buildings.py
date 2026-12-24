"""Houses, walls and village things."""
from kit import *
import kit
from a_reference import window, door, steps, chimney, timber, foundation

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------
def lv(c, d):
    """The same material, d levels lighter or darker."""
    c = rgb(c); r = kit._OWNER.get(c)
    return RAMPS[r][max(0, min(5, RAMPS[r].index(c) + d))] if r else c

def fill(p, x, y, w, h, f):
    for yy in range(int(y), int(y + h)):
        for xx in range(int(x), int(x + w)): p.put(xx, yy, f(xx, yy))

def shade(p, x0, x1, y0, y1, k=.68):
    p.darken(lambda x, y: x0 <= x < x1 and y0 <= y < y1, k)

def cast(p, l, r, bot, k=10, up=24):
    """Ground shadow of a house, falling to the right."""
    p.poly_shadow([(r - 1, bot - up), (r + k, bot - up + k * .8), (r + k, bot + 3), (l + 5, bot + 3), (l, bot - 2), (r - 1, bot - 2)])

def scales(ramp, top, bottom, seed=1, lo=1.4, hi=4.4, r=4):
    """Fish-scale tiles: every tile is a round tongue with a dark rim below."""
    def f(x, y):
        yy = y - top; x += 4000
        for row in (yy // r - 1, yy // r):      # the upper rows lie on top
            off = r if row % 2 else 0
            col = (x + off) // (2 * r); u = (x + off) % (2 * r) + .5 - r
            v = yy - row * r + .5
            d = math.hypot(u, v * .62)
            if d <= r:
                t = yy / max(1, bottom - top)
                b = hi - t * (hi - lo) * .7 + (noise(col, row, seed) - .5) * 1.1
                if d > r - .9: return tone(ramp, max(0, b - 2.2))
                return tone(ramp, b + (.9 if u < 0 and d > r - 2 else 0) - (.8 if u > 1.6 else 0))
        return tone(ramp, lo - .6)
    return f

def slates(ramp, top, bottom, seed=1, lo=1.3, hi=4.0, rh=4):
    """Thin slate: flat rows of plates of different width."""
    def f(x, y):
        row = (y - top) // rh; v = (y - top) % rh; x += 4000
        u = x + int(noise(row, 7, seed) * 9); col = u // 9; w = 3 + int(noise(col, row, seed) * 4)
        k = u % 9; pl = col * 2 + (k >= w); k = k if k < w else k - w
        t = (y - top) / max(1, bottom - top)
        b = hi - t * (hi - lo) * .6 + (noise(pl, row, seed + 1) - .5) * 1.7
        if v == rh - 1: return tone(ramp, lo - 1)
        if k == 0: return tone(ramp, b - 1.2)
        return tone(ramp, b + (.8 if v == 0 and k < 4 else 0))
    return f

def shakes(ramp, top, bottom, seed=1, lo=1.4, hi=4.0, rh=7):
    """Split wood shingles: narrow, with uneven feet and grain."""
    def f(x, y):
        x += 4000; col = x // 4
        yy = y - top + int(noise(col, 3, seed) * 3)
        row = yy // rh; v = yy % rh; c2 = (x + (row % 2) * 2) // 4; k = (x + (row % 2) * 2) % 4
        t = (y - top) / max(1, bottom - top)
        b = hi - t * (hi - lo) * .6 + (noise(c2, row, seed) - .5) * 1.8
        if v == rh - 1: return tone(ramp, 0.2)
        if k == 3: return tone(ramp, b - 1.6)
        if v == 0: return tone(ramp, b - 1.1)
        if v == rh - 2: return tone(ramp, b + .8)
        return tone(ramp, b)
    return f

def straw_eave(p, x0, x1, y, seed=1, th=4):
    """The thick cut edge of a straw roof."""
    for x in range(x0, x1):
        n = noise(x, 0, seed)
        for k in range(th + (n > .6)):
            p.put(x, y + k, tone("straw", (3.9 if k == 0 else 2.8 - k * .45) - (n < .3) * .9))

def slope(p, tl, tr, bl, br, top, eave, mat, ramp, sag=0, lip="wood", dark=8, ridge=True):
    """A roof side facing us: ridge on top (tl..tr), eave below (bl..br)."""
    h = eave - top
    sg = lambda x, t: round(sag * math.sin(math.pi * max(0, min(1, (x - tl) / (tr - tl)))) * (1 - t))
    for y in range(top, eave):
        t = (y - top) / h; l, r = tl + (bl - tl) * t, tr + (br - tr) * t
        for x in range(round(l), round(r)):
            if y < top + sg(x, 0): continue
            c = mat(x, y - sg(x, t))
            if r - x < dark - 2 * t: c = lv(c, -1)
            if r - x < 2: c = lv(c, -1)
            elif x - l < 3: c = lv(c, 1)
            p.put(x, y, c)
    if ridge:
        for x in range(tl - 2, tr + 2):
            k = (x - tl) % 7; s = sg(x, 0)
            for j, v in enumerate((5, 4, 3, .9)): p.put(x, top - 2 + j + s, tone(ramp, v - (1.5 if k == 6 and j < 3 else 0)))
    if lip:
        for x in range(bl, br):
            p.put(x, eave, tone(ramp, 3 - (x % 6 == 5) * 2 - (x > br - dark))); p.put(x, eave + 1, lip + "2"); p.put(x, eave + 2, lip + "0")

def extrude(p, cx, top, D, half, prof, mat, ramp, board="wood", th=3, ridge=True):
    """A roof whose gable faces us: the ridge runs away from us, left side lit, right side dark.
    prof(u): how far the roof has dropped u pixels from the middle."""
    arc = [0]
    for i in range(int(half) + 3): arc.append(arc[-1] + math.hypot(1, prof(i + 1) - prof(i)))
    for x in range(math.floor(cx - half), math.ceil(cx + half)):
        d = x + .5 - cx; u = abs(d)
        if u > half: continue
        y0 = round(top + prof(u)); sl = math.hypot(1, prof(u + .5) - prof(max(0, u - .5)))
        for y in range(y0, y0 + D):
            c = mat(y - y0, int(arc[int(u)] + (u % 1) * sl))
            if ridge and u < 2.2: c = tone(ramp, (5 if d < 0 else 3) - (2 if (y - y0) % 6 == 5 else 0))
            elif d > 0: c = lv(c, -1)
            elif u > half - 2: c = lv(c, 1)
            p.put(x, y, c)
        n = round(th * min(sl, 2.3)) + 1
        for k in range(n):
            p.put(x, y0 + D + k, tone(ramp, 5 if d < 0 else 3) if k < max(1, round(sl * .6)) else tone(board, (3.6 if d < 0 else 2.4) if k / n < .7 else .9))

def face(p, cx, top, half, prof, bottom, f, sh=3):
    """The wall under a gable. Returns a function that puts the shadow of the roof edge on it."""
    for x in range(math.floor(cx - half), math.ceil(cx + half)):
        y0 = round(top + prof(abs(x + .5 - cx)))
        for y in range(y0, bottom): p.put(x, y, f(x, y))
    return lambda: p.darken(lambda x, y: abs(x + .5 - cx) <= half and y < top + prof(abs(x + .5 - cx)) + 8 + sh + (2 if x > cx else 0) and y < bottom, .7)

def round_shade(c, s):
    return lv(c, 1 if -.75 < s < -.35 else 0 if s < .3 else -1 if s < .74 else -2)

def cyl(p, cx, top, bot, ht, hb, f, dip=4):
    """A round wall: the pattern bends around it, dark to the right."""
    for y in range(top, bot + 1):
        w = ht + (hb - ht) * (y - top) / (bot - top)
        for x in range(math.floor(cx - w), math.ceil(cx + w)):
            s = (x + .5 - cx) / w
            if abs(s) > 1: continue
            b = dip * math.sqrt(1 - s * s)
            if y > bot - dip + b: continue
            p.put(x, y, round_shade(f(int(math.asin(s) * w * 1.15) + 400, int(y - b + dip)), s))

def cone(p, cx, top, eave, half, dip, mat, pw=1., tip=.6, lean=0):
    """A round pointed roof. The eave bends towards us. lean: the tip hangs over to the right."""
    for y in range(top, eave + dip + 2):
        t = min(1, (y - top + 1) / (eave - top)); w = half * t ** pw + tip
        c0 = cx + lean * (1 - t) ** 1.7
        for x in range(math.floor(c0 - w), math.ceil(c0 + w)):
            s = (x + .5 - c0) / w
            if abs(s) > 1: continue
            b = dip * math.sqrt(1 - s * s)
            if y > eave + b: continue
            c = round_shade(mat(int(math.asin(s) * half * max(.45, t)), int(y - b * t)), s)
            if y > eave + b - 1: c = lv(c, -2)
            p.put(x, y, c)

def bell_shadow(p, cx, eave, half, dip, n=5):
    """Shadow of a round roof on the round wall under it."""
    p.darken(lambda x, y: abs(x + .5 - cx) < half and y <= eave + dip * math.sqrt(1 - ((x + .5 - cx) / half) ** 2) + n, .66)

def barrel(p, x, y, w=10, h=12, ramp="wood"):
    p.tube(x, y + 2, w, h - 3, ramp, 1, 4, 2)
    p.oval(x + w / 2, y + 2, w / 2, 2, ramp + "4"); p.oval(x + w / 2, y + 2, w / 2 - 1, 1.2, ramp + "2")
    for yy in (y + 5, y + h - 3):
        for i in range(w): p.put(x + i, yy + round(1.6 * math.sqrt(max(0, 1 - ((i + .5) / w * 2 - 1) ** 2))) - 1, "iron3" if i < w * .5 else "iron1")

def crate(p, x, y, w=12, h=11, goods=None):
    """An open box with goods seen from above."""
    p.rect(x, y, w, 5, "wood0")
    if goods:
        for j in range(2):
            for i in range(0, w - 2, 3):
                g = goods[(i // 3 + j) % len(goods)]; X, Y = x + 1 + i + j, y - 1 + j * 3
                p.rect(X, Y, 3, 3, g + "2"); p.rect(X, Y, 2, 2, g + "3"); p.put(X, Y, g + "5")
    for yy in range(y + 5, y + h, 3):
        p.rect(x, yy, w, 3, "wood3"); p.rect(x, yy, w, 1, "wood4"); p.rect(x, yy + 2, w, 1, "wood1")
    p.rect(x, y + 4, 2, h - 4, "wood2"); p.rect(x + w - 2, y + 4, 2, h - 4, "wood2"); p.rect(x, y + 4, w, 1, "wood5")

def ivy(p, x0, x1, y0, length, seed=1, dens=.62, ramp="leaf"):
    """Hanging ivy: strands of different length made of small leaves."""
    for x in range(x0, x1):
        n = y0 + length * (.25 + .9 * smooth(x, 0, seed, 4)) * (1 if noise(x // 2, 1, seed) > .25 else .6)
        for y in range(y0, int(n)):
            if smooth(x, y, seed + 3, 3) > dens + .12: continue
            k = (x + (y // 3) % 2 * 2) % 4; j = y % 3
            v = 3.6 - (y - y0) / length * 1.2 + (noise(x // 4, y // 3, seed) - .5) * 1.6 - (1.6 if j == 2 or k == 3 else 0) + (j == 0 and k == 0) * .8
            p.put(x, y, tone(ramp, max(.6, v)))

def slab_fill(ramp, bw, bh, seed, lo=2, hi=3.4):
    """Cut blocks, each with a lit bevel above and left and a dark one below and right."""
    def f(x, y):
        row = y // bh; v = y % bh; xx = x + (bw // 2 if row % 2 else 0); col = xx // bw; u = xx % bw
        b = lo + noise(col, row, seed) * (hi - lo)
        if v == bh - 1 or u == bw - 1: return tone(ramp, 0.5)
        if v == 0 or u == 0: return tone(ramp, b + 1)
        if v == bh - 2 or u == bw - 2: return tone(ramp, b - 1)
        return tone(ramp, b - (noise(x // 2, y, seed + 2) < .12))
    return f

def arch_hole(p, x, y, w, h, c="dark0", stone="warmstone", ring=3):
    """A round-topped opening with wedge stones around it."""
    cx, r = x + w / 2, w / 2
    for yy in range(int(y - ring), y + h):
        for xx in range(x - ring, x + w + ring):
            dy = yy + .5 - (y + r); dx = xx + .5 - cx
            d = math.hypot(dx, dy) if dy < 0 else abs(dx)
            if d <= r: p.put(xx, yy, c)
            elif d <= r + ring:
                k = int((math.atan2(dy, dx) + 4) * (r + ring) / 4.2) if dy < 0 else int(dy // 4) + 50
                seam = dy >= 0 and int(dy) % 4 == 3
                p.put(xx, yy, tone(stone, 2.6 + noise(k, dx > 0, 4) * 1.9 - (dx > r * .5) * .7 - seam * 1.2))

# ---------------------------------------------------------------------------
# Houses
# ---------------------------------------------------------------------------
def straw_hut():
    p = Pic(80, 80); cx = 39.5
    clay = plaster("dirt", 7, 2.9, 4.3)
    def wall(x, y):
        if x % 9 == 0 and noise(x, y // 5, 2) > .4: return tone("dirt", 1.8)      # wattle posts shine through
        return clay(x, y)
    cyl(p, cx, 40, 73, 24, 25, wall, 5)
    for x in range(15, 65):     # stones at the foot
        s = (x + .5 - cx) / 25
        b = 5 * math.sqrt(max(0, 1 - s * s)); k = x // 5
        for j in range(4): p.put(x, int(68 + b - j), tone("warmstone", 3.3 + j * .25 - (x % 5 == 4) * 2 - (s > .3) - (j == 0) + noise(k, 1, 1)))
    arch_hole(p, 33, 51, 13, 22, "dark0", "wood", 2)
    for y in range(54, 73):     # a hide curtain pulled aside
        w = round(7 - abs(y - 62) * .28)
        for i in range(w): p.put(33 + i, y, tone("red", 3.6 - (i % 3 == 2) * 1.5 - i * .15))
    p.rect(33, 61, 6, 1, "gold3"); p.rect(33, 69, 5, 1, "gold3")
    p.oval(55.5, 60, 4, 4, "wood1"); p.oval(55.5, 60, 2.8, 2.8, "dark0"); p.line(55, 57, 55, 62, "wood3")
    bell_shadow(p, cx, 43, 34, 8, 5)
    r = Pic(80, 80)
    cone(r, cx, 8, 43, 34, 8, thatch(8, 52, 4, layer=11), .72, 2)
    for x in range(4, 76):      # ragged thick straw edge
        s = (x + .5 - cx) / 35
        if abs(s) < 1:
            b = 43 + 8 * math.sqrt(1 - s * s); n = noise(x, 3, 3)
            for k in range(3 + int(n * 3)): r.put(x, int(b) + k, tone("straw", 3 - k * .5 - (n < .35) - (s > .3) * .8))
    r.rect(36, 12, 8, 2, "wood2"); r.rect(36, 12, 4, 1, "wood4")     # tied knot of straw
    for a, b in ((34, 2), (37, 0), (40, 1), (43, 0), (46, 3)): r.line(39 + (a - 39) // 3, 11, a, b + 2, "straw4" if a < 41 else "straw2", 2)
    r.outline(); p.stamp(r, 0, 0)
    p.outline(); p.ground_shadow(45, 71, 31, 7)
    return p
add("Straw Hut", straw_hut(), "big", "Houses", solid=["^^^^^", "^^^^^", "^###^", ".###.", ".#.#."], door=(2, 4))

def farmhouse():
    W, H = 128, 112; p = Pic(W, H)
    fill(p, 58, 56, 58, 40, plaster("plaster", 11)); foundation(p, 58, 89, 58, 7, 3)
    for x in (112, 86): timber(p, x, 56, 4, 33)
    timber(p, 58, 86, 58, 3)
    window(p, 95, 70, 12, 11, shutters="green", box="pink"); window(p, 71, 70, 9, 11)
    r = Pic(W, H); th = thatch(16, 60, 2, layer=12)
    slope(r, 46, 110, 40, 122, 16, 57, th, "straw", sag=3, lip=None, ridge=False)
    straw_eave(r, 41, 122, 57, 4, 4)
    for x in range(44, 112):    # ridge roll, held by crossed rods
        s = round(3 * math.sin(math.pi * max(0, min(1, (x - 46) / 64)))); k = (x - 46) % 8
        for j in range(6): r.put(x, 14 + s + j, "wood2" if j in (k, 7 - k) else tone("straw", 4.9 - j * .55))
        r.put(x, 20 + s, "straw1")
    # an eyebrow window in the straw
    r.oval(96, 42, 12, 8, "straw4"); r.oval(96, 43.5, 10, 6.5, "straw1"); r.oval(96, 45, 8, 5.5, "wood1")
    fill(r, 82, 46, 28, 5, th); r.oval(96, 45, 6.5, 4, "gold4"); fill(r, 89, 46, 14, 4, lambda x, y: "gold3"); r.rect(96, 41, 1, 9, "wood2"); r.rect(88, 46, 16, 1, "wood2"); r.rect(87, 49, 18, 1, "wood4"); r.rect(87, 50, 18, 1, "wood0")
    r.outline(); c = Pic(W, H); chimney(c, 80, 6, 10, 15); c.outline(); r.behind(c)
    shade(p, 58, 116, 60, 67)
    p.stamp(r, 0, 0)
    # the wing towards us
    g = Pic(W, H); prof = lambda u: u * .95 + max(0, u - 24) * .2
    sh = face(g, 40, 40, 25, prof, 106, plaster("plaster", 5))
    foundation(g, 15, 98, 50, 8, 8)
    for x in (15, 61): timber(g, x, 62, 4, 36)
    timber(g, 15, 70, 50, 3); timber(g, 38, 46, 4, 24); g.line(28, 69, 36, 58, "wood2", 2); g.line(51, 69, 43, 58, "wood2", 2)
    sh()
    extrude(g, 40, 16, 24, 32, prof, thatch(0, 46, 9, layer=12), "straw", "straw", 4, ridge=False)
    for y in range(12, 41):
        for x in range(36, 45):
            j = (y + 400) % 8; k = x - 36
            if 12 + abs(x + .5 - 40) * .9 <= y < 37 + abs(x + .5 - 40): g.put(x, y, "wood2" if k in (j, 8 - j) else tone("straw", 4.8 - k * .38))
    door(g, 34, 85, 13, 20); steps(g, 31, 104, 19, 2)
    window(g, 21, 80, 7, 10); window(g, 52, 80, 7, 10)
    g.outline()
    p.darken(lambda x, y: 40 < x < 77 and y > 18 + (x - 40) * .95, .74)
    p.stamp(g, 0, 0)
    barrel(p, 70, 88, 10, 13); p.outline()
    cast(p, 68, 116, 96, 10); cast(p, 16, 65, 106, 8, 12)
    return p
add("Thatched Farmhouse", farmhouse(), "big", "Houses", solid=["^^^^^^^^", "^^^^^^^^", "########", ".#######", ".#######", ".#######", ".#.#...."], door=(2, 6))

def town_house():
    W, H = 80, 128; p = Pic(W, H)
    prof = lambda u: u * 1.5
    fill(p, 15, 84, 50, 38, slab_fill("stone", 10, 6, 4))
    sh = face(p, 40, 30, 27, prof, 84, plaster("plaster", 21))
    for x in (13, 63): timber(p, x, 66, 4, 18)
    timber(p, 13, 64, 54, 3); timber(p, 38, 52, 4, 32); timber(p, 24, 51, 32, 3)
    for a, b, c, d in ((18, 82, 25, 68), (61, 82, 54, 68)): p.line(a, b, c, d, "wood2", 2); p.line(a, b, c, d, "wood3")
    window(p, 27, 69, 9, 10, lit=True); window(p, 44, 69, 9, 10, lit=True)
    # jetty: the upper floor sticks out on carved beam ends
    for x in range(12, 68): p.put(x, 82, "wood4"); p.put(x, 83, "wood3"); p.put(x, 84, "wood2"); p.put(x, 85, "wood0")
    for x in range(15, 64, 7): p.rect(x, 85, 3, 3, "wood3"); p.rect(x, 88, 3, 1, "wood1"); p.put(x + 2, 86, "wood1")
    shade(p, 15, 65, 86, 92, .62)
    for x in (15, 60):
        for y in range(92, 122, 5): p.rect(x, y, 5 - (y // 5 % 2), 4, "stone4"); p.rect(x, y + 4, 5 - (y // 5 % 2), 1, "stone1")
    window(p, 22, 97, 18, 12, box="blue"); p.rect(27, 98, 1, 10, "wood4"); p.rect(34, 98, 1, 10, "wood4")
    door(p, 49, 101, 13, 20, "teal"); steps(p, 46, 120, 19, 2)
    sh()
    extrude(p, 40, 6, 24, 31, prof, slates("roofblue", 0, 56, 3), "roofblue", th=3)
    p.rect(39, 28, 3, 8, "wood3"); p.rect(41, 28, 1, 8, "wood1"); p.rect(39, 36, 3, 2, "gold3")
    p.oval(40.5, 46, 4, 4, "wood1"); p.oval(40.5, 46, 2.8, 2.8, "water3"); p.put(39, 44, "water5")
    q = Pic(W, H); chimney(q, 54, 12, 8, 24); q.outline(); p.behind(q)
    p.outline(); cast(p, 15, 65, 122, 11, 34)
    return p
add("Town House", town_house(), "big", "Houses", solid=["^^^^^", "^^^^^", "^^^^^", "^^^^^", "^###^", "####.", "####.", "###.."], door=(3, 7))

def inn():
    W, H = 144, 128; p = Pic(W, H)
    f = plaster("plaster", 31)
    fill(p, 10, 52, 118, 36, f); fill(p, 12, 86, 114, 36, fieldstones("warmstone", 6, 7, 2, 4))
    for x in (10, 124, 38, 96): timber(p, x, 52, 4, 34)
    timber(p, 10, 58, 118, 3)
    for x in (20, 49, 79, 107): window(p, x, 64, 11, 12, lit=x in (49, 107), shutters="red" if x in (20, 107) else None)
    p.rect(65, 64, 9, 22, "wood0"); fill(p, 66, 65, 7, 21, planks("wood", 3, 30, 3)); p.rect(66, 70, 7, 1, "iron2")
    # ground floor
    for x in (12, 121): timber(p, x, 92, 5, 30)
    for x in (24, 92): window(p, x, 98, 18, 13, lit=True); p.rect(x + 5, 99, 1, 11, "wood4"); p.rect(x + 12, 99, 1, 11, "wood4")
    door(p, 65, 100, 14, 21, "wood"); steps(p, 60, 120, 24, 2)
    for x in (58, 84): p.rect(x, 104, 2, 4, "gold4"); p.rect(x, 103, 2, 1, "iron1"); p.rect(x, 108, 2, 1, "iron1")
    # roof
    shade(p, 10, 128, 54, 61)
    chimney(p, 104, 2, 12, 16); chimney(p, 26, 5, 9, 14)
    slope(p, 22, 116, 4, 134, 14, 51, shingles("roofgreen", 14, 51, 5, 5, 7, mid=69, spread=.25), "roofgreen", sag=1)
    for cx in (44, 94):         # dormers
        g = Pic(W, H); pr = lambda u: u * .95
        face(g, cx, 31, 9, pr, 48, f); g.rect(cx - 5, 38, 10, 9, "wood1"); g.rect(cx - 4, 39, 8, 7, "gold4"); g.rect(cx - 1, 39, 1, 7, "wood3"); g.rect(cx - 4, 42, 8, 1, "wood3"); g.rect(cx - 6, 46, 12, 1, "plaster5")
        extrude(g, cx, 19, 11, 13, pr, shingles("roofgreen", 0, 18, 3), "roofgreen", th=2)
        g.outline(); p.darken(lambda x, y: cx < x < cx + 16 and 24 + (x - cx) * .9 < y < 51, .72); p.stamp(g, 0, 0)
    # balcony: floor seen from above, rail, and its shadow on the stone wall
    b = Pic(W, H)
    b.rect(7, 83, 124, 4, "wood3"); b.rect(7, 83, 124, 1, "wood4")
    for x in range(7, 131, 5): b.rect(x, 83, 1, 4, "wood2")
    b.rect(7, 87, 124, 3, "wood2"); b.rect(7, 87, 124, 1, "wood4"); b.rect(7, 89, 124, 1, "wood0")
    for x in range(9, 130, 5): b.rect(x, 78, 2, 9, "wood3"); b.put(x + 1, 80, "wood1"); b.rect(x + 1, 82, 1, 5, "wood2")
    b.rect(6, 76, 126, 2, "wood4"); b.rect(6, 76, 126, 1, "wood5"); b.rect(6, 78, 126, 1, "wood1")
    for x in (6, 48, 90, 129): b.rect(x, 74, 3, 13, "wood3"); b.rect(x + 2, 75, 1, 12, "wood1"); b.rect(x, 73, 3, 1, "wood5")
    for x in (48, 90): b.rect(x, 90, 3, 32, "wood3"); b.rect(x + 2, 90, 1, 32, "wood1"); b.rect(x - 1, 120, 5, 3, "warmstone4"); b.rect(x - 1, 122, 5, 1, "warmstone1")
    for a in (14, 100):         # flowers on the rail
        for i in range(18): b.put(a + i, 78, "leaf3"); b.put(a + i, 77, "leaf4" if noise(i, a, 1) < .5 else ("gold4" if a < 50 else "pink3")); b.put(a + i, 79 + (noise(i, 2, a) > .5), "leaf2")
    shade(p, 12, 126, 90, 97, .62)
    p.stamp(b, 0, 0)
    # sign with a mug
    p.rect(112, 93, 24, 2, "iron2"); p.rect(112, 93, 24, 1, "iron3"); p.line(113, 99, 118, 95, "iron2")
    for x in (121, 131): p.rect(x, 95, 1, 3, "iron3")
    p.rect(119, 98, 15, 13, "wood1"); p.rect(120, 99, 13, 11, "wood3"); p.rect(120, 99, 13, 1, "wood5")
    p.grid(122, 101, [".ww.ww..", "wwwwwww.", "gGggg.aa", "gGggg..a", "gGggg..a", "gGgggaa.", "hhhhh..."], dict(w="bone5", g="gold3", G="gold5", h="gold1", a="gold2"))
    barrel(p, 20, 111, 10, 13); p.outline()
    cast(p, 12, 127, 122, 11, 40)
    return p
add("Two-Floor Inn", inn(), "big", "Houses", solid=["^^^^^^^^^", "^^^^^^^^^", "#########", "#########", "#########", "#########", "########.", ".###.###."], door=(4, 7))

def smithy():
    W, H = 128, 96; p = Pic(W, H)
    # the open workshop: dark inside, floor of beaten earth
    back = planks("dark", 6, 30, 2, True, 1, 2.6)
    fill(p, 14, 46, 98, 30, back)
    fill(p, 14, 76, 98, 13, lambda x, y: tone("dirt", 1.1 + smooth(x, y, 3, 5) * 1.3 + (y > 84) * .8))
    for x, l in ((76, 8), (82, 10), (88, 7)): p.rect(x, 56, 1, l, "iron3"); p.rect(x - 1, 56 + l, 3, 3, "iron2"); p.put(x - 1, 56 + l, "iron4")
    p.rect(72, 55, 22, 2, "wood3"); p.rect(72, 56, 22, 1, "wood1")
    for y in range(48, 89):     # warm light on everything near the fire
        for x in range(14, 112):
            d = math.hypot(x - 52, (y - 66) * 1.2); q = p.get(x, y)[:3]
            if q in RAMPS["dark"] and d < 23: i = RAMPS["dark"].index(q); p.put(x, y, tone("brick" if d > 14 else "lava", i if d > 14 else i * .7 + .4))
            elif q in RAMPS["dirt"] and d < 32: p.put(x, y, lv(q, 2 if d < 22 else 1))
    # hearth with glowing coals
    foundation(p, 40, 71, 24, 14, 5, 0); p.rect(39, 68, 26, 3, "stone3"); p.rect(39, 68, 26, 1, "stone4"); p.rect(39, 71, 26, 1, "stone0")
    for x in range(42, 62):
        h = 3 + 11 * smooth(x, 0, 8, 2.4) * (1 - abs(x - 52) / 13)
        for y in range(int(h)): p.put(x, 68 - y, tone("lava", 5.2 - y * .42 - abs(x - 52) * .1))
        p.put(x, 69, "lava3" if noise(x, 1, 1) > .4 else "lava5")
    arch_hole(p, 48, 75, 7, 10, "dark0", "warmstone", 1)
    barrel(p, 98, 74, 11, 14); p.oval(103.5, 76, 4, 1.3, "water3")
    # roof posts
    for x in (12, 66, 110): p.rect(x, 46, 5, 43, "wood2"); p.rect(x, 46, 2, 43, "wood3"); p.rect(x + 4, 46, 1, 43, "wood0"); p.rect(x - 1, 86, 7, 4, "stone3"); p.rect(x - 1, 86, 7, 1, "stone4"); p.rect(x - 1, 89, 7, 1, "stone1")
    for x, d in ((71, 1), (109, -1), (65, -1)): p.line(x, 58, x + 7 * d, 50, "wood3", 2)
    shade(p, 12, 115, 49, 54, .6)
    slope(p, 18, 104, 6, 121, 14, 47, slates("slate", 14, 47, 8), "slate", sag=2)
    p.grid(96, 24, [".mm.", "mMmm", "mmm."], dict(m="moss2", M="moss4")); p.rect(78, 30, 11, 5, "wood2"); p.rect(78, 30, 11, 1, "wood4"); p.rect(78, 35, 11, 1, "slate0"); p.put(79, 32, "iron4"); p.put(87, 32, "iron4")
    # stone chimney in front of the left wall, stepping in as it rises
    c = Pic(W, H); st = fieldstones("stone", 5, 6, 2, 4.2)
    for y in range(6, 90):
        k = 0 if y < 40 else min(5, (y - 40) // 3)
        l, r = 13 - k, 29 + k
        for x in range(l, r):
            q = st(x, y); c.put(x, y, lv(q, -1) if x > r - 5 else lv(q, 1) if 40 <= y < 58 and (x < 12 or x > 29) else q)
    c.rect(11, 3, 20, 3, "stone4"); c.rect(11, 3, 20, 1, "stone5"); c.rect(11, 6, 20, 1, "stone0"); c.rect(14, 2, 14, 2, "lava1"); c.rect(16, 2, 9, 1, "lava3")
    c.outline(); p.darken(lambda x, y: 29 <= x < 36 + min(5, max(0, (y - 40) // 3)) and 14 < y < 90, .72); p.stamp(c, 0, 0)
    p.grid(16, 64, ["..iiii..", ".ii..ii.", ".i....i.", ".i....i.", ".ii..ii.", "..i..i.."], dict(i="iron5"))   # horseshoe
    # anvil on its stump
    p.tube(86, 81, 9, 8, "wood", 1, 4, 1)
    p.grid(84, 73, ["LLLLLLLLLLLLL", "wwwwwwwwwwwww", ".mmmmmmmmmmd.", "...mmmmmdd...", "....mmmd.....", "....mmmd.....", "...mmmmmdd...", "..dddddddddd."], dict(L="iron5", w="iron4", m="iron2", d="iron1"))
    p.outline(); cast(p, 12, 115, 90, 9, 30)
    return p
add("Smithy", smithy(), "big", "Houses", solid=["^^^^^^^^", "^^^^^^^^", "########", "########", "####.##.", "####.##."], door=(4, 5))

def shop():
    W, H = 112, 112; p = Pic(W, H)
    fill(p, 10, 46, 88, 60, planks("oldwood", 5, 60, 3, False, 3, 4.6)); fill(p, 10, 98, 88, 8, slab_fill("stone", 12, 4, 2))
    for x in (10, 94): timber(p, x, 46, 4, 52)
    # display window full of goods
    p.rect(16, 63, 50, 29, "wood1"); p.rect(17, 64, 48, 27, "wood3"); p.rect(19, 66, 44, 24, "dark1")
    p.rect(19, 78, 44, 2, "wood4"); p.rect(19, 80, 44, 1, "wood1")
    for x, r in ((21, "red"), (26, "blue"), (33, "green"), (39, "purple")):     # bottles
        p.rect(x + 1, 71, 2, 2, "bone4"); p.rect(x, 73, 4, 5, r + "2"); p.rect(x, 73, 1, 4, r + "4"); p.put(x + 1, 74, r + "5")
    p.oval(52, 75, 4.5, 3.6, "gold3"); p.oval(52, 75, 2, 1.4, "dark1"); p.rect(59, 72, 3, 6, "bone3"); p.rect(59, 72, 1, 6, "bone5"); p.put(60, 71, "lava4")
    for x, r in ((20, "wood"), (34, "straw"), (49, "brick")): p.ball(x + 5, 87, 5.5, 4, r, 2, 5)
    for x in (31, 46): p.rect(x, 66, 2, 24, "wood4"); p.rect(x + 1, 66, 1, 24, "wood2")
    for k in range(5): p.put(56 + k, 88 - k, "water5"); p.put(24 + k, 75 - k, "water5")
    p.rect(14, 92, 54, 2, "wood4"); p.rect(14, 94, 54, 1, "wood1")
    door(p, 74, 85, 13, 20, "red"); p.oval(80.5, 93, 3, 3, "gold4"); p.oval(80.5, 93, 2, 2, "water3"); steps(p, 71, 104, 19, 2)
    # striped awning: comes towards us, waves at its edge, shadow below
    shade(p, 13, 72, 67, 73, .6); shade(p, 72, 92, 79, 82, .7)
    for y in range(52, 68):
        t = (y - 52) / 16; l, r = 15 - t * 6, 66 + t * 6
        for x in range(round(l), round(r)):
            e = (x - l) / (r - l) * 10; s = int(e) % 2; e %= 1
            if y >= 66 and abs(e - .5) > (.36 if y == 66 else .22): continue
            p.put(x, y, tone("red" if s else "bone", (4.4 if t < .3 else 3.6 if t < .68 else 2.5) + (0 if s else .7) - (t > .7 and e > .7)))
    p.rect(14, 51, 53, 1, "wood4")
    p.rect(70, 77, 21, 1, "red4"); p.rect(69, 78, 23, 2, "red3"); p.rect(69, 80, 23, 1, "red1")
    # blue scale roof with a curved front board
    shade(p, 10, 98, 46, 51)
    slope(p, 20, 90, 4, 104, 14, 44, scales("roofblue", 14, 44, 2), "roofblue")
    g = Pic(W, H); prof = lambda u: 4 * (1 - math.cos(min(1, u / 13) * math.pi)) + max(0, u - 16) * 1.5
    face(g, 54, 18, 22, prof, 47, planks("wood", 6, 40, 6, True, 3, 4))
    for x in range(30, 78):
        u = abs(x + .5 - 54)
        if u < 24: y = round(16 + prof(u)); g.rect(x, y, 1, 1, "plaster5"); g.rect(x, y + 1, 1, 2, "plaster3"); g.rect(x, y + 3, 1, 1, "wood1")
    g.rect(31, 45, 46, 2, "plaster4"); g.rect(31, 47, 46, 1, "plaster1")
    g.oval(54, 34, 9, 8.5, "gold2"); g.oval(54, 34, 8, 7.5, "teal2")
    g.grid(49, 29, ["...gg.....", "..g..g....", ".bbbbbbb..", ".bBbbbb...", "..bBbbd...", ".bbbbbbd..", "bbBbbbbdd.", "bbbbbbddd.", ".bbbbddd.."], dict(g="gold5", b="straw3", B="straw5", d="straw1"))      # a coin purse
    g.outline(); p.darken(lambda x, y: 76 < x < 82 and 34 < y < 46, .72); p.stamp(g, 0, 0)
    crate(p, 14, 97, 13, 11, ("red", "red", "green")); crate(p, 29, 98, 12, 10, ("gold", "autumn")); barrel(p, 44, 95, 10, 13)
    p.outline(); cast(p, 12, 98, 106, 10, 34)
    return p
add("General Shop", shop(), "big", "Houses", solid=["^^^^^^^", "^^^^^^^", "#######", "#######", "#######", "#######", "####.#."], door=(4, 6))

def chapel():
    W, H = 128, 144; p = Pic(W, H)
    st = slab_fill("stone", 9, 5, 6, 2.4, 4)
    # bell tower behind, on the left
    t = Pic(W, H); fill(t, 14, 46, 28, 86, st)
    t.darken(lambda x, y: x >= 35, .78)
    for y in (84, 48): t.rect(12, y, 32, 2, "stone5"); t.rect(12, y + 2, 32, 1, "stone3"); t.rect(12, y + 3, 32, 1, "stone0")
    arch_hole(t, 21, 58, 14, 24, "dark0", "stone", 2)
    t.grid(22, 63, [".....ww.....", ".....ww.....", "....gggg....", "...gGgggh...", "...gGgggh...", "...gGgggh...", "..ggGggghh..", "..gGggghhh..", ".ggggggghhh.", ".hhhhhhhhhh.", ".....hh....."], dict(w="wood3", g="gold3", G="gold5", h="gold1"))
    t.rect(20, 79, 16, 1, "stone5"); t.rect(20, 80, 16, 2, "stone2")
    # spire: a pyramid, left face lit, right face dark
    m = slates("slate", 10, 48, 3)
    for y in range(8, 48):
        h = (y - 8) / 40; w = 18 * h ** 1.18 + .7; e = 28 + w * .35
        for x in range(round(28 - w), round(28 + w)): t.put(x, y, lv(m(x, y), 0 if x < e else -2) if abs(x - e) > 1 else "slate4")
    t.rect(9, 46, 38, 1, "slate4"); t.rect(9, 47, 38, 2, "slate1")
    t.darken(lambda x, y: 52 <= y < 56 and 13 < x < 43, .65); t.darken(lambda x, y: 88 <= y < 92, .72)
    t.rect(27, 1, 2, 9, "gold4"); t.rect(25, 3, 6, 2, "gold4"); t.rect(27, 1, 1, 9, "gold5"); t.oval(28, 10, 2, 2, "gold3")
    t.outline(); p.stamp(t, 0, 0)
    # nave with the gable towards us
    g = Pic(W, H); prof = lambda u: u * 1.15
    sh = face(g, 72, 58, 33, prof, 136, plaster("plaster", 41, 3.4, 4.8)); fill(g, 39, 127, 66, 9, slab_fill("stone", 11, 4, 3))
    for x in (39, 99):          # corner stones
        for i, y in enumerate(range(97, 136, 6)):
            w = 6 + i % 2 * 3; a = x - (w - 6 if x > 60 else 0); g.rect(a, y, w, 5, "stone4"); g.rect(a, y + 5, w, 1, "stone2"); g.rect(a + w - 1, y, 1, 5, "stone3")
    g.oval(72, 86, 11, 11, "stone2"); g.oval(71.7, 85.6, 10.4, 10.4, "stone4"); g.oval(72, 86, 8, 8, "dark0")
    for y in range(78, 95):     # rose window
        for x in range(64, 81):
            dx, dy = x + .5 - 72, y + .5 - 86; d = math.hypot(dx, dy); a = (math.atan2(dy, dx) + math.pi) / (math.pi / 4)
            if 2.6 < d < 7.4 and abs(a % 1 - .5) < .36: g.put(x, y, ("blue", "red", "gold", "teal")[int(a) % 4] + ("4" if dx + dy < 0 else "3"))
            elif d < 1.8: g.put(x, y, "gold5")
    for x in (49, 89): arch_hole(g, x, 106, 7, 16, "blue2", "stone", 2); g.rect(x + 3, 106, 1, 16, "dark1"); g.rect(x, 113, 7, 1, "dark1"); g.rect(x + 1, 109, 2, 4, "blue4"); g.rect(x + 4, 114, 3, 4, "red3"); g.rect(x - 2, 122, 11, 1, "stone5"); g.rect(x - 2, 123, 11, 1, "stone1")
    arch_hole(g, 65, 110, 14, 26, "wood0", "stone", 4); arch_hole(g, 65, 110, 14, 26, "wood0", "warmstone", 2)
    for y in range(111, 136):
        for x in range(65, 79):
            if math.hypot(x + .5 - 72, min(0, y - 117)) < 6.6: g.put(x, y, "wood0" if x in (71, 72) else "wood" + ("3" if (x - 65) % 3 else "2"))
    for y in (119, 129): g.rect(66, y, 5, 1, "iron3"); g.rect(73, y, 5, 1, "iron3")
    g.put(70, 125, "gold4"); g.put(74, 125, "gold4")
    sh(); extrude(g, 72, 34, 24, 39, prof, slates("slate", 0, 58, 12), "slate", "stone", 4)
    steps(g, 62, 135, 21, 2); g.outline()
    p.darken(lambda x, y: 32 < x < 42 and y > 80, .74); p.stamp(g, 0, 0)
    p.outline(); cast(p, 16, 105, 136, 12, 44)
    return p
add("Chapel", chapel(), "big", "Houses", solid=["^^^^^^^^", "^^^^^^^^", "^^^^^^^^", "^^^^^^^^", ".#######", ".#######", ".#######", ".#######", "..##.##."], door=(4, 8))

def windmill(k):
    W, H = 112, 144; p = Pic(W, H); cx = 55.5
    pl = plaster("plaster", 13, 3.3, 4.9); br = bricks("warmstone", None, 7, 4, 5)
    def wall(x, y): return br(x, y) if y > 112 + smooth(x, 0, 4, 6) * 10 or smooth(x, y, 31, 8) < .17 else pl(x, y)
    cyl(p, cx, 56, 137, 17, 29, wall, 6)
    for x in range(30, 82):       # a wooden band around the tower
        s = (x + .5 - cx) / 24.5
        if abs(s) < 1:
            b = round(5 * math.sqrt(1 - s * s))
            for j in range(4): p.put(x, 97 + b + j, lv(("wood4", "wood3", "wood2", "wood0")[j], -(s > .4)))
    bell_shadow(p, cx, 55, 22, 5, 5)
    window(p, 51, 80, 9, 10); window(p, 33, 111, 8, 10); door(p, 49, 117, 13, 20, "green"); steps(p, 46, 136, 19, 2)
    cone(p, cx, 24, 55, 22, 5, shakes("wood", 24, 60, 6), .62, 2)
    p.oval(cx, 23, 2.5, 2.5, "gold3"); p.put(54, 22, "gold5")
    p.outline()
    s = Pic(W, H); ang = math.radians(k * 22.5 + 11); hx, hy = 56, 52
    for b in range(4):
        a = ang + b * math.pi / 2; dx, dy = math.cos(a), math.sin(a); nx, ny = -dy, dx
        for y in range(H):
            for x in range(W):
                X, Y = x + .5 - hx, y + .5 - hy; u, v = X * dx + Y * dy, X * nx + Y * ny
                if 0 < u < 50 and abs(v) <= 1.3: s.put(x, y, "wood4" if v < 0 else "wood2")
                elif 11 < u < 49 and 1.2 < v < 11:
                    if v > 9.9 or u % 9 < 1.1 or u > 47.9 or u < 12.1: s.put(x, y, "wood3" if dy < .5 else "wood2")
                    else: s.put(x, y, tone("bone", 5.2 - (v > 6) * 1 - (dx * .6 + dy * .8 > .3) * .9 - ((u % 9) < 2.4)))
    s.outline(); s.oval(hx, hy, 5, 5, "wood1"); s.oval(hx - .4, hy - .4, 4, 4, "wood3"); s.oval(hx - 1, hy - 1, 2, 2, "gold4")
    on = {(x + 4, y + 5) for y in range(H) for x in range(W) if s.solid(x, y)}
    p.darken(lambda x, y: (x, y) in on, .74); p.stamp(s, 0, 0)
    p.ground_shadow(64, 134, 34, 7)
    return p
add("Windmill", [windmill(k) for k in range(4)], "big", "Houses", fps=6, solid=["^^^^^^^"] * 6 + [".^###^.", ".#####.", ".##.##."], door=(3, 8))

def boathouse():
    W, H = 128, 112; p = Pic(W, H)
    for x in (12, 34, 56, 88, 110):     # piles with a wet dark foot
        p.rect(x, 78, 5, 27, "wood2"); p.rect(x, 78, 2, 27, "wood3"); p.rect(x + 4, 78, 1, 27, "wood0"); p.rect(x, 97, 5, 8, "moss1"); p.rect(x, 97, 2, 6, "moss2")
    p.line(92, 94, 110, 83, "wood2", 2); p.line(92, 83, 110, 94, "wood3", 2)
    shade(p, 8, 120, 78, 86, .6)
    fill(p, 16, 44, 92, 30, planks("brick", 5, 50, 4, False, 2.4, 4.2))
    for x in (16, 104, 58): timber(p, x, 44, 4, 30)
    window(p, 26, 56, 10, 11, shutters="blue"); window(p, 88, 56, 9, 11)
    door(p, 66, 54, 13, 20, "blue", False)
    p.oval(49, 62, 6, 6, "red3"); p.oval(48.6, 61.6, 5, 5, "red4"); p.oval(49, 62, 2.6, 2.6, "brick1")          # life ring
    for a in ((48, 56), (43, 61), (53, 61), (48, 66)): p.rect(a[0], a[1], 3, 2, "bone5")
    # deck
    p.rect(7, 74, 112, 5, "oldwood4"); p.rect(7, 74, 112, 1, "oldwood5")
    for x in range(7, 119, 6): p.rect(x, 74, 1, 5, "oldwood1")
    p.rect(7, 79, 112, 3, "oldwood2"); p.rect(7, 81, 112, 1, "oldwood0")
    shade(p, 16, 108, 47, 53, .66)
    slope(p, 18, 106, 6, 118, 10, 45, shakes("oldwood", 10, 45, 3, 1.4, 4.6), "oldwood", sag=3)
    for x, y in ((30, 22), (33, 24), (84, 33)): p.grid(x, y, [".mmm.", "mMmmm", ".mmm."], dict(m="moss2", M="moss4"))
    p.rect(88, 2, 5, 13, "iron2"); p.rect(88, 2, 2, 13, "iron3"); p.rect(86, 1, 9, 2, "iron3"); p.rect(86, 3, 9, 1, "iron1")
    # steps down to the shore
    for i in range(6): y = 78 + i * 5; k = i // 2; p.rect(63 - k, y, 19 + k * 2, 3, "oldwood4"); p.rect(63 - k, y, 19 + k * 2, 1, "oldwood5"); p.rect(63 - k, y + 3, 19 + k * 2, 2, "oldwood0")
    for x in (61, 82): p.rect(x, 66, 2, 13, "wood3"); p.rect(x + 1, 67, 1, 12, "wood1"); p.rect(x, 66, 2, 1, "wood5")
    # a barrel of fish and a moored rowing boat
    barrel(p, 99, 64, 10, 13); p.grid(100, 62, ["..i.i..", ".iIiIi.", "iiIiiIi"], dict(i="iron2", I="iron4"))
    b = Pic(W, H); b.poly([(15, 88), (54, 88), (48, 103), (21, 103)], lambda x, y: "teal1" if y % 5 == 2 else ("teal3" if x < 42 else "teal2")); b.rect(15, 88, 39, 2, "teal5"); b.oval(34.5, 89.5, 16, 3, "wood1"); b.oval(34.5, 91, 13, 1.6, "wood2"); b.rect(27, 87, 4, 5, "wood4"); b.rect(39, 87, 4, 5, "wood4")
    b.line(45, 90, 57, 82, "wood5"); b.outline(); p.stamp(b, 0, 0)
    p.outline()
    for x, w in ((8, 12), (20, 33), (85, 12), (106, 13)):
        for i in range(w): p.put(x + i, 105, "water4" if i % 5 < 3 else None)
        for i in range(w - 6): p.put(x + 4 + i, 107, "water5" if i % 7 < 4 else None)
    p.poly_shadow([(10, 92), (120, 92), (126, 100), (122, 109), (16, 109), (6, 100)], 70)
    return p
add("Boathouse on Stilts", boathouse(), "big", "Houses", solid=["^^^^^^^^", "^^^^^^^^", "########", "########", "####.###", "####.###", "####.###"], door=(4, 4))

def barn():
    W, H = 128, 112; p = Pic(W, H); cx = 56
    prof = lambda u: u * .55 if u < 24 else 13.2 + (u - 24) * 1.75
    sh = face(p, cx, 34, 42, prof, 106, planks("brick", 5, 40, 3, True, 2.2, 3.6)); fill(p, 14, 101, 84, 5, slab_fill("stone", 8, 5, 2))
    for x in (14, 94): p.rect(x, 78, 4, 23, "plaster4"); p.rect(x + 3, 78, 1, 23, "plaster2")
    p.rect(14, 71, 84, 3, "plaster4"); p.rect(14, 73, 84, 1, "plaster1")
    # hay loft
    p.rect(46, 49, 20, 18, "plaster4"); p.rect(48, 51, 16, 16, "dark0")
    for x in range(48, 64):
        for y in range(int(57 + smooth(x, 0, 2, 4) * 4), 67): p.put(x, y, tone("straw", 4.6 - (y - 56) * .2 - noise(x, y // 3, 1) * 1.6))
    for x, l in ((50, 3), (55, 5), (61, 4)): p.rect(x, 67, 1, l, "straw3"); p.put(x + 1, 67, "straw4")
    # double door
    p.rect(39, 76, 34, 30, "plaster4"); p.rect(39, 76, 34, 1, "plaster5"); p.rect(41, 78, 30, 28, "dark0")
    for x0 in (41, 57):
        fill(p, x0, 79, 14, 27, planks("brick", 4, 40, x0, True, 1.8, 2.8))
        p.line(x0 + 1, 92, x0 + 11, 104, "plaster3", 2); p.line(x0 + 11, 92, x0 + 1, 104, "plaster4", 2)
        for a in ((0, 79, 14, 2), (0, 91, 14, 2), (0, 104, 14, 2), (0, 79, 2, 27), (12, 79, 2, 27)): p.rect(x0 + a[0], a[1], a[2], a[3], "plaster4")
        p.rect(x0 + 13, 79, 1, 27, "plaster2"); p.rect(x0 + 2, 93, 10, 1, "brick0")
    shade(p, 41, 71, 78, 81, .7)
    window(p, 22, 84, 9, 10); window(p, 81, 84, 9, 10)
    sh(); extrude(p, cx, 10, 24, 50, prof, shakes("dark", 0, 78, 5, 1.6, 4.8), "dark", "plaster", 3)
    p.rect(54, 33, 5, 13, "wood3"); p.rect(58, 33, 1, 13, "wood1"); p.rect(56, 46, 1, 6, "bone3"); p.rect(55, 52, 3, 2, "iron3")     # hoist
    p.rect(55, 1, 1, 12, "iron2"); p.grid(50, 1, ["...........", "a.....aa...", "aaaaaaaaaa.", "a.....aa..."], dict(a="iron3"))    # weather vane
    p.ball(110, 98, 9, 8.5, "straw", 1, 4, 3)       # a round straw bale beside it
    for q in (2.5, 5, 7):
        for a in range(51): p.put(109.5 + q * math.cos(a / 8), 97.5 + q * math.sin(a / 8), "straw1" if a % 7 < 4 else "straw2")
    p.outline(); cast(p, 16, 98, 106, 12, 34); p.ground_shadow(113, 104, 12, 4)
    return p
add("Red Barn", barn(), "big", "Houses", solid=["^^^^^^^.", "^^^^^^^.", "^^^^^^^.", "^#####^.", "#######.", "########", "###.####"], door=(3, 6))

def watchtower():
    W, H = 80, 144; p = Pic(W, H); cx = 39.5
    cyl(p, cx, 60, 137, 20, 25, slab_fill("stone", 9, 6, 9, 2.6, 4), 6)
    cyl(p, cx, 126, 139, 27, 28, slab_fill("stone", 12, 7, 5, 2.2, 3.4), 6)
    # arrow slits in a rising line, moss at the foot
    for x, y in ((26, 106), (38, 92), (50, 80)): p.rect(x - 1, y - 1, 4, 12, "stone4"); p.rect(x, y, 2, 10, "dark0"); p.rect(x - 1, y + 4, 4, 2, "dark0"); p.rect(x - 1, y + 11, 4, 1, "stone5")
    for y in range(118, 140):
        for x in range(10, 70):
            if p.solid(x, y) and smooth(x, y, 5, 6) * .8 + (y - 118) / 50 > .72: p.put(x, y, tone("moss", 3.4 - (x - 12) / 22 + noise(x, y, 1)))
    door(p, 33, 119, 13, 20); steps(p, 30, 139, 19, 1)
    # the lookout: wider, on stone brackets, open between the posts
    p.darken(lambda x, y: 60 < y < 73 + 5 * math.sqrt(max(0, 1 - ((x - cx) / 27) ** 2)), .6)
    for x in range(17, 62, 6):
        s = (x + 1.5 - cx) / 24; b = round(5 * math.sqrt(1 - s * s))
        p.rect(x, 62 + b, 3, 6, "stone4" if s < .2 else "stone3"); p.rect(x, 68 + b, 3, 1, "stone1")
    g = Pic(W, H)
    cyl(g, cx, 34, 62, 22, 22, lambda x, y: "dark1", 5)
    g.oval(39.5, 47, 5, 5, "lava2"); g.oval(39.5, 47.5, 3, 3.6, "lava4"); g.put(39, 41, "lava3")       # a watch fire inside
    for x in (16, 28, 48, 60): g.rect(x, 34, 4, 22, "wood3" if x < 40 else "wood2"); g.rect(x, 34, 1, 22, "wood4" if x < 40 else "wood3"); g.rect(x + 3, 34, 1, 22, "wood0")
    cyl(g, cx, 54, 67, 26, 26, slab_fill("stone", 9, 6, 4, 2.6, 4.2), 5)
    for x in range(12, 67):     # battlement tops
        s = (x + .5 - cx) / 26.5
        if abs(s) < 1:
            b = 5 * math.sqrt(1 - s * s); u = int(math.asin(s) * 24 + 62.5) % 8
            if u < 5:
                for j in range(7): g.put(x, int(48 + b + j), round_shade(rgb("stone5" if j < 2 else "stone3"), s))
            else:
                for j in range(2): g.put(x, int(53 + b + j), "stone1" if j else "stone4")
    p.stamp(g, 0, 0)
    p.darken(lambda x, y: 30 < y < 42 + 6 * math.sqrt(max(0, 1 - ((x - cx) / 29) ** 2)), .7)
    cone(p, cx, 6, 34, 30, 7, shingles("roofred", 6, 42, 7, 5, 6), .9, .8)
    p.rect(39, 0, 1, 8, "iron3"); p.poly([(40, 1), (52, 3), (48, 5), (52, 8), (40, 7)], lambda x, y: tone("blue", 4.4 - ((x + y) % 5 > 2) - (y > 5)))
    p.outline(); p.ground_shadow(47, 136, 31, 7)
    return p
add("Round Watchtower", watchtower(), "big", "Houses", solid=["^^^^^"] * 6 + ["^###^", ".###.", ".#.#."], door=(2, 8))

def wizard_tower():
    W, H = 96, 160; q = Pic(W, H); cx = 39.5
    stone = fieldstones("cave", 4, 6.5, 2.2, 4.6, gap=0)
    def wall(x, y):
        return tone("moss", 2 + noise(x // 2, y // 2, 3) * 2) if smooth(x, y, 8, 8) < .24 else stone(x, y)
    cyl(q, cx, 62, 153, 15, 23, wall, 6)
    q.poly([(17, 154), (10, 156), (20, 140)], "cave2"); q.poly([(62, 154), (69, 156), (60, 138)], "cave1")      # roots of rock
    door(q, 33, 133, 13, 20, "purple"); q.grid(38, 139, [".g.", "ggg", ".g."], dict(g="gold5")); steps(q, 30, 152, 19, 2)
    # a small round room stuck to the side, half way up
    s = Pic(W, H); s.poly([(51, 116), (72, 116), (56, 130)], lambda x, y: tone("cave", 2.4 - (x > 60)))
    cyl(s, 62, 100, 119, 10, 9, wall, 4)
    cone(s, 62, 84, 100, 14, 4, scales("teal", 84, 104, 4, r=3), .85, .6); s.put(62, 83, "gold4"); s.put(62, 82, "gold5")
    arch_hole(s, 58, 107, 6, 8, "gold4", "cave", 1); s.rect(61, 107, 1, 8, "wood1"); s.outline(); q.stamp(s, 0, 0)
    arch_hole(q, 35, 98, 9, 14, "crystal3", "warmstone", 2)
    q.rect(39, 98, 1, 14, "dark1"); q.rect(35, 105, 9, 1, "dark1"); q.line(36, 104, 38, 101, "crystal5"); q.line(41, 110, 43, 107, "crystal5")
    q.rect(33, 112, 13, 1, "warmstone5"); q.rect(33, 113, 13, 1, "warmstone1")
    # upper room, wider than the tower
    for x in range(20, 60, 5): q.rect(x, 80, 3, 7, "wood2" if x < 45 else "wood1"); q.put(x, 80, "wood4")
    cyl(q, cx, 52, 81, 22, 21, plaster("plaster", 17), 5)
    for x in (19, 29, 48, 57): q.rect(x, 54, 3, 26, "wood2" if x < 45 else "wood1"); q.rect(x, 54, 1, 26, "wood3")
    for x in range(17, 63):
        b = round(5 * math.sqrt(max(0, 1 - ((x - cx) / 23) ** 2)))
        q.put(x, 77 + b, "wood4" if x < 45 else "wood3"); q.put(x, 78 + b, "wood2"); q.put(x, 79 + b, "wood0")
    q.oval(39.5, 73, 6.5, 6.5, "wood1"); q.oval(39.5, 73, 5.4, 5.4, "gold5"); q.oval(41.5, 72, 4.4, 4.4, "purple2"); q.put(43, 71, "gold5"); q.put(41, 75, "gold5")     # moon window
    bell_shadow(q, cx, 56, 28, 6, 4)
    cone(q, cx, 10, 55, 28, 7, scales("purple", 10, 62, 3), 1.35, 1.2, lean=10)
    for x in range(10, 70):     # gold hem
        s1 = (x + .5 - cx) / 28.5
        if abs(s1) < 1: b = int(55 + 7 * math.sqrt(1 - s1 * s1)); q.put(x, b, "gold4" if s1 < .2 else "gold2"); q.put(x, b + 1, "gold1")
    for x, y in ((35, 46), (45, 36), (25, 54), (53, 53)): q.grid(x - 1, y - 1, [".g.", "gGg", ".g."], dict(g="gold3", G="gold5"))
    q.grid(47, 5, ["...a...", "...a...", "aaabaaa", ".abbba.", "..aba..", ".aa.aa."], dict(a="gold4", b="gold5"))
    # lean: every row moves a little more to the right, with a bend
    p = Pic(W, H)
    for y in range(H):
        d = round(17 * (1 - y / 154) ** 1.3) if y < 154 else 0
        for x in range(W):
            c = q.get(x, y)
            if c[3]: p.put(x + d, y, c[:3])
    p.outline()
    b = Pic(W, H); b.line(73, 152, 56, 121, "wood3", 2); b.line(75, 152, 58, 121, "wood1"); b.rect(71, 151, 7, 3, "stone3"); b.rect(71, 151, 7, 1, "stone4"); b.outline(); p.stamp(b, 0, 0)     # a prop holds it up
    p.ground_shadow(50, 152, 36, 7)
    return p
add("Leaning Wizard Tower", wizard_tower(), "big", "Houses", solid=["^^^^^^"] * 6 + [".^###^", ".####^", ".####.", ".#.##."], door=(2, 9))

def ruin():
    W, H = 112, 96; p = Pic(W, H); st = fieldstones("stone", 12, 7, 1.8, 4.2, moss=.3)
    tb = lambda x: 24 + smooth(x, 2, 5, 9) * 12 + max(0, x - 78) * .6           # back wall seen through the hole
    for x in range(12, 98):
        for y in range(int(tb(x)), 60): p.put(x, y, lv(st(x, y + 30), -1))
        for j in range(2): p.put(x, int(tb(x)) + j, "stone4")
    fill(p, 16, 52, 78, 30, lambda x, y: tone("dirt", .8 + smooth(x, y, 2, 4) * 1.6))
    for x in range(52, 92):     # weeds grow inside
        if noise(x, 1, 3) > .5: p.line(x, 68, x + (noise(x, 2, 3) > .5), 62 - int(noise(x, 4, 4) * 6), "leaf3")
    def tf(x):                  # front wall: high on the left, crumbled down to the right
        s = x // 5
        return 50 + (0 if x < 46 else min(24, (s - 9) * 4)) + int(noise(s, 2, 8) * 5) - (14 if x > 86 else 0)
    for x in range(10, 98):
        for y in range(tf(x), 90): p.put(x, y, st(x, y))
        p.put(x, tf(x), "stone5"); p.put(x, tf(x) + 1, "stone4"); p.put(x, tf(x) + 2, "stone2")
    arch_hole(p, 33, 68, 13, 22, "dark0", "warmstone", 3)
    p.poly([(33, 73), (38, 70), (40, 80), (38, 90), (33, 90)], lambda x, y: "wood2" if (x - 33) % 4 else "wood1"); p.rect(33, 78, 6, 1, "iron2")       # what is left of the door
    p.rect(16, 64, 11, 12, "stone1"); p.rect(17, 65, 9, 11, "dark0"); p.line(17, 66, 25, 73, "wood3", 2); p.rect(15, 76, 13, 2, "stone4")
    shade(p, 10, 50, 50, 57, .64)
    # the rafters stand bare on the right, the tiles hold on only on the left
    r = Pic(W, H)
    for x, e in ((50, 52), (62, 52), (74, 34)): r.line(x, 12, x + (e - 12) // 8, e, "wood3", 2); r.line(x + 2, 12, x + 2 + (e - 12) // 8, e, "wood1")
    r.rect(26, 10, 58, 3, "wood3"); r.rect(26, 10, 58, 1, "wood4"); r.rect(26, 12, 58, 1, "wood1"); r.poly([(84, 10), (88, 11), (84, 13)], "wood4")
    r.rect(44, 30, 23, 2, "wood2"); r.rect(44, 32, 23, 1, "wood0")
    m = shingles("brick", 12, 48, 5)
    edge = lambda y: 56 - (y - 10) * .25 + (noise((y - 10) // 5, 1, 6) - .5) * 17
    for y in range(12, 49):
        l = 24 - (y - 12) * 19 / 36
        for x in range(round(l), round(edge(y))):
            if math.hypot(x - 28, (y - 33) * 1.2) < 5 + noise(x // 3, y // 3, 2) * 3: r.put(x, y, "dark0" if (x - y // 6) % 8 > 1 else "wood2"); continue
            c = m(x, y); r.put(x, y, lv(c, 1) if x - l < 3 else c)
        r.put(round(edge(y)), y, "brick0")
    for x in range(22, 50):
        for j in range(4): r.put(x, 9 + j, tone("brick", 5 - j * 1.2 - (x % 6 == 5) * 2))
    for x in range(5, int(edge(48))): r.put(x, 49, "brick4" if x % 6 else "brick1"); r.put(x, 50, "wood1"); r.put(x, 51, "wood0")
    r.outline(); p.stamp(r, 0, 0)
    ivy(p, 78, 97, tf(90) - 1, 34, 6)
    for x, y, w in ((56, 88, 9), (66, 86, 11), (79, 89, 8), (61, 83, 7), (99, 88, 7)):     # fallen stones
        p.ball(x + w / 2, y, w / 2, 3.6, "stone", 1, 5, x)
    for x, y in ((73, 91), (53, 92), (88, 92)): p.rect(x, y, 5, 2, "brick3"); p.rect(x, y, 5, 1, "brick4")
    p.line(64, 90, 83, 79, "wood3", 2); p.line(65, 91, 84, 80, "wood1")
    p.outline(); cast(p, 10, 98, 90, 8, 26)
    return p
add("Ruined House", ruin(), "big", "Houses", solid=["^^^^^^^", "^^^^^^^", "#######", "#######", "#######", "##.####"], door=(2, 5))

def tent():
    W, H = 80, 80; p = Pic(W, H); prof = lambda u: 46 * (u / 29) ** .86
    for x in range(12, 68):     # dark inside, blanket
        for y in range(round(24 + prof(abs(x + .5 - 40))), 73): p.put(x, y, "dark0" if y < 64 else "dark1")
    p.rect(41, 66, 9, 6, "red2"); p.rect(41, 66, 9, 2, "red4"); p.rect(41, 64, 9, 2, "bone4")
    def stripe(a, s):
        w = (a // 6) % 2
        return tone("bone" if w else "teal", (4.6 if w else 3.4) - (s > 30) * .7 - (a % 6 == 5) * .8 - smooth(a * 2, s, 3, 6) * .8)
    # two front flaps, pulled to the side and tied
    for y in range(26, 74):
        hw = 29 * ((y - 26) / 47) ** 1.163
        gap = (9.5 if y < 58 else 9.5 - (y - 58) * .1) * min(1, max(0, (y - 32) / 22)) ** 1.1
        for x in range(round(40 - hw), round(40 + hw)):
            d = x + .5 - 40
            if abs(d) < gap: continue
            fold = int((abs(d) - gap) // 3)
            p.put(x, y, tone("bone", (4.8 if d < 0 else 3.7) - (fold % 2) * .9 - (abs(d) < gap + 1) * 1.2 - (y > 69) * .8))
    p.rect(26, 57, 5, 2, "red3"); p.rect(49, 57, 5, 2, "red2")
    p.darken(lambda x, y: p.get(x, y)[:3] in RAMPS["bone"] and y < 24 + prof(abs(x + .5 - 40)) + 8 and y < 73, .75)
    extrude(p, 40, 6, 18, 31, prof, stripe, "bone", "red", 2, ridge=False)
    p.rect(38, 22, 4, 10, "wood3"); p.rect(41, 22, 1, 10, "wood1"); p.ball(40, 21, 3, 3, "gold", 2, 5); p.rect(39, 2, 2, 5, "wood3")
    p.outline()
    for x0, y0, x1, y1 in ((10, 60, 3, 72), (70, 60, 76, 72)): p.line(x0, y0, x1, y1, "bone3"); p.rect(x1 - 1, y1 - 1, 2, 5, "wood2"); p.put(x1 - 1, y1 - 1, "wood4")
    p.poly_shadow([(68, 52), (78, 62), (77, 76), (12, 76), (9, 71), (68, 71)])
    return p
add("Striped Tent", tent(), "big", "Houses", solid=["^^^^^", "^^^^^", "^###^", "#####", "##.##"], door=(2, 4))

# ---------------------------------------------------------------------------
# Walls: everything repeats every 32 pixels sideways
# ---------------------------------------------------------------------------
def wave(x, y, seed, size=8, per=32):
    """Soft noise that repeats every `per` pixels sideways."""
    n = per // size; fx, fy = x / size, y / size; ix, iy = math.floor(fx), math.floor(fy); tx, ty = fx - ix, fy - iy
    tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty); q = lambda i, j: noise(i % n, j, seed)
    return (q(ix, iy) * (1 - tx) + q(ix + 1, iy) * tx) * (1 - ty) + (q(ix, iy + 1) * (1 - tx) + q(ix + 1, iy + 1) * tx) * ty

def cap(p, ramp, joints, y0=0, hgt=7, x0=0, x1=None):
    """The top of a wall seen from above: light slabs, a lip and its shadow."""
    k = 0; x1 = p.w if x1 is None else x1
    for x in range(x0, x1):
        j = x % 32 in joints; k += j
        for y in range(hgt):
            p.put(x, y0 + y, tone(ramp, 1.6 if j else 4 + (.99 if y == 0 or (x - 1) % 32 in joints else 0) - (noise(x // 3, y // 2, 7 + k % len(joints)) < .12)))
        p.put(x, y0 + hgt, tone(ramp, 3 - j * 2)); p.put(x, y0 + hgt + 1, ramp + "1"); p.put(x, y0 + hgt + 2, ramp + "0")

def foot(p, y0=10, y1=None):
    """Shadow under the cap and at the foot of a wall."""
    b = p.h if y1 is None else y1
    p.darken(lambda x, y: y0 <= y < y0 + 2, .7); p.darken(lambda x, y: b - 3 <= y < b, .78)
    return p

def tbricks(ramp, seed, bw=8, bh=4, lo=2, hi=4, oy=0, per=32):
    """Running bond that repeats sideways."""
    def f(x, y):
        y += oy; row = y // bh; v = y % bh; xx = (x + (bw // 2 if row % 2 else 0)) % per; col = xx // bw; u = xx % bw
        if v == bh - 1 or u == bw - 1: return tone(ramp, 0)
        n = noise(col, row, seed)
        return tone(ramp, lo + n * (hi - lo) + (v == 0) * .9 - (v == bh - 2) * .8 - (u == bw - 2) * .5)
    return f

def soldier_wall():
    p = Pic(32, 32); fill(p, 0, 8, 32, 24, tbricks("brick", 14, oy=2))
    for y0 in (10, 27):         # a row of upright bricks under the cap and one at the foot
        for x in range(32):
            c, u = x // 4, x % 4
            for j in range(7 if y0 == 10 else 5):
                h = 7 if y0 == 10 else 5
                p.put(x, y0 + j, "brick0" if u == 3 or j == h - 1 else tone("brick", 2.7 + noise(c, y0, 3) * 1.6 + (j == 0) - (u == 2) * .8 - (j > h - 3) * .6))
    p.rect(0, 18, 32, 1, "warmstone3"); p.rect(0, 17, 32, 1, "warmstone4"); p.rect(0, 19, 32, 1, "brick0")
    cap(p, "warmstone", (7, 23)); return foot(p)
add("Soldier Course Brick Wall", soldier_wall(), "wall", "Walls")

def herringbone_wall():
    p = Pic(32, 32)
    def f(x, y):
        X, Y = x + 2, y - 11; i, j = X // 4, Y // 4; a, b = X % 4, Y % 4; m = (i - j) % 4
        if m < 2: i -= m; u, v, L, T = m * 4 + a, b, 8, 4        # a lying brick
        else: j -= m == 2; u, v, L, T = a, (m == 2) * 4 + b, 4, 8                # a standing one
        if u == L - 1 or v == T - 1: return rgb("warmstone1")
        return tone("brick", 1.9 + noise(i % 8, j, 5 + (m > 1)) * 1.7 + (v == 0) * 1.0 + (u == 0) * .5 - (v == T - 2) * .7)
    fill(p, 0, 8, 32, 24, f)
    for x0 in (0, 29): p.rect(x0, 10, 3, 22, "warmstone3" if x0 == 0 else "warmstone4");
    p.rect(29, 10, 1, 22, "warmstone5"); p.rect(2, 10, 1, 22, "warmstone1"); p.rect(3, 12, 1, 20, "brick0")
    for y in (15, 22, 28): p.rect(29, y, 3, 1, "warmstone1"); p.rect(0, y, 3, 1, "warmstone1")
    p.rect(0, 29, 32, 3, "warmstone3"); p.rect(0, 29, 32, 1, "warmstone4")
    p.a = np.roll(p.a, 8, axis=1)     # keep the post in one piece
    cap(p, "warmstone", (5, 21)); return foot(p)
add("Herringbone Panel Wall", herringbone_wall(), "wall", "Walls")

def block_wall():
    p = Pic(32, 32)
    for y0, h, off in ((9, 8, 0), (17, 8, 9), (25, 7, 2)):
        for k in range(2):
            x0 = k * 16 + off; b = 2.9 + noise(k, y0, 6) * .9
            for x in range(16):
                for y in range(h):
                    v = b + (y < 2) * 1 + (x < 1) * .8 - (y >= h - 2) * 1 - (x > 13) * .8
                    if y == h - 1 or x == 15: v = .4
                    elif 3 < x < 12 and 2 <= y < h - 2 and noise(x // 2, y, k + y0) < .2: v -= 1.1      # chisel marks
                    if (x, y) in ((0, 0), (14, 0), (0, h - 2), (14, h - 2)): v = 1.5
                    p.put((x0 + x) % 32, y0 + y, tone("stone", v))
    p.line(13, 18, 15, 20, "stone1"); p.line(15, 20, 14, 23, "stone1"); p.put(16, 20, "stone4")       # a crack
    cap(p, "stone", (4, 20), 0, 8); return foot(p, 11)
add("Great Block Wall", block_wall(), "wall", "Walls")

def river_wall():
    p = Pic(32, 32); p.rect(0, 0, 32, 32, "cave1")
    for y0, row in ((29, ((3, 4.4, 3.4), (12, 4.6, 3.8), (21, 4.4, 3.2), (29, 3.4, 3.8))), (22.5, ((7.5, 4.8, 3.8), (16.5, 4, 3.4), (25, 4.6, 4.2), (32.4, 3, 3))), (15.5, ((3, 4.6, 3.6), (12, 4.4, 4.2), (20, 3.6, 3.2), (27.8, 4, 3.6)))):
        for k, (cx, rx, ry) in enumerate(row):
            for o in (-32, 0, 32): p.ball(cx + o, y0 + (k % 2) * .8, rx, ry, ("stone", "warmstone", "stone", "slate")[(k + int(y0)) % 4], 1, 5)
    for x, y in ((7, 18), (16, 27), (24, 18), (25, 27), (0, 19)): p.put(x, y, "moss3"); p.put(x + 1, y, "moss2")
    for y in range(9):          # top: round stones set in mortar
        p.rect(0, y, 32, 1, "cave3")
    for k, (cx, rx) in enumerate(((3, 4), (11.5, 4.6), (20, 4), (28, 4.2))):
        for o in (-32, 0, 32): p.ball(cx + o, 4 + k % 2 * .6, rx, 3.8, ("warmstone", "stone", "slate", "warmstone")[k], 2, 5)
    p.rect(0, 9, 32, 1, "cave1"); p.rect(0, 10, 32, 1, "cave0"); return foot(p)
add("River Stone Wall", river_wall(), "wall", "Walls")

def sandstone_wall():
    p = Pic(32, 32); fill(p, 0, 8, 32, 24, lambda x, y: tone("sand", 2.9 + (wave(x, y * 2, 4) - .5) * 1.3))
    def carve(x, y, rows):
        for j, r in enumerate(rows):
            for i, ch in enumerate(r):
                if ch == "#": p.put(x + i + 1, y + j + 1, "sand4")
        for j, r in enumerate(rows):
            for i, ch in enumerate(r):
                if ch == "#": p.put(x + i, y + j, "sand0")
    for x in (0, 16): p.rect(x, 14, 1, 15, "sand4"); p.rect(x + 15, 14, 1, 15, "sand0"); p.rect(x + 14, 14, 1, 14, "sand1")
    for x in range(32):         # key pattern band
        p.put(x, 10, "sand4"); p.put(x, 15, "sand1"); p.put(x, 16, "sand4"); p.put(x, 28, "sand0"); p.put(x, 29, "sand4")
        if x % 8 in (0, 1, 2, 3, 4): p.put(x, 11, "sand0")
        if x % 8 in (0, 4): p.put(x, 12, "sand0")
        if x % 8 in (0, 2, 3, 4): p.put(x, 13, "sand0")
        if x % 8 in (0, 6, 7): p.put(x, 14, "sand0")
    carve(3, 18, ["....#....", ".#..#..#.", "...###...", "..#...#..", "###.#.###", "..#...#..", "...###...", ".#..#..#.", "....#...."])
    carve(20, 18, [".####....", "#....#...", "#.##..#..", "#..#..#..", ".##...#.#", ".....#.#.", "#####.#.."])
    carve(20, 26, ["#.##.##.#"])
    p.a = np.roll(p.a, 5, axis=1)
    cap(p, "sand", (12, 28)); return foot(p)
add("Carved Sandstone Wall", sandstone_wall(), "wall", "Walls")

def timber_wall():
    p = Pic(32, 32); fill(p, 0, 8, 32, 24, tbricks("brick", 23, 6, 3, 2.2, 4.4, per=48))
    def beam(x0, y0, x1, y1, t=3):
        p.line(x0, y0, x1, y1, "wood0", t + 2); p.line(x0 + 1, y0, x1 + 1, y1, "wood2", t); p.line(x0 + 1, y0, x1 + 1, y1, "wood4")
    beam(4, 29, 14, 13); beam(28, 29, 18, 13)
    p.rect(13, 12, 6, 18, "wood0"); p.rect(14, 12, 4, 18, "wood2"); p.rect(14, 12, 1, 18, "wood4"); p.rect(17, 12, 1, 18, "wood1")
    p.rect(0, 12, 2, 18, "wood2"); p.rect(30, 12, 2, 18, "wood3"); p.rect(30, 12, 1, 18, "wood4"); p.rect(1, 12, 1, 18, "wood1"); p.rect(2, 12, 1, 18, "wood0"); p.rect(29, 12, 1, 18, "wood0")
    for y in (10, 28): p.rect(0, y, 32, 4, "wood2"); p.rect(0, y, 32, 1, "wood4"); p.rect(0, y + 3, 32, 1, "wood0")
    for x in (15, 31): p.put(x, 12, "bone4"); p.put(x, 30, "bone4")
    for x in range(32):         # top: a wide plank, seen from above
        g = wave(x, 0, 3, 4)
        for y in range(8): p.put(x, y, tone("wood", 4.4 - (y in (3, 4) and g > .5) * 1.2 - (y == 7) * 2 + (y == 0) * .6 - (x == 24) * 2))
        p.put(x, 8, "wood1"); p.put(x, 9, "wood0")
    return foot(p)
add("Timber and Brick Wall", timber_wall(), "wall", "Walls")

def log_wall():
    p = Pic(32, 32)
    prof = (2, 4, 4, 3, 2, 1, 0)
    for r, y0 in enumerate((4, 11, 18, 25)):
        for x in range(32):
            g = wave(x, r * 5, 6 + r, 8); h = wave(x, r, 2 + r, 4)
            for j in range(7): p.put(x, y0 + j, tone("wood", prof[j] + .3 - (j in (2, 4) and h > .62) * 1.1 + (g - .5) * .9))
        for x in range(32):     # moss and clay pressed in the gap
            if wave(x, r, 12, 4) > .55: p.put(x, y0 + 6, "moss2"); p.put(x, y0 + 5, "moss3" if wave(x, r, 15, 4) > .6 else "moss1")
        kx = (5, 24, 9, 28)[r]; p.rect(kx, y0 + 2, 3, 2, "wood1"); p.put(kx + 1, y0 + 2, "wood3")       # knot
    for r, y0 in enumerate((1, 8, 15, 22)):      # the ends of a cross wall show between the logs
        cx = 16.5
        p.oval(cx, y0 + 6.5, 4.6, 4.2, "wood0"); p.oval(cx, y0 + 6.3, 3.8, 3.4, "wood5"); p.oval(cx, y0 + 6.5, 2.7, 2.3, "wood4"); p.oval(cx, y0 + 6.5, 1.6, 1.2, "wood3"); p.put(17, y0 + 7, "wood1")
    for x in range(32):         # the top log from above
        g = wave(x, 3, 33, 4)
        for y in range(5): p.put(x, y, tone("wood", (3.6, 4.9, 4.4, 3.8, 2.6)[y] - (g > .6 and y in (1, 3)) * 1))
        p.put(x, 5, "wood0")
    return foot(p, 6)
add("Log Wall", log_wall(), "wall", "Walls")

def flaked_wall():
    p = Pic(32, 32); b = tbricks("brick", 41, oy=1)
    q = lambda x, y: wave(x, y, 22, 8) * .7 + wave(x, y, 9, 4) * .3 - (y - 20) * .012
    for y in range(8, 32):
        for x in range(32):
            if q(x, y) > .49:
                edge = q((x - 1) % 32, y - 1) <= .49 or q(x, y - 1) <= .49
                low = q((x + 1) % 32, y + 1) <= .49 or q(x, y + 1) <= .49
                p.put(x, y, "plaster5" if edge else "plaster2" if low else tone("plaster", 3.5 + (wave(x, y * 2, 3) - .5) * 1.6))
            else:
                p.put(x, y, lv(b(x, y), -1) if q(x, y - 1) > .49 else b(x, y))
    for a in ((20, 12, 22, 15), (22, 15, 21, 18)): p.line(*a, "plaster1")
    p.rect(0, 30, 32, 2, "warmstone2"); cap(p, "brick", (3, 7, 11, 15, 19, 23, 27, 31), 0, 6)
    p.rect(0, 6, 32, 1, "brick3"); return foot(p, 9)
add("Flaked Plaster Wall", flaked_wall(), "wall", "Walls")

def ivy_wall():
    p = Pic(32, 32); fill(p, 0, 8, 32, 24, tbricks("stone", 8, 8, 6, 2, 3.8, oy=1)); cap(p, "stone", (9, 25)); foot(p)
    L = (9, 13, 17, 23, 21, 15, 10, 7, 12, 18, 25, 26, 20, 14, 10, 8)      # how far each strand hangs down
    mask = {(x, y) for x in range(32) for y in range(3 + int(wave(x, 0, 2, 4) * 5), 5 + L[x // 2]) if not (y > 12 and wave(x, y, 5, 4) < .2)}
    p.darken(lambda x, y: ((x - 2) % 32, y - 2) in mask and y > 9, .62)
    for x, y in mask:
        r = y // 4; u = (x + r * 3) % 5; v = y % 4; n = noise(((x + r * 3) // 5) % 7, r, 4)
        s = 2.6 + n * 1.6 - (y - 4) * .035 - (v == 3) * 1.5 - (u == 4) * 1.6 + (v == 0 and u < 3) * .9
        p.put(x, y, tone("leaf", max(.5, s)))
    for x, y in mask:
        if (x, y + 1) not in mask and y > 10: p.put(x, y, "leaf1")
    for x, y in ((6, 14), (12, 8), (21, 17), (23, 10), (2, 9), (28, 8)): p.grid(x - 1, y - 1, [".w.", "wyw", ".w."], dict(w="bone5", y="gold4"))
    return p
add("Ivy Curtain Wall", ivy_wall(), "wall", "Walls")

def palisade():
    p = Pic(32, 48)
    for k, (h, r) in enumerate(((6, "wood"), (2, "oldwood"), (8, "wood"), (4, "wood"))):
        x0 = k * 8
        for x in range(8):
            t = (x + .5) / 8; v = 3.9 - abs(t - .3) * 3.6 + (.6 if k == 3 else 0)
            tip = h + abs(x - 3.5) * 1.7
            for y in range(int(tip), 46 + (k % 2)):
                g = noise(x + k * 8, y // 6, 3) < .22
                c = tone(r, v - g * .9) if y > tip + 7 - abs(x - 3) else tone(r, 5.4 - (x > 3) * 1.8)          # fresh cut point
                if x == 7: c = rgb(r + "0")
                p.put(x0 + x, y, c)
    for y in (20, 36):          # rope and cross beam
        p.rect(0, y, 32, 4, "wood3"); p.rect(0, y, 32, 1, "wood5"); p.rect(0, y + 3, 32, 1, "wood0"); p.darken(lambda x, yy, y=y: yy in (y + 4, y + 5), .7)
        for k in range(4):
            for j in range(6): p.put(k * 8 + 2 + j % 3, y - 1 + j, "bone4" if j % 2 else "bone2"); p.put(k * 8 + 3 + j % 3, y - 1 + j, "bone3")
    for x in range(32): n = int(wave(x, 0, 8, 4) * 5); p.rect(x, 47 - n, 1, n + 1, "dirt2" if n < 2 else "dirt3"); p.put(x, 47, "dirt1")
    p.outline(); return p
add("Palisade", palisade(), "big", "Walls", solid=["^^", "##", "##"])

# pieces that fit the plain brick wall ----------------------------------------
def brick_run(w, tf, seed=3, l=None, r=None):
    """A piece of brick wall whose top follows tf(x); rows of bricks break off one by one at l(row) and r(row)."""
    p = Pic(w, 32); b = tbricks("brick", seed, per=w)
    for y in range(32):
        row = y // 4; o = 4 if row % 2 else 0
        for x in range(w):
            col = (x + o) // 8; a, e = col * 8 - o, col * 8 - o + 7      # whole bricks stay or fall
            if y < tf(x) or (l and a < l(row)) or (r and e > r(row)): continue
            p.put(x, y, b(x, y))
    return p

def lit_breaks(p):
    """Broken tops catch light, and show the brick inside."""
    for x in range(p.w):
        for y in range(31):
            if p.solid(x, y) and not p.solid(x, y - 1) and y > 8:
                for j, c in enumerate(("brick5", "brick4", "brick4", "brick1")):
                    if p.solid(x, y + j): p.put(x, y + j, c if (x + y) % 8 != 7 else "brick1")

def wall_end_left():
    p = brick_run(32, lambda x: 8 if x > 14 else 8 + (14 - x) * .4, l=lambda row: (99, 99, 12, 13, 9, 9, 3, 0)[row] if row < 7 else -5)
    lit_breaks(p); cap(p, "warmstone", (23,), 0, 7, 15, 32)
    for y in range(10): p.put(14, y, None); p.put(15 + (y in (3, 4, 8)), y, "warmstone2")
    for y in (3, 4, 8): p.a[y, 15] = 0
    p.darken(lambda x, y: x > 14 and 10 <= y <= 11, .7); p.darken(lambda x, y: y >= 29, .78)
    p.rect(1, 28, 5, 3, "brick3"); p.rect(1, 28, 5, 1, "brick5"); p.rect(8, 29, 4, 2, "warmstone4"); p.rect(8, 30, 4, 1, "warmstone2")
    p.grid(17, 23, ["..m.", ".mM.", "mMm.", "mmmm"], dict(m="moss2", M="moss4"))
    return p.outline()
add("Broken Wall, Left End", wall_end_left(), "big", "Walls", foot=2)

def wall_end_right():
    p = brick_run(32, lambda x: 8 if x < 9 else 16 if x < 19 else 20, seed=5, r=lambda row: (99, 99, 12, 12, 20, 27, 22, 27)[row])
    lit_breaks(p); cap(p, "warmstone", (2,), 0, 7, 0, 10); p.rect(9, 1, 1, 8, "warmstone2"); p.a[0:2, 9] = 0; p.a[6:9, 9] = 0
    s = Pic(32, 32); s.poly([(10, 11), (19, 15), (18, 20), (9, 16)], "warmstone2"); s.poly([(10, 10), (20, 14), (19, 17), (9, 13)], "warmstone4"); s.line(10, 10, 19, 14, "warmstone5"); s.outline()
    p.darken(lambda x, y: x < 9 and 10 <= y <= 11, .7); p.stamp(s, 2, 1)     # the cap stone slid down
    p.darken(lambda x, y: y >= 29, .78)
    p.line(5, 13, 8, 17, "brick0"); p.line(8, 17, 6, 22, "brick0"); p.line(6, 22, 9, 27, "brick0")
    p.grid(24, 12, ["..l..", "l.g.l", ".gg.g", "..gg.", "..g.."], dict(l="leaf5", g="leaf3"))
    p.rect(27, 28, 4, 3, "brick3"); p.rect(27, 28, 4, 1, "brick5")
    return p.outline()
add("Broken Wall, Right End", wall_end_right(), "big", "Walls", foot=2)

def collapsed_gap():
    p = Pic(64, 32)
    q = brick_run(64, lambda x: 8 if x < 11 or x > 54 else 14 if x < 18 or x > 49 else 20, seed=8, r=None)
    for y in range(32):
        for x in range(64):
            e = 15 + (y // 4) * 1.2 + (y // 4 % 2) * 4; e2 = 49 - (y // 4) * .5 - (y // 4 % 2) * 4
            if x <= e or x >= e2: c = q.get(x, y); p.a[y, x] = c
    lit_breaks(p); cap(p, "warmstone", (3,), 0, 7, 0, 11); cap(p, "warmstone", (27,), 0, 7, 55, 64)
    p.darken(lambda x, y: (x < 11 or x > 54) and 10 <= y <= 11, .7); p.darken(lambda x, y: y >= 29, .78)
    r = Pic(64, 32)
    for x in range(14, 54):     # low heap of dust and earth under the bricks
        h = 7 * math.sin((x - 14) / 40 * math.pi) + noise(x // 2, 2, 2) * 2
        for y in range(int(29 - h), 30): r.put(x, y, tone("warmstone", 2.6 - (y - 24) * .2 + (noise(x // 2, y // 2, 4) - .5)))
    for x, y, w, c in ((18, 24, 6, "brick"), (26, 20, 7, "brick"), (35, 22, 6, "warmstone"), (43, 24, 6, "brick"), (22, 27, 5, "warmstone"), (30, 25, 7, "brick"), (39, 27, 6, "brick"), (48, 28, 5, "brick"), (14, 28, 5, "brick")):
        r.rect(x, y, w, 4, c + "2"); r.rect(x, y, w, 2, c + "4"); r.rect(x, y, w - 1, 1, c + "5"); r.rect(x, y + 4, w + 1, 1, c + "0"); r.rect(x + w, y + 1, 1, 4, c + "0")
    r.line(27, 18, 24, 16, "leaf3"); r.line(28, 19, 29, 15, "leaf4")
    p.stamp(r, 0, 0); return p.outline()
add("Collapsed Wall", collapsed_gap(), "big", "Walls", solid=["#..#", "#..#"])

def arch_wall():
    p = Pic(64, 64); b = tbricks("brick", 3)
    fill(p, 0, 40, 64, 24, lambda x, y: b(x, y - 32)); cap(p, "warmstone", (7, 23), 32)
    p.darken(lambda x, y: 42 <= y <= 43, .7)
    g = Pic(64, 64); st = slab_fill("warmstone", 10, 6, 5, 2.3, 3.8)
    prof = lambda u: 0 if u < 6 else (u - 6) * .45
    for x in range(10, 54):
        for y in range(int(14 + prof(abs(x + .5 - 32))), 64): g.put(x, y, st(x, y))
    arch_hole(g, 19, 29, 26, 35, "dark0", "warmstone", 4)
    g.rect(29, 22, 6, 8, "warmstone4"); g.rect(29, 22, 6, 1, "warmstone5"); g.rect(34, 23, 1, 7, "warmstone2"); g.rect(30, 24, 3, 3, "gold3"); g.rect(30, 24, 2, 2, "gold5")        # key stone
    # roof slab over the gate
    for x in range(6, 58):
        y = round(6 + prof(abs(x + .5 - 32)) * 1.1)
        for j in range(12): g.put(x, y + j, tone("warmstone", 5 if j == 0 else 4.2 - (x > 32) * .6 - (x % 9 == 0) * 1.6 if j < 7 else 3 - (x > 32) * .5 if j < 9 else 1 if j < 11 else 0))
    g.darken(lambda x, y: y < 22 + prof(abs(x + .5 - 32)) and y > 17 + prof(abs(x + .5 - 32)) * 1.1, .7)
    for y in range(29, 64):     # look through: dark under the arch, open ground below
        for x in range(19, 45):
            if g.get(x, y)[:3] == rgb("dark0"):
                top = 29 + 13 - math.sqrt(max(0, 169 - (x + .5 - 32) ** 2))
                if y < top + 5: g.put(x, y, "warmstone1")
                elif x < 21: g.put(x, y, "warmstone1" if y % 6 else "warmstone0")
                elif x > 42: g.put(x, y, "warmstone2" if y % 6 else "warmstone1")
                elif y < 50 - (x - 24) * .3: g.a[y, x] = (*SHADOW, 120)
                else: g.a[y, x] = 0
    for x in (10, 47): g.rect(x - 1, 58, 8, 6, "warmstone3"); g.rect(x - 1, 58, 8, 1, "warmstone5"); g.rect(x - 1, 63, 8, 1, "warmstone1")
    g.outline(); p.a[:, 20:44] = 0
    p.darken(lambda x, y: 53 <= x < 59 and y > 38, .7); p.stamp(g, 0, 0); p.outline()
    return p
add("Wall with Arch Gate", arch_wall(), "big", "Walls", solid=["^^^^", "^^^^", "#^^#", "#..#"])

def buttress_wall():
    p = Pic(32, 48); f = fieldstones("stone", 17, 32 / 5, 1.8, 3.9, tile=32); fill(p, 0, 8, 32, 24, f); cap(p, "stone", (1, 30)); foot(p, 10, 32)
    g = Pic(32, 48); st = slab_fill("stone", 12, 5, 8, 2.6, 4)
    for y0, y1, l, r, d in ((14, 30, 9, 23, 7), (28, 45, 7, 25, 6)):     # two steps, each with a sloped top
        for y in range(y0, y1):
            for x in range(l, r):
                g.put(x, y, tone("stone", 5 - (y - y0) * .22 - (x > r - 3) * 1.4 - ((x - l) % 7 == 6) * .8) if y < y0 + d else lv(st(x, y), -(x > r - 4)))
        g.rect(l - 1, y0 + d, r - l + 2, 1, "stone5"); g.rect(l - 1, y0 + d + 1, r - l + 2, 1, "stone1")
    g.darken(lambda x, y: y in (22, 23, 35, 36), .75); g.outline()
    p.darken(lambda x, y: 23 < x < 29 and 14 + (x - 23) < y < 32, .66); p.stamp(g, 0, 0)
    for x, y in ((8, 43), (11, 44), (21, 43)): p.grid(x - 1, y - 2, [".m.", "mMm", "mmm"], dict(m="moss2", M="moss4"))
    p.poly_shadow([(25, 32), (31, 36), (31, 47), (9, 47), (7, 44)]); return p
add("Buttressed Wall", buttress_wall(), "big", "Walls", solid=["##", "##", "##"])

def pillar():
    p = Pic(32, 48); st = slab_fill("warmstone", 12, 6, 4, 2.6, 4)
    for y in range(16, 44):
        for x in range(8, 24): p.put(x, y, lv(st(x, y), -(x > 18) - (x > 21) + (x == 8)))
    p.rect(6, 39, 20, 6, "warmstone3"); p.rect(6, 39, 20, 1, "warmstone5"); p.rect(20, 40, 6, 5, "warmstone2"); p.rect(6, 44, 20, 1, "warmstone1")
    p.rect(5, 12, 22, 8, "warmstone4"); p.rect(5, 12, 22, 1, "warmstone5"); p.rect(5, 17, 22, 3, "warmstone2"); p.rect(5, 17, 15, 2, "warmstone3"); p.rect(5, 20, 22, 1, "warmstone0")
    p.poly([(8, 16), (12, 10), (20, 10), (24, 16)], lambda x, y: tone("warmstone", 4.9 - (x > 18) * 1.6 - (y > 14) * .6))
    p.rect(13, 9, 7, 2, "warmstone2"); p.ball(16, 6, 5, 4.8, "warmstone", 1, 5)
    p.darken(lambda x, y: 21 <= y <= 23, .7)
    p.oval(16, 31, 4.5, 4.5, "warmstone1"); p.oval(16.5, 31.5, 3.5, 3.5, "warmstone4"); p.grid(13, 28, ["...ll..", "..lLl..", ".lLld..", ".lldl..", ".dll...", "d......"], dict(l="leaf3", L="leaf5", d="leaf1"))
    p.outline(); p.poly_shadow([(25, 28), (31, 33), (31, 46), (9, 46), (6, 43)]); return p
add("Wall Pillar", pillar(), "big", "Walls", solid=["^^", "##", "##"])

# ---------------------------------------------------------------------------
# Village things
# ---------------------------------------------------------------------------
def well():
    p = Pic(48, 64); cx = 23.5
    cyl(p, cx, 42, 59, 16, 16, slab_fill("stone", 8, 6, 5, 2.4, 4), 6)
    p.oval(cx, 42, 17.5, 7, "stone4"); p.oval(cx, 41.6, 17, 6.4, "stone5"); p.oval(cx, 42.4, 12.5, 4.6, "stone1")
    for k in range(9): a = k * .7 + .2; p.line(cx + 12.5 * math.cos(a), 42 + 4.6 * math.sin(a), cx + 16.5 * math.cos(a), 42 + 6.6 * math.sin(a), "stone3")
    p.oval(cx, 43, 11.5, 3.8, "dark0"); p.oval(cx, 44, 8, 1.9, "water1"); p.rect(18, 44, 4, 1, "water3")
    p.darken(lambda x, y: 48 < y < 51 and p.get(x, y)[:3] not in (rgb("stone5"), rgb("stone4")), .8)
    for x in (7, 36): p.rect(x, 18, 4, 27, "wood3"); p.rect(x, 18, 1, 27, "wood4"); p.rect(x + 3, 18, 1, 27, "wood1")
    p.rect(9, 24, 30, 3, "wood3"); p.rect(9, 24, 30, 1, "wood4"); p.rect(9, 26, 30, 1, "wood1"); p.rect(19, 23, 9, 5, "bone3")
    for x in range(19, 28, 2): p.rect(x, 23, 1, 5, "bone1")
    p.rect(40, 24, 3, 2, "iron3"); p.rect(42, 24, 2, 6, "iron3"); p.rect(42, 29, 4, 2, "wood4")      # crank
    p.rect(24, 28, 1, 5, "bone4"); p.tube(20, 34, 8, 8, "wood", 1, 4, 1); p.rect(20, 36, 8, 1, "iron3"); p.line(20, 34, 23, 32, "iron4"); p.line(27, 34, 25, 32, "iron2"); p.oval(24, 34.5, 4, 1.5, "wood1"); p.rect(22, 34, 4, 1, "water4")
    p.darken(lambda x, y: 20 <= y < 25, .68)
    slope(p, 8, 39, 2, 45, 5, 19, shakes("roofred", 5, 19, 4, 1.6, 4.4, 6), "roofred", dark=6)
    p.outline(); p.ground_shadow(28, 57, 19, 6); return p
add("Roofed Well", well(), "big", "Village", solid=["^^^", "^^^", "###", "###"])

def stall():
    p = Pic(64, 64)
    for x in (6, 54): p.rect(x, 14, 3, 46, "wood3"); p.rect(x + 2, 14, 1, 46, "wood1")
    fill(p, 9, 26, 45, 14, lambda x, y: tone("dark", 1.2 + (y > 36)))
    # counter: top with goods in slanted boxes, front cloth in folds
    p.rect(4, 38, 56, 8, "wood4"); p.rect(4, 38, 56, 1, "wood5"); p.rect(4, 45, 56, 2, "wood1")
    for x0, r, r2 in ((6, "red", "red"), (20, "gold", "straw"), (34, "leaf", "leaf"), (48, "autumn", "autumn")):
        w = 12 if x0 < 48 else 10
        p.rect(x0, 33, w, 11, "wood1"); p.rect(x0, 43, w, 2, "wood3")
        for j in range(3):
            for i in range(0, w - 2, 4): X, Y = x0 + 1 + i + (j % 2), 33 + j * 3; p.rect(X, Y, 3, 3, r + "2"); p.rect(X, Y, 2, 2, r2 + "4"); p.put(X, Y, r + "5")
    for x in range(5, 59):
        f = (x // 3) % 3
        for y in range(47, 59 - (x % 9 == 4)): p.put(x, y, tone("blue", 3.4 - f * .8 - (y > 56) * .7))
        if x % 2: p.put(x, 57, "gold4")
    p.darken(lambda x, y: 47 <= y < 50, .72)
    # scales and a hanging string of garlic
    p.rect(44, 25, 1, 8, "iron3"); p.rect(40, 25, 9, 1, "iron4"); p.rect(39, 29, 4, 1, "gold4"); p.rect(46, 29, 4, 1, "gold4"); p.put(40, 27, "iron3"); p.put(48, 27, "iron3")
    for y in (25, 28, 31): p.ball(14, y, 2, 2, "bone", 2, 5); p.ball(20, y - 1, 2, 2, "red", 2, 5)
    # cloth roof sagging between the poles
    for x in range(1, 63):
        s = (x - 1) / 62; k = int(s * 8); e = s * 8 % 1; sag = 3 * math.sin(math.pi * s)
        lx = 5 + (x - 1) * 54 / 62
        for y in range(int(5 + sag), 25):
            t = (y - 5 - sag) / 17; l, r = 6 - 5 * t, 57 + 5 * t
            if not l <= x <= r: continue
            q = (x - l) / (r - l) * 8; k = int(q); e = q % 1
            if y >= 22 and abs(e - .5) > (.45, .34, .2)[y - 22]: continue
            p.put(x, y, tone("green" if k % 2 else "bone", (4.5 if t < .25 else 3.8 if t < .7 else 2.6) + (0 if k % 2 else .6) - (e > .8) * .8 - (x > 50) * .7))
    p.darken(lambda x, y: 25 <= y < 28 and 9 <= x < 54, .7)
    for x in (6, 54): p.ball(x + 1.5, 6, 2.4, 2.4, "gold", 2, 5)
    p.outline(); p.poly_shadow([(58, 40), (63, 45), (63, 62), (9, 62), (5, 58), (58, 58)]); return p
add("Market Stall", stall(), "big", "Village", solid=["^^^^", "^^^^", "####", "####"])

def wood_bridge():
    p = Pic(80, 64); up = lambda x: round(4 * math.sin(math.pi * (x + .5) / 80))
    for x in range(80):
        u = up(x); b = x // 5; k = x % 5; n = noise(b, 1, 3)
        for y in range(15, 52):
            p.put(x, y - u, tone("wood", 0.4 if k == 4 else 3 + n * 1.5 + (k == 0) * .7 - (noise(x, y // 5, 4) < .2) * .9 - (y < 22) * .9))
        if k == 2: p.put(x, 25 - u, "iron1"); p.put(x, 43 - u, "iron1")
        for y in range(52, 57): p.put(x, y - u, tone("wood", (3.8, 2.6, 2.2, 1.6, .6)[y - 52]))         # side beam
    p.rect(50, 28, 4, 8, "wood0"); p.rect(50, 30, 4, 5, "water1"); p.rect(50, 34, 4, 1, "wood4")          # a hole where a board broke
    for x in (4, 40, 74):       # piles under it
        p.rect(x, 56 - up(x), 4, 7 + up(x), "wood2"); p.rect(x, 56 - up(x), 1, 7 + up(x), "wood3"); p.rect(x, 61, 4, 2, "moss1")
    for y0, d in ((9, 0), (46, 1)):      # rails: the far one first
        for x in range(80):
            for j, v in enumerate((4.9, 3.6, 1.4)): p.put(x, y0 + j - up(x), tone("wood", v));
            for j, v in enumerate((3.8, 1.2)): p.put(x, y0 + 6 + j - up(x), tone("wood", v))
        for x in (2, 21, 40, 58, 74):
            p.rect(x, y0 - 2 - up(x), 4, 14, "wood3"); p.rect(x, y0 - 2 - up(x), 1, 14, "wood4"); p.rect(x + 3, y0 - 1 - up(x), 1, 13, "wood1"); p.rect(x, y0 - 2 - up(x), 4, 1, "wood5"); p.rect(x, y0 + 5 - up(x), 4, 1, "bone3")
    p.outline(); return p
add("Wooden Bridge", wood_bridge(), "big", "Village", solid=["#####", ".....", ".....", "#####"])

def stone_bridge():
    p = Pic(96, 64); up = lambda x: round(6 * math.sin(math.pi * (x + .5) / 96))
    cob = fieldstones("warmstone", 6, 5.4, 2.4, 4.2, gap=1); st = slab_fill("stone", 10, 5, 7, 2.2, 3.6)
    def par(y0, h):             # a parapet: light top, front below
        for x in range(96):
            u = up(x)
            for j in range(4): p.put(x, y0 - u + j, tone("stone", (5 if j == 0 else 4.2) - (x % 12 == 11) * 2))
            for j in range(4, 4 + h): p.put(x, y0 - u + j, "stone0" if j == 4 else st(x, y0 + j))
    for x in range(96):
        for y in range(16, 40): p.put(x, y - up(x), lv(cob(x, y), -1 if y < 25 else 0))
    par(11, 7)
    par(37, 22)
    for x in range(96):         # string course that follows the curve
        p.put(x, 46 - up(x), "stone4"); p.put(x, 47 - up(x), "stone1")
    for cx, r, y0 in ((30, 12, 53), (66, 12, 53)):       # two round arches with wedge stones
        for y in range(y0 - r - 4, 64):
            for x in range(cx - r - 4, cx + r + 5):
                dx, dy = x + .5 - cx, y + .5 - y0; d = math.hypot(dx, min(0, dy))
                if d < r: p.put(x, y, tone("stone", 0) if y < y0 + 1 or dx < -r + 3 else tone("water", .9 + (y > 56 and (x + y * 3) % 9 < 4)))
                elif d < r + 3.6 and dy < 2: k = int((math.atan2(dy, dx) + 4) * 4.4); p.put(x, y, tone("stone", 3.2 + noise(k, cx, 2) * 1.5 - (dx > 4) * .8) if ((math.atan2(dy, dx) + 4) * 4.4) % 1 > .14 else "stone1")
    for x0 in (44, ):           # cutwater between the arches
        p.poly([(x0 - 2, 62), (x0 - 2, 46), (x0 + 4, 41), (x0 + 4, 63)], "stone4"); p.poly([(x0 + 4, 41), (x0 + 10, 46), (x0 + 10, 62), (x0 + 4, 63)], "stone2")
        for y in (50, 56): p.line(x0 - 2, y, x0 + 3, y + 2, "stone2"); p.line(x0 + 4, y + 2, x0 + 9, y, "stone1")
    for x in range(96):         # water line and moss
        n = int(wave(x, 0, 4, 8, 96) * 5)
        for y in range(59 - n, 62):
            if p.get(x, y)[:3] in RAMPS["stone"] and not (17 < x < 43 or 53 < x < 79): p.put(x, y, tone("moss", 3 - (y - 55) * .35))
    for x in (0, 84):           # end posts
        fill(p, x, 40, 12, 22, st); p.rect(x, 32, 12, 8, "stone4"); p.rect(x, 32, 12, 1, "stone5"); p.rect(x, 40, 12, 2, "stone1"); p.rect(x + 11, 41, 1, 21, "stone1"); p.rect(x + 3, 34, 6, 3, "stone5")
    p.outline(); return p
add("Stone Arch Bridge", stone_bridge(), "big", "Village", solid=["######", "......", "^^^^^^", "######"])

def rail(p, x0, y0, x1, y1, r="wood"):
    for x in range(x0, x1):
        y = round(y0 + (y1 - y0) * (x - x0) / max(1, x1 - x0))
        for j, v in enumerate((4.6, 3.3, 1.4)): p.put(x, y + j, tone(r, v - (noise(x // 4, y0, 4) < .25) * .8))
def post(p, x, y, h, r="wood"):
    p.rect(x, y, 4, h, r + "3"); p.rect(x, y, 1, h, r + "4"); p.rect(x + 3, y, 1, h, r + "1"); p.rect(x, y, 4, 2, r + "5"); p.put(x + 1, y + 5, r + "1")

def rail_fence():
    p = Pic(32, 32); rail(p, 0, 14, 32, 14); rail(p, 0, 21, 32, 21)
    for x, y in ((6, 10), (22, 11)): post(p, x, y, 18 - (y - 10))
    for x in (4, 11, 20, 27): p.grid(x - 1, 26, ["g.", "Gg"], dict(g="leaf4", G="leaf3"))
    p.outline(); p.poly_shadow([(0, 28), (32, 28), (32, 31), (0, 31)]); return p
add("Rail Fence", rail_fence(), "big", "Village", solid=["^^", "##"])

def picket_fence():
    p = Pic(32, 32)
    for y in (16, 23): p.rect(0, y, 32, 3, "plaster2"); p.rect(0, y, 32, 1, "plaster3"); p.rect(0, y + 2, 32, 1, "plaster1")
    for k in range(4):
        x, h = k * 8 + 1, (0, 1, 0, -1)[k]
        for i, t in enumerate((3, 1, 0, 1, 3)): p.rect(x + i, 9 + h + t, 1, 20 - h - t, ("plaster5", "plaster5", "plaster4", "plaster4", "plaster2")[i])
        p.put(x + 2, 17, "iron2"); p.put(x + 2, 24, "iron2")
    p.outline(); p.poly_shadow([(0, 28), (32, 28), (32, 31), (0, 31)])
    for x, c in ((6, "red"), (22, "gold")): p.rect(x, 26, 1, 4, "leaf3"); p.put(x + 1, 28, "leaf4"); p.grid(x - 1, 23, [".a.", "aba", ".a."], dict(a=c + "4", b="gold5"))
    return p
add("Picket Fence", picket_fence(), "big", "Village", solid=["^^", "##"])

def wattle_fence():
    p = Pic(32, 32)
    for y in range(13, 28):     # woven twigs: over one stake, under the next
        r = (y - 13) // 3; v = (y - 13) % 3
        for x in range(32):
            k = (x // 8 + r) % 2; b = math.sin(math.pi * ((x % 8) + .5) / 8)
            p.put(x, y, tone("oldwood" if r % 3 == 1 else "wood", (.6 if v == 2 else (3.3 if v == 0 else 2.5) + b * 1.1) if k else (0.4 if v == 2 else 1.4 + (v == 0) * .8)))
    for k in range(4):
        x = k * 8 + 3; h = (8, 10, 7, 9)[k]; p.rect(x, h, 3, 6, "wood3"); p.rect(x + 2, h, 1, 6, "wood1"); p.rect(x, h, 2, 1, "wood5")
        for r in range(5):
            if (k + r) % 2 == 0: p.rect(x, 13 + r * 3, 3, 3, "wood3"); p.rect(x, 13 + r * 3, 1, 3, "wood4"); p.rect(x + 2, 13 + r * 3, 1, 3, "wood1")
    for x, y in ((13, 11), (29, 12)): p.line(x, y + 2, x + 3, y - 2, "wood4")
    p.outline(); p.poly_shadow([(0, 28), (32, 28), (32, 31), (0, 31)]); return p
add("Wattle Fence", wattle_fence(), "big", "Village", solid=["^^", "##"])

def gate():
    p = Pic(64, 48)
    for x in (4, 46):
        p.rect(x, 12, 7, 30, "wood3"); p.rect(x, 12, 2, 30, "wood4"); p.rect(x + 5, 12, 2, 30, "wood1"); p.rect(x - 1, 9, 9, 4, "wood4"); p.rect(x - 1, 9, 9, 1, "wood5"); p.rect(x - 1, 12, 9, 1, "wood0")
        p.rect(x - 1, 38, 9, 5, "stone3"); p.rect(x - 1, 38, 9, 1, "stone4"); p.rect(x + 5, 39, 3, 4, "stone2")
    p.rect(0, 22, 4, 3, "wood3"); p.rect(0, 30, 4, 3, "wood3"); p.rect(0, 22, 4, 1, "wood4"); p.rect(0, 30, 4, 1, "wood4"); p.rect(0, 24, 4, 1, "wood1"); p.rect(0, 32, 4, 1, "wood1")
    for y in (22, 30): p.rect(53, y, 11, 3, "wood3"); p.rect(53, y, 11, 1, "wood4"); p.rect(53, y + 2, 11, 1, "wood1")
    # the leaf swings towards us: boards get taller the nearer they are
    g = Pic(64, 48)
    for k in range(5):
        x = 12 + k * 3; y = 16 + k * 2
        g.rect(x, y, 3, 22 + k, "wood3" if k % 2 else "wood4"); g.rect(x + 2, y, 1, 22 + k, "wood1"); g.rect(x, y, 2, 1, "wood5")
    for y in (20, 31): g.line(12, y, 26, y + 9, "wood2", 3); g.line(12, y, 26, y + 9, "wood5")
    g.rect(24, 34, 2, 2, "iron4"); g.outline(); p.stamp(g, 0, 0)
    p.rect(11, 19, 3, 2, "iron2"); p.rect(11, 31, 3, 2, "iron2"); p.rect(43, 24, 3, 3, "iron3"); p.put(43, 25, "iron1")
    p.outline(); p.poly_shadow([(12, 40), (28, 46), (34, 46), (20, 38)]); p.ground_shadow(52, 43, 7, 3); p.ground_shadow(10, 43, 7, 3); return p
add("Open Garden Gate", gate(), "big", "Village", solid=["^^^^", "#..#", "#..#"])

def lamp(k):
    p = Pic(32, 64); gl = (4, 5, 4)[k]
    p.tube(14, 22, 4, 34, "iron", 0, 3); p.rect(13, 32, 6, 2, "iron3"); p.rect(13, 33, 6, 1, "iron1"); p.rect(12, 50, 8, 2, "iron3"); p.rect(12, 51, 8, 1, "iron1")
    p.poly([(12, 52), (20, 52), (23, 60), (9, 60)], lambda x, y: tone("iron", 3 - (x - 9) / 5)); p.rect(8, 58, 16, 3, "stone3"); p.rect(8, 58, 16, 1, "stone4"); p.rect(8, 60, 16, 1, "stone1")
    for s in (-1, 1): p.line(16 + s * 2, 28, 16 + s * 6, 24, "iron3"); p.put(16 + s * 6, 25, "iron2"); p.put(16 + s * 5, 26, "iron2")
    p.poly([(10, 8), (22, 8), (20, 22), (12, 22)], lambda x, y: tone("gold", gl - abs(x - 15.5) * .28 + (y > 11) * .6 - (y > 18)))
    p.grid(14, 12, [(".w..", "ww..", "www.", ".ww."), ("..w.", ".ww.", "wwww", ".ww."), (".w..", ".ww.", ".www", ".ww.")][k], dict(w="lava5"))
    for a in ((10, 8, 12, 22), (21, 8, 19, 22), (15, 8, 15, 11)): p.line(*a, "iron1")
    p.rect(11, 22, 10, 2, "iron3"); p.rect(11, 23, 10, 1, "iron1")
    p.poly([(8, 8), (13, 3), (19, 3), (24, 8)], lambda x, y: tone("iron", 4.2 - (x - 8) / 5)); p.rect(15, 1, 2, 3, "iron4"); p.rect(8, 8, 16, 1, "iron1")
    p.outline(); p.ground_shadow(20, 60, 10, 3)
    halo = Pic(32, 64)
    for y in range(40):
        for x in range(32):
            d = math.hypot(x + .5 - 16, y + .5 - 15)
            if d < (13.5, 15, 14.2)[k]: halo.a[y, x] = (*rgb("gold5"), 64 if d < 10 else 36)
    p.behind(halo); return p
add("Street Lamp", [lamp(k) for k in range(3)], "big", "Village", fps=5, solid=["^^", "^^", "^^", "##"])

def notice_board():
    p = Pic(48, 48)
    for x in (7, 37): p.rect(x, 12, 4, 31, "wood3"); p.rect(x, 12, 1, 31, "wood4"); p.rect(x + 3, 12, 1, 31, "wood1")
    fill(p, 9, 14, 30, 20, planks("wood", 5, 40, 3, False, 2.2, 3.4)); p.rect(9, 33, 30, 2, "wood4"); p.rect(9, 34, 30, 1, "wood1")
    for x, y, w, h, c in ((11, 16, 8, 10, "bone"), (21, 15, 7, 8, "plaster"), (30, 17, 7, 11, "bone"), (20, 25, 9, 7, "straw")):
        p.rect(x + 1, y + 1, w, h, "wood0"); p.rect(x, y, w, h, c + "4"); p.rect(x, y, w, 1, c + "5"); p.rect(x + w - 2, y + h - 2, 2, 2, c + "2"); p.put(x + w // 2, y, "red3"); p.put(x + w // 2, y + 1, "red1")
        for j in range(3, h - 2, 2): p.rect(x + 1, y + j, w - 2 - (j % 4 == 1) * 2, 1, c + "2")
    p.rect(32, 20, 3, 3, "red3"); p.put(32, 20, "red4"); p.rect(13, 23, 3, 2, "red3")
    p.darken(lambda x, y: 14 <= y < 17 and 9 <= x < 39, .7)
    for y in range(3, 14):      # little roof with two sides
        for x in range(2, 46):
            d = abs(x + .5 - 24) * .36; y0 = 3 + d
            if y0 <= y < y0 + 6: v = int(y - y0); p.put(x, y, tone("roofred", (5, 4, 2.6, 4, 1.6, 0.4)[v] - (x > 24) * 1 - ((x + (v > 2) * 3) % 6 == 5) * 1.2))
    for x, y in ((6, 42), (36, 42)): p.ball(x + 3, y, 4, 2.6, "stone", 1, 5)
    p.outline(); p.poly_shadow([(9, 43), (41, 43), (46, 46), (13, 46)]); return p
add("Notice Board", notice_board(), "big", "Village", solid=["^^^", "^^^", "###"])

def hand_cart():
    p = Pic(64, 48)
    p.line(43, 22, 60, 30, "wood4", 2); p.line(43, 24, 60, 32, "wood1"); p.rect(59, 28, 3, 6, "wood3"); p.rect(59, 28, 3, 1, "wood5"); p.rect(50, 28, 2, 13, "wood2")
    # load: sacks, cabbages and a rolled rug
    p.ball(15, 15, 7, 7, "straw", 1, 5, 2); p.rect(13, 8, 4, 2, "straw2"); p.ball(26, 13, 7, 8, "bone", 1, 4, 5); p.rect(24, 5, 4, 2, "bone2"); p.put(23, 4, "bone4"); p.put(28, 4, "bone4")
    p.ball(36, 17, 5, 5, "leaf", 2, 5, 3); p.line(34, 15, 37, 19, "leaf5"); p.ball(20, 19, 4.6, 4.4, "leaf", 2, 5, 4)
    p.poly([(4, 18), (44, 18), (42, 31), (8, 31)], lambda x, y: tone("wood", (4.4 if (y - 18) % 5 == 0 else .6 if (y - 18) % 5 == 4 else 3.1 - (noise(x // 5, y // 5, 2) < .3))))
    for x in (4, 22, 40): p.rect(x, 16, 3, 15, "wood2"); p.rect(x, 16, 1, 15, "wood4"); p.rect(x, 16, 3, 1, "wood5")
    p.rect(8, 31, 34, 3, "wood1"); p.darken(lambda x, y: 29 <= y < 31 and x < 44, .8)
    q = Pic(64, 48); cx, cy = 25, 34      # spoked wheel
    q.oval(cx, cy, 10.5, 10.5, lambda x, y: tone("wood", 3.6 - (x - cx + y - cy) / 10)); q.oval(cx, cy, 10.5, 10.5, lambda x, y: "iron3" if math.hypot(x + .5 - cx, y + .5 - cy) > 9.3 else q.get(x, y)[:3])
    for y in range(26, 43):
        for x in range(16, 34):
            if math.hypot(x + .5 - cx, y + .5 - cy) < 6.9: q.a[y, x] = 0
    for k in range(4): a = k * math.pi / 4 + .2; q.line(cx - 7 * math.cos(a), cy - 7 * math.sin(a), cx + 7 * math.cos(a) - 1, cy + 7 * math.sin(a) - 1, "wood4" if k % 2 else "wood3", 2)
    q.ball(cx, cy, 3, 3, "iron", 1, 5); q.outline(); p.stamp(q, 0, 0)
    p.outline(); p.ground_shadow(33, 43, 26, 4); return p
add("Hand Cart", hand_cart(), "big", "Village", solid=["^^^^", "###^", "####"])

def laundry(k):
    p = Pic(80, 48)
    for x in (5, 71): p.rect(x, 8, 3, 35, "wood3"); p.rect(x, 8, 1, 35, "wood4"); p.rect(x + 2, 8, 1, 35, "wood1"); p.rect(x - 2, 9, 7, 2, "wood4"); p.rect(x - 2, 10, 7, 1, "wood1")
    ly = lambda x: 10 + 4 * math.sin(math.pi * (x - 6) / 66)
    sh = (0, 2, 1)[k]
    def cloth(x0, w, h, c, hem=None, shape=None):
        for i in range(w):
            for j in range(h + (noise(i // 3, x0, k) > .6)):
                if shape and not shape(i, j): continue
                f = math.sin((i + j * .25) * .9 + k * 1.6); dx = round((j / 12) ** 1.5 * sh)
                p.put(x0 + i + dx, int(ly(x0 + i)) + 1 + j, tone(c, (hem if hem and j in (h - 4, h - 3) else 3.7) + f * .85 - (j > h - 2) * .7 + (j < 2) * .4))
        for i in (1, w - 2): p.rect(x0 + i, int(ly(x0 + i)) - 1, 1, 4, "wood5"); p.put(x0 + i, int(ly(x0 + i)) + 2, "wood2")
    for x in range(8, 72): p.put(x, int(ly(x)), "bone4");
    cloth(11, 16, 24, "bone"); cloth(30, 15, 15, "red", 5, lambda i, j: j < 6 or 3 <= i < 12)            # sheet, shirt
    cloth(47, 5, 12, "gold", 2); cloth(55, 13, 18, "blue", 5, lambda i, j: j < 7 or i not in (6,) and abs(i - 6) > (j - 7) * .12)          # sock, trousers
    b = Pic(80, 48); b.oval(39, 37, 9, 3, "bone4"); b.oval(37, 36, 5, 2.6, "bone5"); b.oval(43, 36, 4, 2, "pink3")      # basket
    for y in range(37, 44):
        for x in range(30, 48):
            if abs(x + .5 - 39) < 9 - (y - 37) * .35: b.put(x, y, tone("straw", (3.6 if (x // 2 + y // 2) % 2 else 2.2) - (x > 42) * .9))
    b.rect(30, 37, 18, 1, "straw4"); b.outline(); p.stamp(b, 0, 0)
    p.outline(); p.ground_shadow(9, 43, 6, 2.4); p.ground_shadow(75, 43, 5, 2.4); p.ground_shadow(42, 43, 12, 3)
    p.poly_shadow([(18, 43), (30, 43), (36, 46), (22, 46)], 60); p.poly_shadow([(56, 43), (68, 43), (70, 46), (58, 46)], 60); return p
add("Laundry Line", [laundry(k) for k in range(3)], "big", "Village", fps=3, solid=["^^^^^", "^^^^^", "#.#.#"])

def dovecote():
    p = Pic(48, 80); cx = 23.5
    p.tube(20, 44, 8, 29, "wood", 1, 4)
    for s in (-1, 1): p.line(23 + s * 4, 56, 23 + s * 12, 46, "wood3" if s < 0 else "wood2", 2)
    p.ball(18, 73, 4, 3, "stone", 1, 5); p.ball(30, 73, 4.6, 3, "stone", 1, 4); p.ball(24, 75, 4, 2.8, "stone", 2, 5)
    # eight-sided box: three faces, left lit, right dark
    for x0, w, d in ((8, 8, 1), (16, 15, 0), (31, 8, -2)):
        for x in range(x0, x0 + w):
            lift = 0 if w == 15 else ((15 - x) if x < 16 else (x - 31)) // 3
            for y in range(24 - lift, 46 - lift): p.put(x, y, lv(tone("plaster", 3.7 if (x - x0) % 4 else 2.8), d))
            p.put(x, 35 - lift, lv("wood4", min(0, d))); p.put(x, 36 - lift, "wood1"); p.put(x, 46 - lift, lv("wood4", min(0, d))); p.put(x, 47 - lift, "wood2"); p.put(x, 48 - lift, "wood0")
    for x, y in ((18, 28), (25, 28), (18, 39), (25, 39), (10, 26), (10, 37), (34, 26), (34, 37)):
        w = 4 if 15 < x < 31 else 3
        p.rect(x, y + 1, w, 6, "dark0"); p.rect(x + 1, y, w - 2, 1, "dark0"); p.rect(x - 1, y + 7, w + 2, 1, "wood5")
    p.darken(lambda x, y: 24 <= y < 29 and x > 7, .68)
    cone(p, cx, 6, 24, 20, 5, shingles("teal", 6, 30, 4, 5, 6), .85, .6)
    p.rect(23, 1, 2, 6, "gold3"); p.ball(24, 3, 2, 2, "gold", 2, 5); p.outline()
    dv = dict(w="snow5", s="snow3", d="snow2", b="gold3", e="ink", o="snow0")
    p.grid(9, 12, [".oo.....", "owwo....", "bewwooo.", "owwwwsso", ".owwssdo", "..oooddo", "...b.oo."], dv)       # doves
    p.grid(35, 40, ["....oo.", "...owwo", "ooowweb", "osswwwo", "odsswo.", ".oooo.."], dv)
    p.ground_shadow(28, 74, 14, 4); return p
add("Dovecote", dovecote(), "big", "Village", solid=["^^^", "^^^", "^^^", "^^^", "^#^"])

def stone_steps():
    p = Pic(48, 48)
    for i in range(6):          # every step: light tread, darker riser; worn in the middle
        y = 3 + i * 7
        for x in range(8, 40):
            j = (x + i * 5) % 13 == 0
            for k in range(7): p.put(x, y + k, tone("stone", (5 if k == 3 else 4.2 - (noise(x // 4, i, 2) < .25) * .9) if k < 4 else 1 if j or k == 6 else 2.4))
            if 16 < x < 31: p.put(x, y + 4, "stone4")
    for x0, d in ((1, 0), (39, -1)):     # side walls that come down with the steps
        for y in range(1, 46):
            for x in range(x0, x0 + 8):
                st = y // 15; top = y % 15
                p.put(x, y, lv(tone("warmstone", 5 if top == 0 else 4.2 if top < 9 else 1 if top == 9 else 2.7), d - (x == x0 + 7)))
    p.darken(lambda x, y: 9 <= x < 13 and y < 45, .72)
    for x, y in ((14, 8), (33, 22), (30, 43), (18, 36)): p.grid(x, y, [".g.", "gGg"], dict(g="moss2", G="moss4"))
    p.outline(); return p
add("Stone Steps", stone_steps(), "big", "Village", solid=["#.#", "#.#", "#.#"])

def signpost():
    p = Pic(32, 48); p.tube(14, 5, 4, 37, "wood", 1, 4); p.rect(14, 4, 4, 1, "wood5")
    for y, d, c in ((9, 1, "wood"), (17, -1, "oldwood"), (25, 1, "wood")):
        for j in range(6):
            n = round(3 - abs(j - 2.5))
            l, r = (8, 27 + n) if d > 0 else (5 - n, 24)
            for x in range(l, r): p.put(x, y + j, tone(c, 5 if j == 0 else 1.4 if j == 5 else 3.6 - (noise(x // 3, y + j, 2) < .3)))
        for x in range(10, 22, 3): p.rect(x, y + 2 + (x % 2), 2, 1, c + "1")
        p.put(16, y + 1, "iron4")
    for x, y, r in ((11, 42, 3.6), (20, 42, 4), (16, 43, 3.4)): p.ball(x, y, r, 2.6, "stone", 1, 5)
    p.grid(22, 38, [".p..", "pyp.", ".g.g", ".gg."], dict(p="pink4", y="gold5", g="leaf3"))
    p.outline(); p.ground_shadow(19, 43, 11, 3); return p
add("Crossroads Sign", signpost(), "big", "Village", solid=["^^", "^^", "##"])
