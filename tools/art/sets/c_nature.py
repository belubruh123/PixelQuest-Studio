"""Nature: trees, plants, rocks and ground."""
from kit import *

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------
def limb(p, pts, ramp, lo=1, hi=4, seed=1, grain=.9, long=5):
    """A trunk or branch along [(x, y, width), ...], lit from the top left, with bark grain."""
    xs, ys, ws = zip(*pts); m = max(ws); foot = ws[0] >= 6 and ys[0] == max(ys)      # a thick trunk stands flat on the ground
    for y in range(int(min(ys) - m), int(max(ys) + m) + 1):
        for x in range(int(min(xs) - m), int(max(xs) + m) + 1):
            best = None
            if foot and y > ys[0] + 2.6 * math.sqrt(max(0, 1 - ((x + .5 - xs[0]) / ws[0] * 2) ** 2)): continue
            for (x0, y0, w0), (x1, y1, w1) in zip(pts, pts[1:]):
                L = (x1 - x0) ** 2 + (y1 - y0) ** 2 or 1
                t = max(0, min(1, ((x + .5 - x0) * (x1 - x0) + (y + .5 - y0) * (y1 - y0)) / L))
                dx, dy = x + .5 - x0 - t * (x1 - x0), y + .5 - y0 - t * (y1 - y0)
                r = max(.55, (w0 + (w1 - w0) * t) / 2); d = math.hypot(dx, dy) / r
                if d <= 1 and (best is None or d < best[0]): best = (d, dx / r, dy / r, r)
            if best:
                _, nx, ny, r = best
                v = (lo + hi) / 2 + .5 - (nx * .85 + ny * .5) * (hi - lo) * .55
                if r > 1.6 and noise(x, (y + int(noise(x, 9, seed) * 5)) // long, seed) < .3: v -= grain
                p.put(x, y, tone(ramp, max(lo, min(hi + .9, v))))

ROUND = ["ab.", "abc", ".bc"]
POINT = ["a..", "ab.", ".bc"]
SMALL = ["ab", "bc"]
WIDE = [".aab.", "aabbc", "..bc."]
PUFF = [".aa.", "aabb", "abbc", ".bc."]
def crown(p, clumps, ramp, seed=1, leaf=ROUND, lo=0.6, hi=5, step=(2, 2), rough=.9, body=.8, fill=1.):
    """Leaves in clumps [(cx, cy, rx, ry), ...] back to front. Every leaf is a little stamp, light above, dark below."""
    L = {}
    x0, x1 = min(c[0] - c[2] for c in clumps), max(c[0] + c[2] for c in clumps)
    y0, y1 = min(c[1] - c[3] for c in clumps), max(c[1] + c[3] for c in clumps)
    for k, (cx, cy, rx, ry) in enumerate(clumps):
        for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
            for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
                nx, ny = (x + .5 - cx) / rx, (y + .5 - cy) / ry
                d = nx * nx + ny * ny
                if d > 1: continue
                v = (lo + hi) / 2 + .35 + (-nx * .7 - ny * 1.15) * 1.25
                v += (-(x - x0) / (x1 - x0) * .7 - (y - y0) / (y1 - y0) * 1.5 + 1.1) * body
                if d > .74 and nx * .5 + ny > .2: v = lo - .2
                L[x, y] = v
    for (x, y), v in L.items(): p.put(x, y, tone(ramp, max(0, min(v - .8, hi))))
    w, h = len(leaf[0]), len(leaf)
    for j in range(int(y1 // step[1]) + 2, int(y0 // step[1]) - 2, -1):
        for i in range(int(x0 // step[0]) - 2, int(x1 // step[0]) + 2):
            x = i * step[0] + (j % 2) * (step[0] // 2) + int(noise(i, j, seed) * 2)
            y = j * step[1] + int(noise(i, j, seed + 1) * 2)
            if (x, y) not in L or noise(i, j, seed + 5) > fill: continue
            v = L[x, y] + (noise(i, j, seed + 2) - .5) * 2 * rough
            for b, row in enumerate(leaf):
                for a, ch in enumerate(row):
                    if ch != ".":
                        q = v + {"a": .55, "b": -.1, "c": -1.0}[ch]
                        p.put(x + a - w // 2, y + b - h // 2, tone(ramp, max(0, min(hi + .5, q))))

def roots(p, cx, y, dirs, ramp, w=3, lo=1, hi=3, seed=1):
    for dx, dy in dirs:
        limb(p, [(cx + dx * .25, y - 4, w), (cx + dx * .6, y - 1 + dy * .3, w * .8), (cx + dx, y + dy, 1)], ramp, lo, hi, seed)

def over(p, c, shade=None, k=.62):
    """Put the outlined layer c on p; `shade` = how far its shadow falls down on p."""
    c.outline()
    if shade:
        a = c.a[:, :, 3] > 0
        p.darken(lambda x, y: any(0 <= y - s < p.h and a[y - s, x] for s in range(1, shade + 1)), k)
    p.stamp(c, 0, 0)

# ---------------------------------------------------------------------------
# Trees
# ---------------------------------------------------------------------------
def birch():
    p = Pic(48, 80); W = 4.6
    limb(p, [(23, 75, 6.5), (23, 66, W), (24.5, 45, 4.4), (23.5, 26, 3.2), (25, 12, 2)], "snow", 1, 4, grain=.4)
    for x, y, n in ((21, 70, 3), (23, 65, 3), (22, 60, 2), (24, 56, 3), (22, 51, 3), (25, 47, 2), (23, 42, 3), (24, 36, 2), (23, 31, 2)):
        p.rect(x, y, n, 1, "dark1"); p.put(x + (n if y % 2 else -1), y + (1 if y % 2 else 0), "dark3")
    for x, y in ((20, 75), (26, 75), (22, 76), (20, 74), (25, 74), (24, 73)): p.put(x, y, "dark2")
    for a in ([(24, 50, 2.4), (33, 41, 1.6)], [(24, 44, 2.4), (14, 37, 1.5)], [(24, 32, 2), (33, 26, 1)]): limb(p, a, "snow", 1, 3)
    back = Pic(48, 80); crown(back, [(30, 21, 9, 7), (15, 26, 8, 6)], "moss", 4, SMALL, 0, 3.6)
    back.outline(); back.stamp(p, 0, 0); p = back
    c = Pic(48, 80)
    crown(c, [(36, 41, 9, 6), (11, 37, 8.5, 6.5), (24, 11, 9, 8.5), (35, 26, 8, 5.5), (15, 21, 7, 6), (24, 29, 6, 5)], "moss", 2, SMALL, .7, 5, rough=1.1)
    over(p, c, 3)
    p.outline(); p.ground_shadow(27, 74, 14, 4); return p

def willow():
    p = Pic(64, 80)
    limb(p, [(32, 75, 12), (31, 66, 8), (33, 52, 8), (30, 38, 7)], "oldwood", 1, 3, 3)
    limb(p, [(33, 50, 5), (43, 38, 3)], "oldwood", 1, 3); limb(p, [(31, 52, 5), (21, 40, 3)], "oldwood", 1, 3)
    roots(p, 32, 74, [(-10, 1), (10, 1), (3, 3)], "oldwood", 4)
    def strands(q, x0, x1, top, bot, seed, dim):
        n = int((x1 - x0) // 3)
        for k in range(n):
            x = x0 + k * 3; u = (k + .5) / n * 2 - 1
            y0 = top + (1 - math.sqrt(max(0, 1 - u * u * .93))) * 22
            y1 = bot - noise(k, 1, seed) * 15 - (1 - abs(u)) * 5
            for y in range(int(y0), int(y1)):
                t = (y - y0) / (y1 - y0)
                sway = round(math.sin(y * .13 + k * .9) * .9 + u * t * 2)
                for d in range(3 if t < .8 else 2 if t < .94 else 1):
                    v = 5.1 - t * 1.5 - (u + 1) * .7 + (noise(k // 2, 5, seed) - .5) * 1.6 - (0, .5, 2)[d] + (noise(k, (y + k * 2) // 3, seed) - .5) * 1.5 - dim
                    if (y + d) % 3 == 2: v -= .6
                    q.put(x + d + sway, y, tone("leaf", max(.3, v)))
    b = Pic(64, 80); strands(b, 10, 55, 8, 66, 4, 1.9); b.outline()
    p2 = Pic(64, 80); p2.stamp(b, 0, 0); p2.darken(lambda x, y: y > 40, .8)
    for y in range(44, 72):
        for x in range(22, 43):
            if p.solid(x, y): p2.a[y, x] = 0
    p2.stamp(p, 0, 0); p = p2
    p.darken(lambda x, y: 42 < y < 57 + x % 3 and 25 < x < 40, .7)
    c = Pic(64, 80)
    strands(c, 3, 24, 13, 70, 2, .1); strands(c, 41, 62, 15, 69, 7, .5); strands(c, 12, 53, 5, 56, 3, 0)
    crown(c, [(44, 20, 13, 9), (17, 19, 11, 9), (30, 13, 15, 10)], "leaf", 5, POINT, 1.2, 5, (3, 2))
    over(p, c, 2, .7)
    p.outline(); p.ground_shadow(35, 73, 27, 5.5); return p

def poplar():
    p = Pic(32, 80)
    limb(p, [(15.5, 76, 6), (15.5, 60, 4)], "wood", 1, 3)
    roots(p, 15.5, 75, [(-5, 1), (5, 1)], "wood", 2.5)
    c = Pic(32, 80)
    # upright tongues of leaves, like a flame
    cl = [(16, 56, 9, 12), (9, 50, 5, 14), (23, 48, 5.5, 14), (16, 44, 7, 17), (11, 36, 5.5, 14), (21, 32, 5.5, 14), (16, 24, 6, 15), (15, 13, 3.6, 10)]
    crown(c, cl, "green", 6, [".a", "ab", "bc", "c."], .5, 4.7, (2, 3), .8)
    for x, y in ((15, 2), (16, 1), (8, 37), (24, 34), (7, 60), (25, 59)): c.put(x, y, "green3")
    over(p, c, 4)
    p.outline(); p.ground_shadow(18, 75, 11, 4); return p

def acacia():
    p = Pic(80, 64)
    limb(p, [(38, 59, 7), (37, 48, 5), (40, 38, 5)], "wood", 1, 4, 2)
    for a in ([(39, 42, 4.5), (30, 32, 3.5), (17, 24, 2)], [(40, 40, 4.5), (51, 30, 3.5), (64, 25, 2)], [(40, 38, 4), (41, 26, 3), (39, 16, 2)], [(31, 33, 2.5), (33, 22, 1.5)], [(51, 31, 2.5), (49, 21, 1.5)]): limb(p, a, "wood", 1, 3)
    roots(p, 38, 58, [(-7, 1), (7, 1)], "wood", 3)
    def pad(cx, cy, rx, ry, s):
        c = Pic(80, 64)
        for k in range(-int(rx * .8), int(rx * .8), 5):      # ragged underside
            crown(c, [(cx + k + noise(k, s) * 3, cy + 2, 4, ry * .62)], "moss", s + k, SMALL, 0, 1.6)
        crown(c, [(cx + rx * .45, cy, rx * .55, ry * .75), (cx - rx * .4, cy, rx * .6, ry * .8), (cx, cy - ry * .25, rx * .7, ry * .85)], "moss", s, WIDE, 1.2, 4.6, (3, 2), .7)
        over(p, c, 4)
    pad(19, 23, 15, 7, 2); pad(60, 24, 16, 7, 3); pad(39, 12, 26, 9, 5)
    p.outline(); p.ground_shadow(42, 58, 25, 5); return p

def palm():
    p = Pic(64, 64)
    path = [(27, 59, 7), (28, 50, 5), (32, 38, 4.4), (37, 27, 4), (39, 20, 4)]
    limb(p, path, "wood", 1, 4, grain=0)
    for k in range(13):                                       # old leaf rings on the trunk
        y = 56 - k * 3; i = 0
        row = [x for x in range(64) if p.solid(x, y)]
        for x in row: p.put(x, y, "wood1"); p.put(x - (x == row[0]), y - 1, "wood4" if x < row[0] + 2 else p.get(x, y - 1)[:3])
    roots(p, 27, 59, [(-6, 0), (6, 1)], "wood", 2)
    def frond(q, ang, ln, droop, hi, s):
        x, y = 39., 19.; vx, vy = math.cos(ang), math.sin(ang)
        pts = []
        for i in range(int(ln)):
            pts.append((x, y)); x += vx; y += vy; vy += droop
            m = math.hypot(vx, vy); vx /= m; vy /= m
        for i, (x, y) in enumerate(pts):
            t = i / ln; w = 6.2 * math.sin(math.pi * min(1, .12 + t * .86)) ** .7
            for j in range(int(w) + 1):                       # leaflets hang from the rib
                if (i % 3 == 2 and j > 1): continue
                q.put(x - (1 if vx < 0 else -1) * -j * .35, y + j, tone("leaf", hi - 1 - j * .35 - t * .4 - (i % 3) * .5))
                if j < w * .5: q.put(x + (1 if vx > 0 else -1) * j * .5, y - j, tone("leaf", hi - j * .1 - (i % 3) * .5))
        for i, (x, y) in enumerate(pts): q.put(x, y, tone("leaf", hi + .9))
    for ang, ln, dr, hi in ((-.9, 22, .07, 2.4), (-2.3, 22, .07, 2.8), (-1.35, 17, .085, 2.8), (.1, 24, .05, 2.6), (3.0, 25, .05, 3.2)):
        c = Pic(64, 64); frond(c, ang, ln, dr, hi, 1); over(p, c, 2, .7)
    for x, y in ((35, 22), (41, 23), (38, 24)):
        c = Pic(64, 64); c.ball(x, y, 2.8, 2.8, "wood", 1, 3); over(p, c, 1)
    for ang, ln, dr, hi in ((.75, 20, .035, 3.2), (2.45, 21, .035, 3.8), (-.45, 24, .065, 3.5), (-2.75, 25, .065, 4.3)):
        c = Pic(64, 64); frond(c, ang, ln, dr, hi, 1); over(p, c, 2, .7)
    p.outline(); p.ground_shadow(32, 59, 17, 4); return p

def fruit(c, x, y, ramp="red"):
    c.grid(x, y, [".s..", "ooo.", "olro", "orro", ".oo."], {"s": "wood1", "o": ramp + "1", "l": ramp + "5", "r": ramp + "3"})

def apple():
    p = Pic(64, 64)
    limb(p, [(31, 59, 10), (31, 50, 7), (33, 38, 7)], "wood", 1, 4, 5)
    limb(p, [(32, 47, 4.5), (46, 37, 3)], "wood", 1, 3); limb(p, [(31, 49, 4), (18, 38, 3)], "wood", 1, 4)
    roots(p, 31, 58, [(-9, 1), (8, 2), (-2, 2)], "wood", 4)
    c = Pic(64, 64)
    crown(c, [(50, 34, 11, 9), (13, 34, 10, 9), (32, 36, 12, 8), (52, 23, 9, 9), (11, 23, 9, 9), (43, 14, 11, 9.5), (21, 14, 12, 10), (33, 25, 12, 10), (32, 9, 10, 7)], "leaf", 12, ROUND, .8, 4.8)
    for x, y in ((8, 27), (17, 35), (22, 19), (29, 29), (38, 13), (41, 34), (50, 25), (54, 36), (13, 14)):
        c.darken(lambda a, b: x <= a <= x + 4 and b == y + 5, .7); fruit(c, x, y)
    over(p, c, 4)
    for x, y in ((18, 57), (45, 59)): p.stamp(_fruit(), x, y)
    p.outline(); p.ground_shadow(34, 58, 25, 5); return p
def _fruit():
    q = Pic(16, 16); fruit(q, 0, 0); return q

def cherry():
    p = Pic(80, 64)
    limb(p, [(36, 58, 9), (37, 51, 6.5), (34, 44, 6), (38, 34, 5)], "dark", 1, 4, 5)
    for a in ([(35, 46, 5), (24, 40, 4), (14, 30, 2)], [(37, 40, 5), (51, 36, 4), (66, 28, 2)], [(38, 35, 4), (44, 24, 3), (43, 14, 1.5)], [(26, 41, 3), (27, 28, 2)], [(51, 36, 2.5), (56, 24, 1.5)]): limb(p, a, "dark", 1, 4)
    roots(p, 36, 57, [(-9, 2), (9, 1), (2, 3)], "dark", 3.5, 1, 4)
    for cl, s in (([(13, 30, 11, 7), (20, 24, 9, 7)], 2), ([(66, 29, 11, 7), (59, 23, 10, 8)], 3), ([(30, 22, 12, 8), (47, 18, 13, 9), (38, 11, 14, 8), (24, 14, 8, 6)], 4)):
        c = Pic(80, 64); crown(c, cl, "blossom", s, PUFF, 1, 5, (3, 3), .9, .6)
        for k in range(14):                                    # single flowers with a dark heart
            x, y = int(noise(k, s, 4) * 78), int(noise(k, s, 5) * 38)
            if c.solid(x, y) and c.solid(x + 2, y + 2) and c.solid(x - 2, y - 1): c.grid(x - 1, y - 1, [".a.", "aba", ".a."], {"a": "blossom5", "b": "blossom2"})
        over(p, c, 3)
    p.outline(); p.ground_shadow(42, 57, 28, 5.5)
    for x, y in ((14, 55), (20, 60), (27, 57), (46, 61), (52, 56), (58, 60), (63, 56), (33, 62), (70, 59), (10, 60), (61, 47), (19, 45), (66, 43), (45, 57)):
        p.put(x, y, "blossom4"); p.put(x + 1, y, "blossom5" if x % 2 else "blossom3")
    return p

def hollow():
    p = Pic(64, 80)
    limb(p, [(32, 75, 28), (32, 66, 21), (31, 50, 18), (32, 38, 20), (32, 32, 18)], "oldwood", 1, 4, 5, 1.1, 8)
    for a in ([(26, 38, 10), (15, 27, 6), (11, 14, 3), (14, 7, 1)], [(38, 37, 10), (48, 28, 7), (52, 17, 4), (50, 9, 1)], [(32, 34, 8), (33, 21, 4), (30, 12, 1)], [(15, 27, 4), (5, 22, 1.5)], [(49, 27, 4), (59, 23, 1.5)]): limb(p, a, "oldwood", 1, 4, 6)
    roots(p, 32, 73, [(-22, 2), (21, 2), (-9, 4), (10, 4)], "oldwood", 6, 1, 4)
    # the face: two knots and a wide open hole
    for pts in ([(23, 45), (30, 48), (29, 51), (25, 51)], [(41, 45), (34, 48), (35, 51), (39, 51)]):
        p.poly([(x, y - 1) for x, y in pts], "oldwood1"); p.poly(pts, "dark0")
    p.line(22, 43, 30, 46, "oldwood4"); p.line(41, 43, 34, 46, "oldwood3")
    p.oval(32.5, 62, 7.5, 7.5, "oldwood1"); p.oval(32, 61.5, 7.6, 7.5, lambda x, y: "oldwood4" if x < 31 else "oldwood2"); p.oval(32.5, 62, 6, 6.2, "dark0"); p.oval(33.5, 63, 4, 4.5, "dark1"); p.oval(33.5, 62.4, 4, 4, "dark0")
    p.poly([(30, 52), (34, 52), (35, 56), (29, 56)], "oldwood2"); p.line(30, 52, 29, 55, "oldwood4")
    for a in ((24, 53, 22, 66), (42, 53, 43, 67), (20, 70, 14, 74), (44, 70, 49, 74)): p.line(*a, "oldwood1")
    for x, y in ((35, 63), (30, 64)): p.put(x, y, "gold4")
    for y in range(66, 79):                                     # moss on the roots, left
        for x in range(8, 30):
            if p.solid(x, y) and smooth(x, y, 4, 4) > .62 and p.get(x, y)[:3] != rgb("dark0"): p.put(x, y, tone("moss", 4.2 - (x - 8) * .07 - noise(x, y, 1)))
    for cl, s in (([(9, 13, 8, 6), (17, 8, 7, 5)], 3), ([(52, 13, 9, 6), (58, 20, 5, 4)], 4), ([(31, 13, 7, 5)], 5), ([(6, 23, 5, 4)], 6)):
        c = Pic(64, 80); crown(c, cl, "autumn", s, POINT, .6, 4.2, (2, 2), 1.1, .6); over(p, c, 3)
    p.outline(); p.ground_shadow(36, 74, 27, 5); return p

def dead():
    p = Pic(64, 64)
    limb(p, [(30, 59, 9), (31, 50, 6.5), (28, 40, 5.5), (31, 29, 4.5), (28, 17, 3), (30, 6, 1)], "oldwood", 1, 4, 4)
    for a in ([(29, 42, 4), (19, 35, 3), (15, 25, 2), (9, 20, 1)], [(16, 28, 2), (18, 18, 1)], [(20, 36, 2), (8, 34, 1), (4, 30, .8)], [(30, 34, 4), (42, 29, 3), (48, 18, 2), (47, 8, 1)], [(45, 24, 2), (55, 20, 1.5), (60, 13, .8)], [(40, 30, 2), (52, 33, 1), (57, 30, .8)], [(29, 21, 2), (37, 13, 1), (38, 6, .8)], [(28, 17, 1.5), (21, 10, .8)], [(30, 48, 3), (37, 44, 2), (39, 39, 2.2)]): limb(p, a, "oldwood", 1, 4, 4)
    p.put(38, 37, "oldwood5"); p.put(39, 37, "oldwood5"); p.put(40, 38, "oldwood4")
    roots(p, 30, 58, [(-11, 1), (10, 2), (1, 3)], "oldwood", 4, 1, 4)
    p.oval(30, 47, 1.8, 2.6, "dark0"); p.line(28, 45, 28, 48, "oldwood5")
    p.outline(); p.ground_shadow(34, 58, 18, 4.5); return p

def swamp_tree():
    p = Pic(64, 80)
    for x1, y1, k in ((17, 70, 0), (48, 70, 0), (26, 67, 0), (40, 67, 0)): limb(p, [(32, 50, 4), ((32 + x1) / 2 + (2 if x1 > 32 else -2), 54, 3), (x1, y1, 2)], "dark", 1, 2)
    limb(p, [(32, 55, 9), (31, 46, 8), (34, 34, 7), (32, 24, 6)], "dark", 1, 4, 6)
    for x1, y1, b in ((10, 73, 51), (54, 74, 52), (21, 76, 53), (43, 77, 54), (32, 77, 56)): limb(p, [(32 + (x1 - 32) * .12, 48, 5), (32 + (x1 - 32) * .6, b, 3.6), (x1 - (x1 - 32) * .06, b + 9, 3), (x1, y1, 2.6)], "dark", 1, 4, x1)
    limb(p, [(33, 40, 5), (46, 32, 3)], "dark", 1, 3); limb(p, [(32, 42, 5), (18, 33, 3)], "dark", 1, 4)
    for cl, s in (([(48, 27, 13, 7), (54, 22, 8, 5)], 2), ([(15, 28, 12, 7), (11, 23, 8, 5)], 3), ([(40, 15, 14, 8), (24, 14, 13, 8), (32, 9, 12, 7)], 4)):
        c = Pic(64, 80); crown(c, cl, "pine", s, WIDE, .6, 4.4, (3, 2), .9)
        for k in range(2, 62, 4):                               # beards of moss
            ys = [y for y in range(80) if c.solid(k, y)]
            if ys and noise(k, s, 7) > .3:
                n = int(4 + noise(k, s, 8) * 9)
                for y in range(n): c.put(k + (y // 4 % 2), ys[-1] + y - 1, tone("moss", 3.4 - y * .18)); (y < n - 3) and c.put(k + 1 + (y // 4 % 2), ys[-1] + y - 1, tone("moss", 1.9 - y * .1))
        over(p, c, 4)
    p.outline()
    q = Pic(64, 80)                                             # it stands in a murky pool
    q.oval(33, 73, 29, 6, "moss0"); q.oval(33, 73, 28, 5.2, "pine1"); q.oval(31, 72.5, 22, 3.6, "pine2")
    for x, y, n in ((12, 76, 5), (25, 71, 4), (46, 70, 6), (36, 74, 4), (51, 76, 4), (15, 70, 3)): q.rect(x, y, n, 1, "pine4")
    for x1, y1 in ((10, 73), (54, 74), (21, 76), (43, 77), (32, 77)): q.rect(x1 - 3, min(78, y1 + 1), 7, 1, "pine4")
    p.behind(q); return p

def mushroom_tree():
    p = Pic(64, 64)
    def cap(q, cx, cy, rx, ry, s, spots):
        q.oval(cx, cy + ry * .12, rx * .93, ry * .42, "bone1")
        for x in range(int(cx - rx), int(cx + rx) + 1):       # gills
            for y in range(int(cy), int(cy + ry)):
                if q.get(x, y)[:3] == rgb("bone1"): q.put(x, y, "bone2" if (x - int(cx)) % 3 else "bone1")
        def col(x, y):
            nx, ny = (x + .5 - cx) / rx, (y + .5 - cy) / ry
            v = 3.1 - nx * 1.3 - ny * 1.5 + (noise(x // 3, y // 2, s) - .5) * .5
            if y > edge(x) - 2: v = min(v, 1.6)
            return tone("purple", max(1, min(4.9, v - .2)))
        def edge(x): return cy + .28 * ry * math.sqrt(max(0, 1 - ((x + .5 - cx) / rx) ** 2))
        for y in range(int(cy - ry), int(cy + ry)):
            for x in range(int(cx - rx), int(cx + rx) + 1):
                if ((x + .5 - cx) / rx) ** 2 + ((y + .5 - cy) / ry) ** 2 <= 1 and y <= edge(x): q.put(x, y, col(x, y))
        for x, y, a, b in spots:
            q.oval(x, y + .8, a + .4, b + .3, "purple1"); q.oval(x, y, a, b, "bone4"); q.oval(x - a * .25, y - b * .3, a * .6, b * .5, "bone5"); 
    limb(p, [(51, 59, 6), (52, 52, 4), (50, 44, 3.5)], "bone", 1, 4, 3, .5)
    c = Pic(64, 64); cap(c, 51, 44, 10, 8, 3, [(47, 40, 2, 1.4), (54, 38, 1.5, 1), (56, 43, 1.4, 1.2)]); over(p, c, 3)
    limb(p, [(27, 59, 15), (27, 51, 10), (30, 40, 8.5), (28, 26, 8)], "bone", 1, 4, 2, .5)
    c = Pic(64, 64)
    for x in range(22, 37): c.rect(x, 33 + (x % 3 > 0) + int(2 * math.sin((x - 22) / 14 * 3.14)), 1, 2 + (x % 2), tone("bone", 4.8 - (x - 22) * .16))   # skirt
    over(p, c, 2, .75)
    c = Pic(64, 64); cap(c, 29, 23, 27, 21, 1, [(19, 9, 4.5, 2.6), (34, 6, 3, 1.5), (44, 13, 3.6, 2.8), (30, 15, 3.4, 2.4), (9, 19, 2.6, 2.8), (21, 21, 2.2, 1.8), (41, 22, 3, 2), (51, 21, 1.8, 2)]); over(p, c, 6)
    p.grid(8, 51, [".ppp.", "pqrrp", "ppppp", ".bc..", ".bc..", ".bb.."], {"p": "purple2", "q": "purple4", "r": "purple3", "b": "bone4", "c": "bone2"})
    p.outline(); p.ground_shadow(34, 58, 25, 5); return p

def bamboo():
    p = Pic(48, 64)
    def cane(x, y0, y1, lean, w, b):
        c = Pic(48, 64)
        for y in range(y1, y0 + 1):
            t = (y0 - y) / (y0 - y1); xx = x + lean * t * t; s = (y0 - y + int(x * 3)) % 9
            for d in range(w):
                v = (4.4, 3.2, 2.0, 1.6)[d if w == 4 else d + (d == 2)] - b
                if s == 0: v = 1
                if s == 1: v += 1
                c.put(round(xx) + d, y, tone("green" if b < 1 else "leaf", v))
        over(p, c)
        return x + lean, y1
    def spray(x, y, d, b=0):
        c = Pic(48, 64)
        for a, l in ((-.5, 7), (.15, 9), (.7, 8)):
            for i in range(l):
                q = math.sin(i / (l - 1) * 3.1) * 1.3
                for j in range(int(q) + 1): c.put(x + d * i * math.cos(a), y + i * math.sin(a) + j + i * i * .03, tone("leaf", 4.4 - j * 1.4 - b - i * .08))
        over(p, c, 2, .75)
    for a in ((15, 56, 7, -3, 3, 1.3), (30, 56, 4, 4, 3, 1.3)): cane(*a)
    for x, y, d in ((14, 22, -1), (31, 17, 1), (15, 10, 1), (33, 34, 1)): spray(x, y, d, 1)
    for a in ((10, 59, 14, -4, 4, 0), (22, 60, 3, 1, 4, 0), (34, 59, 12, 5, 4, .3), (28, 58, 24, 2, 3, .5), (17, 58, 30, -1, 3, .5)): cane(*a)
    for x, y, d in ((8, 16, -1), (9, 15, 1), (8, 34, -1), (24, 6, 1), (23, 5, -1), (26, 26, 1), (38, 14, -1), (40, 15, 1), (38, 31, 1), (18, 32, -1)): spray(x, y, d)
    for x in (9, 15, 21, 27, 33, 38): p.grid(x, 57, ["a..", "ab.", ".b."], {"a": "leaf4", "b": "leaf2"})
    p.outline(); p.ground_shadow(26, 59, 18, 3.8); return p

def sapling():
    p = Pic(16, 32)
    for y in range(12, 27): p.put(11, y, "oldwood4"); p.put(12, y, "oldwood2")
    p.line(7, 25, 7, 14, "wood3"); p.line(8, 25, 8, 8, "wood2"); p.line(7, 13, 7, 5, "wood3")
    p.rect(7, 16, 6, 1, "straw4"); p.rect(7, 17, 6, 1, "straw2")
    p.oval(8, 25.6, 5.6, 2.6, "dirt1"); p.oval(7.6, 25, 4.6, 1.8, "dirt2")
    for x, y, f in ((8, 10, 0), (9, 5, 0), (1, 12, 1), (1, 6, 1)):
        p.grid(x, y, ["..lmm.", ".lmmd.", "lmdd.."] if not f else [".lmm..", ".mlmd.", "..dmmd"], {"l": "leaf5", "m": "leaf4", "d": "leaf3"})
    p.grid(5, 1, ["..l..", ".lm..", ".lmd.", ".mmd.", "..d.."], {"l": "leaf5", "m": "leaf4", "d": "leaf3"})
    for x, y in ((5, 24), (9, 24)): p.put(x, y, "dirt3")
    p.outline(); p.ground_shadow(9, 25, 6.5, 3); return p

def topiary():
    p = Pic(16, 32)
    p.rect(7, 15, 2, 6, "wood2"); p.rect(7, 15, 1, 6, "wood3")
    for y in range(20, 30):                                       # clay pot
        w = 5.2 - (y - 20) * .2 if y > 22 else 6
        for x in range(round(8 - w), round(8 + w)): p.put(x, y, tone("copper", 4.4 - (x - 2) * .3 - (1.4 if y == 23 else 0)))
    p.rect(3, 20, 10, 1, "dirt1"); p.rect(2, 21, 11, 1, "copper5")
    c = Pic(16, 32); crown(c, [(8, 9, 6.6, 7)], "green", 5, SMALL, 1, 4.6, (2, 2), .6); over(p, c, 3)
    p.outline(); p.ground_shadow(9, 29, 6.8, 2.4); return p

def log():
    p = Pic(64, 32)
    f = lambda x, y: tone("wood", 4.2 - (y - 8) * .2 - (1 if noise((x + int(noise(y, 1, 3) * 9)) // 7, y, 2) < .33 else 0))
    p.poly([(9, 8), (52, 5), (58, 8), (59, 15), (56, 20), (51, 22), (10, 27)], f)
    for pts in ([(57, 7), (63, 4), (59, 10)], [(58, 12), (62, 14), (57, 17)]): p.poly(pts, "wood3")          # torn end
    limb(p, [(34, 8, 5), (38, 2, 3.4)], "wood", 1, 4); p.oval(38.5, 2.6, 2, 1.4, "wood5")
    p.oval(10, 17.5, 6.6, 9.8, "wood1"); p.oval(10, 17.5, 5.6, 8.8, "wood5"); p.oval(10, 17.5, 4.4, 7.2, "wood4"); p.oval(10, 17.5, 3.5, 5.8, "wood5"); p.oval(10, 17.5, 2.4, 4.2, "wood3"); p.oval(10.4, 18, 1.6, 3, "dark1")
    for x in range(17, 34):                                       # moss blanket
        for y in range(7, int(8 + smooth(x, 0, 3, 3) * 5 + 8 * math.sin((x - 16) / 18 * 3.14))): p.solid(x, y) and p.put(x, y, tone("moss", 5 - (y - 7) * .32 - noise(x, y, 1)))
    for x, y, w in ((40, 14, 7), (44, 18, 6), (48, 12, 5)):     # shelf mushrooms
        p.rect(x, y, w, 1, "autumn5"); p.rect(x, y + 1, w, 1, "autumn4"); p.rect(x + 1, y + 2, w - 2, 1, "autumn1")
    p.outline(); p.ground_shadow(37, 23, 25, 5)
    return p

def stump():
    p = Pic(32, 32)
    limb(p, [(15, 25, 19), (15, 14, 17)], "wood", 1, 3, 4, 1, 7)
    for y in range(0, 14): p.a[y, :] = 0
    roots(p, 15, 25, [(-12, 1), (13, 1), (-4, 3), (7, 3)], "wood", 5)
    p.oval(15.5, 12.5, 9.5, 5.8, "wood1"); p.oval(15.5, 12, 9.2, 5.4, "wood5"); p.oval(15.5, 12, 7, 4, "wood4"); p.oval(15.5, 12, 6, 3.3, "wood5"); p.oval(15, 12, 3.8, 2, "wood4"); p.oval(15, 12, 2.4, 1.2, "wood5"); p.put(14, 11, "wood2"); p.put(15, 11, "wood2")
    p.line(17, 13, 22, 15, "wood2"); p.line(13, 10, 10, 8, "wood3")
    p.poly([(20, 6), (25, 4), (25, 12), (22, 10)], "wood4"); p.line(20, 6, 24, 4, "wood5"); p.line(25, 5, 25, 12, "wood2")   # splinter left standing
    for x, y in ((9, 18), (12, 21)):                              # axe marks
        p.poly([(x, y), (x + 8, y - 2), (x + 8, y), (x + 1, y + 2)], "wood5"); p.line(x, y, x + 7, y - 2, "wood0"); p.put(x + 7, y - 1, "wood4")
    for x, y in ((3, 28), (6, 30), (26, 29), (23, 30)): p.put(x, y, "wood5"); p.put(x + 1, y, "wood4")
    p.outline(); p.ground_shadow(18, 26, 13, 4); return p

T = lambda n, p, s: add(n, p, "big", "Trees", solid=s)
T("Birch", birch(), ["^^^"] * 4 + [".#."])
T("Weeping Willow", willow(), ["^^^^"] * 4 + [".##."])
T("Poplar", poplar(), ["^^"] * 4 + ["##"])
T("Flat Acacia", acacia(), ["^^^^^"] * 3 + ["..#.."])
T("Coconut Palm", palm(), ["^^^^"] * 3 + [".#.."])
T("Apple Tree", apple(), ["^^^^"] * 3 + [".##."])
T("Cherry Tree", cherry(), ["^^^^^"] * 3 + ["..#.."])
T("Hollow Face Tree", hollow(), ["^^^^"] * 3 + [".##.", "####"])
T("Bare Dead Tree", dead(), ["^^^^"] * 3 + [".##."])
T("Stilt Root Swamp Tree", swamp_tree(), ["^^^^"] * 3 + [".##.", "####"])
T("Giant Mushroom Tree", mushroom_tree(), ["^^^^"] * 3 + [".#.#"])
T("Bamboo Group", bamboo(), ["^^^"] * 3 + ["###"])
T("Staked Sapling", sapling(), ["^", "#"])
T("Potted Topiary", topiary(), ["^", "#"])
T("Fallen Trunk", log(), ["^^^^", "####"])
T("Chopped Stump", stump(), ["^^", "##"])

# ---------------------------------------------------------------------------
# Plants
# ---------------------------------------------------------------------------
def blade(p, x, y, h, lean, ramp, lv=3, w=1, dark=True):
    """One bent blade or stem growing up from (x, y)."""
    for i in range(h):
        t = i / max(1, h - 1); xx = round(x + lean * t * t)
        for d in range(w if t < .7 else 1): p.put(xx + d, y - i, tone(ramp, lv + t * 1.3 - d * 1.2 - (1.5 if i < 2 and dark else 0)))
    return round(x + lean), y - h + 1

def berry_bush():
    p = Pic(32, 32)
    crown(p, [(24, 20, 6, 7), (8, 20, 6.5, 7), (17, 20, 9, 8), (21, 12, 7, 6), (12, 11, 7.5, 6.5)], "leaf", 21, POINT, .8, 4.8, (2, 2), 1)
    for x, y in ((10, 8), (19, 10), (6, 18), (13, 16), (22, 19), (16, 22), (25, 15), (9, 23)):
        p.grid(x, y, [".a.b", "ahab", "aab.", ".b.."], {"a": "blue2", "h": "blue5", "b": "blue0"})
    p.outline(); p.ground_shadow(18, 26, 13.5, 4); return p

def fern():
    p = Pic(32, 32)
    for ang, ln, dr, hi in ((-1.35, 17, .07, 2.0), (-1.95, 17, -.07, 2.4), (-.95, 17, .1, 2.6), (-2.25, 17, -.1, 3.1), (-.5, 15, .1, 3), (-2.7, 15, -.1, 3.7), (-1.6, 12, .03, 3.6)):
        c = Pic(32, 32); x, y = 15.5, 25.; pts = []
        for i in range(ln): pts.append((x, y)); x += math.cos(ang); y += math.sin(ang); ang += dr
        for i, (x, y) in enumerate(pts):
            w = 4 * math.sin(math.pi * min(1, .2 + .8 * i / ln)) ** .8; hd = math.atan2(pts[min(i + 1, ln - 1)][1] - pts[max(0, i - 1)][1], pts[min(i + 1, ln - 1)][0] - pts[max(0, i - 1)][0])
            if i > 2:
                for s in (-1, 1):
                    for j in range(1, int(w + (i % 3 == 0) * 1.2) + 1):
                        if i % 3 == 2 and j > 1: continue
                        c.put(round(x + math.cos(hd + s * 1.2) * j), round(y + math.sin(hd + s * 1.2) * j), tone("green", hi + (.7 if math.sin(hd + s * 1.2) < 0 else -.5) - (i % 3) * .4))
        for x, y in pts: c.put(round(x), round(y), tone("green", hi + 1.3))
        over(p, c, 2, .75)
    p.ground_shadow(17, 25, 12, 4); return p

def bramble():
    p = Pic(32, 32)
    for pts, lo in (([(5, 28, 3), (4, 17, 2.6), (10, 8, 2.2), (19, 6, 2), (25, 11, 1.4)], 0), ([(27, 28, 3), (28, 18, 2.6), (24, 10, 2.2), (15, 12, 2), (12, 18, 1.4)], 0),
                    ([(14, 28, 3), (10, 20, 2.6), (14, 14, 2.4), (23, 17, 2), (25, 23, 1.2)], 1), ([(20, 28, 3), (20, 21, 2.6), (12, 22, 2.2), (5, 22, 1.6), (2, 25, 1)], 1)):
        c = Pic(32, 32); limb(c, pts, "dark", 1 + lo, 3.4 + lo, 3, 0); side = 1
        for (x0, y0, _), (x1, y1, _) in zip(pts, pts[1:]):
            for t in (.35, .8):
                x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t; m = math.hypot(x1 - x0, y1 - y0); side = -side
                for j in (1.6, 2.5, 3.3): c.put(round(x - (y1 - y0) / m * j * side - .5), round(y + (x1 - x0) / m * j * side - .5), "bone4" if j > 2 else "bone2")
        over(p, c, 2)
    L = {"a": "moss4", "b": "moss3", "c": "moss1", "r": "red3", "l": "red5", "d": "red1"}
    for x, y in ((7, 9), (26, 12), (9, 17), (21, 24), (2, 18), (17, 4)): p.grid(x, y, ["ab..", "abbc", ".bbc", "..c."], L)
    for x, y in ((15, 16), (22, 5), (3, 25)): p.grid(x, y, ["lr", "rd"], L)
    p.outline(); p.ground_shadow(18, 27, 13.5, 4); return p

def per(x, y, seed, n=4):
    """Soft noise that repeats every 16 pixels, with n lumps per square."""
    fx, fy = (x % 16) * n / 16, (y % 16) * n / 16; ix, iy = int(fx), int(fy); tx, ty = fx - ix, fy - iy
    tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty); q = lambda a, b: noise(a % n, b % n, seed)
    return (q(ix, iy) * (1 - tx) + q(ix + 1, iy) * tx) * (1 - ty) + (q(ix, iy + 1) * (1 - tx) + q(ix + 1, iy + 1) * tx) * ty

def hedge(arms, h=32, seed=1, extra=()):
    """A clipped hedge: flat light top, dark front. arms: which sides go on (l r u d). Drawn larger, then cut, so that pieces join."""
    p = Pic(48, 64); X, Y = 16, 16
    def top(x, y):
        a, b = x - X, y - Y
        if 1 <= a <= 14 and 7 <= b <= 18:
            e = min(a - 1 + (9 if "l" in arms else 0), 14 - a + (9 if "r" in arms else 0)); f = min(b - 7 + (9 if "u" in arms else 0), 18 - b + (9 if "d" in arms else 0))
            return e + f >= 2
        return (7 <= b <= 18 and ((a < 1 and "l" in arms) or (a > 14 and "r" in arms))) or (1 <= a <= 14 and ((b < 7 and "u" in arms) or (b > 18 and "d" in arms)))
    for y in range(64):
        for x in range(48):
            n = (per(x, y, 3, 4) - .5) * 1.1 + (noise((x + y // 2 % 2) // 2, y // 2, seed + 40) - .5) * 2.3
            if top(x, y): p.put(x, y, tone("leaf", 3.9 + n * .8 + (.8 if not top(x - 1, y) or not top(x, y - 1) else 0) - (.8 if not top(x + 1, y) else 0)))
            else:
                d = next((k for k in range(1, 13) if top(x, y - k)), 0)
                if d and d < 12 + (noise(x % 16, 1, 4) > .5):
                    lip = d <= 1 + (noise(x % 16 // 2, 2, 4) > .5)
                    p.put(x, y, tone("leaf", 3.1 + n * .5 if lip else 1 if d == 3 else max(.4, 2.5 - d * .1 + n)))
    for a, b, kind in extra:
        if kind == "ball":                                        # a clipped ball on the end post
            c = Pic(48, 64); crown(c, [(X + a, Y + b, 6.4, 6)], "leaf", seed, SMALL, 1.2, 5, (2, 2), .6); over(p, c, 3)
        else: p.grid(X + a, Y + b, [".w.", "wgv", ".v."] if kind == "rose" else ["wv"], {"w": "blossom5", "v": "blossom3", "g": "gold4"} if kind == "rose" else {"w": "leaf5", "v": "leaf1"})
    p.outline(); p.poly_shadow([(X + (1 if "l" not in arms else -16), Y + 24), (X + (16 if "r" not in arms else 32), Y + 24), (X + (16 if "r" not in arms else 32), Y + 32), (X + (2 if "l" not in arms else -16), Y + 32)]) if "d" not in arms else p.poly_shadow([(X + 15, Y + 22), (X + 17, Y + 22), (X + 17, 64), (X + 15, 64)] if "r" not in arms else [(X + 14, Y + 20), (48, Y + 20), (48, Y + 32), (X + 14, Y + 32)])
    if "d" in arms and "l" in arms: p.poly_shadow([(0, Y + 20), (X + 2, Y + 20), (X + 2, Y + 32), (0, Y + 32)])
    q = Pic(16, h); q.a = p.a[Y + 32 - h:Y + 32, X:X + 16].copy(); return q

def reeds():
    p = Pic(16, 32)
    for x, h, l, v, plume in ((8, 23, 1, 1.4, 1), (3, 18, -2, 1.4, 1), (12, 19, 3, 1.4, 1), (5, 12, -4, 2.4, 0), (10, 13, 3, 2.4, 0), (7, 9, -1, 3, 0)):
        c = Pic(16, 32); tx, ty = blade(c, x, 28, h, l, "moss", v, 2)
        if plume: c.grid(tx - 1, ty - 5, ["..a", ".ab", ".ab", "aab", "abb", "abc", ".bc", ".c."] if l > 0 else ["a..", "ab.", "ab.", "aab", "abb", "abc", ".bc", ".c."], {"a": "straw5", "b": "straw4", "c": "straw2"})
        c.outline("moss0"); p.stamp(c, 0, 0)
    p.ground_shadow(9, 28, 6.8, 2.4); return p

def cattails():
    p = Pic(16, 32)
    for x, h, l in ((3, 17, -2), (13, 15, 2), (7, 20, -3), (10, 19, 4)): blade(p, x, 28, h, l, "green", 2, 2)
    for x, h, y in ((5, 20, 3), (9, 24, 0), (12, 16, 8)):
        p.line(x, 28, x, y + 8, "green3"); p.put(x, y, "straw3"); p.put(x, y + 1, "straw3")
        p.grid(x - 1, y + 2, [".b.", "lbd", "lbd", "lbd", "lbd", ".d."], {"l": "wood4", "b": "wood3", "d": "wood1"})
    p.outline()
    q = Pic(16, 32); q.oval(8, 28.5, 7.6, 2.9, "water1"); q.oval(7.6, 28.2, 6.2, 2, "water2"); q.rect(2, 27, 3, 1, "water4"); q.rect(10, 29, 3, 1, "water4"); p.behind(q); return p

def lily():
    p = Pic(32, 32)
    def pad(cx, cy, rx, ry, a0):
        for y in range(32):
            for x in range(32):
                dx, dy = (x + .5 - cx) / rx, (y + .5 - cy) / ry; d = math.hypot(dx, dy); a = math.atan2(dy, dx)
                if d > 1 or (d > .12 and abs((a - a0 + math.pi) % (2 * math.pi) - math.pi) < .3): continue
                v = 3.4 - dx * .5 - dy * .6
                if d > .2 and abs(math.sin((a - a0) * 3.5)) < .16: v -= 1
                if d > .84: v = 4.6 if dx + dy < 0 else 1.6
                p.put(x, y, tone("green", v))
    pad(10, 11, 9, 6.5, .7); pad(23, 20, 8, 6, 2.5); pad(9, 24.5, 6, 4.2, -.8); pad(25.5, 8, 4, 3, 2)
    p.grid(17, 11, ["....w....", ".w.wpw.w.", ".pwwpwwp.", "wpwwwwwpw", "pwwpgpwwp", ".pwggGwp.", "..ppppp..", "...qqq..."], {"w": "blossom5", "p": "blossom4", "q": "blossom2", "g": "gold4", "G": "gold3"})
    p.outline()
    q = Pic(32, 32); q.stamp(p, 1, 1); q.a[q.a[:, :, 3] > 0] = (*SHADOW, 80); p.behind(q)
    return p

def tall_grass():
    p = Pic(16, 16)
    for x, h, l, v in ((8, 14, 1, 1), (4, 12, -3, 1.4), (12, 12, 3, 1.2), (6, 13, -2, 2.2), (10, 12, 2, 2), (3, 8, -2, 2.8), (13, 8, 2, 2.6), (8, 10, 0, 3), (5, 7, -1, 3.4), (11, 7, 1, 3.2)): blade(p, x, 14, h, l, "leaf", v, 2)
    p.ground_shadow(8.5, 13.5, 7, 2.3); return p

def sunflowers():
    p = Pic(32, 48)
    for x, y0, y, l in ((24, 43, 18, 1), (8, 43, 15, -1), (16, 45, 8, 0)):
        c = Pic(32, 48); limb(c, [(x, y0, 2), (x + l, (y + y0) / 2, 2), (x, y, 2)], "green", 1, 3, grain=0)
        c.grid(x - 8, y + 13, [".aab....", "aaabbb..", ".abbbbbb", "...bb..."], {"a": "green4", "b": "green2"}); c.grid(x + 1, y + 18, ["....ab..", "..aaabb.", "aaabbbb.", "..bbb..."], {"a": "green3", "b": "green2"})
        for yy in range(y - 8, y + 9):
            for xx in range(x - 8, x + 9):
                dx, dy = xx + .5 - x, (yy + .5 - y) * 1.06; d = math.hypot(dx, dy); a = math.atan2(dy, dx); w = abs(math.sin(a * 5.5 + x))
                if d < 3.4: c.put(xx, yy, "wood1" if d > 2.6 or (xx + yy) % 2 else "wood2" if dx + dy < 0 else "wood0")
                elif d < 4.8 + w * 2.6: c.put(xx, yy, tone("gold", 4.1 - (dx + dy) * .1 - (1.3 if w < .35 else 0)))
        over(p, c, 2)
    p.ground_shadow(18, 43, 13, 3.6); return p

def flowers(spots, ramp, stem, head, leaf=None, lv=3):
    """Small flowers: spots = (x, y of the foot, height, lean)."""
    p = Pic(16, 16)
    for x, y, h, l in spots:
        tx, ty = blade(p, x, y, h, l, stem, 1.8)
        if leaf: leaf(p, x, y)
    for x, y, h, l in spots: p.grid(round(x + l) - len(head[0]) // 2, y - h - len(head) // 2 + 1, head, ramp)
    p.ground_shadow(8.5, 13.8, 6.5, 1.8, 70); return p

def tulips():
    def lf(p, x, y): p.grid(x - 2, y - 4, ["a...b", "ab..b", ".ab.b", ".abb."], {"a": "green4", "b": "green2"})
    p = flowers([(8, 11, 7, 0), (3, 12, 6, 0), (13, 13, 7, 0), (8, 15, 5, 0)], {"r": "red3", "l": "red4", "d": "red1"}, "green", ["r.r.r", "lrrrd", "lrrrd", ".rrd."], lf)
    for x, y in ((8, 5), (13, 6)):                                # two of them yellow
        for yy in range(y - 2, y + 3):
            for xx in range(x - 2, x + 3):
                c = p.get(xx, yy)[:3]
                if c in RAMPS["red"] and x == 13: p.put(xx, yy, RAMPS["gold"][RAMPS["red"].index(c)])
    return p
def poppies():
    p = Pic(16, 16)
    for x, y, h, l in ((4, 13, 7, -1), (11, 12, 9, 1), (8, 14, 4, 0), (14, 14, 5, 0)): blade(p, x, y, h, l, "moss", 2)
    for x, y in ((1, 12), (6, 13), (12, 13), (9, 10)): p.grid(x, y, ["a.a", "bab", ".b."], {"a": "moss3", "b": "moss2"})
    R = {"l": "red4", "r": "red3", "d": "red2", "k": "dark0", "e": "red1"}
    p.grid(0, 3, [".lrr..", "lrrrrd", "rrkkrd", ".dkkd.", "..ee.."], R); p.grid(9, 0, ["..lrr..", ".lrrrrd", "lrrkrrd", "rrkkkrd", ".ddrdd.", "..eee.."], R)
    p.grid(6, 8, [".lr.", "lrkd", ".dd."], R); p.grid(13, 8, ["rr", "ed"], R)
    p.ground_shadow(8.5, 13.8, 6.5, 1.8, 70); return p
def bluebells():
    p = Pic(16, 16)
    for x, h, l in ((2, 7, -1), (6, 6, -2), (10, 6, 2), (14, 6, 1), (8, 5, 0)): blade(p, x, 14, h, l, "leaf", 2, 2)
    for pts, bells in (([(5, 14), (5, 6), (4, 3), (1, 3)], ((0, 4), (2, 6), (5, 7))), ([(11, 14), (11, 5), (10, 2), (7, 1)], ((6, 2), (8, 4), (12, 6), (9, 8)))):
        for a, b in zip(pts, pts[1:]): p.line(*a, *b, "leaf3")
        for x, y in bells: p.grid(x, y, ["ab.", "abc", "b.c"], {"a": "blue4", "b": "blue3", "c": "blue1"})
    p.ground_shadow(8.5, 13.8, 6.5, 1.8, 70); return p
def daisies():
    p = Pic(16, 16)
    for x, y in ((2, 11), (7, 12), (12, 11), (10, 13), (4, 13)): p.grid(x, y, ["a.b", "bab", ".c."], {"a": "grass3", "b": "grass2", "c": "grass1"})
    big = [".w.w.", "wwwwv", ".wggv", "wwGwv", ".v.v."]; L = {"w": "snow5", "v": "snow2", "g": "gold4", "G": "gold3"}
    p.grid(1, 2, big, L); p.grid(9, 5, big, L); p.grid(4, 9, [".w.", "wgv", ".v."], L); p.grid(8, 1, [".w.", "wgv", ".v."], L)
    p.line(3, 7, 3, 11, "grass2"); p.line(11, 10, 11, 13, "grass2"); p.line(5, 12, 5, 14, "grass2"); p.line(9, 4, 9, 5, "grass2")
    q = Pic(16, 16); q.stamp(p, 1, 1); q.a[q.a[:, :, 3] > 0] = (*SHADOW, 70); p.behind(q); return p

def shroom(p, x, y, big, ramp="red"):
    L = {"r": ramp + "3", "l": ramp + "4", "d": ramp + "2", "e": ramp + "1", "w": "bone5", "s": "bone4", "t": "bone2", "g": "bone1"}
    p.grid(x, y, ["..llr..", ".lwwrd.", "lrwrrwe", "rrrwrde", ".egggt.", "..sst..", "..sst..", "..stt.."] if big else [".lr.", "lwrd", "rrde", ".st.", ".st."], L)
def red_mushrooms():
    p = Pic(16, 16); shroom(p, 1, 5, True); shroom(p, 10, 8, False); shroom(p, 8, 2, False); p.line(9, 7, 9, 8, "bone3")
    p.grid(6, 11, ["a.b", "bab", ".c."], {"a": "grass3", "b": "grass2", "c": "grass1"})
    p.outline(); p.ground_shadow(8.5, 12.5, 7, 2.5); return p
def mushroom_ring():
    p = Pic(48, 48)
    q = Pic(48, 48)
    for y in range(48):                                           # darker, lusher grass inside
        for x in range(48):
            d = math.hypot((x - 23.5) / 19, (y - 26) / 16)
            if .8 < d + (noise(x // 2, y // 2, 3) - .5) * .12 < 1.05: q.put(x, y, "grass3")
    for k in range(13):
        a = k / 13 * 6.283 + .2; x, y = 23.5 + math.cos(a) * 18, 26 + math.sin(a) * 15
        L = {"a": "bone5", "b": "copper4", "c": "copper3", "d": "copper1", "s": "bone4", "t": "bone2"}
        g = ([".abb.", "abbcc", "bccdd", "..st.", "..st."], ["..ab..", ".abbc.", "abbccd", ".dddd.", "..st..", "..st..", "..st.."], [".ab.", "bccd", ".st."])[(k * 5) % 3]
        c = Pic(48, 48); c.grid(round(x) - 3, round(y) - 4, g, L); c.outline(); p.stamp(c, 0, 0)
        p.ground_shadow(x + 1, round(y) - 4 + len(g), 3.4, 1.5)
    for x, y in ((20, 24), (27, 29), (24, 20), (17, 30)): p.grid(x, y, ["l.b", "bab", ".a."], {"a": "grass2", "b": "grass3", "l": "grass5"})
    q.stamp(p, 0, 0); return q

def pumpkin(p, cx, cy, rx, ry):
    for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
        for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
            dx, dy = (x + .5 - cx) / rx, (y + .5 - cy) / ry
            if dx * dx + abs(dy) ** 2.4 > 1: continue
            u = dx / max(.3, math.sqrt(max(0, 1 - dy * dy * .75))); rib = abs(math.sin((u + 1) * 2.5 * math.pi / 2 + .001))
            p.put(x, y, tone("autumn", max(1, 4.3 - (dx * .9 + dy * 1.2) - (1.6 if rib < .28 else 0))))
    p.grid(round(cx) - 2, round(cy - ry) - 2, ["..aa", ".ab.", "ddbd", ".dd."], {"a": "moss3", "b": "moss1", "d": "autumn1"})
def pumpkins():
    p = Pic(48, 32)
    for a in ((2, 26, 14, 22), (14, 22, 30, 26), (30, 26, 45, 20), (30, 10, 42, 6)): p.line(*a, "moss2")
    def leaf(x, y): p.grid(x, y, ["..ab.ab.", ".aababb.", "aaababbb", ".aabbbb.", "..abb.b."], {"a": "moss4", "b": "moss2"})
    leaf(0, 20); leaf(26, 5); leaf(39, 14)
    for a in ((31, 13, 5.5, 4.8), (13, 15, 10, 8.5), (35, 23, 8, 6.5)):
        c = Pic(48, 32); pumpkin(c, *a); over(p, c)
    leaf(20, 24); leaf(22, 14); p.grid(5, 25, ["aa.", "..a", "aa."], {"a": "moss3"})
    p.outline(); p.ground_shadow(25, 26, 21, 5); return p

def cabbage():
    p = Pic(16, 16)
    for cx, cy, rx, ry, a in ((3.6, 8, 3.2, 4.5, 2), (12.6, 8.5, 3, 4.4, 1), (8, 11.5, 5.5, 3.2, 1.6), (8, 4.6, 5, 3, 2.4)):
        c = Pic(16, 16); c.oval(cx, cy, rx, ry, lambda x, y: tone("green", a + 1.6)); c.oval(cx + .4, cy + .4, rx - 1, ry - 1, lambda x, y: tone("green", a + .7)); c.line(round(cx), round(cy), 8, 8, "green5"); c.outline("green0"); p.stamp(c, 0, 0)
    c = Pic(16, 16); c.ball(8, 8, 4.2, 3.9, "green", 3, 5); c.grid(5, 5, ["..aab.", ".a..ab", "a.aa.b", ".a..b."], {"a": "bone5", "b": "green3"}); c.outline("green1"); p.stamp(c, 0, 0)
    p.ground_shadow(8.8, 12, 7, 3.4); return p

def wheat():
    p = Pic(16, 32)
    for x in range(1, 15):                                        # the thick of the stalks behind
        for y in range(12 + int(noise(x, 1, 2) * 3), 29 + int(noise(x, 2, 2) * 2)): p.put(x, y, "straw2" if noise(x, (y + x * 3) // 6, 4) > .55 and y < 25 else "straw1")
    for y, v, xs in ((24, -.9, (2, 7, 12)), (27, -.2, (4, 10, 14)), (30, .3, (2, 7, 12))):
        c = Pic(16, 32)
        for k, x in enumerate(xs):
            h = 14 + (x * 7 % 4); l = (-1, 1, 1)[k]
            tx, ty = blade(c, x, y, h, l, "straw", 2.4 + v, 1, False)
            c.grid(tx - 1, ty - 6, [".a.", "ab.", ".bc", "ab.", ".bc", "ab.", ".c."], {"a": tone("straw", 4.9 + v), "b": tone("straw", 3.9 + v), "c": tone("straw", 2.5 + v)})
        q = c.a[:, :, 3] > 0; p.darken(lambda x, y: x and y > 1 and (q[y, x - 1] or q[y - 1, x - 1]), .75); p.stamp(c, 0, 0)
    p.outline(); p.ground_shadow(9, 29, 7.4, 2.4); return p

def corn():
    p = Pic(32, 48)
    for x, y0, h in ((22, 43, 34), (9, 44, 38)):
        c = Pic(32, 48); limb(c, [(x, y0, 3), (x, y0 - h, 2)], "leaf", 2, 4, grain=0)
        for k in range(4): c.line(x, y0 - h + 1, x - 3 + k * 2, y0 - h - 4 + (k in (0, 3)) * 2, "straw4" if k < 2 else "straw3")
        for i, (y, d, l) in enumerate(((y0 - 8, 1, 9), (y0 - 13, -1, 9), (y0 - 20, 1, 9), (y0 - 25, -1, 8), (y0 - 30, 1, 6))):
            for t in range(l):
                yy = y - 5 * math.sin(t / l * 2.6) + t * t * .05
                for w in range(3 if 1 < t < l - 3 else 2 if t < l - 1 else 1): c.put(x + d * (t + 1), yy + w, tone("leaf", 4.6 - w * 1.2 - (d > 0) * .5 - t * .05))
        for yy, d in ((y0 - 19, -1), (y0 - 13, 1)):
            c.grid(x + (1 if d > 0 else -4), yy, ["..r.", ".yY.", "yYyY", "yyYo", "gyYG", "ggGG", ".gG."], {"r": "copper3", "y": "gold4", "Y": "gold3", "o": "gold2", "g": "leaf5", "G": "leaf3"})
        over(p, c, 1)
    p.ground_shadow(18, 43, 13, 3.4); return p

def carrots():
    p = Pic(32, 32)
    p.poly([(3, 10), (27, 9), (30, 14), (29, 25), (25, 28), (5, 28), (2, 24), (1, 15)], "dirt1")
    for k, y in enumerate((12, 20)):                              # two raised rows
        for x in range(3, 29):
            for yy in range(7): p.put(x, y + yy, tone("dirt", (2.9, 3.2, 2.6, 2.2, 2, 1, .6)[yy] + (noise(x // 2, y + yy, 2) - .5) * .9))
    for x, y in ((6, 13), (14, 12), (23, 13), (10, 21), (18, 21), (26, 21)):
        c = Pic(32, 32); c.grid(x - 1, y - 1, ["lro", "lro"], {"l": "autumn5", "r": "autumn4", "o": "autumn2"}); c.outline("autumn0")
        for dx, h in ((-3, 5), (3, 5), (-1, 8), (1, 7), (0, 6)):
            tx, ty = blade(c, x, y - 2, h, dx, "green", 2.4)
            c.put(tx - 1, ty + 1, "green4"); c.put(tx + 1, ty + 2, "green2"); c.put(tx - 1, ty + 3, "green3")
        p.stamp(c, 0, 0)
    p.outline(); p.ground_shadow(18, 24, 14, 5, 60); return p

def vine():
    p = Pic(16, 32)
    for x0, n, s in ((4, 25, 1), (11, 29, 2)):
        for y in range(n): p.put(x0 + round(math.sin(y * .33 + s) * 1.4), y, "wood3" if y % 4 else "wood1")
    L = {"a": "leaf5", "b": "leaf4", "c": "leaf3", "d": "leaf1"}
    for x, y, s in ((11, 24, 0), (2, 21, 1), (9, 18, 1), (4, 15, 0), (0, 10, 1), (10, 11, 0), (5, 7, 1), (11, 4, 1), (0, 3, 0), (5, -1, 0), (10, -2, 0), (-1, -2, 1)):
        c = Pic(16, 32); c.grid(x, y, ["ab.b.", "abbbc", "abbcc", ".bcc.", "..c.."] if not s else [".a.ab", "abbbc", "bbbcc", ".bbc.", "..c.."], L); c.outline(); p.stamp(c, 0, 0)
    for x, y in ((7, 12), (4, 26), (13, 17)): p.grid(x, y, [".a.", "abc", ".c."], {"a": "purple5", "b": "purple4", "c": "purple2"})
    q = Pic(16, 32); q.stamp(p, 1, 2); q.a[q.a[:, :, 3] > 0] = (*SHADOW, 90); p.behind(q); return p

def ribs(p, pts, seed=1):
    limb(p, pts, "green", 1, 4, seed, 0)
def saguaro():
    p = Pic(32, 48)
    def arm(pts, spine):
        c = Pic(32, 48); limb(c, pts, "green", 1, 4, 1, 0)
        for (x0, y0, w0), (x1, y1, w1) in zip(pts, pts[1:]):      # ribs run along it, with pale spines
            n = int(max(abs(x1 - x0), abs(y1 - y0)))
            for i in range(n):
                t = i / n; x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t; m = math.hypot(x1 - x0, y1 - y0); ux, uy = -(y1 - y0) / m, (x1 - x0) / m
                for o in spine:
                    X, Yy = round(x + ux * o - .5), round(y + uy * o - .5)
                    if c.solid(X, Yy): c.put(X, Yy, "green1" if o * (ux + uy) > 0 else "green2")
                    if i % 4 == 1 and c.solid(X, Yy): c.put(X, Yy, "bone5")
        over(p, c, 1)
    arm([(16, 43, 9), (16, 24, 9.5), (16, 7, 8)], (-2, 2))
    arm([(13, 31, 5), (6, 29, 5), (5, 24, 5.4), (5, 17, 5)], (0,)); arm([(19, 27, 5), (26, 25, 5), (27, 19, 5.4), (27, 12, 5)], (0,))
    for x, y in ((14, 1), (25, 7)): p.grid(x, y, ["a.a.a", "babab", ".bcb."], {"a": "pink5", "b": "pink3", "c": "gold4"})
    p.outline(); p.ground_shadow(20, 43, 10, 3.4); return p
def barrel_cactus():
    p = Pic(16, 16)
    for y in range(2, 14):
        for x in range(1, 15):
            dx, dy = (x + .5 - 8) / 6.6, (y + .5 - 8) / 6
            if dx * dx + dy * dy > 1: continue
            u = dx / max(.35, math.sqrt(1 - dy * dy * .8)); k = int((u + 1) * 3.5)
            f = (u + 1) * 3.5 - k
            p.put(x, y, tone("teal", max(1, 4.2 - dx * 1.1 - dy * 1.2 - (1.6 if f > .62 else 0))))
            if f < .5 and (y + k) % 3 == 0 and 2 < x < 13: p.put(x, y, "bone5")
    p.grid(5, 1, [".a.a.", "abbba", ".cbc."], {"a": "gold5", "b": "gold4", "c": "copper3"})
    p.outline(); p.ground_shadow(9, 13, 6.8, 2.6); return p
def prickly_pear():
    p = Pic(32, 32)
    for cx, cy, rx, ry, v in ((22, 11, 4.4, 5.4, .5), (8, 12, 4.6, 5.6, 0), (15, 7, 4.2, 5, 0), (25, 20, 4.4, 4.4, .5), (16, 21, 7, 7.4, 0)):
        c = Pic(32, 32)
        c.oval(cx, cy, rx, ry, lambda x, y: tone("moss", 3.9 - v - (x - cx) / rx * 1.1 - (y - cy) / ry * 1.1))
        for j in range(-2, 3):
            for i in range(-2, 3):
                x, y = round(cx + i * 3 + (j % 2) * 1.5), round(cy + j * 2.6)
                if c.solid(x, y) and c.solid(x + 1, y) and c.solid(x - 1, y): c.put(x, y, "bone5"); c.put(x, y + 1, "moss1")
        over(p, c, 1)
    for x, y in ((6, 4), (9, 5), (14, 0), (23, 4), (28, 14)): p.grid(x, y, [".a.", "abc", "bbc"], {"a": "pink4", "b": "pink2", "c": "pink1"})
    p.outline(); p.ground_shadow(19, 27, 11, 3.6); return p

P = lambda n, p, s=None: add(n, p, "big" if s else "deco", "Plants", solid=s)
P("Blue Berry Bush", berry_bush(), ["^^", "##"]); P("Fern", fern()); P("Thorn Bramble", bramble(), ["##", "##"])
P("Hedge Left End", hedge("r", seed=1, extra=[(7.5, 8, "ball")]), ["^", "#"])
P("Hedge Middle", hedge("lr", seed=2, extra=[(2, 9, "rose"), (9, 12, "rose"), (6, 22, "rose"), (12, 25, "rose")]), ["^", "#"])
P("Hedge Right End", hedge("l", seed=3), ["^", "#"])
P("Hedge Back Corner Left", hedge("rd", seed=4, extra=[(8, 8, "ball")]), ["^", "#"]); P("Hedge Back Corner Right", hedge("ld", seed=5, extra=[(4, 12, "rose"), (9, 22, "rose")]), ["^", "#"])
P("Hedge Front Corner Left", hedge("ur", seed=6, extra=[(3, 24, "rose"), (9, 14, "rose"), (4, 5, "rose")]), ["#", "#"]); P("Hedge Front Corner Right", hedge("ul", seed=7, extra=[(5, 10, "rose"), (9, 25, "rose"), (2, 21, "rose")]), ["#", "#"])
P("Hedge Front End", hedge("u", seed=8), ["#", "#"]); P("Hedge Upright", hedge("ud", 16, 9), ["#"])
P("Reeds", reeds(), ["^", "."]); P("Cattails", cattails(), ["^", "."]); P("Lily Pads", lily()); P("Tall Grass", tall_grass())
P("Sunflowers", sunflowers(), ["^^", "^^", "##"]); P("Tulips", tulips()); P("Poppies", poppies()); P("Bluebells", bluebells()); P("Daisies", daisies())
P("Red Capped Mushrooms", red_mushrooms()); P("Mushroom Ring", mushroom_ring()); P("Pumpkin Patch", pumpkins(), ["###", "###"]); P("Cabbage", cabbage())
P("Wheat", wheat(), ["^", "."]); P("Corn", corn(), ["^^", "^^", "##"]); P("Carrot Bed", carrots()); P("Hanging Vine", vine())
P("Saguaro Cactus", saguaro(), ["^^", "^^", ".#"]); P("Barrel Cactus", barrel_cactus(), ["#"]); P("Prickly Pear", prickly_pear(), ["^^", "##"])

# ---------------------------------------------------------------------------
# Rocks
# ---------------------------------------------------------------------------
def rock(p, faces, ramp="stone", seed=1, rough=.16):
    """Stone made of flat faces: [(points, level), ...]. The stone is worn: small chips of the next tone, a lit rim on top faces."""
    for pts, v in faces:
        for x, y in poly_pixels(pts, p.w, p.h):
            n = noise(x // 2, y // 2, seed); p.put(x, y, tone(ramp, v + (.0 if n > rough else -1) + (1 if n > 1 - rough * .45 else 0)))
        if v >= 3:
            e = sorted(pts, key=lambda q: q[0]); up = [q for q in e if q[1] <= e[0][1] + (e[-1][1] - e[0][1]) * (q[0] - e[0][0]) / max(1, e[-1][0] - e[0][0])]
            for a, b in zip(up, up[1:]): p.line(*a, *b, tone(ramp, v + 1))
def cracks(p, ramp, *ls):
    for a in ls:
        for (x0, y0), (x1, y1) in zip(a, a[1:]): p.line(x0, y0, x1, y1, ramp + "1"); p.line(x0 + 1, y0 + 1, x1 + 1, y1 + 1, ramp + "4") if x1 < x0 else None
def mossy(p, ramp, seed, test):
    for y in range(p.h):
        for x in range(p.w):
            if p.solid(x, y) and test(x, y) and smooth(x, y, seed, 4) > .36: p.put(x, y, tone("moss", 4.4 - noise(x // 2, y, seed) * 1.6 - (0 if test(x, y + 2) else 1.4)))

def slab():
    p = Pic(48, 32)
    rock(p, [([(3, 13), (12, 7), (33, 5), (45, 11), (46, 16), (36, 23), (15, 24), (4, 18)], 2), ([(4, 17), (15, 22), (15, 27), (5, 23)], 2.6), ([(15, 22), (36, 21), (36, 27), (15, 28)], 2), ([(36, 21), (46, 14), (45, 20), (36, 27)], 1), ([(3, 13), (12, 7), (33, 5), (45, 11), (46, 14), (36, 21), (15, 22), (4, 17)], 4)], "warmstone", 3, .12)
    p.line(4, 17, 15, 22, "warmstone5"); p.line(15, 22, 36, 21, "warmstone5")
    cracks(p, "warmstone", [(28, 6), (25, 11), (29, 15), (27, 21)], [(27, 21), (27, 26)], [(29, 15), (37, 17)], [(15, 24), (36, 24)]); p.poly([(10, 12), (15, 9), (19, 10), (14, 14)], "warmstone3")
    p.outline(); p.ground_shadow(27, 24, 21, 6); return p
def spires():
    p = Pic(48, 48)
    def sp(x0, x1, tx, ty, by, v, s):
        c = Pic(48, 48); m = tx + (x1 - x0) * .12
        rock(c, [([(tx - 1, ty), (tx + 2, ty + 1), (m + 1, by + 1), (x0, by - 1), (x0 + 1, by - (by - ty) * .4)], 3 - v), ([(tx + 1, ty), (tx + 3, ty + 4), (x1 - 2, by - (by - ty) * .45), (x1, by - 1), (m, by + 1)], 1.4 - v * .4)], "slate", s, .2)
        for k in range(3): y = by - 5 - k * (by - ty) // 4; c.line(x0 + 2 + k, y, m - 1, y + 2, "slate1")
        c.line(tx, ty + 1, round(m) - 1, by - 8, "slate4"); over(p, c)
    sp(22, 36, 30, 9, 36, .4, 2); sp(9, 24, 15, 3, 38, 0, 3); sp(29, 43, 37, 17, 40, 0, 4); sp(3, 14, 6, 23, 41, 0, 5); sp(17, 31, 23, 19, 43, 0, 6)
    for x, y in ((12, 42), (34, 43)): p.grid(x, y, [".ab.", "abbc", "bccc"], {"a": "slate4", "b": "slate3", "c": "slate1"})
    p.outline(); p.ground_shadow(26, 40, 21, 5.5); return p
def cairn():
    p = Pic(32, 48)
    for cx, cy, rx, ry, r, s in ((16, 37, 12, 6, "stone", 2), (15, 28, 9.5, 5, "warmstone", 3), (17, 20.5, 8, 4.2, "stone", 4), (15, 14, 5.6, 3.6, "warmstone", 5), (16.5, 8.5, 3.6, 2.8, "stone", 6)):
        c = Pic(32, 48)
        c.oval(cx, cy, rx, ry, lambda x, y: tone(r, 3.4 - (x - cx) / rx * 1 - (y - cy) / ry * 1.7 + (noise(x // 2, y // 2, s) - .5) * 1.1)); c.put(int(cx - rx * .4), int(cy - ry * .55), r + "5"); c.put(int(cx - rx * .4) + 1, int(cy - ry * .55), r + "5")
        over(p, c); p.darken(lambda x, y: abs(x + .5 - cx - 1) < rx * .55 and cy - ry + .5 < y < cy - ry + 2.5 and cy > 10, .6)
    for cx, cy, rx, ry, r, s in ((16.5, 8.5, 3.6, 2.8, "stone", 6),): pass
    for x, y in ((3, 41), (25, 42), (12, 43)): p.grid(x, y, [".aab.", "abbbc", ".ccc."], {"a": "stone4", "b": "stone3", "c": "stone1"})
    mossy(p, "stone", 4, lambda x, y: 31 < y < 35 and x < 16)
    p.outline(); p.ground_shadow(18, 42, 13, 4); return p
def split():
    p = Pic(48, 32)
    rock(p, [([(3, 20), (5, 10), (13, 4), (21, 4), (19, 12), (21, 19), (17, 28), (7, 28)], 3), ([(5, 10), (13, 4), (21, 4), (18, 10), (9, 12)], 4), ([(21, 4), (23, 12), (21, 19), (22, 27), (17, 28), (19, 19), (17, 12)], 1.2)], "stone", 5)
    c = Pic(48, 32)
    rock(c, [([(28, 8), (36, 6), (43, 12), (46, 21), (42, 28), (28, 29), (25, 22), (27, 15)], 2.3), ([(28, 8), (36, 6), (43, 12), (37, 15), (30, 13)], 4), ([(37, 15), (43, 12), (46, 21), (42, 28), (36, 29)], 1), ([(28, 8), (30, 13), (29, 21), (31, 29), (28, 29), (25, 22), (27, 15)], 4.2)], "stone", 8); over(p, c)
    cracks(p, "stone", [(10, 14), (13, 18), (11, 24)], [(33, 17), (34, 22), (32, 25)])
    for x, y in ((22, 25), (23, 28), (17, 29)): p.grid(x, y, [".a.", "abc"], {"a": "stone4", "b": "stone3", "c": "stone1"})
    p.grid(22, 20, ["a.b", "abb", ".b."], {"a": "leaf4", "b": "leaf3"})
    p.outline(); p.ground_shadow(26, 27, 21, 4.5); return p
def standing():
    p = Pic(32, 48)
    rock(p, [([(7, 9), (11, 3), (19, 2), (24, 7), (25, 41), (6, 42), (5, 24)], 3), ([(20, 8), (24, 7), (27, 22), (26, 40), (21, 43)], 1.3), ([(7, 9), (11, 3), (19, 2), (24, 7), (20, 9), (12, 8)], 4.2)], "warmstone", 7, .13)
    G = {"d": "warmstone1", "l": "warmstone5"}                     # own signs: a spiral sun, waves, steps; lit on their lower edge
    p.grid(8, 12, ["..ddddd..", ".dl...ld.", "dl.ddd.d.", "d.dl.d.d.", "d.d.dd.d.", "d.dl...d.", ".dldddd..", "..l.lll.."], G)
    p.grid(8, 23, ["d..dd..dd", "ldd.ldd.l", ".ll..ll..", "d..dd..dd", "ldd.ldd.l", ".ll..ll.."], G); p.grid(9, 32, ["dddd...", "l..dll.", "...dddd", "......d", ".......", "d.d.d.d"], G)
    p.line(5, 24, 9, 21, "warmstone1"); p.line(15, 2, 17, 6, "warmstone1")
    mossy(p, "warmstone", 6, lambda x, y: y > 36 + abs(x - 8) * .4 or (y < 9 and x > 14))
    for x, y in ((3, 40), (25, 40)): p.grid(x, y, ["a.b", "bab", ".a."], {"a": "grass2", "b": "grass1"})
    p.outline(); p.ground_shadow(19, 42, 12, 4); return p
def pebbles():
    p = Pic(16, 16)
    L = {"a": "stone5", "b": "stone4", "c": "stone3", "d": "stone1", "e": "warmstone4", "f": "warmstone3", "g": "warmstone1"}
    p.grid(1, 4, [".abb.", "abbcc", "bbccd", ".cdd."], L); p.grid(8, 2, [".ef", "effg", ".gg."], L); p.grid(8, 8, ["..ee..", ".eeff.", "eefffg", "fffffg", ".gggg."], L); p.grid(3, 11, ["ab", "cd"], L); p.grid(13, 5, ["ab", "dd"], L)
    p.outline(); q = Pic(16, 16); q.stamp(p, 1, 1); q.a[q.a[:, :, 3] > 0] = (*SHADOW, 80); p.behind(q); return p
def copper_ore():
    p = Pic(32, 32)                                               # low and wide, the ore runs in bands
    rock(p, [([(2, 20), (5, 12), (13, 8), (24, 9), (30, 16), (30, 24), (24, 28), (7, 28), (2, 25)], 2.5), ([(5, 12), (13, 8), (24, 9), (27, 12), (18, 15), (8, 15)], 3.6), ([(27, 12), (30, 16), (30, 24), (24, 28), (21, 28), (22, 18), (18, 15)], 1)], "cave", 2, .18)
    for pts in ([(3, 22), (9, 19), (14, 22), (21, 19), (21, 22), (14, 25), (9, 22), (3, 25)], [(8, 13), (15, 10), (22, 12), (21, 14), (15, 12), (9, 15)]):
        for x, y in poly_pixels(pts, 32, 32): p.solid(x, y) and p.put(x, y, tone("copper", 4.6 - (x - 3) * .07 - noise(x // 2, y // 2, 3) * 1.8))
    for x, y in ((7, 20), (17, 21), (14, 10)): p.put(x, y, "copper5"); p.put(x + 1, y, "copper5")
    for x, y in ((11, 22), (12, 23), (5, 23), (18, 13)): p.put(x, y, "teal3"); p.put(x + 1, y, "teal2")
    p.outline(); p.ground_shadow(18, 26, 14, 4); return p
def gold_ore():
    p = Pic(32, 32)                                               # tall block with nuggets
    rock(p, [([(6, 27), (4, 15), (8, 5), (17, 2), (25, 7), (28, 18), (25, 28), (13, 30)], 2.6), ([(8, 5), (17, 2), (25, 7), (19, 11), (10, 10)], 4), ([(19, 11), (25, 7), (28, 18), (25, 28), (18, 29)], 1.2)], "stone", 9, .18)
    cracks(p, "stone", [(10, 12), (12, 17), (9, 22)], [(22, 12), (23, 18)])
    for x, y, g in ((12, 12, [".ab.", "abbc", "bbcd", ".dd."]), (6, 17, ["ab.", "bbc", ".cd"]), (12, 21, [".abb.", "abbcc", "bbccd", ".ddd."]), (21, 15, [".bc", "bcd", "cd."]), (14, 4, ["abb.", ".bcd"]), (20, 23, ["bc", "cd"])):
        for dx, dy in ((-1, 0), (1, 0), (0, 1), (0, -1)): p.grid(x + dx, y + dy, g, {k: "stone0" for k in "abcd"})
        p.grid(x, y, g, {"a": "gold5", "b": "gold4", "c": "gold3", "d": "gold2"})
    p.outline(); p.ground_shadow(18, 28, 13, 3.6); return p
def crystal_ore():
    p = Pic(32, 48)
    def cr(x, y, w, h, lean, v=0):
        c = Pic(32, 48); t = x + lean; a = w / 2
        c.poly([(x - a, y), (t - a, y - h + a * 1.5), (t - a * .2, y - h), (t + a * .2, y - h + a * 1.8), (x + a * .2, y + 1)], lambda X, Y: tone("crystal", 4.3 - v - (Y - y + h) / h * 1.6))
        c.poly([(t - a * .2, y - h), (t + a, y - h + a * 1.5), (x + a, y), (x + a * .2, y + 1), (t + a * .2, y - h + a * 1.8)], lambda X, Y: tone("crystal", 2.9 - v - (Y - y + h) / h * 1.2))
        c.line(round(t - a * .2), y - h + 1, round(t + a * .2), round(y - h + a * 1.8), "crystal5"); c.line(round(t - a) + 1, round(y - h + a * 2), round((x + t) / 2 - a) + 1, y - h // 2, "crystal5"); over(p, c)
    cr(21, 36, 7, 25, 5, .5); cr(8, 36, 6, 18, -4, .3); cr(14, 37, 9, 34, 0); 
    c = Pic(32, 48)
    rock(c, [([(2, 40), (4, 34), (9, 32), (13, 35), (18, 31), (25, 33), (29, 38), (28, 43), (20, 45), (7, 45)], 2.6), ([(4, 34), (9, 32), (13, 35), (18, 31), (25, 33), (20, 37), (11, 38)], 3.8), ([(20, 37), (25, 33), (29, 38), (28, 43), (20, 45)], 1.2)], "cave", 4); over(p, c)
    cr(24, 40, 5, 10, 2, .2); cr(7, 43, 5, 8, -1)
    p.outline(); p.ground_shadow(18, 43, 13.5, 3.6); return p
def stalagmites():
    p = Pic(32, 48)
    for x, y, w, h, s in ((21, 38, 10, 25, 2), (11, 40, 12, 36, 3), (25, 43, 8, 14, 4), (6, 44, 7, 11, 6), (16, 44, 8, 17, 5)):
        c = Pic(32, 48)
        for yy in range(h):
            t = yy / h; r = .7 + (w / 2 - .7) * t ** 1.3 + (.55 if int(yy + math.sin(yy) * .6) % 5 == 0 else 0)
            for xx in range(int(x - r), int(x + r) + 1):
                d = (xx + .5 - x) / r
                if abs(d) <= 1: c.put(xx, y - h + yy + round(1.5 * t * math.sqrt(1 - d * d)), tone("cave", max(1, 4.5 - (d + .7) * 1.7 - (1 if yy % 5 == 1 and yy > 3 else 0) - t * .4)))
        over(p, c)
    p.outline(); p.ground_shadow(18, 42, 13.5, 4); return p
def arch():
    p = Pic(64, 48)
    hull = [(4, 43), (5, 27), (10, 15), (19, 6), (33, 3), (47, 6), (56, 15), (60, 29), (59, 43), (45, 44), (45, 31), (41, 23), (33, 20), (25, 22), (20, 29), (20, 44)]
    p.poly([(19, 44), (19, 27), (25, 19), (33, 17), (42, 20), (48, 29), (48, 44), (41, 40), (39, 28), (32, 24), (26, 29), (24, 40)], "stone0")
    for x, y in poly_pixels([(20, 41), (20, 27), (26, 19), (34, 17), (36, 23), (27, 27), (24, 33), (24, 41)], 64, 48): p.put(x, y, "stone1")    # thickness inside
    q = Pic(64, 48)
    rock(q, [(hull, 2.6), ([(5, 27), (10, 15), (19, 6), (33, 3), (47, 6), (56, 15), (46, 13), (34, 10), (22, 13), (14, 20), (9, 29)], 4), ([(46, 13), (56, 15), (60, 29), (59, 43), (51, 44), (52, 28)], 1.3), ([(34, 10), (46, 13), (52, 28), (45, 31), (41, 23), (33, 20)], 2.1)], "stone", 11, .15)
    cracks(q, "stone", [(29, 10), (27, 15), (30, 20)], [(10, 28), (14, 33), (11, 38)], [(44, 14), (41, 18), (43, 23)], [(49, 33), (53, 37)], [(16, 18), (20, 24)])
    mossy(q, "stone", 5, lambda x, y: y < 11 + smooth(x, 1, 3, 4) * 5 and 14 < x < 46)
    over(p, q)
    for x, y, n in ((24, 21, 6), (38, 21, 8), (41, 23, 4)):       # hanging strands
        for k in range(n): p.put(x + (k // 3) % 2, y + k, "moss3" if k % 2 else "moss2")
    for x, y in ((16, 43), (44, 43), (2, 42)): p.grid(x, y, [".aab.", "abbbc", "bbccc"], {"a": "stone4", "b": "stone3", "c": "stone1"})
    p.outline()
    for y in range(24, 48):
        for x in range(21, 45):
            if p.a[y, x, 3] == 255 and p.get(x, y)[:3] == rgb("stone0") and 25 < x < 41: p.a[y, x] = 0
    p.poly_shadow([(6, 41), (20, 41), (25, 43), (25, 46), (8, 46)]); p.poly_shadow([(46, 40), (62, 40), (64, 46), (48, 46)]); return p
def sea_rocks():
    fr = []
    for k in range(3):
        p = Pic(48, 32)
        rock(p, [([(5, 22), (7, 13), (14, 7), (21, 9), (25, 16), (25, 23), (15, 25)], 2.6), ([(7, 13), (14, 7), (21, 9), (17, 14), (10, 15)], 4), ([(17, 14), (21, 9), (25, 16), (25, 23), (18, 25)], 1.2)], "slate", 3)
        c = Pic(48, 32); rock(c, [([(29, 25), (30, 19), (35, 15), (41, 18), (43, 25), (36, 27)], 2.6), ([(30, 19), (35, 15), (41, 18), (36, 21)], 4), ([(36, 21), (41, 18), (43, 25), (37, 27)], 1.2)], "slate", 6); over(p, c)
        c = Pic(48, 32); rock(c, [([(30, 10), (34, 6), (38, 8), (39, 12), (31, 12)], 3)], "slate", 8); over(p, c)
        for y in range(32):
            for x in range(48):
                if p.solid(x, y) and (y > 21 + (x > 28) * 3 or (x > 28 and 10 < y < 14)): p.put(x, y, tone("slate", .6 + (x % 7 < 3) * .7))    # wet foot
        p.outline("slate0")
        q = Pic(48, 32)
        for cx, cy, rx, ry in ((15.5, 22.5, 12.5, 5), (36.5, 25, 8.5, 4), (35, 12, 6, 2.6)):
            for y in range(32):
                for x in range(48):
                    dx, dy = (x + .5 - cx) / rx, (y + .5 - cy) / ry; d = math.hypot(dx, dy); a = math.atan2(dy, dx)
                    w = math.sin(a * 5 + k * 2.094 + cx) * .09; g = (k + cx) % 3 * .05
                    if d < 1.0 + w: q.put(x, y, "water5" if d > .86 + w else "water4")
                    elif 1.12 + g < d + w < 1.25 + g and math.sin(a * 4 - k * 2.094) > .1: q.put(x, y, "water4")
        p.behind(q); fr.append(p)
    return fr
R = lambda n, p, s, **k: add(n, p, "big" if s else "deco", "Rocks", solid=s or None, **k)
R("Flat Rock Slab", slab(), ["...", "###"]); R("Pointed Spires", spires(), ["^^^", "###", "###"]); R("Stacked Cairn", cairn(), ["^^", "^^", "##"]); R("Split Boulder", split(), ["###", "###"])
R("Carved Standing Stone", standing(), ["^^", "^^", "##"]); R("Pebbles", pebbles(), None); R("Copper Ore Rock", copper_ore(), ["##", "##"]); R("Gold Ore Rock", gold_ore(), ["##", "##"])
R("Crystal Rock", crystal_ore(), ["^^", "^^", "##"]); R("Stalagmites", stalagmites(), ["^^", "^^", "##"]); R("Small Rock Arch", arch(), ["^^^^", "#^^#", "#..#"]); R("Rocks In Water", sea_rocks(), ["###", "###"], fps=3)

# ---------------------------------------------------------------------------
# Ground: every drawing wraps around the edges, so there is no seam
# ---------------------------------------------------------------------------
class Tile(Pic):
    def __init__(self, f=None):
        super().__init__(16, 16)
        if f:
            for y in range(16):
                for x in range(16): self.put(x, y, f(x, y) if callable(f) else f)
    def put(self, x, y, c, alpha=255): super().put(int(x) % 16, int(y) % 16, c, alpha)
    def get(self, x, y): return super().get(int(x) % 16, int(y) % 16)

def blot(t, cx, cy, rx, ry, c, seed=1):
    """A soft uneven patch: an oval with a wavy edge."""
    for y in range(int(cy - ry) - 2, int(cy + ry) + 3):
        for x in range(int(cx - rx) - 2, int(cx + rx) + 3):
            dx, dy = (x + .5 - cx) / rx, (y + .5 - cy) / ry; a = math.atan2(dy, dx)
            if math.hypot(dx, dy) < 1 + .16 * math.sin(a * 3 + seed) + .1 * math.sin(a * 5 + seed * 2): t.put(x, y, c)

def meadow():
    t = Tile("grass4")
    for x, y, s in ((1, 2, 0), (8, 0, 1), (12, 5, 0), (5, 7, 1), (9, 11, 0), (1, 12, 1), (14, 13, 1), (0, 8, 2), (5, 3, 2), (12, 9, 2)):       # wind-bent blades
        t.grid(x, y, (["..ll", ".bb.", "b..."], ["..bb", ".b..", "b..."], [".b", "b."])[s], {"b": "grass3", "l": "grass5"})
    return t
def forest():
    t = Tile("dirt1")
    for x, y, n in ((0, 2, 4), (6, 1, 3), (9, 5, 4), (1, 8, 3), (12, 9, 3), (5, 12, 4), (10, 13, 3), (13, 0, 2), (6, 15, 3), (14, 4, 2)): t.rect(x, y, n, 1, "dirt2"); t.rect(x + 1, y + 1, n - 2, 1, "dirt2")
    L = {"a": "dirt3", "b": "autumn2", "c": "dirt0", "m": "moss2", "n": "moss1"}
    for x, y, g in ((2, 4, ["ab.", ".bc"]), (11, 2, [".a", "ac"]), (5, 9, ["a.", "ac"]), (14, 11, ["ab", "c."]), (8, 7, [".m", "nn"]), (0, 13, ["nm.", ".nn"])): t.grid(x, y, g, L)
    t.line(8, 11, 11, 10, "dirt3"); t.line(8, 12, 11, 11, "dirt0"); t.line(12, 6, 15, 7, "dirt3"); t.line(12, 7, 15, 8, "dirt0"); return t
def dirt():
    t = Tile("dirt3")
    for x, y, n in ((1, 1, 5), (9, 3, 4), (4, 6, 4), (12, 8, 5), (0, 10, 4), (7, 12, 5), (13, 14, 4)): t.rect(x, y, n, 1, "dirt4"); t.rect(x + 1, y + 1, n - 2, 1, "dirt4")
    for x, y, g in ((8, 0, ["ab", "cc"]), (5, 9, [".a", "ab", "cc"]), (14, 5, ["cc"]), (1, 14, ["ccc"]), (11, 10, ["cc"]), (0, 4, ["b", "c"])): t.grid(x, y, g, {"a": "dirt5", "b": "dirt4", "c": "dirt2"})
    return t
def cracked():
    P = [(2, 3), (9, 1), (13, 7), (6, 9), (11, 13), (1, 13)]
    def gap(x, y):
        d = sorted((math.hypot((x - a + 8) % 16 - 8, ((y - b + 8) % 16 - 8) * 1.15), i) for i, (a, b) in enumerate(P)); return d[1][0] - d[0][0]
    def f(x, y):
        g = gap(x, y)
        if g < .95: return "dirt2" if g < .4 else "dirt3"
        return "dirt5" if gap(x, y - 1) < .95 and noise(x // 3, y, 2) > .3 else "dirt4"
    return Tile(f)
def mud():
    t = Tile("dirt1")
    for x, y, n in ((9, 1, 5), (1, 12, 5), (13, 13, 4), (14, 4, 4), (7, 14, 3)): t.rect(x, y, n, 1, "dirt2"); t.rect(x + 1, y + 1, n - 2, 1, "dirt2")
    q = {(x, y) for y, (a, b) in enumerate(((4, 7), (2, 9), (1, 10), (1, 13), (3, 14), (7, 13)), 4) for x in range(a, b + 1)}
    for x, y in q: t.put(x, y, "dirt0" if (x, y - 1) not in q else "slate1")
    for x, y in q: (x, y + 1) in q or t.put(x, y + 1, "dirt2")
    t.line(3, 6, 6, 6, "slate2"); t.line(9, 8, 11, 8, "slate2"); t.put(4, 2, "dirt2"); t.put(5, 2, "dirt2"); t.put(5, 12, "dirt0"); t.put(11, 11, "dirt2"); return t
def sand():
    t = Tile("sand3")
    for k, (y0, a, n) in enumerate(((2, 1, 13), (7, 9, 14), (12, 4, 12))):      # long soft ripples that fade out
        for i in range(n):
            x = a + i; y = y0 + round(1.2 * math.sin((x + k * 5) * math.pi / 8))
            t.put(x, y, "sand4"); 0 < i < n - 2 and t.put(x, y + 1, "sand2" if 2 < i < n - 4 else "sand3")
    return t
def snow():
    t = Tile("snow4")
    for cx, cy, rx, ry in ((4, 4, 3.4, 2), (12, 9, 3, 1.8), (5, 13, 2.4, 1.4)):
        t.oval(cx, cy, rx, ry, "snow3"); t.oval(cx + .6, cy + .9, rx - .6, ry - .5, "snow4"); t.line(cx - 1, cy + ry, cx + 2, cy + ry, "snow5")
    for x, y in ((11, 2), (1, 9), (14, 14)): t.put(x, y, "snow5"); t.put(x + 1, y, "snow5")
    return t
def fallen_leaves():
    t = Tile("autumn1")
    G = (["a.b.", "abbc", ".bcc", "..d."], [".aab", "abbc", "bbc.", "d..."], [".ab.", "abbc", "bbbc", ".dc."], ["ab..", "bbbc", ".bcd", "..c."])
    for k, (x, y, v) in enumerate(((0, 0, 2), (8, 1, 2), (12, 4, 2), (4, 3, 2), (1, 7, 2), (9, 8, 2), (13, 11, 2), (5, 11, 2), (10, 13, 2), (1, 13, 2), (12, 0, 3), (5, 7, 2), (9, 5, 2))):
        t.grid(x, y, G[k % 4], {"a": tone("autumn", v + 1), "b": tone("autumn", v), "c": tone("autumn", v), "d": "autumn1"})
    return t
def swamp():
    t = Tile("moss2")
    blot(t, 13, 4, 3.6, 2, "moss1", 2); blot(t, 3, 12, 3.4, 1.8, "moss1", 5)
    q = Tile(); [q.rect(*a, "pine2") for a in ((3, 3, 4, 1), (1, 4, 8, 1), (2, 5, 8, 1), (5, 6, 4, 1), (11, 10, 4, 1), (9, 11, 7, 1), (10, 12, 4, 1))]
    for y in range(16):
        for x in range(16):
            if q.get(x, y)[3]: t.put(x, y, "pine2" if q.get(x, y - 1)[3] else "moss0")
            elif q.get(x, y - 1)[3]: t.put(x, y, "moss3")
    t.line(4, 5, 6, 5, "pine3"); t.line(11, 11, 12, 11, "pine3")
    for x, y in ((10, 6), (0, 9), (7, 13), (13, 8), (1, 1)): t.grid(x, y, ["a.a", ".a."], {"a": "moss3"})
    return t
def field():
    V = (1, 2.2, 3.2, 3.5, 3, 2.3, 1.6, .8)
    t = Tile(lambda x, y: tone("dirt", V[(y + (per(x, y // 8 * 8, 6, 4) > .55)) % 8] * .72 + .75 + (noise(x // 2, y, 4) - .5) * .7))
    for x, y in ((2, 2), (9, 3), (5, 11), (13, 10)): t.put(x, y, "dirt4"); t.put(x + 1, y, "dirt4"); t.put(x + 1, y + 1, "dirt1")
    return t
def gravel():
    t = Tile("stone2")
    G = (["ab", "bc"], [".a.", "abb", "bbc"], ["abb", "bbc"], ["a", "c"], ["ab.", "bbb", ".bc"])
    for x, y, k in ((0, 0, 2), (4, 0, 0), (7, 0, 1), (11, 0, 2), (14, 2, 0), (1, 3, 1), (5, 3, 2), (9, 4, 0), (11, 3, 4), (14, 5, 2), (4, 6, 0), (7, 6, 4), (11, 7, 2), (1, 8, 2), (5, 9, 1), (9, 10, 2), (13, 9, 4), (0, 11, 0), (3, 12, 4), (7, 13, 2), (11, 12, 0), (13, 13, 2), (10, 14, 3), (1, 14, 3)):
        w = "warmstone" if (x * 3 + y) % 7 == 0 else "stone"
        t.grid(x, y, G[k], {"a": w + "4", "b": w + "3", "c": w + "3" if w == "stone" else "warmstone2"})
    return t
def flags():
    t = Tile("stone2")
    for x, y, w, h, v in ((0, 0, 8, 7, 3), (9, 0, 6, 4, 3), (9, 5, 6, 6, 3), (0, 8, 4, 7, 3), (5, 8, 3, 7, 3), (9, 12, 6, 3, 3)):
        for yy in range(h):
            for xx in range(w):
                if (xx, yy) in ((w - 1, h - 1), (0, 0) if x else (w - 1, 0)): continue
                t.put(x + xx, y + yy, "stone4" if yy == 0 or (xx == 0 and yy < h - 2) else "stone3")
    for x, y in ((8, 7), (4, 15), (15, 11), (8, 4), (15, 15)): t.put(x, y, "stone1"); t.put(x + 1, y, "stone1")
    t.line(3, 2, 5, 4, "stone2"); t.line(13, 8, 14, 10, "stone2"); t.line(1, 11, 2, 12, "stone2")
    t.put(4, 9, "moss3"); t.put(4, 10, "moss2"); t.put(12, 11, "moss3"); t.put(13, 11, "moss2")
    t.a = np.roll(t.a, (4, 5), (0, 1)); return t
def herring():
    def f(x, y):
        i, j = x // 4, y // 4; k = (i - j) % 4
        if k < 2: u, v, w, h, a, b = x % 4 + 4 * k, y % 4, 8, 4, (i - k) % 4, j
        else: u, v, w, h, a, b = x % 4, y % 4 + (4 if k == 2 else 0), 4, 8, i, (j - (k == 2)) % 4
        if u == w - 1 or v == h - 1: return "brick1"
        n = noise(a, b, 7 + (k < 2)); return tone("brick", 2.75 + n * .95 + (.8 if v == 0 else 0) - (.0 if k < 2 else .25))
    return Tile(f)
def boards():
    t = Tile("wood3")
    for r, (cut, a, n) in enumerate(((5, 8, 5), (12, 1, 6), (2, 6, 4), (9, 12, 5))):
        t.rect(0, r * 4, 16, 1, "wood4"); t.rect(0, r * 4 + 3, 16, 1, "wood2"); t.line(a, r * 4 + 1 + r % 2, a + n, r * 4 + 1 + r % 2, "wood2")
        t.line(cut, r * 4, cut, r * 4 + 2, "wood2"); t.put(cut + 2, r * 4 + 1, "wood1")
    return t
def cave_floor():
    t = Tile("cave2")
    for x, y, n in ((1, 2, 5), (10, 5, 4), (3, 8, 4), (12, 11, 5), (6, 13, 4), (8, 0, 3), (0, 14, 3)): t.rect(x, y, n, 1, "cave3"); t.rect(x + 1, y + 1, n - 2, 1, "cave3")
    for a in ((9, 2, 11, 4), (11, 8, 14, 9), (5, 10, 8, 10), (8, 10, 9, 12), (1, 5, 3, 6)): t.line(*a, "cave1")
    for x, y in ((7, 6), (14, 2), (1, 11)): t.grid(x, y, ["ab", "cc"], {"a": "cave4", "b": "cave3", "c": "cave1"})
    return t
def water():
    fr = []
    for k in range(3):
        t = Tile("water3"); w = 2 * math.pi * k / 3
        for x, y, n, d in ((1, 2, 8, 0), (9, 6, 7, 1), (3, 10, 8, 2), (11, 13, 7, 0)):      # a lit crest with a darker trough below it
            x += round(1.2 * math.sin(w + d * 2)); h = round(.6 * math.cos(w + d * 2))
            for i in range(n):
                yy = y + h + round(math.sin(i / (n - 1) * math.pi) * -1.3)
                0 < i < n - 1 and t.put(x + i, yy, "water4"); t.put(x + i + 1, yy + 2, "water2") if 1 < i < n - 1 else None
            if (k + d) % 3 == 0: t.put(x + n // 2, y + h - 1, "water5"); t.put(x + n // 2 - 1, y + h - 1, "water5")
        fr.append(t)
    return fr
G = lambda n, p, b=0, **k: add(n, p, "ground", "Ground", blend=b, **k)
G("Windy Meadow", meadow(), 7); G("Forest Floor", forest(), 6); G("Dirt Ground", dirt(), 5); G("Dry Cracked Earth", cracked(), 5); G("Mud With Puddles", mud(), 5); G("Rippled Sand", sand(), 4)
G("Dented Snow", snow(), 8); G("Autumn Leaf Floor", fallen_leaves(), 6); G("Swamp Ground", swamp(), 6); G("Ploughed Field", field(), 5); G("Gravel", gravel(), 5); G("Flagstones", flags())
G("Herringbone Brick Path", herring()); G("Wooden Floor", boards()); G("Cave Floor", cave_floor(), 5); G("Open Water", water(), 1, fps=3)

def repeat_sheet():
    """out/c_nature_repeat.png: every ground square repeated 4x4."""
    import os
    from PIL import Image
    g = [(q["name"], f) for q in PIECES if q["group"] == "Ground" and not q["name"].startswith(("Grass ", "Cobbles")) for f in q["frames"]]
    im = Image.new("RGB", (6 * 264, (len(g) + 5) // 6 * 264), (20, 20, 30))
    for i, (_, f) in enumerate(g): im.paste(Image.fromarray(np.tile(f.a, (4, 4, 1)), "RGBA").convert("RGB").resize((256, 256), Image.NEAREST), (i % 6 * 264, i // 6 * 264))
    im.save(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "out", "c_nature_repeat.png"))
if __name__ == "__main__": repeat_sheet()
