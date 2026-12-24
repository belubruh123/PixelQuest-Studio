"""Floors, walls and blocks for castles, dungeons, temples and wild lands."""
from kit import *

# ---------------------------------------------------------------------------
# Floors: every drawing wraps around its edges, so there is no seam
# ---------------------------------------------------------------------------
class T(Pic):
    def __init__(self, n=32, f=None):
        super().__init__(n, n)
        if f:
            for y in range(n):
                for x in range(n): self.put(x, y, f(x, y) if callable(f) else f)
    def put(self, x, y, c, alpha=255): super().put(int(x) % self.w, int(y) % self.h, c, alpha)
    def get(self, x, y): return super().get(int(x) % self.w, int(y) % self.h)

def pn(x, y, seed, size=8, n=32):
    """Soft noise that repeats every n pixels both ways."""
    k = n // size; fx, fy = x / size, y / size; i, j = math.floor(fx), math.floor(fy); a, b = fx - i, fy - j
    a, b = a * a * (3 - 2 * a), b * b * (3 - 2 * b); q = lambda i, j: noise(i % k, j % k, seed)
    return (q(i, j) * (1 - a) + q(i + 1, j) * a) * (1 - b) + (q(i, j + 1) * (1 - a) + q(i + 1, j + 1) * a) * b

def vor(n, pts, sy=1.12):
    """Cells around points, wrapping: (x, y) -> (cell, distance to the joint, dx, dy)."""
    h = n / 2; m = {}
    for y in range(n):
        for x in range(n):
            d = sorted((math.hypot((x + .5 - a + h) % n - h, ((y + .5 - b + h) % n - h) * sy), i) for i, (a, b) in enumerate(pts))
            i = d[0][1]; m[x, y] = (i, d[1][0] - d[0][0], (x + .5 - pts[i][0] + h) % n - h, (y + .5 - pts[i][1] + h) % n - h)
    return lambda x, y: m[x % n, y % n]

def slab(t, x, y, w, h, ramp, v=3, sd=0, joint=1, soft=.62, hi=1, round_=1):
    """One flat stone with its joint on the right and below."""
    n = t.w
    for j in range(h):
        for i in range(w):
            X, Y = x + i, y + j
            if i == w - 1 or j == h - 1: c = tone(ramp, joint)
            elif round_ and (i, j) in ((0, 0), (w - 2, 0), (0, h - 2), (w - 2, h - 2)): c = tone(ramp, joint + .9)
            else:
                k = v + (hi if j == 0 or i == 0 and j < h - 3 else 0) - (1 if j == h - 2 or i == w - 2 and j > 2 else 0)
                if 0 < i < w - 2 and 0 < j < h - 2 and pn(X, Y * 1, 50 + sd, 4, n) > soft: k -= 1
                c = tone(ramp, k)
            t.put(X, Y, c)

def shift(t, dx, dy):
    """Move a repeating picture, so that its joints lie inside and not on the edge."""
    t.a = np.roll(t.a, (dy, dx), (0, 1)); return t

def crack(t, pts, dark, light=None):
    for (a, b), (c, d) in zip(pts, pts[1:]):
        if light: t.line(a + 1, b + 1, c + 1, d + 1, light)
    for (a, b), (c, d) in zip(pts, pts[1:]): t.line(a, b, c, d, dark)

def marble_checker():
    t = T(32)
    for k, (x, y) in enumerate(((0, 0), (16, 0), (0, 16), (16, 16))):
        r, v = ("plaster", 4) if k in (0, 3) else ("slate", 2)
        for j in range(16):
            for i in range(16):
                t.put(x + i, y + j, tone(r, v + 1 if (j == 0 or i == 0) and i + j < 26 else v - 1 if j == 15 or i == 15 else v))
    V = (((3, 12), (6, 9), (8, 9), (12, 4)), ((2, 4), (5, 6), (9, 6), (11, 10), (13, 11)), ((4, 3), (6, 7), (10, 9), (11, 13)), ((2, 9), (5, 11), (8, 10), (13, 13)))
    for k, (x, y) in enumerate(((0, 0), (16, 0), (0, 16), (16, 16))):
        c = "plaster3" if k in (0, 3) else "slate3"
        for (a, b), (d, e) in zip(V[k], V[k][1:]): t.line(x + a, y + b, x + d, y + e, c)
        a, b = V[k][1]; t.line(x + a, y + b, x + a - 1 + 2 * (k % 2), y + b - 4, c)
    return t
add("Marble Checker Floor", shift(marble_checker(), 4, 4), "ground", "Floors")

def castle_slabs():
    t = T(32)
    for k, (x, y, w, h) in enumerate(((0, 0, 20, 11), (20, 0, 12, 11), (6, 11, 12, 11), (18, 11, 20, 11), (0, 22, 14, 10), (14, 22, 18, 10))):
        slab(t, x + 3, y + 2, w, h, "warmstone", 3, k, 1, .66)
    for x, y, n in ((9, 5, 6), (27, 18, 5), (19, 28, 6), (8, 29, 4)):       # worn hollows where feet have passed
        t.rect(x, y, n, 1, "warmstone2"); t.rect(x + 1, y + 1, n, 1, "warmstone4")
    for x, y in ((22, 2), (9, 13), (17, 24), (3, 13)): t.put(x - 1, y - 1, "warmstone1"); t.put(x, y - 1, "warmstone1"); t.put(x - 1, y, "warmstone2")
    return t
add("Worn Castle Slabs", castle_slabs(), "ground", "Floors")

def royal_tile():
    t = T(32, lambda x, y: "red2" if (x + y) % 2 or (x // 2 + y // 2) % 4 else "red2")
    for y in range(32):
        for x in range(32):
            d = abs((x + .5) % 32 - 16) + abs((y + .5) % 32 - 16)
            if 14.5 < d < 17.5: t.put(x, y, "gold3" if 15.5 < d < 16.5 else "red1")
            elif 12 < d < 13.5 or 18.5 < d < 20: t.put(x, y, "red3")
    G = ["....a....", "...aba...", ".a..b..a.", "aba.b.aba", ".abbcbba.", "...dbd...", "..d.b.d..", "...ddd..."]
    for x, y in ((12, 12), (28, 28)): t.grid(x, y, G, {"a": "gold4", "b": "gold3", "c": "gold5", "d": "gold2"})
    for x, y in ((16, 0), (0, 16)):
        for a, b in ((0, -1), (-1, 0), (0, 0), (-1, -1)): t.put(x + a, y + b, "gold4")
        for a, b in ((0, -2), (-1, -2), (0, 1), (-1, 1), (-2, 0), (-2, -1), (1, 0), (1, -1)): t.put(x + a, y + b, "gold2")
    return t
add("Royal Carpet Floor", royal_tile(), "ground", "Floors")

def star_mosaic():
    """Small stones, 3 pixels each, laid as an eight-pointed star (a quarter of it is drawn here)."""
    Q = ("TTTTTTTT", "TGPPPPPB", "TPRPPPPB", "TPPRRPBB", "TPPRRRBB", "TPPPRGGB", "TPPBBGYY", "TBBBBBYY")
    L = {"T": ("teal", 2), "G": ("teal", 3), "P": ("plaster", 4), "R": ("red", 3), "B": ("blue", 3), "Y": ("gold", 4)}
    def f(x, y):
        i, j = x // 3, y // 3; u, v = x % 3, y % 3; ch = Q[min(j, 15 - j)][min(i, 15 - i)]; r, k = L[ch]
        if ch == "B": k -= (i > 7) if abs(j - 7.5) > abs(i - 7.5) else (j > 7)
        if ch == "R": k -= i + j > 15
        k -= noise(i, j, 3) < .12
        return tone(r, k - (u == 2 or v == 2))
    return T(48, f)
add("Star Mosaic Floor", star_mosaic(), "ground", "Floors")

def basket_parquet():
    def f(x, y):
        bx, by = x // 16, y // 16; a, b = (x % 16, y % 16) if (bx + by) % 2 else (y % 16, x % 16)
        s, u = b // 4, b % 4; n = noise(s + bx * 4, by + 3, 8)
        if a == 15 or u == 3: return "wood1" if a == 15 and u == 3 else "wood2"
        v = 3.1 + n * .9 + (u == 0) * 1 - (pn(a * 2 % 32, s * 8 + bx * 3, 4, 4) > .66 and u == 1)
        return tone("wood", v - (1 if a == 14 else 0))
    return T(32, f)
add("Basket Parquet Floor", basket_parquet(), "ground", "Floors")

def chevron_parquet():
    def f(x, y):
        c = x // 12; u = x % 12; d = (y + (u if c % 2 else 11 - u)) % 48; s, v = d // 6, d % 6; n = noise(s, c, 5)
        if u == 11: return "oldwood1"
        if v == 5: return "wood1"
        r = "oldwood" if n > .62 else "wood"
        return tone(r, (3 if r == "wood" else 2) + (n % .3 > .16) * (r == "wood") * .0 + (v == 0) - (v == 3 and noise(u // 3, s, 9 + c) > .55))
    return T(48, f)
add("Chevron Parquet Floor", chevron_parquet(), "ground", "Floors")

def cracked_dungeon():
    t = T(32)
    for k, (x, y) in enumerate(((0, 0), (16, 0), (0, 16), (16, 16))): slab(t, x, y, 16, 16, "slate", 2, k + 7, 0, .64)
    crack(t, [(3, 1), (5, 5), (4, 8), (8, 11), (9, 14)], "slate0", "slate3"); crack(t, [(5, 5), (9, 4), (11, 2)], "slate0", "slate3")
    crack(t, [(31, 22), (27, 24), (24, 23), (21, 27), (22, 30)], "slate0", "slate3"); crack(t, [(24, 23), (22, 19)], "slate0")
    crack(t, [(17, 9), (20, 8), (22, 11)], "slate0", "slate3")
    for x, y, g in ((12, 12, ["..a", ".ab", "abc"]), (0, 17, ["aab", "ac.", "b.."]), (28, 1, ["aba", ".bc", "..a"])):      # broken corners, dirt below
        t.grid(x, y, g, {"a": "slate0", "b": "dirt1", "c": "dirt2"})
    for x, y in ((7, 25), (20, 4), (10, 21)): t.put(x, y, "slate4"); t.put(x + 1, y, "slate3"); t.put(x + 1, y + 1, "slate1"); t.put(x, y + 1, "slate1")
    return t
add("Cracked Dungeon Floor", shift(cracked_dungeon(), 4, 4), "ground", "Floors")

P9 = [(4, 5), (15, 3), (26, 6), (8, 15), (20, 14), (30, 17), (3, 26), (14, 25), (24, 27)]
def stones(n, pts, ramp, seed, lo=2, hi=3, width=1.4, joint=1, sy=1.12, curve=.0, edge=1.1):
    """Fitted stones: a lit upper left rim, a dark lower right rim."""
    q = vor(n, pts, sy)
    def f(x, y):
        i, g, dx, dy = q(x, y)
        if g < width: return tone(ramp, joint)
        v = lo + noise(i, seed, 3) * (hi - lo + .99)
        if g < width + edge: v = int(v) + (1 if dx * .6 + dy < -1 else -1 if dx * .6 + dy > 1 else 0)
        return tone(ramp, v)
    return f

def mossy_dungeon():
    f = stones(32, P9, "stone", 4, 2, 2, 1.5, 0)
    g = vor(32, P9)
    def h(x, y):
        m = pn(x, y, 131, 8) + (noise(x, y, 3) - .5) * .12 + (.22 if g(x, y)[1] < 2.2 else 0)
        if m > .72: return tone("moss", 3 if m > .9 else 2 if m > .78 else 1)
        return f(x, y)
    return T(32, h)
add("Mossy Dungeon Floor", mossy_dungeon(), "ground", "Floors")

def drain_floor():
    t = T(32)
    for k, (x, y, w, h) in enumerate(((-2, -2, 18, 10), (16, -2, 14, 10), (-2, 24, 10, 6), (8, 24, 16, 6), (24, 24, 6, 6), (-2, 8, 10, 16), (24, 8, 6, 16), (8, 8, 16, 16))): slab(t, x, y, w, h, "cave", 3, k + 20, 1, .66)
    t.oval(16, 16, 6.6, 6, "cave1"); t.oval(16, 16, 6, 5.4, "iron3"); t.oval(16.5, 16.5, 5.4, 4.8, "iron2"); t.oval(16, 16, 4.6, 4, "iron0")
    for x in (12, 14, 16, 18): t.rect(x + .5, 12, 1, 8, lambda: 0) if False else [t.put(x + 1, y, "iron3" if y < 14 else "iron2") for y in range(12, 20) if ((x + 1.5 - 16) / 4.8) ** 2 + ((y + .5 - 16) / 4.2) ** 2 < 1]
    for x, y, n in ((13, 23, 5), (15, 22, 2)): t.rect(x, y, n, 1, "cave2")
    return t
add("Dungeon Drain Floor", drain_floor(), "ground", "Floors")

def hex_tiles():
    pts = [(0, 0), (16, 0), (8, 8), (24, 8), (0, 16), (16, 16), (8, 24), (24, 24)]
    q = vor(32, [(a, b) for a, b in ((0, 0), (16, 8), (0, 16), (16, 24))], 1.0)
    def f(x, y):
        i, g, dx, dy = q(x, y)
        if g < 1.3: return "teal0"
        v = (2, 2, 2, 2)[i]; r = "teal"
        if g < 2.9: v += 1 if dy < -1 or dx < -6 else -1 if dy > 1 or dx > 6 else 0
        elif 6 < g < 7.4: v += 1 if dy + dx > 0 else -1
        return tone(r, v)
    return T(32, f)
add("Hexagon Tile Floor", hex_tiles(), "ground", "Floors")

def rosette():
    pts = [(24, 24)]
    for r, k, o in ((7, 7, 0), (13.6, 13, .2), (20.2, 19, .1)): pts += [(24 + r * math.cos(o + a * math.tau / k), 24 + r * math.sin(o + a * math.tau / k)) for a in range(k)]
    pts += [(0, 0)] + [(6.6 * math.cos(.5 + a * math.tau / 6) % 48, 6.6 * math.sin(.5 + a * math.tau / 6) % 48) for a in range(6)]
    q = vor(48, pts, 1.0)
    def f(x, y):
        i, g, dx, dy = q(x, y); R = math.hypot(x - 23.5, y - 23.5)
        if g < 1.3: return "warmstone0"
        r = "warmstone" if i == 0 or 8 <= i < 21 or i == 40 else "stone"
        v = 2.5 + noise(i, 2, 6) * .9 - (dx * .55 + dy) * .42
        return tone(r, max(1, min(4, v)))
    return T(48, f)
add("Cobble Rosette Floor", rosette(), "ground", "Floors")

def rune_floor():
    t = T(32)
    R = (["..#..", "#.#.#", ".###.", "..#..", "..#..", ".#.#.", "#...#"], ["###..", "#..#.", "#.#..", "##...", "#.#.#", "#..#.", "#...."], ["#...#", ".#.#.", "..#..", "#####", "..#..", ".#.#.", ".#.#."], [".###.", "#...#", "..#.#", ".#..#", "#...#", "...#.", "###.."])
    for k, (x, y) in enumerate(((0, 0), (16, 0), (0, 16), (16, 16))):
        slab(t, x, y, 16, 16, "warmstone", 2, k + 31, 0, .68)
        for j in range(2, 13):
            for i in range(2, 13):
                if i in (2, 12) or j in (2, 12): t.put(x + i, y + j, "warmstone1" if i == 2 or j == 2 else "warmstone3")
        for d, c in ((1, "warmstone3"), (0, "teal1")):
            for j, r in enumerate(R[k]):
                for i, ch in enumerate(r):
                    if ch == "#": t.put(x + 5 + i + d, y + 4 + j + d, c)
        for j, r in enumerate(R[k]):
            for i, ch in enumerate(r):
                if ch == "#" and noise(i, j, k) > .55: t.put(x + 5 + i, y + 4 + j, "teal2")
    return t
add("Temple Rune Floor", shift(rune_floor(), 4, 4), "ground", "Floors")

def ice_floor():
    t = T(32, lambda x, y: tone("ice", 3 + (pn(x, y, 5, 8) > .56)))
    for x, y, n in ((3, 9, 6), (6, 9, 4), (19, 6, 4), (21, 7, 5), (12, 27, 7), (15, 27, 4), (28, 20, 5)): t.line(x, y, x + n, y - n, "ice5")
    crack(t, [(0, 17), (5, 15), (9, 18), (15, 17), (20, 20), (27, 18), (32, 17)], "ice2"); crack(t, [(9, 18), (11, 23), (9, 27), (10, 32)], "ice2"); crack(t, [(20, 20), (22, 13), (20, 9)], "ice2"); crack(t, [(10, 0), (12, 3)], "ice2"); crack(t, [(27, 18), (29, 25)], "ice2")
    for x, y in ((5, 14), (15, 16), (26, 17), (10, 22)): t.put(x, y, "ice5"); t.put(x + 1, y, "ice5")
    return t
add("Ice Floor", ice_floor(), "ground", "Floors")

def lava_crust(k):
    pts = [(4, 4), (13, 2), (23, 5), (30, 11), (8, 13), (18, 13), (26, 20), (3, 21), (12, 23), (20, 26), (29, 29), (6, 30)]; q = vor(32, pts)
    def f(x, y):
        i, g, dx, dy = q(x, y); w = math.sin(k * math.tau / 3 + pn(x, y, 3, 8) * 9)
        if g < 1.2: return tone("lava", 3.4 + w * .8)
        if g < 2.5: return tone("lava", 1.6 + w * .6)
        if g < 3.6 and dy + dx * .5 < 0: return "cave3"
        return tone("cave", 1 + (noise(x // 2 + i * 3, y // 2, 9) > .6) + (noise(i, 1, 1) > .6) * .0)
    return T(32, f)
add("Lava Crust Floor", [lava_crust(k) for k in range(3)], "ground", "Floors", fps=3, blend=1)

def magic_floor(k):
    t = T(32)
    for i, (x, y) in enumerate(((0, 0), (16, 0), (0, 16), (16, 16))): slab(t, x, y, 16, 16, "purple", 1, i + 40, 0, .7)
    g = {}
    for y in range(32):
        for x in range(32):
            for cx, cy in ((16, 16), (0, 0), (32, 0), (0, 32), (32, 32)):
                d = math.hypot(x + .5 - cx, y + .5 - cy)
                if abs(d - 13) < .55: g[x, y] = math.atan2(y + .5 - cy, x + .5 - cx) * 2
            d = abs(x + .5 - 16) + abs(y + .5 - 16)
            if 4.5 < d < 5.6: g[x, y] = 1
    for x, y in g:
        for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            if ((x + a) % 32, (y + b) % 32) not in g: t.put(x + a, y + b, "purple2")
    for (x, y), a in g.items(): t.put(x, y, tone("crystal", 3.1 + 1.1 * math.sin(a + k * math.tau / 3)))
    t.rect(15, 15, 2, 2, ("crystal4", "crystal5", "crystal3")[k]); return t
add("Glowing Magic Floor", [magic_floor(k) for k in range(3)], "ground", "Floors", fps=3, blend=1)

def grate():
    t = T(16, "iron0")
    for a in (0, 8):
        for y in range(16): t.put(a, y, "iron4"); t.put(a + 1, y, "iron3"); t.put(a + 2, y, "iron1")
        for x in range(16): t.put(x, a + 3, "iron1")
    for a in (0, 8):
        for x in range(16): t.put(x, a, "iron4"); t.put(x, a + 1, "iron2"); t.put(x, a + 2, "iron2" if x % 8 in (0, 1) else "iron1")
        for b in (0, 8): t.put(b, a, "iron5"); t.put(b + 1, a + 1, "iron3")
    return t
add("Metal Grate Floor", shift(grate(), 4, 4), "ground", "Floors")

def rivet_plates():
    t = T(32)
    for k, (x, y, w, h) in enumerate(((0, 0, 22, 16), (22, 0, 10, 16), (8, 16, 24, 16), (0, 16, 8, 16))):
        for j in range(h):
            for i in range(w):
                v = 3 if j == 0 or i == 0 else 0 if j == h - 1 or i == w - 1 else 1 if j == h - 2 or i == w - 2 else 2
                t.put(x + i, y + j, tone("iron", v))
        for a in ([2, w - 5] if w < 20 else [2, w // 2 - 1, w - 5]):
            for b in (2, h - 5): t.put(x + a, y + b, "iron4"); t.put(x + a + 1, y + b, "iron3"); t.put(x + a, y + b + 1, "iron3"); t.put(x + a + 1, y + b + 1, "iron1")
    for x, y, n in ((6, 8, 5), (14, 7, 3), (16, 24, 6), (13, 25, 4), (26, 8, 2)): t.line(x, y, x + n, y - 2, "iron3")     # scratches
    for x, y in ((20, 13), (21, 13), (20, 12), (9, 29), (10, 29), (24, 1), (24, 2)): t.put(x, y, "copper2")        # rust
    return t
add("Riveted Plate Floor", shift(rivet_plates(), 4, 4), "ground", "Floors")

def straw_floor():
    t = T(32)
    for k, (x, y, w, h) in enumerate(((0, 0, 11, 8), (11, 0, 11, 8), (22, 0, 10, 8), (5, 8, 11, 8), (16, 8, 10, 8), (26, 8, 11, 8), (0, 16, 11, 8), (11, 16, 11, 8), (22, 16, 10, 8), (5, 24, 11, 8), (16, 24, 10, 8), (26, 24, 11, 8))): slab(t, x, y, w, h, "cave", 2, k, 1)
    for x, y, g in ((1, 2, 0), (12, 0, 1), (22, 4, 2), (6, 9, 2), (16, 11, 0), (27, 12, 1), (1, 18, 1), (11, 19, 2), (21, 20, 0), (5, 27, 0), (16, 27, 1), (26, 26, 2)):
        t.grid(x, y, (["......ab", "bb..aab.", "s.bbbs..", ".abssbb.", "ab.s..sb", "s......."], ["b......", ".b..ab.", ".sbb.s.", "..abb..", ".ab.sbb", "bs....s"], ["...b...a", "..ab.ab.", "..bsab.s", ".bsabs..", ".bab.s..", "bab.s...", "sb......"])[g], {"a": "straw4", "b": "straw3", "s": "cave0"})
    for x, y in ((8, 6), (27, 10), (14, 15), (1, 23), (21, 24), (12, 31)): t.put(x, y, "straw3"); t.put(x + 1, y, "straw2")
    return t
add("Straw Floor", straw_floor(), "ground", "Floors")

def mats():
    """Four long mats around a small one."""
    t = T(48)
    for k, (x, y, w, h) in enumerate(((0, 0, 32, 16), (32, 0, 16, 32), (16, 32, 32, 16), (0, 16, 16, 32), (16, 16, 16, 16))):
        for j in range(h):
            for i in range(w):
                lie = w > h; a, b, B = (i, j, h) if lie else (j, i, w)
                if a == 0: c = "moss1"
                elif b in (0, B - 1): c = "pine1"
                elif b in (1, B - 2): c = "pine2" if a % 4 else "gold3"
                else:
                    e = 3 + (b % 2 == 0) - (noise(a // 6, b, k) < .18); c = tone("moss", 3) if False else tone("straw", e)
                t.put(x + i, y + j, c)
    return t
add("Reed Mat Floor", mats(), "ground", "Floors")

def terracotta():
    def f(x, y):
        u, v = (x + 8) % 16 - 7.5, (y + 8) % 16 - 7.5; a, b = abs(u), abs(v); bx, by = ((x + 8) // 16) % 2, ((y + 8) // 16) % 2
        if a + b > 12.2:
            return "plaster1" if a + b < 13.2 else ("plaster4" if u + v < 0 else "plaster3")
        if a > 7 or b > 7: return "copper1"
        s = 3 if (bx + by) % 2 else 2; w = a > 6 or b > 6 or a + b > 11.2
        if w: s += 1 if v < -5 or u < -6 else -1 if v > 5 or u > 6 else 0
        elif noise(x // 3, y // 2, 4) < .12: s -= .5 if s == 2 else 1
        return tone("copper", s)
    return T(32, f)
add("Terracotta Floor", terracotta(), "ground", "Floors")

def crystal_floor():
    q = [(5, 4), (17, 6), (28, 2), (11, 15), (24, 16), (2, 20), (15, 26), (28, 27)]
    t = T(32, stones(32, q, "cave", 9, 1, 2, .9, 0, 1.0, edge=1.3))
    for x, y in ((7, 6), (21, 19), (3, 26), (25, 5)): t.grid(x, y, ["..a..", ".abc.", "abbcd", ".bcd.", "..d.."] if x % 2 else [".a..", "abc.", ".bcd", "..d."], {"a": "crystal4", "b": "crystal3", "c": "crystal2", "d": "crystal1"})
    for x, y in ((15, 12), (29, 12), (12, 29), (18, 1), (9, 21), (28, 22)): t.put(x, y, "crystal3"); t.put(x + 1, y + 1, "crystal1"); t.put(x + 1, y, "crystal2")
    return t
add("Crystal Cave Floor", crystal_floor(), "ground", "Floors")

def bone_floor():
    t = T(32, lambda x, y: tone("cave", 2 + (pn(x, y * 2, 14, 8) > .6) - (pn(x, y * 2, 15, 8) > .66)))
    L = {"a": "bone4", "b": "bone3", "c": "bone2", "d": "cave0", "e": "bone1"}
    for x, y, g in ((2, 3, ["aa.......", "abbbbb.aa", ".cccccbbb", "ddddddccc"]), (19, 1, [".aab..", "aabbc.", "adbdc.", "abbcc.", ".bcbd.", "..ddd."]), (22, 13, ["a..", "ab.", ".bc", ".bc", "..bb", "..cc", "...d"]), (5, 14, ["..a.a.a", ".abbbbb", "a.c.c.c", "..d.d.d"]),
                   (12, 22, ["....aa", "..bbab", "aabc.d", "bac.d.", ".cd..."]), (27, 25, ["aab", "bbc", "ddd"]), (2, 25, [".aa", "bc.", "cd."]), (15, 11, ["ab", "cd"]), (29, 8, ["ab", "cd"])): t.grid(x, y, g, L)
    return t
add("Bone Strewn Floor", bone_floor(), "ground", "Floors")

def sewer_floor():
    t = T(32); W = ((0, 9, 8, 8, 7), (4, 7, 9, 8, 8), (1, 8, 8, 9, 7), (6, 9, 7, 8, 8))
    for r in range(4):
        x = W[r][0]
        for k, w in enumerate(W[r][1:]):
            s = "pine" if noise(k, r, 2) > .55 else "slate"
            for j in range(8):
                for i in range(w):
                    e = (i in (0, w - 2)) and (j in (0, 6)); c = tone(s, 2 + (j == 0 or i == 0 and j < 4) - (j >= 6 or i == w - 2))
                    if i == w - 1 or j == 7 or e: c = "teal1" if pn(x + i, r * 8 + j, 6, 8) > .42 else "teal0"
                    t.put(x + i, r * 8 + j, c)
            t.put(x + 1, r * 8 + 1, s + "4"); t.put(x + 2, r * 8 + 1, s + "4"); x += w
    for x, y, n in ((3, 7, 3), (14, 15, 4), (25, 23, 3), (9, 31, 3), (21, 7, 2)): t.rect(x, y, n, 1, "teal3")        # light on the water
    return t
add("Sewer Stone Floor", sewer_floor(), "ground", "Floors")

def desert_floor():
    t = T(32)
    for k, (x, y, w, h) in enumerate(((0, 0, 20, 12), (20, 0, 12, 20), (12, 20, 20, 12), (0, 12, 12, 20), (12, 12, 8, 8))):
        slab(t, x, y, w, h, "sand", 3, k + 60, 1, .7)
        if w != h:
            for j in range(3, h - 4):
                for i in range(3, w - 4):
                    if i in (3, w - 5) or j in (3, h - 5): t.put(x + i, y + j, "sand2" if i == 3 or j == 3 else "sand4")
    t.grid(14, 13, ["..b..", ".bab.", "ba.ab", ".bab.", "..b.."], {"a": "sand4", "b": "sand1"}); t.put(16, 15, "teal3")
    for x, y, n in ((1, 12, 6), (24, 20, 7), (13, 31, 5), (20, 10, 5)): t.rect(x, y, n, 1, "sand4"); t.rect(x + 1, y - 1, n - 2, 1, "sand4"); t.rect(x + 1, y + 1, n - 1, 1, "sand2")     # drifted sand
    return t
add("Desert Temple Floor", shift(desert_floor(), 4, 4), "ground", "Floors")

def deck():
    def f(x, y):
        c, u = x // 8, x % 8; n = noise(c, 1, 4); cut = (6, 22, 14, 30)[c]
        if u == 7: return "oldwood0"
        if y == cut: return "oldwood1"
        v = 3 + (u == 0) - (u == 6); g = pn(x * 4 % 32, y, 20 + c, 8)
        if u in (2, 4, 5) and g > .56: v -= 1
        if (y - cut) % 32 in (2, 30) and u in (1, 5): return "iron1"
        if (y - cut) % 32 == 1: v += 1
        return tone("oldwood", v)
    return T(32, f)
add("Weathered Deck Floor", shift(deck(), 4, 4), "ground", "Floors")

def gap_planks():
    t = T(32, "dark0")
    for r, (cut, d) in enumerate(((7, 0), (21, 1), (13, 0), (28, 1))):
        y = r * 8
        for x in range(32):
            u = (x - cut) % 32; top = 1 if pn(x, r * 8, 30, 8) > .6 else 0
            if u < (2, 1, 1, 3)[r]: continue
            for j in range(top, 6):
                v = 3 + (j == top) - (j == 5) * 2 - (j in (2, 3) and pn(x, r * 8 + j * 4, 31, 4) > .62); t.put(x, y + j, tone("wood", v if u < 31 else v - 1))
            t.put(x, y + 6, "dark1")
        for a in (4, 28): t.put(cut + a, y + 2, "wood1"); t.put(cut + a, y + 4, "wood1")
    t.grid(18, 16, [".dd.", "dddd", ".ddde", "eddd", ".dde"], {"d": "dark0", "e": "wood1"})         # a hole
    return t
add("Gapped Plank Floor", shift(gap_planks(), 4, 4), "ground", "Floors")

def clover():
    t = T(32, lambda x, y: "grass3")
    for x, y in ((2, 1), (13, 3), (24, 0), (29, 8), (8, 10), (19, 12), (1, 17), (27, 19), (13, 21), (5, 26), (21, 27), (30, 29)): t.grid(x, y, ["..a", "b.a", "bb."], {"a": "grass4", "b": "grass2"})
    C = {"a": "grass5", "b": "grass4", "c": "leaf2", "w": "snow4", "p": "pink4", "q": "pink3"}
    for x, y in ((5, 4), (9, 6), (3, 8), (20, 5), (24, 7), (15, 15), (11, 17), (17, 19), (28, 14), (24, 23), (28, 25), (7, 21), (9, 29), (2, 30), (16, 30)): t.grid(x, y, [".ab.", "abcb", "bccb", ".cc."] if x % 2 else [".ab", "abc", "bcb", "c.c"], C)
    for x, y in ((7, 3), (14, 13), (25, 22), (21, 8)): t.grid(x, y, [".w.", "wpw", ".q."], C)
    return t
add("Clover Meadow Ground", clover(), "ground", "Floors")

def moss_floor():
    pts = [(5, 5), (17, 2), (27, 8), (11, 14), (22, 18), (3, 22), (14, 27), (28, 27)]; q = vor(32, pts, 1.35)
    def f(x, y):
        i, g, dx, dy = q(x, y); v = 2.6 - (dx * .5 + dy) * .2 + (noise(x // 2, y, 5) - .5) * 1.1
        return tone("moss", 1 if g < 1.2 else max(1, min(4, v)))
    return T(32, f)
add("Moss Cushion Ground", moss_floor(), "ground", "Floors")

def drifts(t, spots, light, dark):
    """Low wind-blown heaps: a light back, a thin dark foot."""
    for k, (cx, cy, rx, ry) in enumerate(spots):
        for x in range(int(cx - rx), int(cx + rx) + 1):
            e = 1 - ((x + .5 - cx) / rx) ** 2; h = ry * math.sqrt(max(0, e)) * (.8 + noise(x // 2, k, 3) * .5); b = cy + math.sin(x * .7 + k) * .8
            if h < .5: continue
            for y in range(round(b - h), round(b + h * .4) + 1): t.put(x, y, light)
            if h > ry * .55: t.put(x, round(b + h * .4) + 1, dark)

def ash():
    t = T(32, "slate2")
    drifts(t, ((4, 3, 7, 2.4), (21, 8, 6, 2), (9, 15, 6, 2.2), (27, 19, 7, 2.4), (14, 24, 6, 2), (30, 29, 5, 1.8)), "slate3", "slate1")
    for x, y in ((4, 6), (20, 3), (27, 14), (11, 18), (2, 25), (22, 26)): t.grid(x, y, ["ab.", ".ab"] if x % 2 else ["aab", "..b"], {"a": "slate4", "b": "slate3"})
    for x, y, g in ((13, 8, [".cc.", "cddc", ".cc."]), (25, 20, ["ccc", "cdc"]), (6, 13, ["cc.", ".dc"]), (17, 29, ["cc", "dc"])): t.grid(x, y, g, {"c": "dark1", "d": "lava2"})
    t.put(14, 9, "lava3"); return t
add("Ash Ground", ash(), "ground", "Floors")

def coral_sand():
    t = T(32, "sand4")
    drifts(t, ((7, 11, 6, 1.6), (24, 10, 5, 1.4), (14, 20, 6, 1.6), (29, 23, 5, 1.5), (4, 28, 5, 1.4), (15, 2, 6, 1.5)), "sand5", "sand3")
    L = {"a": "pink4", "b": "pink3", "c": "pink2", "s": "sand2", "w": "snow4", "x": "blossom4", "t": "teal3", "u": "teal2"}
    for x, y, g in ((4, 4, ["a.a..", "ab.a.", ".bab.", "..b..", "..cs."]), (20, 19, [".a..a", ".ab.b", "..bb.", "..c..", ".scs."]), (19, 5, [".ww.", "wxwx", ".xxs"]), (8, 22, ["wx", "xs"]), (28, 12, ["tu", "us"]), (13, 13, ["b.b", ".c."]), (27, 28, [".w.", "wxw", ".w."]), (1, 16, ["ws"]), (14, 29, ["ts"]), (25, 1, ["bs"])): t.grid(x, y, g, L)
    return t
add("Coral Sand Ground", coral_sand(), "ground", "Floors")

# ---------------------------------------------------------------------------
# Walls: 32 wide, repeat sideways; the lit top first, then the front
# ---------------------------------------------------------------------------
def wn(x, y, seed, size=8):
    """Soft noise that repeats every 32 pixels sideways only."""
    k = 32 // size; fx, fy = x / size, y / size; i, j = math.floor(fx), math.floor(fy); a, b = fx - i, fy - j
    a, b = a * a * (3 - 2 * a), b * b * (3 - 2 * b); q = lambda i, j: noise(i % k, j, seed)
    return (q(i, j) * (1 - a) + q(i + 1, j) * a) * (1 - b) + (q(i, j + 1) * (1 - a) + q(i + 1, j + 1) * a) * b

def courses(p, ramp, rows, v=2.5, spread=.9, seed=1, joint=0):
    """Cut stones row by row: (y, height, [x where each stone starts])."""
    for r, (y, h, js) in enumerate(rows):
        for k, a in enumerate(js):
            b = js[(k + 1) % len(js)] + (32 if k == len(js) - 1 else 0); n = v + (noise(k, r, seed) - .5) * 2 * spread
            for i in range(b - a):
                for q in range(h):
                    if i == b - a - 1 or q == h - 1: c = tone(ramp, joint)
                    else: c = tone(ramp, max(joint + 1, n + (q == 0) * 1 + (i == 0 and q < h - 3) * .7 - (q == h - 2) * .9 - (i == b - a - 2) * .6 - (noise((a + i) // 2, y + q, seed + 5) < .07)))
                    p.put((a + i) % 32, y + q, c)

def lid(p, ramp, h=7, joints=(), y0=0, v=4, lip=2):
    """The top of the wall from above, its front lip and the shadow it throws."""
    for x in range(p.w):
        for y in range(h):
            k = v + (y == 0) - (wn(x, y * 2, 17, 4) > .8)
            p.put(x, y0 + y, tone(ramp, v - 2 if x % 32 in joints else k + ((x - 1) % 32 in joints)))
        for y in range(lip): p.put(x, y0 + h + y, tone(ramp, v - 1 - y - (x % 32 in joints)))
        p.put(x, y0 + h + lip, ramp + "0")
    p.darken(lambda x, y: y0 + h + lip < y <= y0 + h + lip + 2, .68); p.darken(lambda x, y: y >= p.h - 2, .75)
    return p

def battlement_wall():
    p = Pic(32, 48)
    courses(p, "stone", [(14, 8, [0, 11, 22]), (22, 8, [6, 17, 27]), (30, 7, [0, 12, 21])], 2.6, .5, 3)
    courses(p, "stone", [(37, 11, [5, 21])], 3, .3, 8); p.rect(0, 36, 32, 1, "stone0"); p.rect(0, 37, 32, 1, "stone5")
    for x in range(32):         # the walk between the teeth
        p.put(x, 8, "stone0"); p.put(x, 12, "stone4"); p.put(x, 13, "stone1")
        for y in range(9, 12): p.put(x, y, "stone3")
    for x0 in (2, 18):
        for y in range(15):
            for x in range(12):
                if x in (0, 11) or y in (0, 14): c = "stone0"
                elif y < 6: c = "stone5" if y == 1 else "stone4"
                elif y == 6 and x < 10: c = "stone5"
                else: c = tone("stone", 3 - (y > 11) - (x == 10))
                p.put(x0 + x, y, None if (x, y) in ((0, 0), (11, 0)) else c)
        p.rect(x0 + 5, 9, 2, 3, "stone2"); p.rect(x0 + 5, 12, 2, 1, "stone4")
    p.darken(lambda x, y: 14 <= y < 17, .72); p.darken(lambda x, y: 8 < y < 12 and 12 <= (x - 2) % 16 < 14, .72); p.darken(lambda x, y: y > 45, .72)
    return p
add("Castle Battlement Wall", battlement_wall(), "wall", "Walls")

def slit_wall():
    p = Pic(32, 48)
    courses(p, "warmstone", [(10 + k * 6, 6, ([0, 8, 24], [4, 12, 20, 28])[k % 2]) for k in range(6)] + [(46, 2, [0])], 2.4, .7, 4)
    x, w, y, h = 11, 10, 13, 25
    p.rect(x - 1, y - 1, w + 2, h + 2, "warmstone0"); p.rect(x, y, w, h, "warmstone3"); p.rect(x, y, w, 1, "warmstone5"); p.rect(x, y, 1, h, "warmstone4"); p.rect(x + w - 1, y + 1, 1, h - 1, "warmstone2"); p.rect(x, y + h - 1, w, 1, "warmstone2")
    for a in (21, 29): p.rect(x, a, w, 1, "warmstone1")
    p.rect(15, 16, 2, 18, "dark0"); p.rect(13, 23, 6, 2, "dark0"); p.rect(14, 34, 4, 2, "dark0")
    for y in range(17, 34): p.put(17, y, "dark0" if y in (23, 24) else "warmstone4")
    p.rect(13, 25, 2, 1, "warmstone4"); p.rect(17, 25, 2, 1, "warmstone4"); p.rect(14, 36, 4, 1, "warmstone5"); p.rect(10, 38, 12, 2, "warmstone4"); p.rect(10, 40, 12, 1, "warmstone0")
    return lid(p, "warmstone", 7, (4, 20))
add("Arrow Slit Wall", slit_wall(), "wall", "Walls")

def banner_wall():
    p = Pic(32, 48); courses(p, "slate", [(10, 12, [2, 18]), (22, 12, [10, 26]), (34, 14, [2, 18])], 2.4, .4, 6)
    p.rect(5, 12, 22, 1, "gold4"); p.rect(5, 13, 22, 1, "gold2"); p.ball(5, 13, 2, 2, "gold", 2, 5); p.ball(27, 13, 2, 2, "gold", 1, 4)
    for x in range(8, 24):
        u = x - 8; b = int(41 - abs(u - 7.5) * .55); f = (3, 4, 3, 3, 2, 3, 3, 3, 3, 3, 2, 2, 3, 2, 2, 1)[u]
        for y in range(14, b):
            c = tone("blue", f - (y > 34 and u % 5 == 4))
            if u in (1, 14): c = tone("gold", 3 - (u == 14))
            if y >= b - 2: c = tone("gold", 3 + (u % 2) - (u > 11))
            p.put(x, y, c)
        p.put(x, b, "slate0")
    for y in range(15, 38): p.put(24, y, "slate0"); p.put(25, y + 1, "slate1")
    p.grid(11, 20, ["....a.....", "...aab....", ".a..b..a..", "..aaaab...", ".aa55aabb.", "a.a5aab..b", ".aaaaabb..", "..aabbb...", ".a..b..b..", "...aab....", "....b....."], {"a": "gold4", "b": "gold2", "5": "gold5"})     # a sun
    p.darken(lambda x, y: y == 14 and 7 < x < 24, .7)
    return lid(p, "slate", 7, (10, 26))
add("Castle Banner Wall", banner_wall(), "wall", "Walls")

def chain_wall():
    p = Pic(32, 32); courses(p, "slate", [(9, 6, [0, 13, 22]), (15, 6, [5, 14, 27]), (21, 6, [1, 11, 23]), (27, 5, [6, 18, 29])], 1.8, .6, 12)
    for x0, n in ((5, 10), (14, 5), (25, 12)):
        p.rect(x0 - 1, 11, 4, 3, "iron1"); p.rect(x0 - 1, 11, 3, 1, "iron4"); p.put(x0, 12, "iron3")
        for k in range(n):
            y = 13 + k; p.put(x0 + 2, y, "slate0")
            if k % 3 == 2: p.put(x0, y, "iron4"); p.put(x0 + 1, y, "iron2")
            else: p.put(x0 - 1, y, "iron3"); p.put(x0, y, "iron5" if k % 3 == 0 else "slate0"); p.put(x0 + 1, y, "slate0" if k % 3 else "iron4"); p.put(x0 + 2, y, "iron2")
        p.grid(x0 - 2, 13 + n, [".abb.", "ab.bc", "b...c", "bb.cc"] if x0 != 14 else [".abb.", "a...c", "b...c", ".bcc."], {"a": "iron5", "b": "iron3", "c": "iron2"})
    for x, y in ((19, 25), (20, 25), (20, 26), (30, 18)): p.put(x, y, "copper2")
    return lid(p, "slate", 6, (8, 19, 29), 0, 3, 2)
add("Dungeon Chain Wall", chain_wall(), "wall", "Walls")

SKULL = ["..aabb..", ".aaaabb.", "aaaaabbc", "a##ab##c", "a##ab##c", ".bb#bbc.", "..bbbc..", "..b#b#.."]
def niche_wall():
    p = Pic(32, 32); courses(p, "cave", [(9, 7, [4, 12, 24]), (16, 8, [0, 10, 22]), (24, 8, [4, 12, 20])], 2.4, .5, 13)
    for y in range(11, 29):
        for x in range(8, 24):
            d = math.hypot(x + .5 - 16, y + .5 - 18) if y < 18 else abs(x + .5 - 16)
            if d < 5.3: p.put(x, y, "dark0")
            elif d < 7.6 and y < 27:
                a = math.atan2(y - 18, x + .5 - 16) * 8 / math.pi if y < 18 else y / 4.5; p.put(x, y, tone("cave", 4 - (x > 19) - (y > 23) - (a % 1 < .16) * 3))
    p.rect(8, 27, 16, 1, "cave5"); p.rect(8, 28, 16, 1, "cave3"); p.rect(8, 29, 16, 1, "cave0")
    p.grid(12, 19, SKULL, {"a": "bone5", "b": "bone4", "c": "bone2", "#": "dark0"})
    p.rect(21, 23, 2, 4, "bone4"); p.put(22, 24, "bone3"); p.put(22, 26, "bone2"); p.put(21, 22, "lava4"); p.put(21, 21, "lava5"); p.put(23, 26, "bone4")      # a burned-down candle
    return lid(p, "cave", 6, (3, 15, 25), 0, 4, 2)
add("Skull Niche Wall", niche_wall(), "wall", "Walls")

def mossy_wall():
    p = Pic(32, 32); courses(p, "stone", [(9, 5, [3, 10, 19, 25]), (14, 9, [4, 14, 23]), (23, 5, [6, 12, 21, 29]), (28, 4, [2, 17])], 2.1, .5, 15)
    lid(p, "stone", 7, (6, 20))
    for x in range(32):         # moss hangs from the top in tongues
        d = int(5 + wn(x, 0, 21, 8) * 9 + wn(x, 5, 22, 4) * 8)
        for y in range(2 + int(wn(x, 1, 23, 4) * 4), d): p.put(x, y, tone("moss", 1 if y >= d - 1 else 4 if y < 5 else 3 - (y > 9) * .6 + (noise(x, y // 2, 5) - .5) * 1.4))
        h = int(wn(x, 3, 24, 8) * 7) - 1
        for k in range(h): p.put(x, 31 - k, tone("moss", 3 if k == h - 1 else 2 - (k < 1)))
    for x, y in ((11, 20), (27, 17), (18, 26)): p.grid(x, y, [".a", "ab", ".b"], {"a": "moss4", "b": "moss2"})
    return p
add("Mossy Dungeon Wall", mossy_wall(), "wall", "Walls")

LEVEL = {c: i for r in RAMPS.values() for i, c in enumerate(r)}
def torch_wall(k):
    p = Pic(32, 32); courses(p, "cave", [(9, 8, [4, 12, 21]), (17, 7, [5, 16, 26]), (24, 8, [2, 13, 22])], 2.2, .5, 18); lid(p, "cave", 6, (2, 18), 0, 3, 2)
    R = (10.5, 11.5, 11)[k]
    for y in range(6, 32):      # warm light on the stones
        for x in range(32):
            d = math.hypot(x + .5 - 16, y - 15); l = LEVEL.get(p.get(x, y)[:3], 1)
            if d < R: p.put(x, y, tone("dirt", l + (d < R * .6)))
    p.rect(15, 21, 3, 7, "wood2"); p.rect(15, 21, 1, 7, "wood4"); p.rect(17, 21, 1, 7, "wood0"); p.rect(14, 18, 5, 3, "iron2"); p.rect(14, 18, 5, 1, "iron4"); p.put(18, 19, "iron1"); p.rect(14, 24, 5, 1, "iron3"); p.rect(15, 28, 3, 1, "dark0"); p.rect(19, 19, 1, 8, "dark0")
    F = ([".....o..", "...oo...", "..ooyo..", ".roywoo.", ".oywwyo.", ".rywwyr.", "..royr.."], ["..o.....", "...oo.o.", "..oyoo..", ".rowyoo.", ".oywwyo.", ".rywwyr.", "..ryor.."], ["....o...", "...oo...", ".o.oyo..", "..oywor.", ".oywwyo.", ".rywwyr.", "..royr.."])[k]
    p.grid(12, 12, F, {"o": "lava3", "r": "lava2", "y": "lava4", "w": "lava5"}); return p
add("Torch Wall", [torch_wall(k) for k in range(3)], "wall", "Walls", fps=6)

def marble_wall():
    p = Pic(32, 48)
    for y in range(8, 48):
        for x in range(32): p.put(x, y, tone("plaster", 3 + (wn(x + y * .6, y, 30, 8) > .6)))
    for a in ((1, 20, 5, 26), (5, 26, 4, 32), (28, 15, 31, 19), (27, 34, 30, 38)): p.line(*a, "plaster2")
    p.rect(0, 13, 32, 1, "plaster5"); p.rect(0, 14, 32, 1, "plaster1"); p.rect(0, 44, 32, 1, "plaster1"); p.rect(0, 45, 32, 1, "plaster5"); p.rect(0, 46, 32, 2, "plaster2")
    p.rect(8, 11, 18, 37, "plaster0"); p.rect(26, 15, 2, 29, "plaster2")
    for x in range(12): p.rect(11 + x, 17, 1, 24, tone("plaster", (3, 5, 4, 5, 4, 3, 4, 3, 2, 3, 2, 1)[x]))
    for y, x, w, v in ((11, 8, 18, 5), (12, 8, 18, 4), (13, 8, 18, 3), (14, 9, 16, 1), (15, 10, 14, 4), (16, 10, 14, 2), (41, 10, 14, 5), (42, 10, 14, 3), (43, 9, 16, 1), (44, 8, 18, 5), (45, 8, 18, 4), (46, 8, 18, 3), (47, 8, 18, 2)):
        for i in range(w): p.put(x + i, y, tone("plaster", v - (i > w * .65) - (i > w * .88)))
    for x in (8, 23): p.grid(x, 14, ["bab", "aba", ".a."], {"a": "gold3", "b": "gold4"})
    return lid(p, "plaster", 6, (), 0, 4, 2)
add("Marble Column Wall", marble_wall(), "wall", "Walls")

def throne_wall():
    p = Pic(32, 48); p.rect(0, 0, 32, 48, "red2")
    for y in range(12, 34):
        for x in range(32):
            if abs((x + .5) % 8 - 4) + abs((y + .5) % 8 - 4) < 1.5: p.put(x, y, "red3")
    for y, c in ((10, "gold5"), (11, "gold3"), (12, "gold1"), (33, "gold5"), (34, "gold3"), (35, "gold1")): p.rect(0, y, 32, 1, c)
    p.rect(0, 36, 32, 1, "dark3"); p.rect(0, 37, 32, 9, "dark2")            # wooden panels below
    for x0 in (4, 20): p.rect(x0, 38, 11, 7, "gold2"); p.rect(x0 + 1, 39, 9, 5, "dark1"); p.rect(x0 + 2, 40, 8, 4, "dark3"); p.rect(x0, 38, 11, 1, "gold4"); p.rect(x0, 38, 1, 7, "gold4")
    p.rect(0, 46, 32, 1, "gold3"); p.rect(0, 47, 32, 1, "gold1")
    for x0 in (1, 17):          # gilded half posts and a crown in each field
        for y in range(13, 33): p.put(x0, y, "gold4"); p.put(x0 + 1, y, "gold5"); p.put(x0 + 2, y, "gold2"); p.put(x0 + 3, y, "red0")
        for y in (13, 31): p.grid(x0 - 1, y, ["abbbc", "bccc2"], {"a": "gold5", "b": "gold4", "c": "gold2", "2": "gold1"})
        p.grid(x0 + 5, 18, ["....a....", "..a.b.a..", "a.ababa.c", "ab.aba.bc", "abbaaabbc", ".bbbbbcc.", ".d.ded.d.", ".cccccccc"], {"a": "gold5", "b": "gold4", "c": "gold2", "d": "red4", "e": "blue4"})
    return lid(p, "gold", 6, (4, 12, 20, 28), 0, 3, 2)
add("Throne Room Wall", throne_wall(), "wall", "Walls")

def ice_wall():
    p = Pic(32, 32); pts = [(3, 13, 2), (10, 12, 4), (18, 14, 3), (26, 12, 4), (6, 22, 3), (14, 24, 2), (22, 22, 4), (30, 23, 2), (9, 31, 2), (19, 32, 3), (27, 31, 2)]
    for y in range(32):
        for x in range(32):
            d = sorted((abs((x + .5 - a + 16) % 32 - 16) * 1.5 + abs(y + .5 - b) * .8 + ((x + .5 - a + 16) % 32 - 16) * .4, v, (x - a + 16) % 32 - 16) for a, b, v in pts)
            p.put(x, y, "ice1" if d[1][0] - d[0][0] < .9 else tone("ice", d[0][1] + (d[0][2] < -1.5)))
    for a in ((4, 15, 7, 12), (5, 16, 9, 12), (20, 26, 25, 21), (21, 27, 24, 24), (28, 17, 30, 15)): p.line(*a, "ice5")
    lid(p, "snow", 6, (), 0, 4, 1)
    for x in range(32): p.put(x, 7, "snow3"); p.put(x, 8, "ice1")
    for x, n in ((1, 5), (5, 9), (9, 4), (13, 7), (17, 4), (20, 10), (25, 5), (29, 7)):
        for k in range(n):
            w = 3 if k < n * .35 else 2 if k < n * .7 else 1
            for i in range(w): p.put((x + i) % 32, 7 + k, ("snow5", "ice4", "ice2")[i])
            p.put((x + w) % 32, 7 + k, "ice1")
    return p
add("Ice Wall", ice_wall(), "wall", "Walls")

def rock_front(p, pts, ramp, y0, v=2.4, sy=1.0, joint=0, seed=1, gap=1.1):
    """Natural rock: bulging lumps, lit from the upper left. Returns the joints."""
    J = set()
    for y in range(y0, p.h):
        for x in range(32):
            d = sorted((math.hypot((x + .5 - a + 16) % 32 - 16, (y + .5 - b) * sy), i, (x + .5 - a + 16) % 32 - 16, y + .5 - b) for i, (a, b) in enumerate(pts)); n, i, dx, dy = d[0]
            if d[1][0] - n < gap: p.put(x, y, ramp + str(joint)); J.add((x, y))
            else: p.put(x, y, tone(ramp, max(joint + 1, v + (noise(i, 1, seed) - .5) * .8 - dx * .2 - dy * .24 - (noise(x // 2, y // 2, seed + 3) < .1))))
    return J

def lava_wall(k):
    p = Pic(32, 32); J = rock_front(p, [(4, 12), (13, 11), (23, 13), (31, 18), (8, 20), (18, 20), (26, 25), (3, 28), (13, 29), (21, 31)], "cave", 8, 1.7, 1.0, 0, 3)
    hot = {(x, y) for x, y in J if wn(x, y, 5, 8) > .33}
    for x, y in hot: p.put(x, y, tone("lava", 2.6 + 1.3 * math.sin(k * math.tau / 3 + y * .35) + (y > 24) * .7))
    for x, y in sorted(hot):
        for a, b in ((1, 0), (-1, 0), (0, 1)):
            q = ((x + a) % 32, y + b)
            if q not in J and y + b < 32: p.put(*q, "lava1" if noise(*q, 4) > .3 else "lava0")
    lid(p, "cave", 6, (), 0, 3, 2)
    for x in range(32):
        h = 6 + int(wn(x, 2, 8, 4) * 3)
        for y in range(6, h + 1): p.put(x, y, "cave2" if y < h else "cave0")
    for x, y in ((6, 2), (7, 3), (8, 3), (20, 4), (21, 3), (22, 3), (23, 4)): p.put(x, y, tone("lava", 2 + (k + x) % 3 * .7))
    return p
add("Lava Rock Wall", [lava_wall(k) for k in range(3)], "wall", "Walls", fps=3, blend=1)

def shard(p, x, y, lean, h, w, ramp="crystal"):
    """One crystal growing up from (x, y)."""
    for k in range(h):
        t = k / h; W = w if t < .62 else max(1, round(w * (1 - t) / .38)); cx = x + lean * t
        for i in range(W): p.put(round(cx - W / 2) + i, y - k, tone(ramp, 4 if i < W * .34 else 3 if i < W * .67 else 2) if t < .62 else tone(ramp, 5 if i < W * .5 else 3))
def cluster(p, cx, cy, L, ramp="crystal"):
    for dx, dy, l, h, w in L: s = Pic(p.w, p.h); shard(s, cx + dx, cy + dy, l, h, w, ramp); s.outline(); p.stamp(s, 0, 0)

def crystal_wall():
    p = Pic(32, 48); rock_front(p, [(5, 14), (16, 13), (27, 16), (1, 25), (11, 25), (22, 27), (30, 35), (6, 37), (17, 38), (26, 46), (10, 47)], "slate", 8, 1.7, .8, 0, 7)
    lid(p, "slate", 6, (), 0, 3, 2)
    for x in range(32):
        h = 7 + int(wn(x, 2, 9, 4) * 4)
        for y in range(6, h + 1): p.put(x, y, "slate2" if y < h else "slate0")
    for cx, cy, L in ((9, 33, ((-4, 1, -5, 10, 3), (4, 1, 5, 11, 3), (0, 1, 0, 17, 5), (-2, 2, -2, 8, 3), (3, 2, 2, 7, 3))), (24, 45, ((-3, 0, -3, 9, 3), (3, 0, 3, 8, 3), (0, 1, 1, 13, 4)))):
        p.oval(cx + .5, cy, 7, 2.4, "slate0"); cluster(p, cx, cy, L); p.oval(cx + .5, cy + 2, 6, 1.4, "slate2"); p.rect(cx - 4, cy + 1, 6, 1, "slate3")
    for x, y in ((21, 18), (28, 25), (2, 42), (18, 30)): p.grid(x, y, ["ab", "bc"], {"a": "crystal4", "b": "crystal3", "c": "crystal1"})
    p.darken(lambda x, y: y >= 46, .75); return p
add("Crystal Cave Wall", crystal_wall(), "wall", "Walls")

def cave_wall():
    """Tall lumps of rock, the upper ones hang over the lower ones; rubble at the foot."""
    p = Pic(32, 32); rock_front(p, [(4, 12), (11, 15), (19, 11), (27, 14), (1, 22), (8, 25), (16, 21), (23, 24), (30, 27)], "warmstone", 6, 2.3, .62, 0, 12, 1.3)
    for x in range(32):
        h = 6 + int(wn(x, 0, 31, 8) * 4 + wn(x, 3, 35, 4) * 3)
        for y in range(h + 2): p.put(x, y, "warmstone0" if y == h + 1 else "warmstone3" if y == h else tone("warmstone", 4 + (y == 0) - (wn(x, y * 2, 36, 4) > .68)))
        p.put(x, h + 2, "warmstone1")
    for x, y, r in ((3, 29, 3), (9, 31, 2), (20, 30, 3), (26, 31, 2)): p.ball(x, y, r, r * .8, "warmstone", 1, 4); p.put(x - r, y + 1, "warmstone0")
    return p
add("Rough Cave Wall", cave_wall(), "wall", "Walls")

def glyph_wall():
    p = Pic(32, 48)
    for y in range(8, 48):
        for x in range(32): p.put(x, y, tone("sand", 3 + (wn(x, y * 2, 50, 8) > .64) - (wn(x, y * 2, 51, 8) > .72)))
    p.rect(0, 13, 32, 1, "sand1"); p.rect(0, 14, 32, 1, "sand4"); p.rect(0, 40, 32, 1, "sand1"); p.rect(0, 41, 32, 1, "sand5")
    for x in range(32): p.rect(x, 11, 1, 2, "teal2" if x % 4 < 2 else "red2"); p.put(x, 43, "teal2" if x % 8 < 4 else "gold3"); p.put(x, 44, "teal1" if x % 8 < 4 else "gold2")
    for x in (1, 11, 21): p.rect(x, 15, 1, 25, "sand1"); p.rect(x + 1, 15, 1, 25, "sand4")
    G = {"bird": ["..##...", ".#.#...", "..###..", "..####.", "..#####", "...#...", "..##..."], "eye": [".####..", "#.##.#.", "######.", "..#.#..", ".##..#."], "wave": ["#..#..#", ".##.##.", "#..#..#", ".##.##."], "reed": [".#...#.", "##..##.", ".#...#.", ".#...#."], "sun": ["..###..", ".#...#.", ".#.#.#.", ".#...#.", "..###.."],
         "snake": ["##.....", "#.#....", "..#..##", "..###.."], "man": ["..##...", "..##.#.", ".#####.", "#.##...", "..##...", ".#..#.."], "pot": [".#####.", "..###..", ".#####.", ".#####.", "..###.."], "ladder": ["#####", "#...#", "#####", "#...#", "#####"], "star": ["...#...", ".#.#.#.", "..###..", "#######", "..###.."], "boat": ["...#...", "...##..", "#..#..#", ".#####."]}
    for x, col in ((3, ("bird", "wave", "sun", "reed")), (13, ("eye", "man", "boat", "ladder")), (23, ("star", "snake", "pot", "eye"))):
        y = 16
        for n in col:
            for d, c in ((1, "sand4"), (0, "sand0")):
                for j, r in enumerate(G[n]):
                    for i, ch in enumerate(r):
                        if ch == "#": p.put(x + i, y + j + d, c)
            y += len(G[n]) + 1
    p.line(28, 41, 30, 47, "sand1"); p.line(16, 45, 14, 47, "sand1")
    return lid(p, "sand", 6, (5, 21), 0, 4, 2)
add("Hieroglyph Temple Wall", glyph_wall(), "wall", "Walls")

def iron_wall():
    p = Pic(32, 32)
    for x0, y0, w, h in ((4, 9, 18, 13), (22, 9, 14, 10), (22, 19, 14, 13), (4, 22, 18, 10)):
        for y in range(h):
            for x in range(w): p.put((x0 + x) % 32, y0 + y, tone("iron", 4 if y == 0 or x == 0 and y < h - 2 else 0 if y == h - 1 or x == w - 1 else 1 if x == w - 2 or y == h - 2 else 3 if (x + y) % 23 < 3 else 2))
        for a in range(2, w - 2, 5):
            for b in (2, h - 4): X = x0 + a; p.put(X % 32, y0 + b, "iron5"); p.put((X + 1) % 32, y0 + b, "iron3"); p.put(X % 32, y0 + b + 1, "iron1"); p.put((X + 1) % 32, y0 + b + 1, "iron0")
    for x, y, n in ((9, 17, 4), (17, 13, 5), (26, 24, 6), (1, 13, 4), (13, 26, 4)):        # running rust
        for k in range(n): p.put(x, y + k, tone("copper", 3 - k * .5))
        p.put(x + 1, y, "copper2"); p.put(x + 1, y + 1, "copper1")
    for k in range(3): p.rect(23, 23 + k * 2, 8, 1, "iron0"); p.rect(23, 24 + k * 2, 8, 1, "iron4")     # a vent
    return lid(p, "iron", 6, (12, 28), 0, 3, 2)
add("Iron Plate Wall", iron_wall(), "wall", "Walls")

def bamboo_wall():
    p = Pic(32, 48)
    for k in range(8):
        x0 = k * 4; top = (6, 3, 8, 4, 7, 2, 5, 9)[k]; r = "green" if k % 3 else "moss"
        for y in range(top, 48):
            nd = (y + k * 7) % (11 + k % 2 * 2)
            for i, v in enumerate((3, 4, 2, 0)): p.put(x0 + i, y, tone(r, v + 1 if nd == 0 and i < 3 else v - 1 if nd == 1 else v))
        p.rect(x0, top, 3, 2, r + "5"); p.put(x0 + 1, top + 1, r + "0"); p.rect(x0, top + 2, 3, 1, r + "1")
    for y0 in (17, 36):
        for x in range(32):
            for j, v in enumerate((4, 3, 2)): p.put(x, y0 + j, tone("straw", v - (x % 4 == 3) - (x % 8 == j + 2)))
            p.put(x, y0 + 3, "pine1")
    for x, y in ((10, 20), (26, 39)): p.line(x, y, x - 2, y + 4, "straw3"); p.line(x + 1, y, x + 2, y + 5, "straw2")
    for x, y in ((3, 10), (20, 26), (12, 43)): p.grid(x, y, ["..ab", "abb.", "..ba", "...b"], {"a": "leaf5", "b": "leaf4"})
    p.darken(lambda x, y: y >= 46, .72); return p
add("Bamboo Wall", bamboo_wall(), "wall", "Walls")

def thorn_wall():
    p = Pic(32, 32)
    for y in range(32):
        for x in range(32):
            if y < 2 + wn(x, 0, 60, 4) * 4: continue
            u = (x + y // 4 * 2) % 32; k = u % 4
            p.put(x, y, tone("pine", (3.6 if y < 11 else 2.1) + (noise(u // 4, y // 4, 61) - .5) * 1.6 - (y % 4 == 3) * 1.2 - (k == 3) * .9 + (y % 4 == 0) * .5))
    p.darken(lambda x, y: 11 <= y < 14, .75)
    for a, b, c, ph, cc in ((14, 5, 1, 0, "wood"), (21, 4, 2, 2, "dark"), (8, 2.5, 1, 4, "wood"), (27, 2, 1, 1, "wood")):
        f = lambda x: round(a + b * math.sin(x * math.tau / 32 * c + ph))
        for x in range(32):
            lo, hi = sorted((f(x), f(x + 1)))
            for yy in range(lo, hi + 1): p.put(x, yy, cc + "3"); p.put(x, yy + 1, cc + "1"); p.put(x, yy + 2, "pine0")
            if x % 5 == a % 5: s = -1 if x % 2 else 2; p.put(x, f(x) + s, "bone3"); p.put(x - 1, f(x) + s + (1 if s > 0 else -1), "bone5")
    for x, y in ((6, 10), (19, 17), (27, 7), (11, 24)): p.grid(x, y, [".ab.", "abbc", "bcab", ".cc."], {"a": "red4", "b": "red3", "c": "red1"})
    p.outline("pine0"); p.darken(lambda x, y: y >= 30, .7); return p
add("Thorn Hedge Wall", thorn_wall(), "wall", "Walls")

def library_wall():
    p = Pic(32, 48); p.rect(0, 0, 32, 48, "dark1")
    B = ([("red", 4, 9), ("red", 4, 9), ("blue", 3, 8), ("straw", 3, 9), ("green", 4, 7), ("purple", 3, 9), ("bone", 3, 8), ("copper", 4, 9)], [("teal", 3, 8), ("oldwood", 4, 9), ("oldwood", 4, 9), None, ("gold", 3, 7), ("red", 3, 9), ("blue", 4, 8)], [("purple", 4, 9), ("green", 3, 8), ("copper", 3, 9), ("bone", 3, 7), ("teal", 4, 9), ("blue", 3, 9), ("blue", 3, 9), ("red", 4, 8)])
    for s, y1 in enumerate((20, 32, 44)):
        x = 3
        for b in B[s]:
            if b is None:           # a skull keeps watch between the books
                p.grid(x, y1 - 6, ["..aab..", ".aaaab.", ".aaaab.", ".#a#bc.", ".abbbc.", "..b#b.."], {"a": "bone5", "b": "bone4", "c": "bone2", "#": "dark0"}); x += 7; continue
            r, w, h = b
            for i in range(min(w, 30 - x)):
                for j in range(h): p.put(x + i, y1 - h + j, tone(r, (4 if i == 0 else 1 if i == w - 1 else 3) + (j == 0) * (i < w - 1)))
            p.rect(x, y1 - h + 2, w - 1, 1, "gold4" if r != "gold" else "red2"); p.rect(x, y1 - 2, w - 1, 1, "gold3" if r != "gold" else "red2"); x += w
        p.rect(2, y1, 28, 1, "wood5"); p.rect(2, y1 + 1, 28, 1, "wood3"); p.rect(2, y1 + 2, 28, 1, "wood0")
        p.darken(lambda x, y: y1 - 10 <= y < y1 - 8 and 1 < x < 30, .6)
    for x, c in ((0, "wood4"), (1, "wood2"), (2, "wood0"), (30, "wood0"), (31, "wood3")): p.rect(x, 9, 1, 39, c)
    p.rect(0, 45, 32, 1, "wood4"); p.rect(0, 46, 32, 1, "wood2"); p.rect(0, 47, 32, 1, "wood0")
    return lid(p, "wood", 6, (), 0, 4, 2)
add("Library Wall", library_wall(), "wall", "Walls")

def bone_wall():
    p = Pic(32, 32); p.rect(0, 0, 32, 32, "dark0"); L = {"a": "bone5", "b": "bone4", "c": "bone2", "#": "dark0"}
    for x0 in (0, 8, 16, 24): p.grid(x0, 8, SKULL if x0 % 16 else ["..aabb..", ".aaabbb.", "aaaabbbc", "b##bb##c", "b##bb##c", "cbb#bbcc", ".b.b.bc.", "..bbbc.."], L)
    for r in range(3):          # the ends of stacked leg bones
        for k in range(8): p.grid(k * 4 + r % 2 * 2 - 4 * 0, 16 + r * 4, ["ab.", "bbc", "cc."] if (k + r) % 3 else ["bb.", "bdc", "cc."], {"a": "bone5", "b": "bone4" if r < 2 else "bone3", "c": "bone2", "d": "bone0"})
    p.grid(0, 20, ["."], L); p.put(0, 20, "bone2")
    p.rect(0, 28, 32, 1, "bone4"); p.rect(0, 29, 32, 1, "bone3"); p.rect(0, 30, 32, 1, "bone1")      # long bones along the foot
    for x in (2, 18): p.grid(x, 27, ["ab.ab", "bbabc", "bb.bc", "ac.bc"], L)
    for y, o in ((0, 0), (3, 9)):           # on top: bones laid side by side
        p.rect(0, y + 1, 32, 1, "bone5" if y == 0 else "bone4"); p.rect(0, y + 2, 32, 1, "bone3")
        for x in (6 + o, 22 + o):
            for i, r in enumerate(["ab.ab", "bb.bb", "bc.bc", "cc.cc"]):
                for j, ch in enumerate(r): p.put((x + j) % 32, y + i, L.get(ch, "dark0"))
    p.rect(0, 7, 32, 1, "dark0"); p.darken(lambda x, y: 8 <= y < 10, .78); p.darken(lambda x, y: y >= 30, .75); return p
add("Bone Wall", bone_wall(), "wall", "Walls")

def glass_wall():
    p = Pic(32, 48); courses(p, "warmstone", [(9, 7, [4, 12, 20]), (16, 8, [5, 27]), (24, 8, [2, 29]), (32, 8, [5, 27]), (40, 8, [3, 12, 22])], 2.5, .4, 22)
    def arch(x, y, w, y1):      # a pointed arch: two big circles
        dx = abs(x + .5 - 16)
        return y <= y1 and (dx < w if y > 23 else math.hypot(dx + w * .55, y + .5 - 24) < w * 1.55)
    for y in range(9, 44):
        for x in range(32):
            if arch(x, y, 10.4, 41): p.put(x, y, tone("warmstone", 4 if x < 12 else 2 if x > 20 else 3))
            if arch(x, y, 8.6, 40): p.put(x, y, "dark0")
    cell = {}
    for y in range(10, 40):
        for x in range(32):
            if not arch(x, y, 7.7, 39): continue
            dx, dy = x + .5 - 16, y + .5 - 25; d = math.hypot(dx, dy)
            if d < 3.4: c = ("gold", 4, 0)
            elif y > 33 + 1.6 * math.sin(x * .7): c = ("green", 3, 1 + (x > 13) + (x > 18))
            elif y > 28.5 + 1.2 * math.sin(x * .5 + 2): c = ("teal", 2, 5 + (x > 10) + (x > 16) + (x > 21))
            else:
                s = int((math.atan2(dy, dx) + math.pi + .22) / (math.pi / 7)); c = (("blue", 3), ("purple", 3), ("red", 3), ("blue", 4), ("red", 2))[s % 5] + (10 + s + 20 * (d > 8.2),)
            cell[x, y] = c
    for (x, y), c in cell.items():
        edge = any(cell.get(q, c)[2] != c[2] for q in ((x + 1, y), (x, y + 1))); p.put(x, y, "dark0" if edge else tone(c[0], c[1] + ((x + y) % 11 < 2)))
    p.rect(5, 41, 22, 1, "warmstone5"); p.rect(5, 42, 22, 2, "warmstone3"); p.rect(5, 44, 22, 1, "warmstone0")
    return lid(p, "warmstone", 6, (9, 25), 0, 4, 2)
add("Stained Glass Wall", glass_wall(), "wall", "Walls")

def sewer_wall():
    p = Pic(32, 32)
    for y in range(9, 32):
        r = (y - 9) // 3; v = (y - 9) % 3
        for x in range(32):
            u = (x + (r % 2) * 4 + 2) % 32; n = noise(u // 8, r, 70); p.put(x, y, "pine0" if v == 2 or u % 8 == 7 else tone("pine" if n > .3 else "slate", 1.6 + n + (v == 0) * .8))
    p.oval(16, 18, 8.6, 8, "iron0"); p.oval(16, 18, 7.8, 7.2, lambda x, y: tone("copper", 4 - (x + y * 1.3 - 26) * .16)); p.oval(16.3, 18.4, 5.6, 5, "copper0"); p.oval(16.5, 18.8, 5, 4.4, "dark0")
    for a in range(8): p.put(16 + 6.6 * math.cos(a * math.tau / 8 + .4) - .4, 18 + 6 * math.sin(a * math.tau / 8 + .4) - .4, "copper5" if 3 <= a <= 6 else "copper1")
    for y in range(21, 32):     # foul water runs out
        for x in range(13 if y > 24 else 14, 20 if y > 24 else 19): p.put(x, y, tone("moss", 4 if x in (14, 17) and (y + x) % 5 else 3 if x < 18 else 2))
        if y > 24: p.put(12, y, "pine0"); p.put(20, y, "pine0")
    p.rect(10, 30, 13, 2, "moss3"); p.rect(11, 30, 4, 1, "moss5"); p.rect(17, 31, 5, 1, "moss4")
    for x, y, n in ((3, 9, 6), (4, 9, 9), (26, 9, 8), (29, 9, 5), (5, 9, 4)):
        for k in range(n): p.put(x, y + k, tone("moss", 3 - k * .25))
    return lid(p, "slate", 6, (4, 12, 20, 28), 0, 3, 2)
add("Sewer Pipe Wall", sewer_wall(), "wall", "Walls")

# ---------------------------------------------------------------------------
# Blocks: a lit top, a front and a small shadow to the right
# ---------------------------------------------------------------------------
def cube(ramp, top=5, v=3, h=13, w=13, x0=1, y0=1, H=16):
    """The plain body: top rows light, front one tone darker with a dark right side and foot. Add details, then call done()."""
    p = Pic(16, H)
    for y in range(h):
        for x in range(w):
            if y < top: c = v + 1 + (y == 0) - (x == w - 1)
            elif y == top: c = v + 2 - (x > w - 3)
            else: c = v + (x == 0) - (x >= w - 2) - (y >= h - 2)
            p.put(x0 + x, y0 + y, tone(ramp, c))
    return p

def done(p, round_=True, c=None, low=None):
    """Outline and shadow. The two lowest rows are kept free for them."""
    p.a[-2:] = 0
    if round_:
        ys, xs = np.where(p.a[:, :, 3] == 255)
        for x, y in ((xs.min(), ys.min()), (xs.max(), ys.min()), (xs.min(), ys.max()), (xs.max(), ys.max())): p.a[y, x] = 0
    p.outline(c); b = p.h; p.poly_shadow([(5, b - 4), (14, b - 9), (16, b - 7), (16, b - 1), (14, b), (3, b)] if low is None else low); return p
def block(name, p, **k):
    q = p if isinstance(p, list) else [p]; th = q[0].h // 16
    add(name, p, "big", "Blocks", solid=["^"] * (th - 1) + ["#"], **k)

def stone_block():
    p = cube("stone"); p.rect(4, 2, 6, 1, "stone5"); p.rect(8, 4, 3, 1, "stone3")
    for x, y in ((3, 8), (4, 8), (3, 9), (9, 10), (10, 10), (6, 12), (10, 8)): p.put(x, y, "stone2")
    for x, y in ((4, 9), (10, 11), (5, 12)): p.put(x, y, "stone4")
    return done(p)
block("Stone Block", stone_block())

def cracked_block():
    p = cube("warmstone")
    crack(p, [(6, 1), (7, 3), (5, 5), (7, 8), (5, 10), (6, 13)], "warmstone0", "warmstone5"); crack(p, [(7, 8), (10, 9), (11, 12)], "warmstone0", "warmstone4"); crack(p, [(7, 3), (11, 4)], "warmstone0"); crack(p, [(5, 10), (2, 11)], "warmstone0"); p.put(9, 7, "warmstone1"); p.put(10, 6, "warmstone0")
    for x, y in ((12, 1), (13, 1), (13, 2), (13, 3), (1, 13), (1, 12), (2, 13), (6, 1), (12, 13), (13, 12)): p.put(x, y, None); p.a[y, x] = 0
    p = done(p, False); p.rect(1, 14, 2, 1, "warmstone3"); p.put(14, 14, "warmstone3"); p.put(13, 15, "warmstone1"); p.put(14, 15, "warmstone1"); p.put(1, 15, "warmstone1"); return p
block("Cracked Block", cracked_block())

def push_block():
    p = cube("slate", 6)
    p.grid(1, 1, ["......5......", ".....515.....", "...5.....5...", "..51.....15..", "...5..5..5...", ".....515....."], {"5": "gold4", "1": "gold2"})
    p.rect(3, 8, 9, 5, "slate1"); p.rect(4, 9, 8, 4, "slate4"); p.rect(4, 9, 7, 3, "slate2"); p.rect(2, 13, 11, 1, "slate1")
    p.grid(4, 9, ["..4...4.", ".44444443"[:8], "..4...4."], {"4": "gold3", "3": "gold2"}); return done(p)
block("Push Block", push_block())

def brick_block():
    p = Pic(16, 16)
    for r, (y, h, js) in enumerate(((1, 3, (1, 6, 11)), (4, 3, (1, 4, 9)), (7, 3, (1, 7, 13)), (10, 4, (1, 5, 10)))):
        for k, a in enumerate(js):
            b = js[k + 1] if k < 2 else 14
            for x in range(a, b):
                for j in range(h): e = x == b - 1 and b < 14 or j == h - 1; p.put(x, y + j, tone("brick", 1 if e else (4 if r < 2 else 3) + (j == 0 and r < 3) - (noise(k, r, 3) > .6) - (x > 11 and r > 1)))
    p.rect(1, 6, 13, 1, "brick5"); p.rect(1, 13, 13, 1, "brick1"); return done(p)
block("Brick Block", brick_block())

def ice_block():
    p = cube("ice", 5, 3)
    p.poly([(2, 7), (8, 7), (2, 13)], "ice4"); p.poly([(13, 7), (13, 13), (7, 13)], "ice2"); p.poly([(1, 5), (6, 1), (10, 1), (5, 6), (1, 6)], "ice5")
    p.line(10, 13, 13, 10, "ice1"); p.line(4, 12, 9, 7, "ice5"); p.line(6, 12, 11, 7, "snow5"); p.line(3, 9, 5, 7, "snow5"); p.line(9, 10, 10, 11, "ice5"); p.put(11, 12, "ice4")
    p.rect(1, 1, 5, 1, "snow5"); p.rect(1, 1, 1, 4, "snow5"); return done(p, True, "ice0")
block("Ice Block", ice_block())

def iron_crate():
    p = cube("iron", 5, 2)
    p.rect(3, 2, 9, 3, "iron2"); p.rect(3, 2, 9, 1, "iron1")
    p.rect(3, 8, 9, 5, "iron0"); p.grid(3, 8, ["44.....43", ".443.443.", "...454...", ".344.344.", "43.....33"], {"5": "iron5", "4": "iron4", "3": "iron3"})
    for x, y in ((2, 7), (12, 7), (2, 12), (12, 12), (2, 2), (12, 2), (2, 4), (12, 4)): p.put(x, y, "iron5")
    p.rect(1, 12, 1, 2, "copper2"); p.put(11, 13, "copper2"); return done(p, False)
block("Iron Crate Block", iron_crate())

def gold_block():
    p = Pic(16, 16)             # a big cast bar, narrower at the top
    for y in range(1, 14):
        a = 3 if y < 6 else 3 - (y - 5) // 3; a = max(1, a)
        for x in range(a, 15 - a): p.put(x, y, tone("gold", 5 if y in (1, 6) or y < 6 and x == a else 4 if y < 6 else (4 if x < a + 2 else 3 if x < 10 else 2) - (y > 12)))
    p.rect(5, 3, 5, 2, "gold3"); p.rect(5, 3, 4, 1, "gold2")
    p.grid(5, 8, [".aa.", "a..b", "a..b", ".bb."], {"a": "gold1", "b": "gold5"}); p.grid(10, 1, [".5.", "555", ".5."], {"5": "snow5"}); return done(p)
block("Gold Block", gold_block())

def rune_block():
    p = cube("cave", 5, 2); p.rect(3, 2, 9, 3, "cave2"); p.rect(3, 4, 9, 1, "cave4")
    for x in (4, 7, 10): p.put(x, 3, "crystal3")
    g = ["..aaa..", ".a...a.", "a..5..b", ".a...b.", "..abb.."]       # an open eye
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)): p.grid(4 + dx, 8 + dy, g, {"a": "purple2", "b": "purple2", "5": "purple2"})
    p.grid(4, 8, g, {"a": "crystal4", "b": "crystal3", "5": "crystal5"}); p.rect(1, 13, 13, 1, "cave1"); return done(p)
block("Rune Block", rune_block())

def skull_block():
    p = cube("slate", 4, 2, 14, 13, 1, 0)
    p.grid(2, 4, ["..aaaabb...", ".aaaaabbbc.", "aaaaaabbbcc", "a###aab###c", "a#r#aab#r#c", "aa#aa#ab#bc", ".bbb###bbc.", "..bbbbbbc..", "..b#b#b#c..", "..c#c#c#c.."], {"a": "bone5", "b": "bone3", "c": "bone2", "#": "dark0", "r": "lava3"}); p.rect(4, 1, 6, 1, "slate4"); return done(p)
block("Skull Block", skull_block())

def mossy_block():
    p = cube("warmstone", 5, 2)
    p.rect(1, 9, 13, 1, "warmstone1"); p.rect(7, 10, 1, 4, "warmstone1"); p.rect(4, 7, 1, 2, "warmstone1"); p.rect(11, 7, 1, 2, "warmstone1"); p.rect(1, 10, 6, 1, "warmstone3"); p.rect(8, 10, 4, 1, "warmstone3")
    for x in range(1, 14):
        d = (6, 9, 10, 7, 6, 7, 8, 7, 5, 5, 8, 11, 9)[x - 1]
        for y in range(1 if x < 11 else 2, d): p.put(x, y, tone("moss", 1 if y == d - 1 else 5 if (x * 5 + y * 3) % 11 < 2 and y < 5 else 4 if y < 4 else 3 if (x + y) % 4 else 2))
    for x, y in ((4, 3), (9, 2)): p.put(x, y, "pink4"); p.put(x + 1, y, "pink5")
    p.rect(1, 13, 4, 1, "moss2"); p.put(2, 12, "moss3"); return done(p)
block("Mossy Block", mossy_block())

def sand_block():
    p = Pic(16, 16); L = (2, 1, 1, 1, 1, 1, 2, 1, 1, 2, 1, 1, 1, 1); R = (12, 13, 13, 13, 13, 13, 12, 13, 13, 12, 13, 13, 13, 12)
    for y in range(1, 14):      # layers of old sand, the soft ones eaten by the wind
        for x in range(L[y], R[y] + 1):
            c = 4 + (y < 3) if y < 6 else {6: 5, 7: 3, 8: 3, 9: 1, 10: 4, 11: 3, 12: 2, 13: 2}[y] + (math.sin(x * .9) > .6 and y in (8, 11))
            p.put(x, y, tone("sand", c - (x > 11 and y > 5)))
    for x, y, n in ((3, 3, 4), (8, 4, 4), (9, 2, 2)): p.rect(x, y, n, 1, "sand3")
    p.grid(5, 11, ["ab", ".b"], {"a": "sand1", "b": "sand2"}); done(p); p.grid(1, 13, ["..b", "baab", "bbbb"], {"a": "sand4", "b": "sand3"}); p.rect(11, 15, 3, 1, "sand3"); return p
block("Sand Block", sand_block())

def beam_block():
    p = Pic(16, 16)             # four beams lashed together, their cut ends in front
    for x0 in (1, 7):
        for y in range(1, 6):
            for x in range(6 if x0 == 1 else 7): p.put(x0 + x, y, tone("wood", 1 if x == 5 and x0 == 1 else 4 + (x == 0) - ((x * 3 + y) % 7 == 0)))
        for y0 in (6, 10):
            for y in range(4):
                for x in range(6 if x0 == 1 else 7): p.put(x0 + x, y0 + y, "wood1" if x == 5 and x0 == 1 or y == 3 else tone("wood", 5 if y == 0 else 4 if x < 5 else 3))
            p.rect(x0 + 1, y0 + 1, 3, 1, "wood2"); p.put(x0 + 4, y0 + 1, "wood3"); p.put(x0 + 2, y0 + 1, "wood4"); p.put(x0 + 1, y0 + 2, "wood3")
    for y in (2, 3): p.rect(1, y, 13, 1, "straw4" if y == 2 else "straw2"); [p.put(x, y, "straw1") for x in range(2 + y % 2, 14, 3)]
    return done(p, False)
block("Wooden Beam Block", beam_block())

def crystal_block():
    p = Pic(16, 16)
    p.poly([(4, 1), (11, 1), (14, 4), (14, 11), (11, 14), (4, 14), (1, 11), (1, 4)], "crystal3")
    for pts, c in (([(4, 1), (11, 1), (9, 4), (5, 4)], "crystal5"), ([(1, 4), (4, 1), (5, 4), (4, 7)], "crystal4"), ([(11, 1), (14, 4), (11, 7), (9, 4)], "crystal4"), ([(5, 4), (9.5, 4), (11, 7), (4, 7)], "crystal4"),
                   ([(1, 4), (4, 7), (4, 11), (1, 11)], "crystal3"), ([(11, 7), (14, 4), (14, 11), (11, 11)], "crystal1"), ([(4, 7), (11, 7), (11, 11), (4, 11)], "crystal3"), ([(4, 11), (11, 11), (11, 14), (4, 14)], "crystal2"), ([(1, 11), (4, 11), (4, 14)], "crystal2"), ([(11, 11), (14, 11), (11, 14)], "crystal1")): p.poly(pts, c)
    p.line(4, 7, 10, 7, "crystal5"); p.line(2, 4, 4, 6, "crystal5"); p.line(5, 10, 7, 8, "crystal5"); p.line(6, 10, 7, 9, "crystal4"); p.put(6, 2, "snow5"); p.put(5, 2, "snow5"); return done(p, False)
block("Crystal Block", crystal_block())

def lava_block(k):
    p = cube("cave", 5, 1); s = lambda a: tone("lava", 3 + 1.2 * math.sin(a + k * math.tau / 3)); n = 0
    for pts in (((1, 3), (4, 2), (6, 4), (6, 7), (4, 9), (5, 13)), ((6, 4), (10, 3), (12, 1)), ((6, 7), (9, 9), (13, 8)), ((9, 9), (10, 13)), ((4, 9), (1, 10))):
        for (a, b), (c, d) in zip(pts, pts[1:]): p.line(a, b + 1, c, d + 1, "lava1")
    for pts in (((1, 3), (4, 2), (6, 4), (6, 7), (4, 9), (5, 13)), ((6, 4), (10, 3), (12, 1)), ((6, 7), (9, 9), (13, 8)), ((9, 9), (10, 13)), ((4, 9), (1, 10))):
        for (a, b), (c, d) in zip(pts, pts[1:]): n += 1; p.line(a, b, c, d, s(n * .9))
    p.put(6, 7, "lava5"); p.put(9, 9, "lava5"); p.rect(8, 6, 4, 1, "cave4"); p.rect(2, 6, 3, 1, "cave4"); return done(p)
block("Lava Block", [lava_block(k) for k in range(3)], fps=3, blend=1)

def spike_block():
    p = cube("iron", 4, 2, 9, 11, 2, 5)
    for x in (2, 6, 10): p.grid(x, 1, [".5.", ".5.", ".42", "542", "431"], {"5": "snow5", "4": "iron4", "3": "iron3", "2": "iron2", "1": "iron1"})
    for x in (4, 8): p.grid(x, 5, [".5.", ".42", "542", "431"], {"5": "snow5", "4": "iron4", "3": "iron3", "2": "iron2", "1": "iron1"})
    for x in range(2, 13): p.put(x, 11, "red2" if (x // 2) % 2 else "gold3"); p.put(x, 12, "red2" if ((x + 1) // 2) % 2 else "gold3")
    return done(p, False)
block("Spike Block", spike_block())

def ring(p, x0, w, y, h, ramp, v=3, dip=1):
    """A flat round slab of a pillar: lit upper edge, lower edge bent down."""
    for x in range(w):
        t = (x + .5) / w; b = round(dip * math.sqrt(max(0, 1 - (2 * t - 1) ** 2)) * 1.2)
        for j in range(h + b): p.put(x0 + x, y + j, tone(ramp, v + (j == 0) + (t < .35) - (t > .62) - (t > .85) - (j == h + b - 1)))

LOW = lambda b: [(9, b - 5), (15, b - 6), (16, b - 4), (16, b - 1), (13, b), (5, b)]
def stump():
    p = Pic(16, 16); ring(p, 1, 13, 11, 2, "stone", 3)
    for x in range(2, 13):      # what is left of a pillar, its broken top slopes to the right
        top = (4, 3, 2, 2, 3, 4, 4, 5, 6, 6, 7)[x - 2]; v = (2, 4, 3, 4, 3, 4, 3, 2, 3, 1, 1)[x - 2]
        for y in range(top, 12): p.put(x, y, tone("stone", v))
    p.poly([(2, 5), (5, 2), (9, 5), (12, 7), (11, 8), (7, 7), (4, 6)], "stone4"); p.line(4, 4, 8, 5, "stone5"); p.put(7, 6, "stone2"); p.put(9, 7, "stone3"); p.line(6, 8, 7, 11, "stone1")
    done(p, False, None, LOW(16)); p.grid(0, 13, [".ab", "abb", "11."], {"a": "stone4", "b": "stone3", "1": "stone0"}); p.put(3, 11, "moss3"); p.put(4, 12, "moss3"); p.put(3, 12, "moss2"); return p
block("Pillar Stump", stump())

def stone_pillar():
    p = Pic(16, 32)             # stacked square drums with a heavy head
    for y in range(1, 5): p.rect(1, y, 13, 1, "warmstone5" if y == 1 else "warmstone4")
    p.rect(1, 5, 13, 3, "warmstone3"); p.rect(1, 5, 13, 1, "warmstone5"); p.rect(11, 6, 3, 2, "warmstone2"); p.rect(2, 8, 11, 2, "warmstone2"); p.rect(2, 8, 3, 1, "warmstone3")
    for y0, h in ((10, 6), (16, 5), (21, 5)):
        for y in range(h):
            for x in range(3, 12): p.put(x, y0 + y, tone("warmstone", 1 if y == h - 1 else 3 + (x < 5) - (x > 8) - (x > 10) + (y == 0) * .5))
    p.rect(5, 13, 2, 1, "warmstone2"); p.line(8, 17, 7, 19, "warmstone1"); p.rect(4, 23, 2, 1, "warmstone2"); p.rect(3, 10, 9, 1, "warmstone1")
    p.rect(2, 26, 11, 1, "warmstone5"); p.rect(2, 27, 11, 1, "warmstone3"); p.rect(1, 28, 13, 1, "warmstone4"); p.rect(1, 29, 13, 1, "warmstone3"); p.rect(11, 27, 3, 3, "warmstone1")
    return done(p, False, None, LOW(32))
block("Stone Pillar", stone_pillar())

def marble_column():
    p = Pic(16, 48)
    p.rect(1, 1, 13, 3, "plaster4"); p.rect(1, 1, 13, 1, "plaster5"); p.rect(1, 4, 13, 1, "plaster5"); p.rect(1, 5, 13, 1, "plaster3"); p.rect(11, 5, 3, 1, "plaster2")
    p.rect(3, 6, 9, 4, "plaster3"); p.grid(0, 6, [".abba.abbc....", "ab.abab.bb..."[:13], "ab1.aba1.bb", ".abb...bbc."], {"a": "plaster5", "b": "plaster4", "c": "plaster2", "1": "plaster1"})
    p.grid(0, 6, [".555544443222..", "55115555541122.", "51551444515512.", "55515433455522.", ".555.3332.222.."], {"5": "plaster5", "4": "plaster4", "3": "plaster3", "2": "plaster2", "1": "plaster1"})        # two curls
    for x in range(3, 12):
        v = (4, 5, 3, 5, 3, 4, 2, 3, 1)[x - 3]; p.rect(x, 11, 1, 30, tone("plaster", v))
    p.rect(3, 11, 9, 1, "plaster1"); p.rect(4, 12, 7, 1, "gold3"); p.rect(3, 12, 1, 1, "gold4"); p.rect(10, 12, 2, 1, "gold2")
    for a in ((4, 20, 6, 24), (6, 24, 5, 28), (9, 31, 10, 35)): p.line(*a, "plaster2")
    ring(p, 2, 11, 40, 1, "plaster", 4); ring(p, 1, 13, 42, 1, "plaster", 4); p.rect(1, 44, 13, 1, "plaster5"); p.rect(1, 45, 13, 1, "plaster3"); p.rect(10, 45, 4, 1, "plaster2")
    return done(p, False, None, LOW(48))
block("Marble Column", marble_column())

def broken_column():
    p = Pic(16, 32)
    for x in range(3, 12):
        top = (13, 11, 10, 12, 11, 8, 7, 9, 12)[x - 3]; v = (3, 5, 3, 5, 3, 4, 2, 3, 1)[x - 3]
        for y in range(top, 26): p.put(x, y, tone("plaster", 5 if y == top and x < 10 else 4 if y == top + 1 and x < 10 else v))
    p.rect(3, 17, 9, 1, "plaster1"); p.line(7, 13, 9, 16, "plaster1"); p.line(5, 18, 6, 22, "plaster1")
    ring(p, 2, 11, 25, 1, "plaster", 4); p.rect(1, 27, 13, 1, "plaster5"); p.rect(1, 28, 13, 2, "plaster3"); p.rect(10, 28, 4, 2, "plaster2")
    for x, y in ((3, 22), (3, 23), (4, 23), (3, 24), (4, 24), (5, 24), (10, 18), (11, 18), (11, 19)): p.put(x, y, "leaf3" if (x + y) % 2 else "leaf4")
    done(p, False, None, LOW(32)); p.grid(9, 26, [".0000.", "055430", "054320", "043210", ".0000."], {"5": "plaster5", "4": "plaster4", "3": "plaster3", "2": "plaster2", "1": "plaster1", "0": "plaster0"}); return p
block("Broken Column", broken_column())

def statue():
    """A stone owl with folded wings on a plinth."""
    p = Pic(16, 32)
    p.rect(1, 23, 13, 2, "stone4"); p.rect(1, 23, 13, 1, "stone5"); p.rect(2, 25, 11, 4, "stone3"); p.rect(2, 25, 11, 1, "stone1"); p.rect(10, 26, 3, 3, "stone2"); p.rect(1, 29, 13, 1, "stone4"); p.rect(11, 29, 3, 1, "stone2"); p.rect(5, 26, 4, 2, "gold3"); p.rect(5, 26, 3, 1, "gold4")
    p.grid(2, 3, ["4.........3", "54.......32", "5544444433.", "54444443332", "5411441132.", "41cc14cc12.", "41cc14cc12.", "441166112..", "444466332..", "5444433322.", "54545333212", "5445433321.", "54434532321", "5443433321.", "54454532321", "5443433321.", "5434433221.", ".43444322..", ".4.4332.2..", "..5.5.4...."],
           {"5": "stone5", "4": "stone4", "3": "stone3", "2": "stone2", "1": "stone1", "c": "teal4", "6": "gold3"})
    p.rect(3, 22, 8, 1, "stone2"); p.put(3, 18, "moss3"); p.put(3, 19, "moss2"); return done(p, False, None, LOW(32))
block("Owl Statue", statue())

def weak_wall():
    """A wall block two squares high with a painted bomb: blow it up."""
    p = cube("slate", 6, 3, 29, 14, 1, 1, 32)
    for r, (y, js) in enumerate(((8, (6, 11)), (14, (4, 12)), (20, (5, 11)), (26, (8,)))): p.rect(1, y + 5 if y < 26 else 29, 14, 1, "slate1"); p.rect(1, y + 6, 14, 1, "slate4") if y < 24 else None; [p.rect(x, y, 1, 5 if y < 26 else 3, "slate1") for x in js]
    p.oval(7.5, 14, 5.6, 5.8, "bone3"); p.oval(7.3, 13.8, 5.2, 5.4, "bone4")         # a warning painted on it
    p.grid(3, 9, ["......r..", "....ddr.r", "...d..r..", "..ddd....", ".dwddd...", "ddwdddd..", "ddddddd..", ".ddddd...", "..ddd...."], {"d": "dark1", "w": "bone5", "r": "red3"})
    for x, y in ((3, 17), (11, 11), (10, 17), (4, 10)): p.put(x, y, "slate3")
    crack(p, [(2, 30), (4, 25), (7, 22), (9, 25), (12, 22), (14, 23)], "slate0", "slate5"); crack(p, [(7, 22), (6, 20)], "slate0"); crack(p, [(9, 25), (10, 29)], "slate0"); crack(p, [(3, 1), (5, 3), (4, 6)], "slate0"); crack(p, [(12, 5), (13, 9), (12, 11)], "slate0")
    for x, y in ((14, 1), (13, 1), (14, 2), (14, 28), (14, 29), (13, 29), (1, 29)): p.a[y, x] = 0
    done(p, False); p.grid(0, 28, [".44.", "4332", "1111"], {"4": "slate4", "3": "slate3", "2": "slate2", "1": "slate0"}); return p
block("Weak Bomb Wall", weak_wall())

def lock_block():
    p = cube("blue", 5, 2); p.rect(1, 1, 13, 1, "gold5"); p.rect(1, 6, 13, 1, "gold4"); p.rect(1, 13, 13, 1, "gold2")
    for x in (1, 13): p.rect(x, 1, 1, 13, "gold4" if x == 1 else "gold2")
    p.rect(6, 1, 3, 5, "gold4"); p.rect(8, 1, 1, 5, "gold2")
    p.oval(7.5, 10, 3.7, 3.4, "gold1"); p.oval(7.5, 9.6, 3.2, 3, "gold4"); p.rect(8, 11, 2, 1, "gold2"); p.grid(6, 8, [".0.", "000", ".0.", ".0.", "000"][0:4], {"0": "dark0"}); return done(p)
block("Locked Keyhole Block", lock_block())

def hay():
    p = Pic(16, 16)
    for y in range(2, 14):
        for x in range(1, 14): p.put(x, y, tone("straw", (4 if y < 7 else 3) + (y in (2, 7)) - (x > 11) - (noise(x // 3, y, 4) < .3) * 1.2 + (noise(x // 2, y, 9) > .78) - (y == 13)))
    for x in (4, 10): p.rect(x, 2, 1, 12, "red2"); p.put(x, 7, "red4"); p.put(x, 2, "red4"); p.rect(x + 1, 3, 1, 11, "straw1")
    for x, y in ((0, 5), (2, 1), (7, 1), (12, 1), (14, 9), (0, 11), (6, 1)): p.put(x, y, "straw4")
    done(p, False); p.line(1, 15, 4, 14, "straw4"); p.line(9, 15, 12, 15, "straw3"); p.put(15, 13, "straw3"); return p
block("Hay Bale Block", hay())

def snow_block():
    p = Pic(16, 16)             # packed snow, soft edges, a cap that sags over the front
    p.ball(7.5, 8, 7, 6.6, "snow", 2, 4); p.rect(1, 6, 13, 7, "snow2"); p.rect(1, 6, 10, 6, "snow3"); p.rect(2, 12, 11, 2, "snow1")
    for x in range(1, 14): p.rect(x, 2 if 2 < x < 12 else 3, 1, (5, 6, 7, 6, 5, 5, 6, 7, 7, 6, 5, 6, 5)[x - 1], "snow5" if x < 11 else "snow4"); p.put(x, (2 if 2 < x < 12 else 3) + (5, 6, 7, 6, 5, 5, 6, 7, 7, 6, 5, 6, 5)[x - 1], "snow1")
    for x, y, n in ((5, 4, 4), (9, 5, 3), (3, 6, 2)): p.rect(x, y, n, 1, "snow3")
    for x, y in ((3, 11), (6, 10), (11, 11), (8, 12)): p.put(x, y, "snow4"); p.put(x + 1, y, "snow4")
    return done(p, True, "snow0")
block("Snow Block", snow_block())
