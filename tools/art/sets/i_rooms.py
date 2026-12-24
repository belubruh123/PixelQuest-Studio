"""Rooms seen from inside: wall parts and furniture."""
import kit
from kit import *

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------
def lv(c, d):
    """The same material, d steps lighter or darker."""
    c = rgb(c); r = kit._OWNER.get(c)
    return c if r is None else RAMPS[r][max(0, min(5, RAMPS[r].index(c) + int(d)))]
def fill(p, x, y, w, h, f):
    for yy in range(y, y + h):
        for xx in range(x, x + w): p.put(xx, yy, f(xx, yy))
def shift(p, test, d):
    """Lighter or darker by whole steps where test(x, y)."""
    for y in range(p.h):
        for x in range(p.w):
            if p.solid(x, y) and test(x, y): p.put(x, y, lv(p.get(x, y), d))
def panel(p, x, y, w, h, r, v=3):
    """A board or block front: lit top and left, dark right and bottom."""
    p.rect(x, y, w, h, tone(r, v)); p.rect(x, y, 1, h, tone(r, v + 1)); p.rect(x + w - 1, y, 1, h, tone(r, v - 1))
    p.rect(x, y, w, 1, tone(r, v + 1)); p.rect(x, y + h - 1, w, 1, tone(r, v - 2))
def sunk(p, x, y, w, h, r, v=2):
    """A field set back into the front."""
    p.rect(x, y, w, h, tone(r, v)); p.rect(x, y, w, 1, tone(r, v - 2)); p.rect(x, y, 1, h, tone(r, v - 1)); p.rect(x, y + h - 1, w, 1, tone(r, v + 1))
def slab(p, x, y, w, d, t, r="wood", v=4):
    """A table top: d pixels of top (lit, with long grain), a bright front edge, t pixels of front."""
    for yy in range(d):
        for xx in range(w): p.put(x + xx, y + yy, tone(r, v - (noise((x + xx) // 5, yy, y + w) < .22) - (yy % 4 == 3) * .6 + (yy == 0 and xx < w * .6)))
    p.rect(x, y + d - 1, w, 1, tone(r, v + 1)); p.rect(x, y + d, w, t, tone(r, v - 1.5)); p.rect(x, y + d + t - 1, w, 1, tone(r, 1))
def sh(p, x0, x1, yb, d=3):
    """The soft shadow of a box that stands on the floor."""
    return p.poly_shadow([(x0 + 2, yb - 3), (x1, yb - 8), (x1 + d, yb - 5), (x1 + d, yb + 2), (x0 + d, yb + 2)])
def halo(p, cx, cy, r, c="gold5", a=56):
    q = Pic(p.w, p.h)
    for y in range(p.h):
        for x in range(p.w):
            d = math.hypot(x + .5 - cx, y + .5 - cy)
            if d < r: q.a[y, x] = (*rgb(c), a if d < r * .68 else a * 5 // 9)
    p.behind(q)
def flame(p, cx, by, w, h, k, r="lava"):
    """Fire in picture k of 3: a hot core, a swaying tip."""
    for j in range(h + 1):
        t = j / h; half = w / 2 * min(1, .72 + t * 1.2) * max(0, 1 - t ** 1.6) + .3
        off = math.sin(t * 3.4 + k * 2.1) * t * w * .24
        for x in range(int(cx - w), int(cx + w) + 1):
            d = abs(x + .5 - cx - off) / half
            if d <= 1: p.put(x, by - j, tone(r, 5.6 - d * 2.1 - t * 1.7))
def candle(p, x, y, h, k=0, r="bone"):
    p.rect(x, y, 2, h, r + "4"); p.rect(x + 1, y + 1, 1, h - 1, r + "2")
    p.put(x + (k == 1), y - 1, "lava3"); p.put(x + (k == 1), y - 2, "lava5"); p.put(x + (k != 2), y - 2 - (k == 2), "lava4"); p.put(x + 1 - (k == 1), y - 1, "lava4")
def books(p, x, y, w, h, seed):
    i = x; n = 0
    while i < x + w:
        r = noise(n, seed, 3); bw = min(x + w - i, 2 + (r > .45)); bh = h - int(noise(n, seed, 4) * 3.4)
        c = ("red", "blue", "green", "gold", "purple", "wood", "teal", "brick")[int(noise(n, seed, 5) * 8)]
        if noise(n, seed, 6) < .1: i += 2; n += 1; continue
        p.rect(i, y + h - bh, bw, bh, c + "3"); p.rect(i, y + h - bh, 1, bh, c + "4"); p.rect(i + bw - 1, y + h - bh, 1, bh, c + "1")
        if bw > 2: p.put(i + 1, y + h - bh + 2, "gold4"); p.put(i + 1, y + h - 2, c + "2")
        i += bw; n += 1
def ring(p, cx, cy, rx, ry, w, f):
    """An oval band, w pixels thick."""
    for y in range(p.h):
        for x in range(p.w):
            if ((x + .5 - cx) / rx) ** 2 + ((y + .5 - cy) / ry) ** 2 <= 1 < ((x + .5 - cx) / (rx - w)) ** 2 + ((y + .5 - cy) / (ry - w)) ** 2 + 1e-9:
                p.put(x, y, f(x, y) if callable(f) else f)

# ---------------------------------------------------------------------------
# Rooms
# ---------------------------------------------------------------------------
def tile(f):
    p = Pic(16, 16); fill(p, 0, 0, 16, 16, f); return p

def roll(p, dx, dy):
    """Move a repeating pattern, so that its joints do not lie on the edge of the square."""
    p.a = np.roll(p.a, (dy, dx), (0, 1)); return p

def crypt_top():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "dark1")
    for a in ((0, 7, 15, 7), (0, 15, 15, 15), (5, 0, 5, 6), (12, 8, 12, 14)): p.line(*a, "dark0")
    for x, y in ((7, 1), (8, 1), (14, 2), (1, 9), (2, 9), (3, 9)): p.put(x, y, "dark2")
    return p
def crypt_face():
    p = Pic(16, 16)
    T = [(2, 3), (3, 2), (2, 2.6)]
    for y in range(3, 15):
        r, v = divmod(y - 3, 4)
        for x in range(16):
            xx = (x + 4 * (r % 2)) % 16; u = xx % 8; b = T[r][xx // 8]
            p.put(x, y, "dark0" if v == 3 or u == 7 else tone("dark", b + (v == 0) * 1 - (v == 2 and u > 2) * .7 - (u == 6) * .6))
    p.rect(0, 0, 16, 1, "warmstone4"); p.rect(0, 1, 16, 1, "warmstone3"); p.rect(0, 2, 16, 1, "dark0")
    for x in (6, 14): p.put(x, 0, "warmstone2"); p.put(x, 1, "warmstone1")
    p.darken(lambda x, y: y == 3, .7); p.darken(lambda x, y: y >= 12, .72); p.rect(0, 15, 16, 1, "dark0")
    return p
def crypt_face_detail():
    p = crypt_face()
    p.rect(8, 7, 5, 4, "dark0"); p.rect(8, 10, 5, 1, "dark2"); p.put(12, 9, "dark1"); p.put(8, 11, "dark3")       # a brick is missing
    p.grid(0, 0, ["..gGGg..", "...ghG..", "...gh...", "..ghg...", "..hg....", "...h....", "...g...."], dict(g="moss2", G="moss4", h="moss3"))
    p.grid(10, 11, ["..g...", ".gGh..", "ghhGg.", "gggggg"], dict(g="moss1", G="moss3", h="moss2"))
    return p
def crypt_window():
    p = crypt_face()
    for y in range(3, 12):
        for x in range(3, 13):
            if y > 4 or 4 <= x < 12: p.put(x, y, "warmstone2" if x < 12 else "warmstone1")
    p.rect(4, 3, 8, 1, "warmstone3"); p.rect(4, 5, 8, 6, "blue0"); p.rect(5, 4, 6, 1, "dark0"); p.rect(4, 5, 1, 6, "dark0"); p.rect(6, 8, 6, 3, "blue1")
    for x in (5, 8, 10): p.rect(x, 4, 1, 7, "iron3"); p.put(x, 5, "iron4"); p.put(x, 10, "iron2")
    p.rect(3, 11, 10, 1, "warmstone4"); p.rect(3, 12, 10, 1, "warmstone1")
    return p
def crypt_floor():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "warmstone3")
    for a in ((0, 7, 15, 7), (0, 15, 15, 15), (9, 0, 9, 6), (3, 8, 3, 14)): p.line(*a, "warmstone2")
    for a in ((1, 0, 5, 0), (11, 0, 13, 0), (5, 8, 11, 8)): p.line(*a, "warmstone4")
    return roll(p, 0, 4)
def crypt_floor_detail():
    p = crypt_floor()
    for a in ((6, 2, 8, 4), (8, 4, 7, 9), (7, 9, 11, 12)): p.line(*a, "warmstone1")
    p.line(9, 4, 8, 9, "warmstone4"); p.put(5, 2, "warmstone2"); p.put(12, 12, "warmstone2")
    p.grid(1, 5, [".g..", "gGg.", "ggGg", ".gg."], dict(g="moss2", G="moss3")); p.grid(11, 5, [".g..", "gGgg", ".g.."], dict(g="moss2", G="moss3"))
    return p

def tower_top():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "slate2")
    p.line(0, 15, 15, 15, "slate1"); p.line(15, 0, 15, 15, "slate1"); p.line(0, 0, 14, 0, "slate2")
    p.grid(5, 5, ["..a..", ".aba.", "ab.ba", ".aba.", "..a.."], dict(a="slate1", b="slate2"))
    return roll(p, 8, 8)
def tower_face():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "slate4")
    for y, c in ((0, "stone5"), (1, "slate5"), (2, "slate3"), (3, "slate2"), (8, "slate3"), (13, "slate5"), (14, "slate3"), (15, "slate1")): p.rect(0, y, 16, 1, c)
    for y, x in ((4, 15), (9, 7)):
        p.rect(x, y, 1, 4, "slate3"); p.rect(0, y, 16, 1, "slate4")
        p.rect((x + 1) % 16, y, 9, 1, "slate5"); p.rect(0, y + 3, 16, 1, "slate4")
    p.rect(9, 10, 3, 2, "slate4"); p.darken(lambda x, y: y == 4, .88)
    return p
def tower_face_detail():
    p = tower_face()             # a carved star in a round field, a crack in the stone
    p.oval(7.5, 8.5, 5, 5, lambda x, y: "slate2" if x + y < 13 else "slate5"); p.oval(7.5, 8.5, 4, 4, "slate3")
    p.grid(4, 5, ["...w...", "...w...", ".wwWs..", "wwWWWss", "..WWs..", "...s...", "...s..."], dict(w="stone5", W="slate5", s="slate4"))
    for a in ((13, 4, 14, 7), (14, 7, 13, 10)): p.line(*a, "slate2")
    return p
def tower_window():
    p = tower_face()
    p.poly([(4, 13), (4, 6), (8, 1), (12, 6), (12, 13)], "stone5")
    p.poly([(5, 12), (5, 6.4), (8, 2.6), (11, 6.4), (11, 12)], lambda x, y: ("blue1", "blue2", "blue3")[0 if y < 5 or x == 5 else 1 + (x - y) % 7 // 3 % 2])
    p.line(7, 3, 7, 11, "slate1"); p.line(5, 7, 10, 7, "slate1"); p.put(8, 5, "gold4"); p.put(9, 9, "blue5"); p.put(8, 10, "blue5"); p.put(6, 9, "purple3")
    p.rect(3, 12, 10, 1, "stone5"); p.rect(3, 13, 10, 1, "slate2"); p.rect(12, 6, 1, 6, "slate3")
    return p
def tower_floor():
    p = Pic(16, 16)
    for y in range(16):
        for x in range(16): p.put(x, y, "slate4" if x % 8 == 7 and y % 8 == 7 else "slate5" if x % 8 == 7 or y % 8 == 7 or (x // 8 + y // 8) % 2 else "stone5")
    return roll(p, 4, 4)
def tower_floor_detail():
    p = tower_floor()
    for a in ((2, 3, 5, 6), (5, 6, 9, 7), (9, 7, 11, 11), (5, 6, 4, 10)): p.line(*a, "slate3")
    for x, y in ((3, 3), (6, 5), (10, 8)): p.put(x, y, "snow5")
    p.grid(11, 11, ["aa", ".a"], dict(a="slate4")); p.put(4, 11, "slate4"); return p

def home_top():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "wood1")
    for y in (7, 15): p.rect(0, y, 16, 1, "wood0")
    p.put(11, 3, "wood0"); p.put(11, 11, "wood0"); p.line(2, 2, 7, 2, "wood2"); p.line(6, 10, 9, 10, "wood2"); p.line(3, 5, 5, 5, "wood0")
    return p
def home_face():
    p = Pic(16, 16); p.rect(0, 2, 16, 8, "plaster4")
    for y, c in ((0, "wood5"), (1, "wood3"), (2, "plaster2"), (3, "plaster3"), (9, "wood4"), (10, "wood1"), (14, "wood1"), (15, "wood0")): p.rect(0, y, 16, 1, c)
    for x in range(16): p.rect(x, 11, 1, 3, ("wood3", "wood2", "wood2", "wood1")[x % 4])
    p.rect(3, 5, 4, 1, "plaster5"); p.rect(10, 7, 4, 1, "plaster3")
    return p
def home_face_detail():
    p = home_face()              # the plaster fell off: woven laths behind it
    p.poly([(4, 4), (8, 3), (12, 5), (11, 9), (6, 9), (3, 7)], "plaster1")
    for y in (4, 6, 8):
        for x in range(4, 12):
            if p.get(x, y)[:3] == rgb("plaster1"): p.put(x, y, "wood3" if x % 4 else "wood1")
    p.line(12, 6, 11, 8, "plaster5"); p.line(1, 3, 2, 6, "plaster2"); p.put(3, 7, "plaster2"); p.rect(7, 11, 2, 2, "wood0"); p.put(13, 5, "plaster2"); p.put(14, 6, "plaster2")
    return p
def home_window():
    p = home_face(); p.rect(3, 2, 10, 9, "wood2"); p.rect(3, 2, 10, 1, "wood4"); p.rect(4, 3, 8, 6, "water3"); p.rect(4, 3, 8, 1, "water1")
    for x, y in ((5, 6), (6, 5), (9, 7), (10, 6), (11, 5)): p.put(x, y, "water5")
    p.rect(7, 3, 2, 6, "wood4"); p.rect(8, 3, 1, 6, "wood2")
    for x, s in ((2, 1), (12, -1)): p.rect(x, 2, 2, 7, "red3"); p.rect(x + (s < 0), 2, 1, 7, "red2"); p.put(x + s, 8, None)
    p.rect(2, 1, 12, 1, "gold3"); p.rect(2, 9, 12, 1, "wood5"); p.rect(2, 10, 12, 1, "wood0"); return p
def home_floor():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "wood4")
    for y in (3, 7, 11, 15): p.rect(0, y, 16, 1, "wood3")
    for x, y in ((4, 0), (12, 4), (7, 8), (1, 12)): p.rect(x, y, 1, 3, "wood3")
    for x, y, w in ((6, 1, 5), (0, 5, 4), (10, 9, 4), (5, 13, 3)): p.rect(x, y, w, 1, "wood5")
    return p
def home_floor_detail():
    p = home_floor(); p.rect(5, 4, 7, 3, "wood3"); p.rect(5, 4, 7, 1, "wood4"); p.rect(4, 4, 1, 3, "wood2")                    # a mended board, a knot
    p.put(6, 5, "wood1"); p.put(10, 5, "wood1"); p.grid(9, 8, [".aa.", "abba", ".aa."], dict(a="wood3", b="wood2")); p.line(2, 9, 5, 9, "wood3"); p.line(3, 13, 6, 14, "wood2"); return p

def grotto_top():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "cave1")
    for a in ((2, 0, 5, 4), (5, 4, 3, 9), (3, 9, 7, 13), (7, 13, 2, 15), (5, 4, 11, 5), (11, 5, 15, 2), (11, 5, 12, 10), (12, 10, 7, 13), (12, 10, 15, 12), (0, 12, 2, 10), (0, 2, 1, 1)): p.line(*a, "cave0")
    for a in ((7, 7, 9, 6), (12, 13, 13, 13), (0, 5, 1, 4), (9, 1, 11, 0)): p.line(*a, "cave2")
    return p
def grotto_face():
    p = Pic(16, 16)
    edge = (1, 1, 0, 0, 0, 1, 2, 1, 0, 0, 0, 0, 1, 2, 2, 1)              # the rough upper edge
    cols = ((0, 5, 3.4), (5, 4, 2.3), (9, 5, 3.5), (14, 2, 2.2))         # standing slabs of rock
    for x0, w, v in cols:
        for i in range(w):
            for y in range(16):
                b = v - (i == w - 1) * 1.6 + (i == 0) * .7 - (y > 9) * .6
                p.put(x0 + i, y, tone("cave", b))
    for x in range(16):
        e = edge[x]; p.rect(x, 0, 1, e, "cave1"); p.put(x, e, "cave5"); p.put(x, e + 1, "cave4")
    for a in ((1, 8, 4, 6), (6, 9, 8, 11), (10, 5, 12, 7), (12, 7, 11, 11), (2, 11, 2, 13)): p.line(*a, "cave1")
    for a in ((1, 9, 3, 8), (10, 8, 10, 10), (6, 5, 7, 5)): p.line(*a, "cave4")
    for x in range(16): p.rect(x, 14 - (x % 7 in (2, 3)), 1, 3, "cave1")
    p.rect(0, 15, 16, 1, "cave0"); return p
def grotto_face_detail():
    p = grotto_face()            # roots and a seep of water with moss below
    p.line(7, 3, 7, 14, "water2"); p.line(8, 4, 8, 14, "water3"); p.put(8, 6, "water5"); p.put(8, 10, "water5"); p.put(7, 12, "water4")
    p.grid(4, 11, [".gg...gg.", "gGhg.gGhg", "ghgg.gggh", ".gg...gg."], dict(g="moss1", G="moss3", h="moss2"))
    for a in ((12, 1, 13, 5), (13, 5, 12, 9), (2, 1, 1, 5)): p.line(*a, "oldwood2")
    p.put(14, 4, "oldwood3"); return p
def grotto_window():
    p = grotto_face(); p.poly([(1, 14), (3, 6), (8, 4), (13, 6), (15, 14)], "cave0")
    q = Pic(16, 16)
    for (x, y, w, bx, by), d in (((4, 5, 3, 7, 14), 0), ((12, 6, 3, 9, 14), -1), ((8, 2, 4, 8, 14), 0)):
        q.poly([(x, y), (x + w / 2, y + 2), (bx + 1.5, by), (bx - 1.5, by), (x - w / 2, y + 2)], lambda i, j: tone("crystal", (4.2 if i < x + (bx - x) * (j - y) / 12 else 2.8) + d))
        q.put(x, y, "crystal5"); q.line(x, y + 2, (x + bx) // 2, 9, "crystal5")
    q.outline(); p.stamp(q, 0, 0)
    for x, y in ((2, 11), (13, 12)): p.grid(x, y, ["a.", "ab", "bb"], dict(a="crystal4", b="crystal2"))
    p.rect(0, 15, 16, 1, "cave0"); return p
def grotto_floor():
    """Two by two squares of worn rock: a few short cracks and one pebble, nothing that catches the eye when it repeats."""
    p = Pic(32, 32); p.rect(0, 0, 32, 32, "cave3")
    for a in ((3, 5, 6, 6), (6, 6, 8, 4), (6, 6, 7, 9), (21, 12, 25, 10), (25, 10, 28, 11), (5, 25, 8, 27), (8, 27, 12, 26), (24, 22, 26, 24)): p.line(*a, "cave2")
    for a in ((4, 6, 5, 7), (22, 13, 23, 12), (9, 28, 11, 27)): p.line(*a, "cave4")
    p.grid(20, 27, [".a.", "bbc"], dict(a="cave4", b="cave4", c="cave2")); p.line(20, 29, 22, 29, "cave2"); return p
def grotto_floor_detail():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "cave3")
    for a in ((3, 4, 7, 6), (7, 6, 8, 10), (8, 10, 12, 12), (7, 6, 11, 4)): p.line(*a, "cave1")
    p.line(8, 7, 9, 10, "cave4"); p.grid(2, 9, [".ee.", "dddc", ".cc."], dict(e="cave5", d="cave4", c="cave1")); p.grid(11, 6, ["ed", "cc"], dict(e="cave5", d="cave4", c="cave1")); return p

for room, parts in (("Crypt", (crypt_top, crypt_face, crypt_face_detail, crypt_window, crypt_floor, crypt_floor_detail)), ("Tower", (tower_top, tower_face, tower_face_detail, tower_window, tower_floor, tower_floor_detail)),
                    ("Home", (home_top, home_face, home_face_detail, home_window, home_floor, home_floor_detail)), ("Grotto", (grotto_top, grotto_face, grotto_face_detail, grotto_window, grotto_floor, grotto_floor_detail))):
    for f, n, kd in zip(parts, ("Wall Top", "Wall Face", "Wall Face Detail", "Window", "Floor", "Floor Detail"), ("wall", "wall", "big", "big", "ground", "ground")):
        add(f"{room} {n}", f(), kd, "Rooms", variant="Detail" in n, **(dict(solid=["#"]) if kd == "big" else {}))

def crypt_torch(k):
    p = crypt_face(); shift(p, lambda x, y: 2 < y < 15 and math.hypot(x - 7.5, y - 5) < (6, 7, 6.4)[k], 1)
    p.rect(6, 9, 4, 2, "iron3"); p.rect(6, 11, 4, 1, "iron1"); p.rect(7, 11, 2, 3, "wood3"); p.put(8, 13, "wood1"); p.put(5, 9, "iron1"); p.put(10, 9, "iron1")
    flame(p, 8, 8, 6, 7, k); return p
def tower_lamp(k):
    p = tower_face(); shift(p, lambda x, y: 2 < y < 13 and math.hypot(x - 7.5, y - 7) < (6, 7, 6.6)[k], 1)
    p.line(7, 2, 8, 2, "gold2"); p.rect(6, 3, 4, 1, "gold3"); p.rect(5, 4, 6, 1, "gold2")
    p.rect(5, 5, 6, 5, "crystal3"); p.rect(5, 5, 1, 5, "gold3"); p.rect(10, 5, 1, 5, "gold1"); p.rect(5, 10, 6, 1, "gold3"); p.rect(6, 11, 4, 1, "gold1")
    p.grid(6, 5, (("..c.", ".cw.", "cwwc", ".wwc", ".cc."), (".c..", ".wc.", "cwwc", "cww.", ".ccc"), (".cc.", "cww.", ".wwc", "cwwc", ".cc."))[k], dict(c="crystal4", w="crystal5")); return p
add("Crypt Torch Wall", [crypt_torch(k) for k in range(3)], "big", "Rooms", fps=6, solid=["#"])
add("Tower Lamp Wall", [tower_lamp(k) for k in range(3)], "big", "Rooms", fps=6, solid=["#"])

def crypt_north():
    p = crypt_face()
    p.oval(8, 8, 7, 7.6, lambda x, y: tone("warmstone", 3.4 - (x > 9) - ((x * 2 + y) % 5 == 0) * 1.4)); p.rect(1, 8, 14, 8, "warmstone3"); p.rect(14, 8, 1, 8, "warmstone1")
    for y in (8, 12): p.rect(1, y, 14, 1, "warmstone1"); p.rect(1, y + 1, 13, 1, "warmstone4")
    p.oval(8, 8, 5, 5.4, "dark0"); p.rect(3, 8, 10, 8, "dark0"); p.rect(4, 10, 8, 2, "dark1"); p.rect(4, 12, 9, 2, "warmstone1"); p.rect(4, 14, 9, 2, "warmstone2"); p.rect(7, 0, 2, 3, "warmstone5"); p.rect(8, 1, 1, 2, "warmstone3")
    return p
def tower_north():
    p = tower_face()
    p.poly([(1, 16), (1, 7), (8, 0), (15, 7), (15, 16)], lambda x, y: "stone5" if x < 8 else "slate4")
    p.poly([(3, 16), (3, 7.6), (8, 2.4), (13, 7.6), (13, 16)], "slate0"); p.rect(4, 10, 9, 2, "slate1"); p.rect(4, 12, 9, 1, "slate2"); p.rect(4, 13, 9, 3, "slate3"); p.rect(4, 15, 9, 1, "slate4")
    p.rect(0, 14, 3, 2, "slate5"); p.rect(13, 14, 3, 2, "slate3"); p.rect(7, 0, 2, 2, "gold4"); p.put(8, 1, "gold2"); p.line(3, 8, 3, 15, "slate2"); return p
def way(room, d):
    """An opening in the thick wall, seen from above. The far end lies in the dark."""
    crypt = room == "crypt"; r = "warmstone" if crypt else "slate"
    p = (crypt_floor if crypt else tower_floor)(); face = (crypt_face if crypt else tower_face)()
    if d == "south":
        p.rect(0, 0, 16, 2, r + "4"); p.rect(0, 2, 16, 1, r + "2")                                       # worn sill
        for x in ((5, 10) if crypt else (3, 8, 12)): p.put(x, 0, r + "2"); p.put(x, 1, r + "2")
        shift(p, lambda x, y: y > 8, -1); shift(p, lambda x, y: y > 12, -1)
        for x, c in ((0, "3"), (1, "4"), (14, "4"), (15, "3")): p.rect(x, 0, 1, 16, (r if crypt else "stone") + c)
        p.rect(2, 0, 1, 16, r + "1"); p.rect(13, 0, 1, 16, r + ("2" if crypt else "3")); p.darken(lambda x, y: x == 3, .8)
        for y in (5, 11): p.rect(0, y, 2, 1, r + "2"); p.rect(14, y, 2, 1, r + "2")
        if not crypt: p.rect(0, 0, 2, 2, "gold4"); p.rect(14, 0, 2, 2, "gold3")
    else:
        far = (lambda x: x) if d == "east" else (lambda x: 15 - x)
        shift(p, lambda x, y: far(x) > 8, -1); shift(p, lambda x, y: far(x) > 12, -1)
        for y, s in enumerate((0, 1, 4, 5, 6, 14, 15)):              # the passage wall at the back, low
            for x in range(16): p.put(x, y, lv(face.get(x, s), -(far(x) > 10)))
        p.darken(lambda x, y: 7 <= y < 9, .74)
        x0 = 0 if d == "east" else 14
        p.rect(x0, 7, 2, 7, r + "4"); p.rect(x0 + (d == "east"), 7, 1, 7, r + "3"); p.put(x0, 10, r + "2"); p.put(x0 + 1, 10, r + "2")
        p.rect(0, 13, 16, 1, r + "1"); p.rect(0, 14, 16, 2, (r if crypt else "slate") + ("2" if crypt else "3")); p.rect(0, 14, 16, 1, r + ("3" if crypt else "5"))
        a = x0 if d == "east" else 13
        p.rect(a, 0, 3, 7, r + "3"); p.rect(a, 0, 3, 2, r + "5"); p.rect(a + 2, 2, 1, 5, r + "1"); p.rect(a, 13, 3, 3, r + "4"); p.rect(a, 13, 3, 1, r + "5")
        if not crypt: p.put(a + 1, 4, "gold4"); p.put(a + 1, 14, "gold4")
    return p
add("Crypt Doorway North", crypt_north(), "big", "Rooms", solid=["."]); add("Tower Doorway North", tower_north(), "big", "Rooms", solid=["."])
for room in ("crypt", "tower"):
    for d in ("south", "east", "west"): add(f"{room.title()} Doorway {d.title()}", way(room, d), "big", "Rooms", solid=["."])

def room_shadow(left):
    p = Pic(16, 16)
    for y in range(16):
        for x in range(16):
            v = ((0, 0, 3)[x] if x < 3 else 9) if left else y
            if v < 6: p.a[y, x] = (*SHADOW, 96 if v < 3 else 48)
    return p
add("Room Shadow", room_shadow(False), "deco", "Rooms"); add("Room Shadow Left", room_shadow(True), "deco", "Rooms")

# ---------------------------------------------------------------------------
# Furniture: bedroom and books
# ---------------------------------------------------------------------------
def F(name, pic, solid, **kw): add(name, pic, "big", "Furniture", solid=solid, **kw)

def pillow(p, cx, cy, rx, ry, r="plaster"):
    p.oval(cx, cy, rx, ry, r + "2"); p.oval(cx - .5, cy - .8, rx - .6, ry - .8, r + "4"); p.oval(cx - 1.5, cy - 1.4, rx * .55, ry * .45, r + "5")

def cozy_bed():
    p = Pic(32, 48)
    p.poly([(5, 16), (5, 7), (10, 4), (21, 4), (26, 7), (26, 16)], lambda x, y: tone("wood", 4 if y < 6 else 3 - (x % 5 == 0) * 1.4))
    p.rect(14, 8, 3, 3, "wood1"); p.put(13, 8, "wood1"); p.put(17, 8, "wood1")
    for x in (3, 25): p.rect(x, 7, 3, 12, "wood3"); p.rect(x, 7, 1, 12, "wood4"); p.ball(x + 1.5, 6, 2.2, 2.2, "wood", 2, 5)
    p.rect(4, 14, 23, 24, "plaster4"); p.rect(25, 14, 2, 24, "plaster2"); p.rect(4, 14, 23, 1, "plaster2"); pillow(p, 15.5, 17, 8.5, 3.6)
    for y in range(21, 39):             # patchwork quilt, the sheet folded over its edge
        for x in range(3, 28):
            a, b = (x - 3) // 5, (y - 24) // 5; u, v = (x - 3) % 5, (y - 24) % 5
            c = ("red", "gold", "teal", "bone")[(a + b * 3) % 4]
            p.put(x, y, tone("plaster", 5 - (y == 23) * 2) if y < 24 else tone(c, 3.2 - (x > 24) - (u == 4 or v == 4) + (u == 1 and v == 1)))
    p.rect(3, 36, 25, 3, "wood4"); p.rect(3, 36, 25, 1, "wood5"); p.rect(3, 39, 25, 5, "wood3"); p.rect(3, 43, 25, 1, "wood1"); p.rect(6, 40, 8, 2, "wood2"); p.rect(17, 40, 8, 2, "wood2")
    for x in (3, 25): p.rect(x, 36, 3, 9, "wood3"); p.rect(x, 36, 1, 9, "wood4"); p.rect(x, 35, 3, 2, "wood5"); p.rect(x + 2, 37, 1, 8, "wood1")
    p.outline(); return sh(p, 2, 28, 45)
F("Cozy Bed", cozy_bed(), ["##", "##", "##"])

def canopy_bed():
    p = Pic(48, 64)
    p.rect(8, 12, 32, 26, "purple0"); p.poly([(11, 36), (11, 23), (18, 17), (29, 17), (36, 23), (36, 36)], lambda x, y: tone("gold", 3 - (x > 30) - (y % 5 == 0))); p.poly([(13, 36), (13, 24), (19, 19), (28, 19), (34, 24), (34, 36)], "purple1")
    p.grid(21, 22, ["g.g.g", "ggggg", "GGGGG"], dict(g="gold4", G="gold2"))
    p.rect(8, 30, 32, 26, "bone4"); p.rect(38, 30, 2, 26, "bone2"); pillow(p, 17, 32, 6.5, 3.4, "bone"); pillow(p, 31, 32, 6.5, 3.4, "bone")
    for y in range(37, 56):             # silk cover with a gold hem
        for x in range(7, 41): p.put(x, y, "gold4" if y in (38, 39) and x % 4 else tone("blue", 2.6 + math.sin((x - y * .3) * .7) * .6 - (x > 36) + (y < 42) * .4))
    for x, y in ((13, 45), (24, 43), (35, 45), (18, 49), (30, 49)): p.grid(x - 1, y - 1, [".g.", "gGg", ".g."], dict(g="gold3", G="gold5"))
    p.rect(6, 52, 36, 7, "wood2"); p.rect(6, 52, 36, 2, "wood4"); p.rect(6, 58, 36, 1, "wood0"); sunk(p, 11, 55, 10, 3, "wood", 3); sunk(p, 27, 55, 10, 3, "wood", 3); p.ball(24, 56, 2.6, 2.6, "gold", 1, 5)
    for x in (5, 40): p.tube(x, 10, 3, 51, "gold", 1, 5); p.ball(x + 1.5, 49, 2.4, 2.4, "gold", 2, 5)
    for x0, s in ((8, 1), (39, -1)):    # curtains tied back
        for y in range(15, 46):
            w = 8 if y < 18 else 7.5 - min(5, (y - 18) * .36) if y < 33 else 2.6 + (y - 33) * .3
            for i in range(int(w)): p.put(x0 + s * i, y, tone("purple", 3.2 - (i % 3 == 2) * 1.4 - (s < 0) * .6 + (i % 3 == 0) * .6))
        p.rect(x0 - (s < 0) * 3, 32, 4, 2, "gold4"); p.rect(x0 - (s < 0) * 3, 33, 4, 1, "gold2")
    p.poly([(4, 10), (9, 3), (38, 3), (43, 10)], lambda x, y: tone("purple", 4 - (x > 36) - (y > 7) * .6 - (x % 8 == 0) * .8))
    for x in range(3, 45):              # scalloped edge
        d = [0, 2, 3, 3, 3, 2][(x - 3) % 6]
        p.rect(x, 10, 1, 4 + d, tone("purple", 3 - (x > 37) - ((x - 3) % 6 == 5))); p.put(x, 14 + d, "gold3"); p.put(x, 10, "gold4"); p.put(x, 11, "gold2")
    p.darken(lambda x, y: 18 <= y < 21 and 9 < x < 39, .7)
    for x in (6, 41): p.ball(x + .5, 8, 2.4, 2.4, "gold", 2, 5); p.put(x, 5, "gold4")
    p.outline(); return sh(p, 4, 44, 61)
F("Royal Canopy Bed", canopy_bed(), ["^^^", "###", "###", "###"])

def bunk_bed():
    p = Pic(32, 48)
    p.rect(4, 22, 24, 21, "dark0"); p.rect(4, 28, 23, 9, "plaster3"); pillow(p, 9, 30, 4.5, 2.8)
    p.rect(13, 28, 14, 9, "blue3"); p.rect(13, 28, 2, 9, "blue4"); p.rect(19, 28, 1, 9, "blue2"); p.rect(24, 28, 3, 9, "blue2"); p.darken(lambda x, y: 22 < y < 31 and 3 < x < 28, .72)
    p.rect(4, 6, 24, 13, "plaster4"); p.rect(4, 6, 24, 1, "plaster2"); pillow(p, 9.5, 12, 4.6, 4.6)
    for x in range(14, 28):
        for y in range(6, 19): p.put(x, y, tone("green", 3 - (x > 25) + (x == 14) - ((x - 14) % 5 == 4) - (y % 5 == 4)))
    for y in (18, 36): p.rect(3, y, 26, 5, "wood3"); p.rect(3, y, 26, 1, "wood5"); p.rect(3, y + 4, 26, 1, "wood1"); p.rect(8, y + 2, 6, 1, "wood2")
    for x in (2, 27): p.rect(x, 3, 3, 41, "wood3"); p.rect(x, 3, 1, 41, "wood4"); p.rect(x + 2, 4, 1, 40, "wood1"); p.rect(x, 2, 3, 2, "wood5")
    q = Pic(32, 48)
    for x in (18, 24): q.line(x, 15, x, 44, "wood4"); q.line(x + 1, 15, x + 1, 44, "wood2")
    for y in (18, 24, 30, 36, 41): q.rect(19, y, 6, 2, "wood4"); q.rect(19, y + 1, 6, 1, "wood1")
    q.outline(); p.stamp(q, 0, 0); p.outline(); return sh(p, 1, 29, 45)
F("Bunk Bed", bunk_bed(), ["^^", "##", "##"])

def bookshelf():
    p = Pic(32, 32); p.rect(2, 2, 28, 4, "wood4"); p.rect(2, 2, 28, 1, "wood5"); p.rect(3, 6, 26, 24, "wood3"); p.rect(3, 6, 26, 1, "wood1"); p.rect(27, 7, 2, 23, "wood1"); p.rect(3, 7, 1, 23, "wood4")
    for y, s in ((8, 3), (18, 8)):
        p.rect(5, y, 22, 8, "dark0"); books(p, 5, y, 22, 8, s); p.rect(5, y, 22, 1, "dark0"); p.rect(4, y + 8, 24, 1, "wood5"); p.rect(4, y + 9, 24, 1, "wood1")
    p.rect(20, 9, 7, 7, "dark0"); p.line(20, 9, 23, 15, "red3", 2); p.line(22, 9, 25, 15, "red1")
    p.rect(8, 18, 6, 8, "dark0"); p.ball(11, 22.6, 2.8, 2.8, "teal", 1, 5); p.rect(9, 25, 4, 1, "gold3")
    p.rect(3, 28, 26, 2, "wood2"); p.rect(3, 29, 26, 1, "wood0"); p.outline(); return sh(p, 2, 29, 29, 2)
F("Bookshelf", bookshelf(), ["##", "##"])

def tall_shelf():
    p = Pic(16, 48); p.rect(2, 12, 12, 33, "oldwood2"); p.rect(2, 12, 1, 33, "oldwood4"); p.rect(13, 12, 1, 33, "oldwood1"); p.poly([(1, 13), (1, 10), (4, 7), (12, 7), (15, 10), (15, 13)], lambda x, y: tone("oldwood", 4 - (y > 9) + (y == 7) - (y == 12) * 2))
    for y in (14, 22, 30): p.rect(4, y, 8, 6, "dark0"); p.rect(3, y + 6, 10, 1, "oldwood4"); p.rect(3, y + 7, 10, 1, "oldwood1")
    for x in (4, 7, 10): p.rect(x, 17, 2, 2, "bone4"); p.put(x + 1, 18, "bone2"); p.rect(x, 19, 2, 1, "bone3")               # rolled maps
    for x in (5, 8): p.rect(x, 16, 2, 2, "bone3"); p.put(x, 16, "bone5")
    books(p, 4, 22, 5, 6, 5); p.ball(10.5, 26, 1.8, 2, "bone", 3, 5); p.put(10, 26, "ink"); p.put(11, 26, "ink")             # a little skull
    for x, c in ((4, "red"), (7, "green"), (10, "purple")): p.rect(x, 33, 2, 3, c + "3"); p.put(x, 33, c + "4"); p.put(x, 32, "bone3"); p.put(x + 1, 35, c + "1")
    sunk(p, 4, 39, 8, 4, "oldwood", 3); p.put(8, 40, "gold4"); p.rect(2, 44, 12, 1, "oldwood0")
    p.ball(6, 5, 2.4, 2, "copper", 2, 5); p.grid(3, 1, ["l..l..", ".lLlL.", "..ll.."], dict(l="leaf3", L="leaf4")); p.outline(); return sh(p, 1, 13, 45, 2)
F("Tall Narrow Bookshelf", tall_shelf(), ["^", "#", "#"])

def wardrobe():
    p = Pic(32, 48); panel(p, 3, 10, 26, 34, "wood", 2)
    p.poly([(1, 11), (4, 5), (12, 5), (16, 2), (20, 5), (28, 5), (31, 11)], lambda x, y: tone("wood", 4 - (y > 7) - (y == 10) * 2)); p.rect(2, 8, 28, 1, "wood5"); p.ball(16, 6, 2, 2, "gold", 2, 5)
    sunk(p, 5, 14, 10, 21, "wood", 3); p.oval(10, 18, 4, 3, "wood4"); p.rect(7, 20, 6, 11, "wood4"); p.rect(12, 20, 1, 11, "wood2"); p.rect(7, 31, 6, 1, "wood1"); p.put(13, 26, "gold5"); p.put(13, 27, "gold3")
    p.rect(17, 13, 10, 22, "dark0"); p.rect(17, 15, 10, 1, "iron3")                                                       # clothes behind the open door
    for x, c, h in ((17, "red", 13), (20, "teal", 16), (23, "gold", 11)): p.rect(x, 16, 3, h, c + "3"); p.rect(x, 17, 1, h - 1, c + "4"); p.rect(x + 2, 17, 1, h - 1, c + "1")
    p.poly([(26, 13), (30, 11), (30, 38), (26, 35)], lambda x, y: tone("wood", 4 - (x > 28) - (y % 12 == 0))); p.put(29, 25, "gold5")
    panel(p, 5, 36, 21, 6, "wood", 3); p.rect(9, 38, 3, 1, "gold4"); p.rect(19, 38, 3, 1, "gold4"); p.rect(15, 37, 1, 4, "wood1")
    for x in (4, 25): p.rect(x, 43, 3, 2, "wood1")
    p.outline(); return sh(p, 2, 28, 45)
F("Wardrobe", wardrobe(), ["^^", "##", "##"])

def dresser():
    p = Pic(32, 48)
    p.rect(13, 23, 6, 4, "wood2"); ring(p, 16, 13, 9, 11, 2, lambda x, y: tone("gold", 4.3 - (x + y - 20) * .09)); p.oval(16, 13, 7, 9, lambda x, y: "ice4" if (x + y) % 13 in (3, 4, 5, 7) else "ice3" if x + y < 32 else "ice2")
    p.ball(16, 2.9, 2.4, 1.8, "gold", 2, 5)
    slab(p, 2, 24, 28, 7, 2); panel(p, 3, 32, 26, 12, "wood", 2)
    for x in (5, 17):
        for y in (33, 38): panel(p, x, y, 10, 5, "wood", 3); p.rect(x + 4, y + 2, 2, 1, "gold4"); p.put(x + 5, y + 3, "gold1")
    p.rect(5, 23, 3, 5, "pink3"); p.rect(5, 23, 1, 5, "pink4"); p.rect(6, 21, 1, 2, "gold4"); p.oval(24, 27, 3.4, 1.8, "bone4"); p.put(23, 26, "red3"); p.put(25, 26, "blue3"); p.line(10, 28, 13, 28, "wood2"); p.line(10, 27, 13, 27, "bone5")
    for x in (3, 26): p.rect(x, 43, 3, 2, "wood1")
    p.outline(); return sh(p, 2, 28, 45)
F("Dresser with Mirror", dresser(), ["^^", "##", "##"])

# ---- kitchen and hearth -----------------------------------------------------
def brickset(r, x, y, seed, bw=7, bh=4, v=3):
    """Cut stones for hearths, light on top."""
    row, j = divmod(y, bh); xx = x + (bw // 2 if row % 2 else 0); u = xx % bw
    return tone(r, v - 2 if j == bh - 1 or u == bw - 1 else v + noise(xx // bw, row, seed) * .9 - .2 + (j == 0) * .7)
def log(p, x, y, w):
    p.rect(x, y, w, 3, "wood2"); p.rect(x, y, w, 1, "wood3"); p.rect(x, y + 2, w, 1, "wood0"); p.rect(x + w - 2, y, 2, 3, "straw3"); p.put(x + w - 1, y + 1, "wood2")

def fireplace(k):
    p = Pic(48, 48); st = lambda x, y: brickset("warmstone", x, y, 4)
    p.poly([(11, 14), (13, 0), (35, 0), (37, 14)], lambda x, y: lv(st(x, y), -(x > 33)))
    fill(p, 4, 18, 40, 24, st); p.rect(42, 18, 2, 24, "warmstone1")
    p.oval(24, 30, 13, 11, lambda x, y: tone("warmstone", 4.6 - (int((math.atan2(y - 30, x - 23.5) + 4) * 4) % 2) * 1.2 - (x > 27))); p.oval(24, 30, 10, 8.5, "dark0"); p.rect(11, 30, 26, 12, "warmstone3"); p.rect(14, 30, 20, 12, "dark0")
    for y in (30, 34, 38): p.rect(11, y, 3, 1, "warmstone1"); p.rect(34, y, 3, 1, "warmstone1")
    for x in range(15, 33):              # fire light on the back wall
        for y in range(25, 40):
            if math.hypot((x - 23.5), (y - 38) * .8) < (9, 10, 9.6)[k]: p.put(x, y, "brick1" if (x + y * 2) % 7 else "brick0")
    log(p, 16, 38, 14); log(p, 19, 36, 13)
    flame(p, 20, 38, 8, 12, k); flame(p, 28, 38, 7, 10, (k + 1) % 3); flame(p, 24, 39, 9, 15, (k + 2) % 3)
    for x in (16, 30): p.rect(x, 33, 1, 9, "iron3"); p.put(x, 32, "iron4")
    p.rect(14, 41, 20, 1, "iron2")
    slab(p, 2, 13, 44, 4, 3); p.rect(5, 20, 4, 3, "wood1"); p.rect(39, 20, 4, 3, "wood1")
    p.ball(10, 11, 3, 3.6, "blue", 1, 5); p.rect(9, 6, 2, 2, "blue3"); p.grid(7, 3, ["r.r", ".g.", "rg."], dict(r="red4", g="leaf3"))
    candle(p, 35, 9, 5, k); candle(p, 39, 11, 3, (k + 1) % 3); p.rect(20, 7, 8, 7, "wood2"); p.rect(20, 7, 8, 1, "wood4"); p.oval(24, 10.5, 2.6, 2.6, "bone5"); p.put(24, 10, "ink"); p.put(24, 9, "ink"); p.put(25, 10, "ink")
    for x in range(2, 46): p.rect(x, 42, 1, 2, tone("stone", 4 - (x % 9 == 8) * 2)); p.put(x, 44, "stone2")
    for y in (42, 43):                   # glow on the hearth stone
        for x in range(14, 34): p.put(x, y, tone("gold", 3 + (abs(x - 24) < (7, 9, 8)[k]) + (y == 42) * .4))
    p.outline(); return sh(p, 2, 45, 45, 2)
F("Fireplace", [fireplace(k) for k in range(3)], ["^^^", "###", "###"], fps=6)

def stove(k):
    p = Pic(32, 48); p.tube(20, 1, 5, 20, "iron", 0, 3); p.rect(19, 5, 7, 2, "iron3"); p.rect(19, 14, 7, 2, "iron3"); p.rect(19, 15, 7, 1, "iron1"); p.rect(19, 6, 7, 1, "iron1")
    slab(p, 2, 19, 28, 7, 2, "iron", 2); p.oval(9, 22.5, 4.6, 2.2, "iron1"); p.rect(3, 28, 26, 15, "iron1"); p.rect(3, 28, 1, 15, "iron3"); p.rect(28, 28, 1, 15, "iron0")
    p.tube(5, 14, 9, 7, "copper", 1, 5, 1); p.oval(9.5, 14.5, 4.6, 1.6, "copper1"); p.oval(9.5, 14.6, 3.6, 1, "autumn4"); p.put(3, 16, "copper4"); p.put(4, 15, "copper4"); p.put(14, 15, "copper2"); p.put(15, 16, "copper2")
    p.rect(6, 30, 12, 9, "iron3"); p.rect(6, 30, 12, 1, "iron4"); p.rect(7, 32, 10, 6, "lava1")
    for x in range(8, 16):
        n = (3, 1, 4, 2, 4, 3, 1, 2)[(x + k * 3) % 8]; p.rect(x, 37 - n, 1, 1 + n, "lava3"); p.put(x, 37, "lava4" if (x + k) % 3 else "lava5")
    for x in (9, 12, 15): p.rect(x, 32, 1, 6, "iron1")
    panel(p, 20, 30, 7, 9, "iron", 2); p.rect(21, 33, 5, 1, "gold3"); p.rect(6, 40, 21, 1, "iron2")
    for x in (3, 26): p.rect(x, 43, 3, 2, "iron2")
    p.outline()
    for x, y in (((8, 11), (9, 10), (8, 9), (7, 7), (11, 8), (12, 6)), ((9, 11), (8, 10), (9, 8), (10, 7), (12, 9), (11, 5)))[k]: p.put(x, y, "stone5", 170); p.put(x + 1, y, "stone5", 110)
    return sh(p, 2, 29, 45, 2)
F("Kitchen Stove", [stove(k) for k in range(2)], ["^^", "##", "##"], fps=3)

def kitchen_shelf():
    p = Pic(32, 48); p.rect(3, 4, 26, 24, "wood1"); p.rect(3, 4, 2, 26, "wood3"); p.rect(27, 4, 2, 26, "wood2")
    for x in (10, 16, 22): p.rect(x, 4, 1, 24, "wood0")
    slab(p, 2, 11, 28, 2, 2); p.rect(4, 14, 24, 1, "wood0")
    p.tube(5, 5, 6, 7, "brick", 1, 5); p.rect(5, 4, 6, 2, "brick4"); p.rect(13, 7, 5, 5, "blue3"); p.rect(13, 7, 5, 1, "blue5"); p.rect(17, 8, 1, 4, "blue1"); p.tube(20, 6, 4, 6, "bone", 2, 5); p.rect(20, 5, 4, 1, "wood4"); p.tube(25, 8, 3, 4, "moss", 1, 4)
    p.ball(8, 20, 3.4, 3.4, "copper", 1, 5); p.oval(8, 20, 2, 2, "copper1"); p.rect(7, 15, 1, 3, "copper3"); p.rect(14, 15, 1, 4, "iron4"); p.oval(14.5, 21, 2, 2.2, "iron3"); p.put(14, 20, "iron5")
    p.rect(18, 15, 1, 3, "iron4"); p.rect(17, 18, 4, 5, "iron3"); p.rect(17, 18, 1, 5, "iron5"); p.grid(23, 15, [".s.", "ww.", "wWw", "ww.", ".Ww", "ww."], dict(s="straw3", w="plaster4", W="plaster2"))                # garlic
    slab(p, 2, 26, 28, 6, 2); panel(p, 3, 34, 26, 10, "wood", 2)
    sunk(p, 5, 35, 9, 8, "wood", 3); p.rect(16, 36, 11, 7, "dark0"); p.ball(19, 40.6, 2.6, 2.6, "straw", 2, 5); p.ball(24, 40.6, 2.6, 2.6, "straw", 1, 4); p.put(12, 39, "gold4")
    p.rect(5, 27, 9, 3, "wood5"); p.rect(5, 30, 9, 1, "wood2"); p.oval(9, 28.6, 3, 1.6, "autumn4"); p.put(8, 28, "autumn5"); p.line(16, 29, 20, 28, "iron5"); p.line(20, 28, 22, 27, "wood1"); p.ball(26, 27.6, 2, 2, "red", 2, 5); p.put(26, 25, "leaf3")
    p.outline(); return sh(p, 2, 29, 45, 2)
F("Kitchen Shelf with Pots", kitchen_shelf(), ["^^", "##", "##"])

# ---- tables and seats --------------------------------------------------------
def round_table():
    p = Pic(32, 32); p.rect(14, 18, 4, 9, "wood2"); p.rect(14, 18, 1, 9, "wood3"); p.poly([(8, 29), (13, 25), (19, 25), (24, 29), (20, 29), (16, 27), (12, 29)], "wood3")
    p.oval(16, 14.5, 14, 9.5, "wood1"); p.oval(16, 12.5, 14, 9.5, lambda x, y: tone("wood", 4 - (y % 4 == 1) * .9)); ring(p, 16, 12.5, 14, 9.5, 1, lambda x, y: "wood5" if x + y < 33 else "wood3")
    p.poly([(16, 3), (26, 12), (16, 21), (6, 12)], lambda x, y: "red4" if abs(abs(x - 15.5) + abs(y - 11.5) - 6.5) < .8 else "plaster5" if x < 17 else "plaster4")
    p.oval(16, 12, 5.4, 3.6, "stone3"); p.oval(15.6, 11.6, 4.8, 3, "stone5"); p.ball(16, 10.5, 3.6, 2.8, "autumn", 1, 5); p.line(18, 9, 20, 7, "bone5"); p.put(21, 7, "bone4")
    p.rect(6, 9, 4, 5, "wood3"); p.rect(6, 9, 4, 1, "plaster5"); p.rect(6, 10, 1, 4, "wood4"); p.rect(6, 12, 4, 1, "iron3"); p.put(5, 11, "wood2")
    p.ball(25, 12, 3, 2, "straw", 2, 5); p.put(24, 11, "straw2"); p.put(26, 11, "straw2"); p.oval(15, 18, 2.6, 1.4, "leaf3"); p.put(14, 17, "red4"); p.put(16, 18, "red3"); p.put(15, 17, "leaf5")
    p.outline(); return p.ground_shadow(18, 27.5, 12, 3.4)
F("Round Table with Meal", round_table(), ["##", "##"])

def long_table():
    p = Pic(64, 32)
    for x in (5, 55): p.rect(x, 20, 4, 9, "wood2"); p.rect(x, 20, 1, 9, "wood3"); p.rect(x - 1, 27, 6, 2, "wood3")
    p.rect(9, 25, 46, 2, "wood2"); p.rect(9, 26, 46, 1, "wood0"); slab(p, 2, 5, 60, 14, 3)
    p.rect(2, 9, 60, 6, "blue2"); p.rect(2, 9, 60, 1, "gold4"); p.rect(2, 14, 60, 1, "gold3")
    for x in range(6, 60, 8): p.put(x, 11, "blue4"); p.put(x + 1, 12, "blue4"); p.put(x - 1, 12, "blue4"); p.put(x, 13, "blue4")
    for x in (10, 25, 40, 54):
        for y in (7, 17): p.oval(x, y, 3.4, 1.7, "stone3"); p.oval(x - .3, y - .4, 2.8, 1.1, "stone5")
        p.put(x + 4, 16, "gold4"); p.put(x + 4, 17, "gold2"); p.put(x - 5, 17, "iron5")
    p.rect(30, 12, 4, 1, "gold2"); p.rect(31, 6, 2, 6, "gold4"); p.rect(26, 6, 12, 1, "gold3")
    for x in (26, 31, 36): candle(p, x, 3, 3, x % 3)
    p.oval(17, 12, 4.4, 2, "gold2"); p.ball(15, 10.5, 2, 2, "red", 2, 5); p.ball(19, 10.5, 2, 2, "green", 2, 5); p.ball(17, 9, 2, 2, "autumn", 2, 5); p.ball(47, 11, 4.4, 2.4, "straw", 1, 5)
    for x in (45, 48): p.line(x, 9, x + 1, 11, "straw2")
    p.outline(); return sh(p, 3, 60, 28)
F("Long Dining Table", long_table(), ["####", "####"])

def stool():
    p = Pic(16, 16); p.line(4, 8, 3, 13, "wood3", 2); p.line(11, 8, 11, 13, "wood2", 2); p.line(7, 9, 7, 14, "wood3", 2)
    p.oval(8, 7.2, 5.6, 3.2, "wood1"); p.oval(8, 5.6, 5.6, 3.2, "wood4"); p.oval(7.4, 5, 3.4, 1.6, "wood5"); p.line(6, 5, 9, 5, "wood3"); p.outline(); return p.ground_shadow(9, 13.4, 6, 2)
F("Small Stool", stool(), ["#"])

def chair():
    p = Pic(16, 32)
    for x in (3, 11): p.rect(x, 8, 2, 20, "wood3"); p.rect(x, 8, 1, 20, "wood4"); p.put(x, 7, "wood5"); p.put(x + 1, 7, "wood4")
    p.rect(5, 9, 6, 2, "wood4"); p.rect(5, 11, 6, 1, "wood1"); p.rect(5, 14, 6, 2, "wood3"); p.rect(5, 16, 6, 1, "wood1")
    p.poly([(3, 18), (13, 18), (14, 23), (2, 23)], lambda x, y: tone("red", 4 - (y > 20) - (x > 11))); p.rect(2, 23, 12, 2, "wood3"); p.rect(2, 24, 12, 1, "wood1")
    for x in (2, 12): p.rect(x, 25, 2, 5, "wood3" if x < 5 else "wood2")
    p.outline(); return sh(p, 1, 13, 29, 2)
F("Chair", chair(), ["^", "#"])

def armchair():
    p = Pic(32, 32); g = "green"
    p.poly([(6, 20), (6, 7), (10, 3), (21, 3), (25, 7), (25, 20)], lambda x, y: tone(g, 3.4 - (x > 21) - (y > 14) * .6 + (y < 5)))
    for x, y in ((11, 8), (16, 8), (20, 8), (13, 12), (18, 12)): p.put(x, y, g + "1"); p.put(x - 1, y - 1, g + "4")
    p.oval(15.5, 19.5, 8, 4, lambda x, y: tone(g, 4 - (y > 20) - (x > 20) * .6)); p.rect(8, 20, 15, 6, g + "2"); p.rect(8, 22, 15, 1, g + "1"); p.rect(8, 25, 15, 2, "wood2")
    for x, v in ((2, 3.2), (22, 2.4)): p.rect(x, 13, 7, 14, tone(g, v)); p.oval(x + 3.5, 13.5, 4, 3, tone(g, v + 1)); p.oval(x + 3.5, 18, 2.4, 2.4, tone(g, v - 1)); p.put(x + 3, 17, tone(g, v + 1)); p.rect(x, 25, 7, 2, "wood3")
    q = Pic(32, 32); q.poly([(13, 13), (20, 11), (22, 18), (15, 20)], "gold3"); q.line(13, 13, 20, 11, "gold5"); q.line(16, 12, 18, 19, "red3"); q.outline(); p.stamp(q, 0, 0)
    for x in (3, 25): p.rect(x, 27, 3, 2, "wood1")
    p.outline(); return sh(p, 2, 28, 29, 2)
F("Armchair", armchair(), ["##", "##"])

def counter():
    p = Pic(48, 32); slab(p, 1, 7, 45, 9, 2); panel(p, 2, 17, 43, 12, "wood", 2)
    for x in (4, 18, 32): sunk(p, x, 19, 11, 8, "wood", 3); p.line(x + 2, 25, x + 8, 20, "wood4")
    p.poly([(17, 16), (30, 16), (30, 24), (23.5, 28), (17, 24)], lambda x, y: "gold4" if y < 18 else "teal2" if x < 27 else "teal1"); p.oval(23.5, 22, 2.6, 2.6, "gold4"); p.oval(23.5, 22, 1.4, 1.4, "gold2")
    p.rect(8, 3, 1, 8, "gold3"); p.rect(4, 3, 9, 1, "gold4"); p.rect(6, 11, 5, 2, "gold2"); p.oval(4.5, 8, 2.6, 1.4, "gold4"); p.oval(12.5, 6.6, 2.6, 1.4, "gold4"); p.put(4, 5, "gold2"); p.put(12, 4, "gold2"); p.put(8, 2, "gold5")
    p.rect(34, 3, 6, 9, "water4"); p.rect(34, 6, 6, 6, "red3"); p.rect(34, 3, 1, 9, "water5"); p.rect(33, 2, 8, 2, "wood4"); p.put(36, 8, "red4"); p.put(38, 7, "red2"); p.rect(42, 8, 3, 4, "gold3"); p.rect(42, 8, 1, 4, "gold5")
    p.poly([(18, 9), (26, 8), (28, 13), (19, 14)], "bone4"); p.line(20, 10, 25, 9, "bone2"); p.line(20, 12, 24, 11, "bone2"); p.oval(30, 13, 1.6, 1, "gold4"); p.oval(16, 12, 1.6, 1, "gold5")
    p.outline(); return sh(p, 1, 45, 29, 2)
F("Shop Counter", counter(), ["###", "###"])

def display():
    p = Pic(32, 32); panel(p, 3, 19, 26, 10, "wood", 2); p.rect(3, 19, 26, 2, "wood4"); sunk(p, 6, 23, 8, 4, "wood", 3); sunk(p, 18, 23, 8, 4, "wood", 3); p.rect(15, 22, 2, 3, "gold4"); p.put(15, 23, "ink")
    p.poly([(5, 4), (26, 4), (28, 19), (3, 19)], "purple1"); p.poly([(5, 4), (26, 4), (27, 10), (4, 10)], "purple2")
    for i in range(12): p.put(8 + i // 2, 16 - i, "purple3"); p.put(22 + i // 3, 16 - i, "purple3"); p.put(23 + i // 3, 16 - i, "purple3")                # shine on the glass
    p.ball(8.5, 14, 2.6, 2.6, "red", 2, 5); p.put(7, 13, "red5"); p.grid(13, 7, ["gGGGg", "g...g", "g...g", ".g.g.", "..b.."], dict(g="gold3", G="gold5", b="crystal4")); p.poly([(20, 13), (23, 11), (26, 13), (23, 17)], "crystal3"); p.line(20, 13, 23, 11, "crystal5"); p.rect(13, 15, 5, 1, "iron5"); p.put(18, 15, "gold3"); p.put(12, 15, "iron4")
    for a in ((5, 4, 26, 4), (5, 4, 3, 19), (26, 4, 28, 19), (3, 18, 28, 18)): p.line(*a, "gold4")
    p.line(27, 6, 28, 18, "gold2"); p.rect(3, 28, 26, 1, "wood0"); p.outline(); return sh(p, 2, 29, 29, 2)
F("Display Case", display(), ["##", "##"])

def desk():
    p = Pic(48, 32); slab(p, 2, 8, 43, 10, 2)
    for x in (3, 32):
        panel(p, x, 20, 12, 9, "wood", 2); panel(p, x + 1, 21, 10, 3, "wood", 3); panel(p, x + 1, 25, 10, 3, "wood", 3); p.put(x + 6, 22, "gold4"); p.put(x + 6, 26, "gold4")
    p.rect(15, 20, 17, 8, "dark0"); p.rect(15, 20, 17, 2, "wood2")
    for pts, c in (([(16, 9), (25, 8), (27, 15), (17, 16)], "bone4"), ([(24, 11), (32, 12), (31, 18), (23, 16)], "bone5")): p.poly([(a + 1, b + 1) for a, b in pts], "wood2"); p.poly(pts, c)
    for a in ((18, 10, 23, 10), (18, 12, 22, 12), (26, 13, 30, 14), (25, 15, 29, 16)): p.line(*a, "bone2")
    p.rect(35, 11, 4, 4, "blue1"); p.rect(35, 11, 4, 1, "blue3"); p.line(37, 10, 41, 3, "snow4"); p.line(38, 10, 42, 4, "snow2"); candle(p, 6, 7, 5); p.rect(4, 12, 6, 2, "gold3"); p.rect(4, 13, 6, 1, "gold1")
    p.rect(9, 13, 6, 3, "red3"); p.rect(9, 12, 6, 1, "bone5"); p.rect(10, 10, 6, 2, "green3"); p.rect(10, 9, 6, 1, "bone4"); p.rect(9, 15, 6, 1, "red1"); p.outline(); return sh(p, 2, 44, 29, 2)
F("Desk with Papers", desk(), ["###", "###"])

# ---- household things ----------------------------------------------------------
def clock():
    p = Pic(16, 48); p.poly([(2, 10), (3, 5), (8, 2), (13, 5), (14, 10)], lambda x, y: tone("wood", 4 - (x > 9) - (y == 9) * 2)); p.rect(7, 1, 2, 2, "gold4")
    panel(p, 2, 9, 12, 12, "wood", 3); p.oval(8, 14.5, 5, 5, "gold3"); p.oval(8, 14.5, 4, 4, "bone5"); p.line(8, 14, 8, 11, "ink"); p.line(8, 14, 10, 15, "ink")
    for x, y in ((7, 11), (4, 14), (11, 13), (7, 17)): p.put(x, y, "bone2")
    panel(p, 3, 21, 10, 17, "wood", 2); sunk(p, 5, 23, 6, 13, "dark", 1); p.line(8, 23, 9, 31, "gold3"); p.ball(9, 32, 1.9, 1.9, "gold", 2, 5); p.rect(6, 23, 1, 5, "gold2"); p.rect(6, 28, 1, 3, "gold4")
    panel(p, 2, 38, 12, 6, "wood", 3); p.rect(1, 37, 14, 1, "wood5"); p.rect(5, 40, 6, 2, "wood2"); p.rect(1, 44, 14, 1, "wood1"); p.outline(); return sh(p, 1, 13, 45, 2)
F("Grandfather Clock", clock(), ["^", "#", "#"])

def piano():
    p = Pic(48, 48); slab(p, 3, 6, 41, 5, 2, "dark", 3); panel(p, 4, 12, 39, 15, "dark", 2)
    sunk(p, 7, 15, 10, 9, "dark", 3); sunk(p, 31, 15, 10, 9, "dark", 3); p.poly([(18, 13), (30, 13), (31, 23), (17, 23)], "bone5"); p.line(24, 13, 24, 22, "bone2")
    for y in (15, 17, 19, 21): p.line(19, y, 22, y, "bone3"); p.line(26, y, 29, y, "bone3")
    for x, y in ((20, 16), (22, 18), (27, 18), (26, 15), (28, 20)): p.put(x, y, "ink")
    p.rect(17, 23, 14, 1, "gold3")
    p.rect(2, 26, 43, 8, "dark3"); p.rect(2, 26, 43, 1, "dark4"); p.rect(4, 27, 39, 5, "bone5"); p.rect(4, 31, 39, 1, "bone3")
    for i in range(13):
        x = 4 + i * 3; p.rect(x + 2, 27, 1, 5, "bone2")
        if i % 7 not in (2, 6): p.rect(x + 1, 27, 2, 3, "ink")
    p.rect(2, 33, 43, 2, "dark1"); panel(p, 6, 35, 35, 9, "dark", 1); p.rect(21, 42, 2, 2, "gold4"); p.rect(25, 42, 2, 2, "gold4")
    for x in (3, 40): p.rect(x, 34, 4, 11, "dark3"); p.rect(x, 34, 1, 11, "dark4"); p.rect(x + 3, 34, 1, 11, "dark1")
    candle(p, 8, 3, 5); p.ball(37, 6, 3, 3, "teal", 1, 5); p.grid(34, 1, ["p.r.p", ".g.g."], dict(p="pink4", r="red4", g="leaf3")); p.outline(); return sh(p, 2, 44, 45, 2)
F("Piano", piano(), ["^^^", "###", "###"])

def spinning_wheel():
    p = Pic(32, 32)
    p.line(6, 26, 5, 29, "wood3", 2); p.line(25, 21, 27, 28, "wood2", 2); p.line(15, 24, 16, 29, "wood2", 2); p.poly([(3, 24), (28, 19), (29, 22), (4, 27)], "wood3"); p.line(3, 24, 28, 19, "wood5")
    p.rect(19, 13, 2, 9, "wood4"); ring(p, 20, 12, 9.5, 10, 2, lambda x, y: tone("wood", 4.6 - (x + y - 24) * .09))
    for k in range(4): a = k * math.pi / 4 + .2; p.line(19.5 - 7 * math.cos(a), 11.5 - 7.4 * math.sin(a), 19.5 + 7 * math.cos(a), 11.5 + 7.4 * math.sin(a), "wood4" if k % 2 else "wood3")
    p.ball(20, 12, 2.2, 2.2, "gold", 2, 5)
    p.rect(6, 10, 2, 15, "wood3"); p.rect(6, 10, 1, 15, "wood4"); p.rect(4, 13, 6, 3, "red3"); p.rect(4, 13, 6, 1, "red4"); p.ball(7, 7, 3, 3.6, "bone", 2, 5); p.line(5, 7, 9, 6, "bone2"); p.outline()
    p.line(10, 14, 12, 13, "bone4"); return p.ground_shadow(17, 28, 14, 2.6)
F("Spinning Wheel", spinning_wheel(), ["^^", "##"])

def bathtub():
    p = Pic(48, 32)
    for x in (9, 35): p.rect(x, 25, 4, 4, "gold3"); p.rect(x, 25, 1, 4, "gold5"); p.rect(x, 28, 5, 1, "gold2")
    for y in range(12, 27):
        w = 20.5 - max(0, y - 18) ** 1.6 * .2
        for x in range(int(24 - w), int(24 + w)): p.put(x, y, tone("copper", 4.4 - abs((x - 17) / 18) * 2.2 - (y > 22) * .8))
    p.rect(42, 3, 2, 9, "gold3"); p.rect(38, 3, 6, 2, "gold4"); p.rect(38, 5, 2, 2, "gold2")
    p.oval(24, 12, 21, 7, "copper5"); p.oval(24, 12.4, 18.6, 5.4, "copper1"); p.oval(24, 13.4, 18, 4.4, "water3"); p.line(10, 14, 16, 15, "water5"); p.line(30, 16, 37, 15, "water5")
    for x, y, r in ((26, 11, 3), (31, 12, 3.4), (36, 11, 2.6), (29, 9.6, 2.4), (22, 13, 2)): p.ball(x, y, r, r * .8, "snow", 2, 5)
    q = Pic(48, 32); q.poly([(5, 8), (12, 6), (13, 20), (6, 21)], "red3"); q.line(5, 8, 12, 6, "red4"); q.line(6, 18, 12, 17, "plaster5"); q.outline(); p.stamp(q, 0, 0)
    p.outline(); return p.ground_shadow(26, 27, 19, 3.6)
F("Bathtub", bathtub(), ["###", "###"])

def pot(p, cx, y, w, h, r, band=None):
    for j in range(h):
        hw = w / 2 - j * .22
        for x in range(round(cx - hw), round(cx + hw)): p.put(x, y + j, tone(r, 4 - (x - cx + hw) / (2 * hw) * 2.6 - (j == 2) * 1.2))
    p.rect(round(cx - w / 2) - 1, y, w + 2, 2, r + "4"); p.rect(round(cx + w / 2) - 2, y, 3, 2, r + "2")
    if band: p.rect(round(cx - w / 2) + 1, y + h // 2 + 1, w - 2, 1, band)
def fern():
    p = Pic(16, 32); pot(p, 8, 20, 8, 9, "brick", "brick5"); q = Pic(16, 32)
    for (x1, y1, x2, y2), c in (((2, 11, 1, 18), 2), ((13, 10, 15, 17), 1), ((4, 6, 1, 10), 3), ((11, 5, 14, 8), 2), ((8, 4, 7, 2), 3), ((5, 14, 4, 20), 3), ((11, 14, 12, 20), 2)):
        for i in range(14):
            t = i / 13; x = 8 * (1 - t) ** 2 + 2 * t * (1 - t) * x1 + t * t * x2; y = 19 * (1 - t) ** 2 + 2 * t * (1 - t) * y1 + t * t * y2; w = 0 if t > .9 else 1
            q.put(x, y, tone("leaf", c + 1.5)); q.put(x + w, y + (i % 2), tone("leaf", c + .4)); q.put(x - w, y + (i % 2), tone("leaf", c + .9))
    q.outline(); p.stamp(q, 0, 0); p.outline(); return p.ground_shadow(9.4, 28, 6, 2.4)
F("Potted Fern", fern(), ["^", "#"])
def house_plant():
    p = Pic(32, 48); pot(p, 16, 33, 12, 12, "blue", "gold4"); p.line(16, 34, 15, 14, "wood3", 2); p.line(16, 26, 22, 17, "wood2")
    for x, y in ((13, 36), (17, 37), (20, 36)): p.put(x, y, "blue5")
    def leaf(cx, cy, a, l, w, v):
        q = Pic(32, 48)
        for y in range(48):
            for x in range(32):
                dx, dy = x + .5 - cx, y + .5 - cy; u = dx * math.cos(a) + dy * math.sin(a); s = -dx * math.sin(a) + dy * math.cos(a)
                if 0 <= u <= l and abs(s) <= w * math.sin(math.pi * min(1, (u / l) ** .8)) + .3: q.put(x, y, tone("leaf", v + (s < 0) - (abs(s) < .5) * 1.4))
        q.outline(); p.stamp(q, 0, 0)
    for a in ((14, 28, 2.9, 11, 3.4, 2), (18, 26, .1, 11, 3.4, 1.6), (15, 18, 3.5, 13, 4, 2.4), (20, 18, -.1, 10, 3.6, 2), (21, 17, -1, 12, 3.8, 2.6), (15, 15, -2.2, 12, 3.8, 3), (16, 16, -1.5, 13, 3.6, 3.4), (15, 22, 2.5, 9, 3, 3.2)): leaf(*a)
    p.outline(); return p.ground_shadow(18, 44, 10, 3)
F("Tall House Plant", house_plant(), ["^^", "^^", "##"])

def painting():
    p = Pic(16, 16); p.rect(1, 2, 14, 12, "gold3"); p.rect(1, 2, 14, 1, "gold5"); p.rect(1, 2, 1, 12, "gold4"); p.rect(1, 13, 14, 1, "gold1"); p.rect(14, 3, 1, 11, "gold1")
    p.rect(3, 4, 10, 8, "ice4"); p.rect(3, 4, 10, 1, "ice2"); p.poly([(3, 12), (3, 9), (6, 5), (9, 9), (10, 7), (13, 10), (13, 12)], "slate3"); p.line(5, 6, 6, 6, "snow5"); p.put(6, 5, "snow5"); p.rect(3, 10, 10, 2, "grass3"); p.line(6, 11, 9, 10, "water4"); p.put(11, 5, "gold5"); p.put(11, 10, "red3")
    p.outline(); p.put(7, 0, "iron3"); p.put(8, 0, "iron3"); return p
F("Hanging Painting", painting(), ["#"])
def wall_map():
    p = Pic(32, 16); p.poly([(2, 2), (30, 1), (29, 14), (3, 13)], lambda x, y: tone("straw", 4.4 - (smooth(x, y, 3, 5) < .3) - (y > 11)))
    p.poly([(5, 4), (12, 3), (15, 6), (12, 8), (13, 11), (7, 11), (5, 8)], "moss3"); p.poly([(18, 4), (26, 3), (27, 8), (22, 12), (18, 9)], "moss3"); p.line(5, 4, 12, 3, "moss4"); p.line(18, 4, 26, 3, "moss4")
    p.grid(7, 5, [".a..", "aba.", "...a"], dict(a="dirt1", b="dirt4")); p.grid(23, 5, [".a.", "aba"], dict(a="leaf1", b="leaf3"))
    for x, y in ((10, 9), (13, 9), (15, 8), (17, 7)): p.put(x, y, "red2")
    p.grid(19, 6, ["r.r", ".r.", "r.r"], dict(r="red3")); p.grid(15, 11, [".b.", "bBb"], dict(b="blue2", B="blue4"))
    p.outline()
    for x, y in ((3, 2), (28, 2), (4, 12), (27, 13)): p.put(x, y, "red4"); p.put(x + 1, y + 1, "red1")
    return p
F("Wall Map", wall_map(), ["##"])

# ---- rugs (you walk on them) -----------------------------------------------------
def wide_rug():
    p = Pic(64, 48)
    for y in range(3, 45):
        for x in range(4, 60):
            e = min(x - 4, 59 - x, y - 3, 44 - y); a, b = abs(x - 31.5), abs(y - 23.5); m = a * .62 + b
            c = "red2" if e < 1 else "gold3" if e < 2 else "blue2" if e < 7 else "gold3" if e < 8 else "red3"
            if 3 <= e < 6 and (x + y) % 8 in (0, 1): c = "blue4"
            if e >= 8:
                if m > 25.5: c = "teal2" if (x + y) % 6 else "teal3"
                elif m > 24: c = "gold4"
                elif m < 4: c = "gold5"
                elif m < 7: c = "blue2"
                elif m < 8.2: c = "gold4"
                elif 13 < m < 14.4 and int(a + b) % 4 < 3: c = "red4"
                elif m > 21: c = "red2"
            p.put(x, y, c)
    for y in range(4, 44, 2): p.rect(1, y, 3, 1, "bone4"); p.put(1, y + 1, "bone2"); p.rect(60, y, 3, 1, "bone3"); p.put(62, y + 1, "bone2")
    p.line(4, 45, 59, 45, "red0"); return p
F("Wide Rug", wide_rug(), ["....", "....", "...."])
def round_rug():
    p = Pic(48, 48)
    for y in range(48):
        for x in range(48):
            dx, dy = x - 23.5, y - 23.5; d = math.hypot(dx, dy); a = math.atan2(dy, dx); w = math.cos(a * 8)
            if d > 21.5 + w * 1.2: continue
            c = "green1" if d > 20.5 + w * 1.2 else "bone4" if d > 18 else "green3" if d > 12.5 + w * 2 else "gold4" if d > 11.4 + w * 2 else "green2" if d > 7 + w else "bone4" if d > 3 else "red3"
            if 18 < d < 20 and int((a + 4) * 11) % 3 == 0: c = "red3"
            p.put(x, y, c)
    q = p.copy()
    for y in range(47):
        for x in range(48):
            if q.solid(x, y) and not q.solid(x, y + 1): p.put(x, y + 1, "green0")
    return p
F("Round Rug", round_rug(), ["...", "...", "..."])
def carpet(end):
    p = Pic(32, 16); p.rect(2, 0, 28, 16, "red2")
    for x, c in ((2, "red1"), (3, "gold3"), (4, "gold4"), (5, "red1"), (26, "red1"), (27, "gold4"), (28, "gold3"), (29, "red1")): p.rect(x, 0, 1, 16, c)
    p.rect(6, 0, 20, 16, "red3"); p.rect(24, 0, 2, 16, "red2")
    if not end:
        for y in range(16):
            for x in range(6, 26):
                d = min(abs(x - a) + abs(y - b) for a, b in ((15.5, 7.5), (7.5, -.5), (7.5, 15.5), (23.5, -.5), (23.5, 15.5)))
                if d <= 1: p.put(x, y, "gold4")
                elif 3 <= d <= 4: p.put(x, y, "red2")
    else:
        p.a[13:] = 0; p.rect(3, 10, 26, 1, "gold4"); p.rect(3, 11, 26, 1, "gold3"); p.rect(2, 12, 28, 1, "red1")
        for x in range(2, 30, 2): p.rect(x, 13, 1, 2, "gold4"); p.put(x, 15, "gold2"); p.put(x + 1, 13, "gold2")
        p.grid(12, 2, ["...gg...", ".g.gg.g.", "g.gGGg.g", "gggGGggg", ".gg..gg."], dict(g="gold3", G="gold5"))
    return p
F("Red Carpet Middle", carpet(False), [".."]); F("Red Carpet End", carpet(True), [".."])

# ---- armory, forge and study -------------------------------------------------------
def weapon_rack():
    p = Pic(32, 32)
    for x in (2, 26): p.rect(x, 7, 4, 21, "wood3"); p.rect(x, 7, 1, 21, "wood4"); p.rect(x + 3, 7, 1, 21, "wood1"); p.rect(x, 6, 4, 2, "wood5"); p.rect(x - 1, 27, 6, 2, "wood2")
    for y in (11, 22): p.rect(3, y, 26, 3, "wood3"); p.rect(3, y, 26, 1, "wood5"); p.rect(3, y + 2, 26, 1, "wood1")
    q = Pic(32, 32)
    q.rect(7, 7, 2, 12, "iron4"); q.rect(7, 7, 1, 12, "iron5"); q.put(7, 6, "iron5"); q.rect(5, 19, 6, 1, "gold4"); q.rect(7, 20, 2, 4, "red2"); q.rect(7, 24, 2, 1, "gold4")
    q.rect(14, 3, 1, 24, "wood5"); q.rect(15, 3, 1, 24, "wood3"); q.poly([(16, 5), (19, 2), (20, 7), (19, 13), (16, 10)], "iron4"); q.line(19, 2, 19, 12, "iron5"); q.rect(16, 5, 1, 5, "iron2")
    q.rect(24, 6, 1, 21, "wood5"); q.poly([(24.5, 0), (27, 4), (24.5, 8), (22, 4)], "iron4"); q.line(24, 1, 24, 6, "iron5"); q.rect(23, 8, 3, 2, "red3")
    q.outline(); p.stamp(q, 0, 0)
    p.outline(); return sh(p, 1, 30, 29, 1)
F("Weapon Rack", weapon_rack(), ["^^", "##"])

def armor_stand():
    p = Pic(16, 32); p.rect(7, 18, 2, 11, "wood3"); p.rect(8, 18, 1, 11, "wood1"); p.rect(3, 28, 10, 2, "wood3"); p.rect(3, 28, 10, 1, "wood4")
    p.grid(1, 2, ["......RR......", ".....RrrR.....", "....4555r.....", "...45554433...", "...45544332...", "...50000001...", "...45504331...", "....450321....", "..5544443332..", ".545gGggg2333.", "45445554332233", "44.455444322.3", "34.455443322.2", "23.345444321.1", "...34443321...", "...wWwwwwwv...", "...34433221...", "..3432.23211..", "..321...2221.."],
           {"0": "iron0", "1": "iron1", "2": "iron2", "3": "iron3", "4": "iron4", "5": "iron5", "R": "red4", "r": "red3", "g": "gold3", "G": "gold5", "w": "wood3", "W": "gold4", "v": "wood1"})
    p.outline(); return p.ground_shadow(9, 29, 6, 2)
F("Armor Stand", armor_stand(), ["^", "#"])

def dummy():
    p = Pic(16, 32); p.rect(7, 20, 2, 9, "wood3"); p.rect(8, 20, 1, 9, "wood1"); p.poly([(2, 30), (7, 26), (9, 26), (14, 30)], "wood2"); p.rect(1, 12, 14, 2, "wood4"); p.rect(1, 13, 14, 1, "wood2")
    p.ball(8, 7, 4, 4.4, "straw", 1, 5, 3); p.rect(5, 11, 6, 1, "red3"); p.line(5, 6, 6, 7, "wood0"); p.line(6, 6, 5, 7, "wood0"); p.line(9, 6, 10, 7, "wood0"); p.line(10, 6, 9, 7, "wood0"); p.line(6, 9, 9, 9, "wood1")
    p.ball(8, 17, 5, 6, "straw", 1, 5, 7); p.oval(8, 17, 3.4, 3.4, "plaster5"); ring(p, 8, 17, 3.5, 3.5, 1, "red3"); p.rect(7, 16, 2, 2, "red3"); p.rect(4, 21, 8, 1, "wood1")
    for x, y in ((0, 11), (14, 11)): p.rect(x, y, 2, 4, "straw4"); p.put(x + 1, y + 3, "straw2"); p.put(x, y + 1, "straw5")
    p.line(11, 14, 13, 20, "straw5"); p.put(5, 2, "straw4"); p.put(8, 1, "straw5"); p.put(11, 3, "straw3"); p.outline(); return p.ground_shadow(9.4, 29.4, 6, 2)
F("Training Dummy", dummy(), ["^", "#"])

def forge(k):
    p = Pic(48, 48); st = lambda x, y: brickset("stone", x, y, 7, 8, 5, 2.4)
    fill(p, 13, 0, 17, 10, lambda x, y: brickset("brick", x, y, 3, 6, 3, 3)); p.rect(27, 0, 3, 10, "brick1")
    p.poly([(12, 8), (31, 8), (40, 21), (3, 21)], lambda x, y: tone("copper", 3.4 - (x - 10) / 14 + (y < 10) + (y % 6 == 0) * .6)); p.rect(3, 20, 38, 2, "copper4"); p.rect(3, 22, 38, 1, "copper0")
    for x in range(6, 40, 5): p.put(x, 21, "copper5")
    p.rect(5, 23, 4, 8, "stone2"); p.rect(5, 23, 1, 8, "stone4"); p.rect(35, 23, 4, 8, "stone2"); p.rect(38, 23, 1, 8, "stone1"); p.rect(9, 23, 26, 8, "brick0")
    for x in range(9, 35):
        for y in range(23, 31):
            if math.hypot((x - 21.5) * .62, y - 31) < (7, 7.8, 7.4)[k]: p.put(x, y, "brick1")
    fill(p, 3, 30, 38, 14, st); p.rect(3, 29, 38, 2, "stone4"); p.rect(3, 29, 38, 1, "stone5"); p.rect(39, 31, 2, 13, "stone1")
    p.oval(22, 31, 13, 3, "dark0")
    for x in range(10, 34):              # glowing coals
        for y in range(29, 33):
            if ((x - 21.5) / 12) ** 2 + ((y - 31) / 2.6) ** 2 < 1: p.put(x, y, tone("lava", 1.5 + noise(x // 2, y // 2 + k * 5, 4) * 3.4))
    flame(p, 15, 30, 6, 7, k); flame(p, 27, 30, 6, 8, (k + 1) % 3); flame(p, 21, 30, 8, 11, (k + 2) % 3)
    p.oval(22, 41, 8, 6, "stone4"); p.oval(22, 41, 6, 4.6, "dark0"); p.rect(14, 41, 16, 3, "stone2"); p.rect(16, 41, 12, 3, "dark0"); p.ball(20, 42.4, 2, 1.6, "dark", 1, 3); p.ball(24, 42.4, 2.4, 1.6, "dark", 1, 4)
    q = Pic(48, 48)                      # anvil on its block, with a hot blade
    q.rect(35, 38, 9, 7, "wood3"); q.rect(35, 38, 9, 1, "wood5"); q.rect(42, 38, 2, 7, "wood1"); q.rect(37, 34, 5, 4, "iron2"); q.rect(33, 31, 12, 3, "iron3"); q.rect(33, 30, 12, 1, "iron5"); q.put(32, 31, "iron4"); q.put(31, 30, "iron4"); q.put(32, 30, "iron5"); q.rect(36, 37, 7, 1, "iron1")
    q.rect(36, 29, 9, 1, ("lava4", "lava5", "lava3")[k]); q.rect(34, 29, 2, 1, "wood2"); q.outline(); p.stamp(q, 0, 0)
    p.outline(); return sh(p, 3, 43, 45, 2)
F("Forge", [forge(k) for k in range(3)], ["^^^", "###", "###"], fps=6)

def grindstone():
    p = Pic(32, 32)
    for x0, x1, c in ((6, 9, "wood3"), (24, 21, "wood2")): p.line(x1, 14, x0, 28, c, 3); p.line(x1, 14, x0, 28, "wood4" if c == "wood3" else "wood3")
    p.rect(6, 23, 20, 3, "wood3"); p.rect(6, 23, 20, 1, "wood5"); p.rect(6, 25, 20, 1, "wood1")
    p.oval(17.5, 13, 9.5, 10.5, "stone1"); p.oval(15, 13, 9.5, 10.5, lambda x, y: tone("stone", 4.7 - (x + y - 14) * .09)); ring(p, 15, 13, 9.5, 10.5, 1, lambda x, y: "stone5" if x + y < 28 else "stone2"); ring(p, 15, 13, 6.5, 7.4, 1, "stone3")
    p.ball(15, 13, 2.4, 2.4, "iron", 1, 5); p.line(15, 13, 5, 16, "iron3"); p.line(4, 16, 4, 20, "wood4", 2)
    for x, y in ((20, 7), (10, 17), (18, 19)): p.put(x, y, "stone2"); p.put(x + 1, y, "stone2")
    p.rect(25, 17, 5, 6, "wood3"); p.rect(25, 17, 5, 1, "water4"); p.rect(25, 19, 5, 1, "iron3"); p.rect(29, 18, 1, 5, "wood1"); p.outline(); return sh(p, 4, 28, 29, 2)
F("Grindstone", grindstone(), ["##", "##"])

def bottle(p, x, y, c, w=4, h=5):
    p.rect(x + w // 2 - 1, y - 3, 2, 3, "ice3"); p.rect(x + w // 2 - 1, y - 4, 2, 1, "wood4"); p.rect(x, y, w, h, c + "3"); p.rect(x, y, 1, h, c + "4"); p.rect(x + w - 1, y, 1, h, c + "2"); p.rect(x, y, w, 1, "ice4"); p.put(x + 1, y + 1, c + "5")
def alchemy():
    p = Pic(48, 48); slab(p, 2, 21, 43, 11, 2, "oldwood", 3)
    for x in (4, 39): p.rect(x, 34, 4, 11, "oldwood2"); p.rect(x, 34, 1, 11, "oldwood3"); p.rect(x + 3, 34, 1, 11, "oldwood1")
    p.rect(8, 39, 31, 2, "oldwood3"); p.rect(8, 40, 31, 1, "oldwood1"); p.ball(16, 36.4, 3, 2.6, "bone", 2, 5); p.put(15, 36, "ink"); p.put(17, 36, "ink"); p.rect(24, 35, 9, 2, "purple3"); p.rect(24, 37, 9, 2, "red3"); p.rect(24, 36, 9, 1, "purple1"); p.rect(32, 35, 1, 4, "bone4")
    p.rect(11, 6, 22, 2, "oldwood4"); p.rect(11, 8, 22, 1, "oldwood1"); p.rect(11, 6, 2, 17, "oldwood3"); p.rect(31, 6, 2, 17, "oldwood2")                              # rack with hanging glass
    q = Pic(48, 48)
    q.ball(22, 18, 5, 5, "crystal", 3, 5); q.oval(22, 19.4, 4.4, 3.2, "green3"); q.line(18, 18, 25, 18, "green5"); q.rect(21, 10, 3, 4, "crystal4"); q.line(23, 10, 33, 12, "crystal4"); q.line(33, 12, 37, 18, "crystal4"); q.ball(38, 22, 3.4, 3.4, "pink", 2, 5); q.put(20, 15, "crystal5")
    q.rect(20, 24, 5, 3, "copper3"); q.rect(20, 24, 5, 1, "lava4"); q.put(22, 23, "lava5")
    bottle(q, 13, 23, "purple"); bottle(q, 5, 25, "red", 5, 5); bottle(q, 29, 26, "gold", 4, 4); q.outline(); p.stamp(q, 0, 0)
    p.poly([(32, 27), (41, 26), (43, 30), (33, 31)], "bone4"); p.line(34, 28, 40, 27, "bone2"); p.line(34, 30, 41, 29, "bone2")
    p.ball(17, 4, 2, 2, "leaf", 2, 5); p.ball(27, 3.6, 2.4, 2, "moss", 2, 5); p.outline(); return sh(p, 2, 44, 45, 2)
F("Alchemy Table", alchemy(), ["^^^", "###", "###"])

def crystal_ball():
    p = Pic(32, 32)
    p.oval(16, 18, 13, 5, "purple4")
    for x in range(3, 29):               # cloth in folds
        d = math.sqrt(max(0, 1 - ((x - 15.5) / 13) ** 2)) * 5; y1 = 26 + d * .55 + (x % 5 < 2)
        for y in range(int(18 + d), int(y1) + 1): p.put(x, y, "gold4" if y >= int(y1) - 1 and x % 5 else tone("purple", 3.2 + math.sin(x * 1.25) * .9 - (x > 22)))
    p.oval(16, 17.5, 12, 4.2, "purple3"); p.grid(5, 16, ["g...", "gg..", ".ggg"], dict(g="gold4")); p.put(24, 17, "gold5"); p.put(26, 18, "gold3")
    q = Pic(32, 32); q.poly([(11, 20), (13, 15), (20, 15), (22, 20)], lambda x, y: tone("gold", 4.4 - (x - 11) * .22)); q.rect(10, 19, 13, 2, "gold2"); q.rect(10, 19, 13, 1, "gold4")
    q.ball(16, 9, 8, 8, "crystal", 1, 5); q.grid(11, 8, ["..pp....", ".pppPp..", "..pPPPp.", "....pp.."], dict(p="purple4", P="pink4")); q.grid(11, 3, [".ww", "ww.", "w.."], dict(w="crystal5")); q.outline(); p.stamp(q, 0, 0)
    p.outline(); halo(p, 16, 9, 12, "crystal4", 60); return p.ground_shadow(18, 28, 13, 3)
F("Crystal Ball Table", crystal_ball(), ["##", "##"])

def telescope():
    p = Pic(32, 48)
    for x1, c in ((5, "wood3"), (26, "wood2"), (16, "wood4")): p.line(16, 25, x1, 44 + (x1 == 16), c, 2); p.put(x1, 45, "gold3")
    p.rect(12, 34, 9, 1, "gold3"); p.ball(16.5, 25, 3.2, 3, "gold", 1, 5)
    def tub(x0, y0, x1, y1, w, r, lo, hi):
        L = math.hypot(x1 - x0, y1 - y0); ux, uy = (x1 - x0) / L, (y1 - y0) / L
        for y in range(48):
            for x in range(32):
                dx, dy = x + .5 - x0, y + .5 - y0; u = dx * ux + dy * uy; s = dx * uy - dy * ux
                if 0 <= u <= L and abs(s) <= w: p.put(x, y, tone(r, hi - (s + w) / (2 * w) * (hi - lo)) if s * ux >= -99 else r)
    tub(4, 31, 10, 25, 2.2, "gold", 1, 5); tub(8, 27, 18, 17, 3.4, "blue", 1, 4.6); tub(16, 19, 26, 9, 4.6, "blue", 1, 4.6)
    tub(15, 20, 17, 18, 5, "gold", 1, 5); tub(24.5, 10.5, 27, 8, 5.8, "gold", 1, 5); p.line(23, 4, 30, 11, "crystal4", 2); p.line(24, 4, 27, 7, "crystal5")
    p.put(20, 13, "gold4"); p.put(21, 16, "gold4"); p.put(12, 22, "gold4"); p.outline(); return p.ground_shadow(18, 45, 12, 2.6)
F("Telescope", telescope(), ["^^", "^^", "##"])

def globe():
    p = Pic(32, 32); p.rect(15, 23, 3, 5, "wood3"); p.rect(17, 23, 1, 5, "wood1"); p.oval(16.5, 28, 8, 2.4, "wood3"); p.oval(16, 27.2, 7, 1.6, "wood4")
    p.ball(16, 13, 9.4, 9.4, "blue", 1, 5)
    for pts in ([(10, 7), (15, 5), (17, 9), (14, 11), (15, 15), (11, 17), (9, 12)], [(20, 8), (24, 9), (25, 14), (21, 16), (18, 12)], [(15, 19), (21, 18), (19, 21)]):
        p.poly(pts, lambda x, y: tone("moss", 5 - (x + y - 14) * .13) if p.solid(x, y) else None)
    p.line(11, 10, 12, 13, "straw4"); p.put(22, 11, "straw3")
    for y in range(32):                  # brass ring around it
        for x in range(32):
            d = math.hypot(x + .5 - 16, y + .5 - 13)
            if 10.4 < d < 12.2 and (x < 12 or y > 16 or y < 4) and x < 25: p.put(x, y, tone("gold", 4.4 - (x + y - 12) * .07))
    p.ball(18.6, 2, 1.8, 1.8, "gold", 2, 5); p.outline(); return p.ground_shadow(18.5, 28.6, 9, 2.4)
F("Globe", globe(), ["^^", "##"])

# ---- halls and crypts --------------------------------------------------------------
def throne():
    p = Pic(32, 48)
    for i, (x, y, w) in enumerate(((3, 37, 26), (1, 41, 30))): p.rect(x, y, w, 2, "stone4"); p.rect(x, y, w, 1, "stone5"); p.rect(x, y + 2, w, 2 + i, "stone2"); p.rect(x, y + 3 + i, w, 1, "stone1")
    p.poly([(6, 34), (6, 10), (11, 5), (20, 5), (25, 10), (25, 34)], lambda x, y: tone("gold", 4 - (x > 15) - (x > 22)))
    p.poly([(9, 30), (9, 12), (12, 8), (19, 8), (22, 12), (22, 30)], lambda x, y: tone("red", 3 - (x > 19) + (x == 9)))
    for x, y in ((13, 12), (18, 12), (15, 16), (11, 18), (20, 18), (13, 21), (18, 21)): p.put(x, y, "red1"); p.put(x - 1, y - 1, "red4")
    p.grid(9, 0, ["......gg......", "g.....GG.....g", "gg...gjjg...gg", "gGg.gGjJGg.gGg", ".gGgGGGGGGgGg.", "..gggggggggg.."], dict(g="gold3", G="gold5", j="crystal3", J="crystal2"))
    p.poly([(7, 24), (24, 24), (25, 30), (6, 30)], lambda x, y: tone("red", 4 - (y > 27) - (x > 21))); p.rect(6, 30, 20, 2, "gold4"); p.rect(6, 32, 20, 5, "gold2"); p.rect(8, 33, 16, 3, "red2"); p.rect(14, 33, 4, 3, "gold4"); p.put(15, 34, "red3"); p.put(16, 34, "red3")
    for x, c in ((2, 4), (25, 3)): p.rect(x, 22, 5, 15, "gold" + str(c - 1)); p.rect(x, 22, 1, 15, "gold" + str(c)); p.rect(x + 4, 23, 1, 14, "gold1"); p.ball(x + 2.5, 21.5, 3.2, 2.8, "gold", 1, 5); p.rect(x + 1, 26, 3, 7, "gold1"); p.rect(x + 1, 33, 3, 1, "gold5")
    p.rect(12, 37, 8, 8, "red3"); p.rect(12, 40, 8, 1, "red1"); p.rect(12, 37, 1, 8, "gold4"); p.rect(19, 37, 1, 8, "gold3"); p.outline(); return sh(p, 1, 30, 45, 1)
F("Throne", throne(), ["^^", "##", "##"])

def altar():
    p = Pic(48, 32); p.rect(3, 10, 41, 8, "stone4"); p.rect(3, 10, 41, 1, "stone5"); p.rect(3, 18, 41, 3, "stone3"); p.rect(3, 20, 41, 1, "stone1"); p.rect(6, 21, 35, 6, "stone2"); p.rect(39, 21, 2, 6, "stone1"); p.rect(4, 26, 39, 3, "stone3"); p.rect(4, 26, 39, 1, "stone4")
    for x in (9, 34): p.rect(x, 21, 4, 5, "stone3"); p.rect(x, 21, 1, 5, "stone4")
    p.rect(15, 10, 17, 9, "purple3"); p.poly([(15, 18), (32, 18), (32, 24), (23.5, 28), (15, 24)], lambda x, y: tone("purple", 2.6 - (x > 28))); p.rect(15, 10, 1, 14, "gold4"); p.rect(31, 10, 1, 14, "gold3"); p.line(16, 24, 23, 27, "gold4"); p.line(24, 27, 31, 24, "gold3")
    p.grid(21, 19, ["..g..", ".gGg.", "gGGGg", ".gGg.", "..g.."], dict(g="gold3", G="gold5"))
    p.poly([(18, 11), (23, 12), (23, 16), (17, 15)], "bone5"); p.poly([(24, 12), (29, 11), (30, 15), (24, 16)], "bone4")                                    # open book
    for x, y in ((19, 13), (19, 14), (26, 13), (26, 14)): p.line(x, y, x + 2, y, "bone2")
    for i, (x, h) in enumerate(((6, 6), (10, 4), (35, 4), (40, 7))): candle(p, x, 14 - h, h, i % 3); p.rect(x - 1, 14, 4, 1, "bone3")
    p.outline(); return sh(p, 3, 44, 29, 2)
F("Altar with Candles", altar(), ["###", "###"])

def sarcophagus():
    p = Pic(32, 48); r = "warmstone"
    p.poly([(7, 5), (23, 5), (27, 11), (27, 36), (3, 36), (3, 11)], r + "3"); p.poly([(8, 7), (22, 7), (25, 12), (25, 34), (5, 34), (5, 12)], r + "4"); p.line(7, 5, 23, 5, r + "5"); p.line(3, 11, 7, 5, r + "5"); p.rect(25, 12, 1, 23, r + "2"); p.rect(5, 34, 21, 1, r + "2")
    p.rect(3, 36, 25, 8, r + "2"); p.rect(3, 36, 25, 1, r + "1"); p.rect(3, 43, 25, 1, r + "0"); p.rect(26, 37, 2, 7, r + "1")
    for x in (6, 13, 20): sunk(p, x, 38, 5, 4, r, 2)
    q = Pic(32, 48)                     # the king, carved in stone
    q.oval(15.5, 14, 4, 4.4, r + "4"); q.grid(11, 7, ["g.g.g.g.g", "ggggggggg", "GgGgGgGgG"], dict(g="gold4", G="gold2")); q.line(13, 14, 14, 14, r + "1"); q.line(17, 14, 18, 14, r + "1"); q.line(15, 15, 15, 16, r + "2"); q.poly([(12, 16), (19, 16), (18, 21), (15.5, 23), (13, 21)], r + "3")
    q.poly([(9, 20), (12, 19), (19, 19), (22, 20), (21, 32), (10, 32)], lambda x, y: tone(r, 3.6 - (x > 17) - (x % 4 == 1) * .8)); q.poly([(12, 18), (19, 18), (18, 22), (15.5, 24), (13, 22)], r + "4"); q.line(14, 20, 15, 22, r + "2"); q.line(17, 20, 16, 22, r + "2")
    q.rect(15, 23, 2, 9, "iron4"); q.rect(16, 23, 1, 9, "iron2"); q.rect(12, 25, 8, 1, "gold3"); q.rect(13, 26, 6, 2, r + "5"); q.put(15, 27, r + "2"); q.outline(r + "1"); p.stamp(q, 0, 0)
    for a in ((24, 14, 22, 17), (22, 17, 24, 20)): p.line(*a, r + "1")
    p.grid(3, 30, ["g..", "gGg", "ggG"], dict(g="moss2", G="moss4")); p.outline(); return sh(p, 3, 28, 45)
F("Sarcophagus", sarcophagus(), ["##", "##", "##"])

def coffin():
    p = Pic(32, 48)
    q = Pic(32, 48); q.poly([(22, 10), (27, 9), (30, 18), (29, 40), (24, 43)], lambda x, y: tone("wood", 3.4 - (x > 27) - (x % 4 == 3) * 1.2)); q.line(22, 10, 24, 42, "wood5"); q.rect(25, 20, 3, 1, "iron4"); q.rect(26, 18, 1, 8, "iron4"); q.outline(); p.stamp(q, 0, 0)   # lid leaning on it
    p.poly([(8, 4), (18, 4), (23, 13), (20, 38), (6, 38), (3, 13)], "wood4"); p.poly([(9, 6), (17, 6), (21, 13), (18, 36), (8, 36), (5, 13)], "dark0"); p.poly([(9, 9), (17, 9), (20, 14), (17.6, 36), (8.4, 36), (6, 14)], lambda x, y: tone("red", 1 + ((x + y) % 5 == 0 or (x - y) % 5 == 0) * .0 + (x > 8)))
    p.poly([(6, 38), (20, 38), (20, 44), (6, 44)], "wood2"); p.rect(6, 38, 15, 1, "wood5"); p.rect(6, 43, 15, 1, "wood0"); p.rect(9, 40, 2, 2, "iron3"); p.rect(16, 40, 2, 2, "iron3")
    p.grid(8, 9, ["..bbbbb..", ".bBBBBBb.", ".bkkBkkb.", ".bkkBkkb.", "..bBkBb..", "...bBb...", "...bkb...", "..a.b.a..", ".bbbBbbb.", "b..aba..b", "b.bbBbb.b", "b..aba..b", "bb.bBb.bb", ".bb.b.bb.", "...bbb...", "..bbBbb..", "..b...b..", "..b...b..", "..b...b..", "..a...a..", "..b...b..", "..b...b..", "..b...b..", ".bb...bb."], dict(b="bone4", B="bone5", a="bone2", k="dark0"))
    p.darken(lambda x, y: 6 <= y < 9 and 8 < x < 18, .7); p.outline(); return sh(p, 5, 27, 45)
F("Open Coffin", coffin(), ["##", "##", "##"])

def candle_stand(k):
    p = Pic(16, 32); p.rect(7, 10, 2, 17, "gold3"); p.rect(8, 10, 1, 17, "gold1"); p.ball(8, 18, 2, 2, "gold", 1, 5); p.poly([(3, 30), (7, 26), (9, 26), (13, 30), (10, 30), (8, 28), (6, 30)], "gold3")
    p.line(2, 11, 4, 14, "gold4"); p.line(4, 14, 11, 14, "gold3"); p.line(11, 14, 13, 11, "gold2"); p.rect(1, 10, 4, 1, "gold5"); p.rect(11, 10, 4, 1, "gold4"); p.rect(6, 9, 4, 1, "gold5")
    for i, (x, y, h) in enumerate(((2, 6, 4), (12, 6, 4), (7, 4, 5))): candle(p, x, y, h, (k + i) % 3)
    p.outline(); halo(p, 8, 6, (8, 9.5, 8.8)[k]); return p.ground_shadow(9, 29.6, 5.4, 1.8)
F("Candle Stand", [candle_stand(k) for k in range(3)], ["^", "#"], fps=6)

def brazier(k):
    p = Pic(32, 32); flame(p, 11, 15, 8, 9, (k + 1) % 3); flame(p, 21, 15, 8, 10, (k + 2) % 3); flame(p, 16, 16, 11, 14, k)
    for x0, x1, c in ((9, 6, "iron3"), (22, 25, "iron2"), (15, 15, "iron3")): p.line(x0, 20, x1, 29, c, 2)
    p.rect(9, 26, 14, 1, "iron3")
    for y in range(15, 24):
        w = 12 * math.sqrt(max(0, 1 - ((y - 15) / 9) ** 2))
        for x in range(round(16 - w), round(16 + w)): p.put(x, y, tone("iron", 3.8 - (x - 6) / 8 - (y > 20) * .6))
    for x in range(5, 27): p.put(x, 14, "lava4" if noise(x, k, 2) > .5 else "lava2")
    p.rect(3, 15, 26, 2, "iron3"); p.rect(3, 15, 26, 1, "iron5"); p.rect(24, 16, 5, 1, "iron1")
    for x in (7, 12, 18, 23): p.put(x, 18, "gold4"); p.put(x, 19, "gold2")
    p.outline()
    for x, y in (((8, 5), (22, 3), (18, 1)), ((10, 3), (24, 5), (13, 1)), ((7, 7), (20, 1), (25, 7)))[k]: p.put(x, y, "lava4")
    halo(p, 16, 12, (13, 15, 14)[k]); return p.ground_shadow(18, 28.6, 11, 2.8)
F("Brazier", [brazier(k) for k in range(3)], ["^^", "##"], fps=6)

def statue():
    p = Pic(32, 48); r = "stone"
    panel(p, 5, 36, 22, 8, r, 2); p.rect(3, 33, 26, 3, r + "4"); p.rect(3, 33, 26, 1, r + "5"); p.rect(3, 43, 26, 2, r + "3"); p.rect(3, 44, 26, 1, r + "1"); sunk(p, 10, 38, 12, 4, r, 2); p.line(12, 40, 19, 40, r + "4")
    q = Pic(32, 48)
    for s, v in ((-1, 3), (1, 2)):      # stone wings folded high behind the shoulders
        for i, (a, b, w) in enumerate(((11, 5, 3), (9, 11, 4), (7, 18, 4))): q.poly([(16 + s * 4, 15 + i * 2), (16 + s * a, 4 + b - 3), (16 + s * (a + w * .6), 10 + b), (16 + s * 5, 22 + i * 2)], tone(r, v - i * .5 + (i == 0))); q.line(16 + s * 4, 15 + i * 2, 16 + s * a, 1 + b, tone(r, v + 1.5 - i * .5))
    q.outline(); p.stamp(q, 0, 0); q = Pic(32, 48)
    q.poly([(11, 16), (21, 16), (22, 33), (9, 33)], lambda x, y: tone(r, 3.8 - (x > 16) - (x > 19) * .8 - ((x + (y > 25)) % 4 == 0) * .9)); q.oval(11, 17, 3, 2.6, r + "4"); q.oval(21, 17, 3, 2.6, r + "2"); q.rect(9, 18, 3, 7, r + "3"); q.rect(20, 18, 3, 7, r + "1"); q.poly([(10, 24), (15, 22), (17, 22), (22, 24), (17, 26), (15, 26)], r + "4")
    q.poly([(12, 13), (12, 7), (15.5, 3), (19.5, 7), (19.5, 13), (16, 16)], lambda x, y: tone(r, 4.4 - (x > 15) - (x > 17))); q.rect(13, 9, 6, 1, r + "0"); q.put(14, 9, "crystal4"); q.put(17, 9, "crystal4"); q.rect(15, 10, 2, 4, r + "1"); q.line(15, 2, 15, 6, r + "5")
    q.outline(); p.stamp(q, 0, 0); q = Pic(32, 48)
    q.rect(15, 23, 2, 11, r + "4"); q.rect(16, 23, 1, 11, r + "2"); q.rect(12, 21, 8, 2, r + "4"); q.rect(12, 22, 8, 1, r + "2"); q.rect(15, 17, 2, 4, r + "3"); q.put(15, 16, r + "5"); q.outline(); p.stamp(q, 0, 0)
    p.grid(3, 31, [".g...", "gGg..", "gggG."], dict(g="moss2", G="moss4")); p.grid(22, 35, ["gG", "gg", ".g"], dict(g="moss2", G="moss3")); p.outline(); return sh(p, 2, 29, 45, 2)
F("Stone Guardian Statue", statue(), ["^^", "^^", "##"])

def bones():
    p = Pic(32, 16)
    for a in ((3, 12, 14, 8), (9, 6, 22, 13), (15, 13, 28, 9), (20, 5, 27, 12)): p.line(*a, "bone4", 2); p.line(a[0], a[1] + 1, a[2], a[3] + 1, "bone2"); p.rect(a[0] - 1, a[1] - 1, 2, 3, "bone5"); p.rect(a[2], a[3] - 1, 2, 3, "bone3")
    q = Pic(32, 16)
    q.ball(13, 5.6, 5, 4.4, "bone", 2, 5); q.rect(10, 9, 6, 2, "bone4"); q.grid(9, 5, ["kk.kk", "kk.kk", "..k.."], dict(k="dark0")); q.line(10, 10, 15, 10, "bone1"); q.ball(24, 10.6, 3.4, 3, "bone", 1, 5); q.put(23, 11, "dark0"); q.put(25, 11, "dark0"); q.outline(); p.stamp(q, 0, 0)
    for x in (2, 4, 6): p.line(x, 6, x + 1, 9, "bone4")
    p.outline(); return p.ground_shadow(17, 13.4, 14, 2.4)
F("Bone Pile", bones(), [".."])

def cage():
    p = Pic(32, 48); cx = 15.5
    p.oval(16, 39, 12, 4.6, "iron1"); p.oval(16, 38, 11, 3.8, "straw2")
    for x, y in ((9, 37), (14, 39), (20, 36), (22, 39), (12, 36)): p.line(x, y, x + 3, y - 1, "straw4")
    for x in (9, 14, 18, 23): p.rect(x, 14, 1, 22, "iron1")                                                                                       # bars at the back
    p.rect(22, 25, 1, 8, "iron2"); p.oval(22, 34, 1.8, 1.8, "iron3"); p.ball(11, 35, 2.4, 2, "bone", 2, 5); p.put(10, 35, "ink"); p.put(12, 35, "ink")
    for i, x in enumerate((4, 8, 13, 18, 23, 27)):
        d = round(math.sqrt(max(0, 1 - ((x + .5 - 16) / 13) ** 2)) * 4); p.rect(x, 13 + d // 2, 1 + (2 < x < 26), 24 + d // 2, "iron4" if i < 2 else "iron3"); p.rect(x + 1, 13 + d // 2, 1, 24 + d // 2, "iron1")
        p.line(x, 13 + d // 2, 16 + (x - 16) * .25, 5, "iron4" if i < 3 else "iron2")
    for y in (13, 26, 38):
        for x in range(3, 29): d = round(math.sqrt(max(0, 1 - ((x + .5 - 16) / 13) ** 2)) * 4); p.put(x, y + d, "iron4" if x < 18 else "iron3"); p.put(x, y + d + 1, "iron2" if y < 38 else "iron3"); p.put(x, y + d + 2, "iron1") if y == 38 else None
    p.rect(13, 3, 7, 3, "iron3"); p.rect(13, 3, 7, 1, "iron5"); ring(p, 16, 2, 3, 2.4, 1, "iron4"); p.rect(19, 28, 5, 5, "gold3"); p.rect(19, 28, 5, 1, "gold5"); p.put(21, 30, "ink"); p.put(21, 31, "ink"); p.outline(); return p.ground_shadow(18, 42, 13, 4)
F("Prison Cage", cage(), ["^^", "##", "##"])

def cobweb():
    p = Pic(16, 16)
    p.grid(0, 0, ["WwwwwwwwwwwwwwW.", "ww...w....w..w..", "w.w..w...w..w...", "w..w.w..w..w....", "w...ww.w..w.....", "wwwwwWwwww......", "w...wwW..w......", "w..w..wW.w......",
                  "w.w...w.Ww......", "ww...w..wWw.....", "w...w..w..Ww....", "w..w.ww....W....", "w.ww.......w....", "ww.........w....", "W.........d1d...", ".........d.r.d.."], dict(w="stone4", W="stone5", d="dark2", **{"1": "dark1"}, r="red3")); return p
F("Cobweb Corner", cobweb(), ["."])

# ---- caves, treasure and ways down ---------------------------------------------------
def treasure():
    p = Pic(48, 32)
    top = lambda x: 27 - 17 * max(0, 1 - ((x - 23) / 21) ** 2) ** .8 - smooth(x, 0, 5, 4) * 3
    for x in range(2, 45):
        for y in range(int(top(x)), 29 - (abs(x - 23) > 18)):
            c = (x + (y // 2 % 2) * 2) // 4; u = (x + (y // 2 % 2) * 2) % 4; v = 3.5 - (x - 14) / 18 - (y > 25) + (noise(c, y // 2, 4) - .5) * 1.8
            p.put(x, y, tone("gold", max(1, v + (u == 0 and y % 2 == 0) - (u == 3 or y % 2) * .9)))
    for x, y in ((12, 17), (20, 11), (31, 15), (17, 23), (36, 22), (26, 25), (8, 24)): p.oval(x + .5, y, 2.6, 1.7, "gold2"); p.oval(x + .5, y - .5, 2.6, 1.5, "gold4"); p.put(x, y - 1, "gold5"); p.put(x + 1, y, "gold3")
    q = Pic(48, 32)
    q.line(33, 3, 29, 18, "iron4", 2); q.line(33, 3, 29, 18, "iron5"); q.rect(30, 6, 7, 1, "gold4"); q.rect(33, 1, 2, 5, "red3"); q.put(34, 0, "gold5")                                        # a sword stuck in it
    q.rect(10, 8, 7, 4, "gold3"); q.rect(10, 8, 7, 1, "gold5"); q.oval(13.5, 8, 3.6, 1.4, "gold1"); q.rect(12, 12, 3, 4, "gold2"); q.rect(11, 15, 5, 2, "gold4"); q.put(13, 10, "red4"); q.put(13, 11, "red2")     # goblet
    q.grid(20, 4, ["g..g..g", "gr.b.rg", "gggGggg", "GgGgGgG"], dict(g="gold4", G="gold2", r="red4", b="crystal3")); q.outline(); p.stamp(q, 0, 0)
    q = Pic(48, 32)
    for (x, y), c in (((23, 18), "crystal"), ((38, 25), "red"), ((14, 25), "green"), ((6, 27), "purple")): q.poly([(x - 2, y), (x, y - 2), (x + 2, y - 2), (x + 4, y), (x + 1, y + 4)], c + "3"); q.line(x - 1, y - 1, x + 2, y - 2, c + "5"); q.line(x + 3, y, x + 1, y + 3, c + "1")
    for i in range(9): q.put(26 + i, 20 + round(2.4 * math.sin(i * .5)), "snow5" if i % 2 else "snow3")
    q.outline(); p.stamp(q, 0, 0); p.outline(); return sh(p, 2, 45, 28, 2)
F("Treasure Heap", treasure(), ["###", "###"])

def stalagmites():
    p = Pic(32, 32)
    def spike(cx, top, base, w, lean, d=0):
        q = Pic(32, 32)
        for y in range(top, base + 1):
            t = (y - top) / (base - top); hw = .6 + w * t ** 1.25 + ((y - top) % 5 == 4) * .8 * t; c = cx + lean * (1 - t)
            for x in range(32):
                s = (x + .5 - c) / hw
                if abs(s) <= 1: q.put(x, y, tone("cave", 5.3 - (s + 1) * 1.5 - t * .5 - ((y - top) % 5 == 4) * .8 + d))
        q.oval(cx, base, w + .6, 2, lambda x, y: tone("cave", 2.6 - (x > cx) + d)); q.put(int(cx + lean), top, "cave5"); q.outline(); p.stamp(q, 0, 0)
    spike(22, 7, 23, 4.6, 1, -.6); spike(13, 1, 25, 6.4, -1); spike(26.5, 17, 28, 3.4, .6); spike(5, 15, 27, 3.4, -.6); spike(17, 20, 29, 3.2, .4, .4)
    for x, y in ((11, 14), (10, 20), (23, 15)): p.put(x, y, "crystal4"); p.put(x, y + 1, "crystal3")
    p.outline(); return p.ground_shadow(17.6, 28, 14, 3.2)
F("Cave Stalagmites", stalagmites(), ["^^", "##"])

def mushrooms():
    p = Pic(32, 32); p.oval(16, 27, 11, 2.6, "moss1"); p.oval(15, 26.6, 8, 1.6, "moss2")
    def cap(cx, y, r, h, by, lean=0):
        q = Pic(32, 32)
        for yy in range(y, by): t = (yy - y) / (by - y); x = round(cx + lean * t) - 1; w = 2 + (r > 5); q.rect(x, yy, w, 1, "bone3"); q.put(x, yy, "bone5"); q.put(x + w - 1, yy, "bone2")
        q.oval(cx, y, r, r * .36, lambda x, yy: "teal5" if (x % 2) else "teal4")                                # glowing gills
        for yy in range(y - h, y + 1):
            w = r * math.sqrt(max(0, 1 - ((y - yy) / (h + .4)) ** 2))
            for x in range(round(cx - w), round(cx + w)): q.put(x, yy, tone("teal", 4.2 - (x - cx + r) / (2 * r) * 2.4 + (y - yy > h * .6) * .8))
        for a, b in ((-.5, .5), (.1, .75), (.45, .35), (-.1, .25)): x, yy = int(cx + a * r), int(y - b * h); q.put(x, yy, "ice5"); q.put(x + (r > 4), yy, "ice4")
        q.outline(); p.stamp(q, 0, 0)
    cap(22, 13, 6, 7, 26, -2); cap(11, 10, 8, 8, 27, 2); cap(26, 21, 3.6, 4, 27); cap(17, 20, 4.6, 5, 28); cap(5.5, 22, 3.4, 4, 27)
    p.outline()
    for x, y in ((3, 13), (19, 2), (29, 9), (14, 15), (22, 18)): p.put(x, y, "teal5", 200)
    halo(p, 15, 14, 15.5, "teal4", 60); return p.ground_shadow(17.6, 28, 12, 2.6)
F("Glowing Mushrooms", mushrooms(), ["^^", "##"])

def lens():
    p = Pic(32, 48); cx, cy = 16, 17
    p.poly([(5, 45), (9, 38), (23, 38), (27, 45)], lambda x, y: tone("slate", 4 - (x > 18) - (x > 23))); p.rect(3, 42, 26, 3, "slate3"); p.rect(3, 42, 26, 1, "slate5"); p.rect(3, 44, 26, 1, "slate1"); p.tube(12, 33, 8, 8, "copper", 1, 5); p.rect(11, 36, 10, 2, "gold4"); p.rect(11, 37, 10, 1, "gold2")
    for s in (-1, 1): p.line(16 + s * 5, 37, 16 + s * 14 - (s > 0), 24, "gold3" if s < 0 else "gold2", 2)
    ring(p, cx, cy, 15, 15.5, 3, lambda x, y: tone("gold", 4.8 - (x + y - 10) * .085 - ((int((math.atan2(y - 16.5, x - 15.5) + 4) * 4)) % 3 == 0) * .7)); ring(p, cx, cy, 12.4, 12.9, 1, "gold1")
    for y in range(4, 31):               # ground rings of glass round a bright heart
        for x in range(3, 29):
            dx, dy = x + .5 - cx, (y + .5 - cy) * .96; d = math.hypot(dx, dy)
            if d >= 11.7: continue
            lit = (-dx - dy) / (d + 1)
            p.put(x, y, "crystal5" if d < 3 else "gold5" if d < 4.2 else tone("crystal", (3.9 if int(d * 10) % 26 < 17 else 2.4) + (lit * .8 if d > 4.6 else 0)))
    for i in range(7): p.put(8 + i, 14 - i, "crystal5"); p.put(9 + i, 14 - i, "crystal5") if i in (2, 3, 4) else None
    for x, y in ((16, 1), (2, 17), (30, 17)): p.ball(x, y + .6, 2, 2, "copper", 2, 5)
    q = Pic(32, 48)                      # the gear that turns it
    for k in range(8): a = k * math.pi / 4; q.rect(round(24 + 4.4 * math.cos(a)) - 1, round(36 + 4.4 * math.sin(a)) - 1, 2, 2, "copper3")
    q.ball(24, 36, 4.2, 4.2, "copper", 2, 5); q.oval(24, 36, 1.6, 1.6, "copper1"); q.outline(); p.stamp(q, 0, 0)
    p.outline(); return sh(p, 3, 28, 45, 2)
F("Great Beacon Lens", lens(), ["^^", "^^", "##"])

def ladder():
    p = Pic(16, 32)
    for x in (3, 11): p.rect(x, 0, 3, 29, "wood3"); p.rect(x, 0, 1, 29, "wood4"); p.rect(x + 2, 0, 1, 29, "wood1")
    for i, y in enumerate((2, 7, 12, 17, 22)): p.rect(2 + (i == 3), y, 12, 3, "wood4"); p.rect(2 + (i == 3), y, 12, 1, "wood5"); p.rect(2 + (i == 3), y + 2, 12, 1, "wood1")
    for y in (7, 17): p.rect(3, y, 3, 3, "straw4"); p.rect(11, y, 3, 3, "straw3"); p.line(3, y + 2, 5, y, "straw2"); p.line(11, y + 2, 13, y, "straw1")
    p.outline(); return p.poly_shadow([(4, 26), (14, 26), (15, 31), (5, 31)])
F("Ladder Up", ladder(), [".", "."])

def stairs_down():
    p = Pic(32, 32); p.rect(1, 2, 30, 29, "stone3")
    for i in range(6):                   # the frame stones
        x = 1 + i * 5; p.rect(x, 2, 5, 4, tone("stone", 3.6 + noise(i, 1, 2))); p.rect(x + 4, 2, 1, 4, "stone2"); p.rect(x, 2, 4, 1, "stone5"); p.rect(1, 6 + i * 4, 4, 4, tone("stone", 3.4 + noise(i, 2, 2))); p.rect(1, 9 + i * 4, 4, 1, "stone2"); p.rect(27, 6 + i * 4, 4, 4, tone("stone", 2.4 + noise(i, 3, 2))); p.rect(27, 9 + i * 4, 4, 1, "stone1")
    p.rect(5, 6, 22, 24, "dark0")
    for i in range(5):                   # steps sink away from us into the dark
        y = 26 - i * 4; v = 4.6 - i * .9; p.rect(5, y, 22, 4, tone("stone", v)); p.rect(5, y, 22, 1, tone("stone", v - 1)); p.rect(5, y + 3, 22, 1, tone("stone", v + .6)); p.rect(5, y - 1, 22, 1, "stone0")
        for x in ((10, 19), (14, 22), (8, 17), (12, 21), (15, 15))[i]: p.put(x, y + 1, tone("stone", v - 1)); p.put(x, y + 2, tone("stone", v - 1))
    p.rect(5, 6, 22, 4, "dark0"); p.darken(lambda x, y: 5 <= x < 8 and y > 5, .66); p.darken(lambda x, y: x < 14 - (y - 6) * .25 and 5 <= x and y > 5, .85)
    p.grid(1, 24, ["g...", "Gg..", "gGg.", "ggGg"], dict(g="moss2", G="moss4")); p.outline(); return p
F("Stairs Down", stairs_down(), ["..", ".."])

def trapdoor():
    p = Pic(16, 16); p.rect(1, 2, 14, 13, "wood1"); p.rect(1, 2, 14, 1, "wood3"); p.rect(1, 2, 1, 13, "wood2")
    for x in range(2, 14): p.rect(x, 3, 1, 11, ("wood4", "wood3", "wood3", "wood1")[(x - 2) % 4])
    for y in (4, 11): p.rect(2, y, 12, 2, "iron3"); p.rect(2, y, 12, 1, "iron4"); [p.put(x, y, "iron5") for x in (3, 7, 11)]
    ring(p, 8, 8.6, 2.8, 2.4, 1, "gold4"); p.put(8, 6, "gold5"); p.put(9, 10, "gold2"); p.outline(); return p
F("Trapdoor", trapdoor(), ["."])

def mine_cart():
    p = Pic(32, 32)
    for x in range(2, 31, 6): p.rect(x, 26, 4, 4, "oldwood2"); p.rect(x, 26, 4, 1, "oldwood3")
    p.rect(0, 27, 32, 2, "iron2"); p.rect(0, 27, 32, 1, "iron4")
    for x, y, r in ((9, 8, 4), (23, 8, 4), (16, 6, 5), (12, 10, 4), (20, 10, 4)): p.ball(x, y, r, r * .9, "cave", 1, 5, x)
    q = Pic(32, 32)
    for x, y, c in ((10, 7, "crystal"), (19, 4, "gold"), (23, 8, "crystal"), (15, 9, "gold")): q.poly([(x - 1, y + 2), (x, y - 2), (x + 2, y - 1), (x + 3, y + 2), (x + 1, y + 3)], c + "3"); q.line(x, y - 2, x, y + 1, c + "5"); q.put(x + 2, y + 1, c + "1")
    p.stamp(q, 0, 0)
    p.poly([(3, 11), (29, 11), (26, 24), (6, 24)], lambda x, y: tone("oldwood", 3 - (x > 23) - ((y - 11) % 4 == 3) * 1.4 + ((y - 11) % 4 == 0) * .8))
    p.rect(2, 10, 28, 2, "iron4"); p.rect(2, 10, 28, 1, "iron5"); p.rect(2, 12, 28, 1, "iron1"); p.rect(6, 23, 20, 2, "iron2")
    for x0, x1 in ((6, 8), (15, 15), (25, 23)): p.line(x0, 12, x1, 23, "iron3", 2); p.put(x0, 14, "iron5"); p.put(x1, 21, "iron5")
    for x in (9, 23): p.ball(x, 25.4, 3.6, 3.6, "iron", 1, 5); p.oval(x, 25.4, 1.2, 1.2, "iron0")
    p.outline(); return p.poly_shadow([(6, 29), (30, 29), (31, 31), (8, 31)])
F("Mine Cart", mine_cart(), ["^^", "##"])
