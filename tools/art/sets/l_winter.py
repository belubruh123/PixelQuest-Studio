"""Winter places: a snowy village, a gingerbread wood, a frozen lake and an ice castle."""
from kit import *
import kit
from a_reference import door

# --- small helpers, the same as in b_buildings and c_nature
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

ROUND = ["ab.", "abc", ".bc"]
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

def over(p, c, shade=None, k=.62):
    """Put the outlined layer c on p; `shade` = how far its shadow falls down on p."""
    c.outline()
    if shade:
        a = c.a[:, :, 3] > 0
        p.darken(lambda x, y: any(0 <= y - s < p.h and a[y - s, x] for s in range(1, shade + 1)), k)
    p.stamp(c, 0, 0)

# ---------------------------------------------------------------------------
# Snow, ice, lights and candy
# ---------------------------------------------------------------------------
BULBS = ("red", "gold", "water", "green", "pink")

def drape(p, x0, x1, top, th=4, seed=1, lump=3, size=4.5, shadow=3, dim=None, end=3):
    """A thick cushion of snow along an edge. top: a height or a function of x. dim: right of this x it lies in the shade."""
    q = Pic(p.w, p.h); f = top if callable(top) else (lambda x: top)
    for x in range(int(x0), int(x1)):
        e = min(x - x0, x1 - 1 - x); r = max(0, end - e); y0 = round(f(x))
        a = y0 + round(r * r * .22); b = max(a + 2, y0 + th + round((smooth(x, 0, seed, size) - .25) * lump - r * .5))
        for y in range(a, b):
            v = 5 if y - a < max(1, (b - a) * .4) else 4
            if y == b - 1: v = 2
            elif y == b - 2 and b - a > 3: v = 3
            if dim is not None and x > dim: v -= 1
            q.put(x, y, "snow" + str(v))
    over(p, q, shadow, .66)

def icicles(p, x0, x1, y, seed=1, dens=.5, long=6):
    f = y if callable(y) else (lambda x: y)
    for x in range(int(x0), int(x1) - 1, 3):
        n = noise(x, 1, seed)
        if n > dens: continue
        L = 2 + int(noise(x, 2, seed) * long); X = x + int(noise(x, 3, seed) * 2); t = round(f(X))
        for k in range(L):
            p.put(X, t + k, "ice5" if k < L * .6 else "ice4")
            if k < L * .55: p.put(X + 1, t + k, "ice3" if k else "ice4")

def snowy(base, seed=1, amt=.7, size=8, lo=3.7, hi=5.3):
    """A roof under snow: where the snow slid off you see `base`. amt: how much is white."""
    def c(x, y): return smooth(x * .75, y, seed, size) * .8 + smooth(x, y, seed + 1, 3) * .2
    def f(x, y):
        if c(x, y) < amt:
            if c(x, y + 1) >= amt: return tone("snow", 2)
            if c(x + 1, y) >= amt or c(x, y + 2) >= amt: return tone("snow", 3)
            return tone("snow", lo + smooth(x, y * 1.5, seed + 4, 6) * (hi - lo))
        b = base(x, y)
        return lv(b, -1) if c(x, y - 1) < amt or c(x, y - 2) < amt else b
    return f

def snow_gable(p, cx, top, D, half, prof, seed, ramp="roofred", amt=.66, base=None, lip=4, lump=4, board="wood", ice=.45, long=6):
    """A roof whose gable faces us, with snow on both sides and a thick snow lip hanging over the front edge."""
    b = base or shingles(ramp, 0, int(half * 1.5), seed)
    extrude(p, cx, top, D, half, prof, snowy(b, seed, amt, 5), "snow", board, 4, ridge=False)
    e = lambda x: top + prof(abs(x + .5 - cx)) + D - 2
    icicles(p, cx - half + 2, cx + half - 2, lambda x: e(x) + lip + 3, seed, ice, long)
    drape(p, math.floor(cx - half) - 1, math.ceil(cx + half) + 1, e, lip + 1, seed, lump, shadow=2, dim=cx)

def logs(ramp="wood", seed=1, lo=2.2):
    def f(x, y):
        r, v = y // 5, y % 5; b = (lo + 2.1, lo + 1.2, lo + .9, lo, .4)[v]
        if v and v < 4 and noise((x + int(noise(r, 2, seed) * 9)) // 7, y, seed) < .22: b -= .9
        return tone(ramp, b + (noise(r, 4, seed) - .5) * .5)
    return f

def glow_window(p, x, y, w, h, snow=True, frame="wood", cols=2, rows=2, seed=1):
    """A warm window: brightest in the middle, snow on its sill."""
    p.rect(x - 1, y - 1, w + 2, h + 2, frame + "0"); p.rect(x, y, w, h, frame + "3"); p.rect(x, y, w, 1, frame + "4")
    cx, cy = x + w / 2, y + h * .55
    for yy in range(y + 1, y + h - 1):
        for xx in range(x + 1, x + w - 1): p.put(xx, yy, tone("gold", 5.3 - math.hypot((xx + .5 - cx) / w, (yy + .5 - cy) / h) * 3.6))
    for k in range(1, cols): p.rect(x + round(w * k / cols), y + 1, 1, h - 2, frame + "3")
    for k in range(1, rows): p.rect(x + 1, y + round(h * k / rows), w - 2, 1, frame + "3")
    p.rect(x - 2, y + h, w + 4, 2, frame + "2")
    if snow:
        for i in range(-2, w + 2):
            p.put(x + i, y + h, "snow4"); p.put(x + i, y + h + 1, "snow2")
            if noise(i, seed, x) > .35 and -2 < i < w + 1: p.put(x + i, y + h - 1, "snow5")

def wreath(p, cx, cy, r=4):
    for y in range(int(cy - r) - 1, int(cy + r) + 2):
        for x in range(int(cx - r) - 1, int(cx + r) + 2):
            d = math.hypot(x + .5 - cx, y + .5 - cy)
            if r * .42 < d <= r: p.put(x, y, tone("pine", 3.4 - (x - cx + (y - cy) * 1.3) / r * 1.2 + (noise(x, y, 3) - .5) * 1.6))
    for a in (.6, 2.2, 3.9, 5.2): p.put(round(cx - .5 + math.cos(a) * r * .72), round(cy - .5 + math.sin(a) * r * .72), "red3")
    y = int(cy + r) - 2; x = int(cx); p.rect(x - 2, y, 2, 2, "red3"); p.rect(x + 1, y, 2, 2, "red2"); p.put(x, y, "red4"); p.put(x - 1, y + 2, "red2"); p.put(x + 1, y + 2, "red1")

def garland(p, x0, x1, y, sag=3, n=2, seed=1, gap=5, k=0, lights=True):
    """Pine twigs hanging in `n` bows, with colored lights."""
    w = (x1 - x0) / n
    f = lambda x: y + sag * math.sin(math.pi * (((x - x0) % w) / w))
    for x in range(int(x0), int(x1)):
        Y = round(f(x)); p.put(x, Y - 1, "pine4" if x % 3 else "pine3"); p.put(x, Y, "pine3" if x % 2 else "pine2"); p.put(x, Y + 1, "pine1")
    if lights:
        for i, x in enumerate(range(int(x0) + 2, int(x1) - 1, gap)):
            b = BULBS[(i + seed) % 5]; Y = round(f(x)); on = (i + k) % 4 != 0 or k == 0
            p.rect(x, Y, 2, 2, b + ("3" if on else "2")); p.put(x, Y, b + ("5" if on else "3"))

def cane_post(p, x, y, w, h, gap=3):
    for yy in range(y, y + h):
        for i in range(w):
            r = ((i + yy) // gap) % 2
            p.put(x + i, yy, tone("red", 3.5 - (i >= w - 1) * 1.3 + (i == 0) * .6) if r else tone("snow", 5 - (i >= w - 1) * 2.2))

def mound(p, x0, x1, y, h=4, seed=1):
    """Snow heaped against a wall."""
    q = Pic(p.w, p.h); m = (x0 + x1) / 2; r = (x1 - x0) / 2
    for x in range(x0, x1):
        t = round(h * max(0, 1 - ((x + .5 - m) / r) ** 2) * (.6 + .7 * smooth(x, 1, seed, 5)) - .3)
        if t < 0: continue
        for k in range(t + 1): q.put(x, y - k, "snow5" if k >= t - 1 else "snow4" if k > t * .4 else "snow3")
        q.put(x, y, "snow2")
    q.outline(bottom=False); p.stamp(q, 0, 0)

def gumdrop(p, cx, y, r, ramp):
    """y: its foot."""
    for yy in range(int(y - r * 2), int(y)):
        t = (yy - (y - r * 2) + .5) / (r * 2); w = r * min(1, (t * 1.9) ** .5) * (.86 + .14 * t)
        for x in range(math.floor(cx - w), math.ceil(cx + w)):
            if abs(x + .5 - cx) > w: continue
            s = (x + .5 - cx) / r; v = 3.6 - s * 1.3 - (t - .4) * 1.4
            p.put(x, yy, tone(ramp, max(1, v)) if noise(x, yy, 5) > .1 else tone(ramp, min(5, v + 1.4)))
    p.put(cx - r * .45, y - r * 1.5, ramp + "5"); p.put(cx - r * .45, y - r * 1.5 + 1, ramp + "5")

def lolly(p, cx, cy, r, a="pink", b="snow", foot=None):
    if foot:
        for y in range(int(cy), foot): p.put(cx - 1, y, "snow5"); p.put(cx, y, "snow3")
    for y in range(int(cy - r) - 1, int(cy + r) + 2):
        for x in range(int(cx - r) - 1, int(cx + r) + 2):
            dx, dy = x + .5 - cx, y + .5 - cy; d = math.hypot(dx, dy)
            if d > r: continue
            s = int((math.atan2(dy, dx) / (2 * math.pi) + d / (r * 1.25) + 4) * 3) % 2
            v = -(dx + dy * 1.2) / r * .9
            p.put(x, y, tone(a, 3.2 + v) if s else tone(b, 4.4 + v))
    p.put(cx - r * .5, cy - r * .55, "snow5")

def spark(p, x, y, s):
    for d in range(1, s + 1):
        for dx, dy in ((d, 0), (-d, 0), (0, d), (0, -d)): p.put(x + dx, y + dy, "ice5" if d < s else "crystal4")
    if s: p.put(x, y, "snow5")

def flake(p, x, y, c="snow5"):
    """A snow star, 7x7."""
    p.grid(x - 3, y - 3, ["...a...", ".a.a.a.", "..aaa..", "aaa.aaa", "..aaa..", ".a.a.a.", "...a..."], dict(a=c))

def shard(p, x, y, w, h, lean=0, ramp="ice", d=0):
    """A crystal standing on (x, y), pointing up."""
    tx, ty = x + lean, y - h; sh = h * .28
    L = [(tx, ty), (tx - w * .5 - lean * .2, ty + sh), (x - w * .5, y), (x + w * .1, y), (tx + w * .08, ty + sh * 1.15)]; R = [(tx, ty), (tx + w * .08, ty + sh * 1.15), (x + w * .1, y), (x + w * .5, y), (tx + w * .5 - lean * .2, ty + sh)]
    q = Pic(p.w, p.h); q.poly(R, lambda i, j: tone(ramp, 2.7 + d - (j - ty) / h * .9)); q.poly(L, lambda i, j: tone(ramp, 4.8 + d - (j - ty) / h * 1.2)); q.line(round(tx), round(ty + 1), round(tx + w * .08), round(ty + sh), ramp + "5")
    q.line(round(tx - w * .25 - lean * .15), round(ty + sh + 2), round(x - w * .25), round(y - h * .25), ramp + "5"); q.outline(); p.stamp(q, 0, 0)

# ---------------------------------------------------------------------------
# Houses
# ---------------------------------------------------------------------------
HG = "Winter houses"
def snowy_cottage():
    W, H = 96, 96; p = Pic(W, H)
    # side room with a low roof
    fill(p, 60, 58, 26, 30, logs("wood", 4)); glow_window(p, 71, 64, 9, 9, seed=3)
    slope(p, 58, 80, 56, 91, 40, 58, snowy(shingles("slate", 40, 58, 3), 7, .64), "snow", lip=None, ridge=False)
    icicles(p, 64, 90, 64, 5, .6, 4); drape(p, 56, 93, 57, 5, 9, 4); drape(p, 56, 82, 38, 4, 3, 2, shadow=0)
    # a field stone chimney
    q = Pic(W, H); fill(q, 67, 18, 11, 26, fieldstones("warmstone", 5, 5, 1.8, 3.8)); q.rect(76, 18, 2, 26, "warmstone1"); q.rect(66, 17, 13, 3, "warmstone3"); q.rect(66, 19, 13, 1, "warmstone1"); drape(q, 65, 80, 13, 4, 2, 2, shadow=1); q.outline(); p.behind(q)
    # firewood, stacked dry against the wall
    q = Pic(W, H)
    for j in range(3):
        for i in range(4 - (j == 2)):
            x, y = 70 + i * 6 + (j % 2) * 2 + (j == 2) * 3, 88 - j * 5
            q.oval(x, y, 3.2, 3, "wood1"); q.oval(x, y, 2.4, 2.2, "wood4"); q.put(x - 1, y - 1, "wood5"); q.put(x, y, "wood2")
    drape(q, 69, 93, 73, 4, 6, 3); q.outline()
    g = Pic(W, H); prof = lambda u: u * 1.02
    sh = face(g, 39.5, 28, 25.5, prof, 90, logs("wood", 2))
    for y in range(57, 89, 5):      # log ends cross at the corners
        for x in (13, 66): g.oval(x, y, 3, 2.6, "wood1"); g.oval(x - .4, y - .3, 2.1, 1.8, "wood4"); g.put(x, y, "wood2")
    for x in (15, 63): g.rect(x, 80, 2, 8, "wood1")
    sh()
    glow_window(g, 35, 43, 9, 10, seed=5)
    door(g, 33, 68, 13, 21, "roofgreen"); wreath(g, 39.5, 75, 4)
    glow_window(g, 18, 70, 8, 10, seed=2); glow_window(g, 52, 70, 8, 10, seed=8)
    snow_gable(g, 39.5, 5, 23, 33, prof, 3, "slate", .62)
    mound(g, 10, 29, 91, 5, 2); mound(g, 49, 70, 91, 4, 7)
    g.outline(); p.darken(lambda x, y: 60 < x < 78 and y > 24 + (x - 39), .74); p.stamp(g, 0, 0); p.stamp(q, 0, 0)
    p.outline(); cast(p, 12, 88, 91, 7, 20); return p
add("Snowy Cottage", snowy_cottage(), "big", HG, solid=["^^^^^^", "######", "######", "######", ".####.", ".#.###"], door=(2, 5), light=[(39, 48, 22), (22, 75, 22), (56, 75, 22), (75, 68, 22)])

def snowy_town_house():
    W, H = 80, 128; p = Pic(W, H); cx = 37
    levels = [(7, 14), (13, 24), (19, 34), (25, 44), (29, 55)]      # a gable like stairs: half width, top
    b = bricks("brick", "brick0", 7, 4, 5, lo=1.7, hi=3.2)
    for i, (h, y) in enumerate(levels):
        y1 = levels[i + 1][1] if i < 4 else 122
        fill(p, cx - h, y, 2 * h, y1 - y, b); p.rect(cx + h - 2, y, 2, y1 - y, "brick1")
        p.rect(cx - h, y, 3, 3, "plaster4"); p.rect(cx + h - 3, y, 3, 3, "plaster3")
    for x in (8, 61):
        for y in range(58, 122, 6): p.rect(x, y, 5 - (y // 6 % 2) * 2 if x == 8 else 5, 4, "plaster4" if x == 8 else "plaster3"); p.rect(x, y + 4, 5, 1, "plaster1")
    p.rect(8, 88, 58, 2, "plaster5"); p.rect(8, 90, 58, 1, "plaster2"); p.rect(8, 54, 58, 2, "plaster4"); p.rect(8, 56, 58, 1, "plaster1")
    p.oval(cx, 35, 7.5, 7.5, "plaster3"); p.oval(cx, 35, 6, 6, "wood1"); p.oval(cx, 35, 5, 5, lambda x, y: tone("gold", 5.2 - math.hypot(x - 36, y - 36) * .35)); p.rect(cx - 5, 35, 10, 1, "wood2"); p.rect(cx, 30, 1, 10, "wood2")
    for x in (13, 31, 49):          # tall windows with round tops
        p.oval(x + 5, 65, 7, 6, "plaster4"); p.rect(x - 2, 65, 14, 15, "plaster4"); p.rect(x + 11, 65, 1, 15, "plaster2"); p.oval(x + 5, 65, 5, 5, "wood1"); glow_window(p, x, 65, 10, 14, rows=3, seed=x); p.oval(x + 5, 65, 4, 4, "gold3"); p.rect(x + 5, 61, 1, 5, "wood3"); p.rect(x + 1, 65, 8, 1, "wood3")
    # the bay window of the ground floor with its own little roof
    q = Pic(W, H); q.rect(13, 99, 30, 22, "wood2"); q.rect(13, 99, 30, 1, "wood4"); q.rect(13, 113, 30, 8, "roofgreen2"); q.rect(13, 113, 30, 1, "roofgreen4"); q.rect(13, 120, 30, 1, "roofgreen0")
    for x in (15, 24, 33): q.rect(x, 115, 7, 4, "roofgreen1"); q.rect(x, 118, 7, 1, "roofgreen3")
    for x in (15, 24, 33): glow_window(q, x, 101, 8, 11, snow=False)
    for i, c in enumerate(("red", "teal", "gold", "purple", "red")): q.rect(17 + i * 5, 109, 3, 3, c + "2"); q.put(17 + i * 5, 109, c + "4")
    q.poly([(16, 93), (40, 93), (45, 100), (11, 100)], snowy(slates("roofgreen", 93, 100), 3, .5)); drape(q, 10, 46, 98, 3, 4, 3); drape(q, 14, 42, 91, 4, 8, 2, shadow=0); over(p, q, 3)
    door(p, 49, 101, 12, 21, "roofblue"); wreath(p, 55, 108, 4)
    garland(p, 8, 66, 85, 3, 3, 2)
    for i, (h, y) in enumerate(levels):         # a cushion of snow on every stair
        h0 = levels[i - 1][0] if i else 0
        if i == 0: drape(p, cx - h - 2, cx + h + 2, y - 5, 6, 3, 2)
        else: drape(p, cx - h - 2, cx - h0, y - 4, 5, i, 2); drape(p, cx + h0, cx + h + 2, y - 4, 5, i + 9, 2, dim=0)
    p.rect(cx - 1, 4, 3, 5, "gold3"); p.rect(cx - 1, 4, 1, 5, "gold4"); p.oval(cx + .5, 4, 2.4, 2.4, "gold4")
    icicles(p, 8, 64, 91, 6, .3, 4)
    q = Pic(W, H); fill(q, 50, 20, 9, 30, fieldstones("stone", 8, 4.5, 1.6, 3.6)); q.rect(57, 20, 2, 30, "stone1"); q.rect(49, 18, 11, 3, "plaster3"); drape(q, 48, 61, 14, 5, 5, 2); q.outline(); p.behind(q)
    mound(p, 5, 16, 123, 6, 3); p.rect(47, 121, 16, 2, "snow4"); p.rect(47, 123, 16, 1, "snow2")
    p.outline(); cast(p, 9, 66, 123, 11, 40); return p
add("Snowy Town House", snowy_town_house(), "big", HG, solid=["^^^^^", "^^^^^", "^^^^^", "^^^^^", "^###^", "####.", "####.", "###.."], door=(3, 7), light=[(18, 70, 22), (36, 70, 22), (54, 70, 22), (28, 106, 26), (37, 35, 18)])

def smoke(p, x, y, k, n=4, gap=8):
    """Puffs rising from a chimney; after 4 pictures each puff stands where the next one was."""
    for i in range(n):
        t = i * gap + k * gap / 4; yy = y - t; r = 1.6 + t * .13; xx = x + t * .16 + math.sin(t * .3) * 1.3; al = max(60, int(235 - t * 6))
        for j in range(int(yy - r) - 1, int(yy + r) + 2):
            for m in range(int(xx - r) - 1, int(xx + r) + 2):
                if math.hypot(m + .5 - xx, j + .5 - yy) <= r and p.inside(m, j) and p.a[j, m, 3] < 255: p.put(m, j, "snow4" if (m - xx) + (j - yy) < -r * .2 else "snow2", al)

def workshop_frames():
    W, H = 144, 128; p = Pic(W, H); cx = 72
    wall = planks("red", 6, 60, 7, lo=1.6, hi=2.7)
    fill(p, 8, 62, 128, 58, wall)
    f = fieldstones("stone", 4, 6, 2, 4); fill(p, 8, 112, 128, 9, f)
    for x in (8, 132): p.rect(x, 62, 4, 50, "plaster5"); p.rect(x + 3, 62, 1, 50, "plaster2")
    for x in (16, 106):             # shop windows full of toys
        p.rect(x - 3, 77, 28, 28, "plaster5"); p.rect(x - 3, 104, 28, 1, "plaster2"); p.rect(x + 24, 77, 1, 28, "plaster3"); p.rect(x - 1, 79, 24, 23, "wood1")
        for yy in range(80, 101):
            for xx in range(x, x + 22): p.put(xx, yy, tone("gold", 5.2 - math.hypot((xx - x - 10.5) / 22, (yy - 88) / 21) * 3.4))
        for a in (x + 7, x + 14): p.rect(a, 80, 1, 8, "plaster5")
        p.rect(x, 87, 22, 1, "plaster5")
    # left: a bear, a ball, blocks. right: a rocket, a drum, a doll house
    p.grid(17, 90, ["b...b", "bbbbb", "babab", ".bab.", ".bbb.", "bbabb", "bbabb", ".bbb.", "bb.bb", "aa.aa"], dict(b="wood2", a="wood4"))
    p.ball(27.5, 97, 3.6, 3.6, "teal", 2, 5); p.rect(25, 97, 5, 1, "gold4")
    for x, y, c in ((31, 97, "blue"), (34, 97, "green"), (33, 94, "red")): p.rect(x, y, 3, 3, c + "2"); p.rect(x, y, 2, 2, c + "4")
    p.grid(107, 90, ["..r..", ".rrr.", ".www.", ".wbw.", ".www.", ".www.", "rwwwr", "rwwwr", "r.o.r", "..o.."], dict(r="red3", w="snow4", b="blue3", o="lava3"))
    p.rect(114, 94, 7, 6, "blue3"); p.rect(114, 94, 7, 1, "gold4"); p.rect(114, 99, 7, 1, "gold2"); p.rect(114, 93, 7, 1, "snow5"); p.line(115, 95, 117, 98, "snow5"); p.line(118, 98, 120, 95, "snow4"); p.line(113, 90, 116, 92, "wood1")
    p.poly([(121, 94), (125, 89), (129, 94)], "green2"); p.rect(122, 94, 6, 6, "pink3"); p.rect(124, 96, 2, 4, "purple2")
    for x in (12, 102):             # awnings of candy stripes
        for xx in range(x, x + 30):
            c = ((xx - x) // 5) % 2; s = 2 if (xx - x) % 5 in (1, 2, 3) else 1
            for yy in range(72, 79 + s): p.put(xx, yy, tone("green" if c else "snow", (4 if c else 5.4) - (yy > 77) * 1.2 - (yy > 79)))
        shade(p, x, x + 30, 81, 84, .7); drape(p, x - 1, x + 31, 69, 4, x, 2, shadow=2)
    slope(p, 18, 126, 3, 141, 36, 61, snowy(shingles("roofgreen", 36, 61, 5, 5, 7), 12, .6), "snow", lip=None, ridge=False)
    icicles(p, 6, 138, 68, 9, .5, 5); drape(p, 2, 142, 60, 6, 5, 5); drape(p, 15, 129, 33, 5, 8, 3, shadow=0)
    # the round front
    g = Pic(W, H); prof = lambda u: 34 * (1 - math.sqrt(max(0, 1 - (u / 37) ** 2)))
    sh = face(g, cx, 22, 29, prof, 120, wall); fill(g, 43, 112, 58, 9, f); sh()
    for x in (43, 97): g.rect(x, 52, 4, 60, "plaster5"); g.rect(x + 3, 52, 1, 60, "plaster2")
    # the toy sign: a rocking horse on a blue shield with a gold ring
    g.oval(cx, 50, 18, 16.5, "gold1"); g.oval(cx - .5, 49.5, 17, 15.5, "gold4"); g.oval(cx, 50, 15, 13.5, "blue2"); g.oval(cx - 1, 49, 13.5, 12, "blue3")
    g.grid(62, 40, ["..............gg...",
                    ".............wwwg..",
                    "............wwwkw..",
                    "............wwwwww.",
                    "g..........wwwg.ww.",
                    "gg..rrrr..wwwg.....",
                    ".g.wrrrrwwwwg......",
                    ".gwwrrrrwwww.......",
                    "..wwwrrwwwww.......",
                    "..wwwwwwwww........",
                    "..ww.....ww........",
                    "..ww.....ww........",
                    "o.ww.....ww....o...",
                    "oo...........ooo...",
                    ".ooooooooooooo.....",
                    "...oooooooo........"], dict(w="plaster5", g="gold3", k="ink", r="red3", o="wood4"))
    garland(g, 47, 97, 71, 4, 3, 1)
    # porch on two candy canes
    for x in (55, 85): cane_post(g, x, 90, 4, 30)
    door(g, 66, 100, 13, 21, "roofgreen"); wreath(g, 72.5, 108, 4)
    for x in (61, 82): g.rect(x, 101, 2, 4, "gold5"); g.rect(x, 100, 2, 1, "iron1"); g.rect(x, 105, 2, 1, "iron1")
    q = Pic(W, H); q.poly([(56, 80), (88, 80), (93, 91), (51, 91)], snowy(shingles("roofgreen", 80, 91, 2), 5, .6)); q.rect(51, 91, 42, 2, "wood2"); drape(q, 50, 94, 88, 4, 4, 4); drape(q, 55, 89, 77, 4, 7, 2, shadow=0)
    icicles(g, 54, 92, 93, 4, .5, 4); over(g, q, 4)
    snow_gable(g, cx, 7, 15, 35, prof, 21, "roofgreen", .62, lip=4, ice=.35)
    g.rect(64, 121, 17, 2, "stone4"); g.rect(64, 123, 17, 1, "stone1")
    mound(g, 41, 58, 121, 5, 3); mound(g, 87, 104, 121, 6, 8)
    g.outline(); p.darken(lambda x, y: 100 < x < 107 and 56 < y < 121, .72); p.stamp(g, 0, 0)
    mound(p, 4, 20, 122, 6, 1); mound(p, 122, 139, 122, 7, 5)
    q = Pic(W, H); cane_post(q, 112, 25, 12, 24, 4); q.rect(122, 25, 2, 24, "brick1"); q.rect(110, 23, 16, 4, "plaster4"); q.rect(110, 26, 16, 1, "plaster1"); drape(q, 109, 127, 20, 4, 3, 2); q.rect(115, 20, 6, 1, "dark1"); q.outline(); p.behind(q)
    p.outline(); cast(p, 8, 134, 122, 8, 40)
    out = []
    for k in range(4):
        q = p.copy(); smoke(q, 118, 17, k, 3, 8); out.append(q)
    return out
add("Toy Workshop", workshop_frames(), "big", HG, fps=4, solid=["^^^^^^^^^", "^^^^^^^^^", "^^#####^^", "#########", "#########", "#########", "#########", "####.####"], door=(4, 7), light=[(27, 90, 30), (117, 90, 30), (62, 103, 18), (83, 103, 18)])

def gingerbread():
    W, H = 112, 112; p = Pic(W, H); cx = 56
    prof = lambda u: 50 * (1 - math.exp(-u / 23))
    def cookie(x, y):
        n = noise(x // 2, y // 2, 4); return tone("dirt", 3.1 + smooth(x, y, 3, 7) * .9 - (n < .06) * 1.2 + (n > .95) * .9)
    sh = face(p, cx, 26, 33, prof, 104, cookie)
    p.rect(87, 66, 2, 38, "dirt2")
    for x in range(23, 89):         # icing: a wavy line at the foot, dots on top of it
        y = round(98 + 2 * math.sin(x * .75)); p.put(x, y, "snow5"); p.put(x, y + 1, "snow3")
        if x % 4 == 0: p.put(x, 94, "pink4")
    for y in range(68, 94, 5):
        for x, c in ((26, "red"), (84, "green")): p.rect(x, y, 3, 3, (c if y // 5 % 2 else "gold") + "3"); p.put(x, y, "snow5"); p.put(x + 2, y + 2, (c if y // 5 % 2 else "gold") + "1")
    sh()
    for x in (38, 74):              # round sugar windows
        p.oval(x, 80, 8, 8, "snow3"); p.oval(x - .4, 79.6, 7.4, 7.4, "snow5"); p.oval(x, 80, 5.4, 5.4, "wood2"); p.oval(x, 80, 4.8, 4.8, lambda a, b: tone("gold", 5.2 - math.hypot(a - x, b - 81) * .35)); p.rect(x - 5, 80, 10, 1, "snow4"); p.rect(x, 75, 1, 10, "snow4")
        for a in range(8): p.put(round(x - .5 + 6.6 * math.cos(a * .785)), round(79.5 + 6.6 * math.sin(a * .785)), "red3" if a % 2 else "green3")
    p.grid(50, 52, [".www...www.", "wggww.wwggw", "wgggwwwggdw", "wggggggggdw", ".wggggggdw.", "..wggggdw..", "...wggdw...", "....wdw....", ".....w....."], dict(w="snow5", g="gold4", d="gold3"))
    # a chocolate door between two candy canes
    for y in range(82, 105):
        for x in range(48, 64):
            if y < 89 and ((x + .5 - 56) / 8) ** 2 + ((y + .5 - 89) / 7) ** 2 > 1: continue
            u, v = (x - 48) % 8, (y - 82) % 7
            p.put(x, y, "wood0" if u == 7 or v == 6 else "wood3" if u == 0 or v == 0 else "wood1" if u == 6 or v == 5 else "wood2")
    p.oval(61, 95, 1.6, 1.6, "gold4")
    for y in range(76, 105):
        for x in range(42, 70):
            dx, dy = x + .5 - 56, min(0, y + .5 - 89); d = math.hypot(dx / 12, dy / 11) if dy else abs(dx) / 12
            if .68 < d <= 1.01: p.put(x, y, (tone("red", 3.2 - (dx > 8)) if int((math.atan2(dy, dx) * 11 if dy else y + (30 if dx > 0 else 0)) + 90) // 4 % 2 else tone("snow", 5 - (dx > 9) * 2)))
    # frosting roof
    def frost(y, a):
        wave = (y + round(2 * math.sin(a * .55))) % 9; v = 3.7 + smooth(a, y, 5, 6) * 1.2
        return tone("pink", v - (wave == 0) * 1 + (wave == 1) * .8)
    r = Pic(W, H); extrude(r, cx, 8, 20, 45, prof, frost, "pink", "dirt", 6, ridge=False)
    for i, (x, dy) in enumerate(((16, 8), (25, 13), (34, 7), (43, 12), (68, 12), (77, 7), (86, 13), (96, 8), (50, 4), (62, 6))):
        y = round(8 + prof(abs(x + .5 - cx)) + dy); c = BULBS[i * 2 % 5]; r.oval(x + .5, y + .5, 2.4, 2.4, c + "1"); r.oval(x, y, 2, 2, c + "3"); r.put(x - 1, y - 1, c + "5")
    drape(r, 9, 103, lambda x: 25 + prof(abs(x + .5 - cx)), 6, 5, 10, 3.2, 2, dim=cx + 4)
    r.outline(); p.stamp(r, 0, 0)
    gumdrop(p, 56, 13, 5, "red"); p.rect(50, 12, 12, 2, "snow5"); p.rect(51, 14, 10, 1, "snow3")
    q = Pic(W, H)                   # a wafer chimney
    for y in range(16, 46):
        for x in range(76, 87): q.put(x, y, "straw1" if (x - 76) % 4 == 3 or y % 4 == 3 else "straw3" if x < 83 else "straw2")
    drape(q, 74, 89, 13, 5, 3, 5, 3); q.outline(); p.behind(q)
    for x, y, c, rr in ((13, 80, "green", 7), (99, 76, "purple", 7.4)): q = Pic(W, H); lolly(q, x, y, rr, c, foot=105); q.outline(); p.stamp(q, 0, 0)
    for x, c, rr in ((22, "gold", 4), (31, "green", 5), (40, "red", 3.4), (74, "purple", 4), (83, "teal", 5), (92, "pink", 4)): q = Pic(W, H); gumdrop(q, x, 106, rr, c); q.outline(); p.stamp(q, 0, 0)
    for x in range(46, 66): p.put(x, 105, "snow5" if (x // 3) % 2 else "pink3"); p.put(x, 106, "snow3" if (x // 3) % 2 else "pink2")
    p.outline(); cast(p, 22, 90, 107, 9, 30); p.ground_shadow(15, 106, 8, 3); return p
add("Gingerbread House", gingerbread(), "big", HG, solid=["^^^^^^^", "^^^^^^^", "^^###^^", "#######", "#######", "#######", "###.###"], door=(3, 6), light=[(38, 80, 22), (74, 80, 22), (56, 56, 20)])

def ice_plates(top, bottom, seed):
    """Spires of blue ice plates: long pointed tongues."""
    def f(x, y):
        x += 4000; row = (y - top) // 6; v = (y - top) % 6; u = (x + (row % 2) * 3) % 6; col = (x + (row % 2) * 3) // 6
        b = 3.5 - (y - top) / (bottom - top) * .9 + (noise(col, row, seed) - .5) * 1.3
        if v == 5 and u not in (2, 3): b -= 1.6
        elif v == 0 and u in (2, 3): b -= 1.6
        elif u == 5: b -= .8
        elif u == 1 and v < 4: b += .9
        return tone("crystal", max(.6, b))
    return f

def ice_castle_frames():
    W, H = 160, 176
    ice = slab_fill("ice", 9, 7, 6, 2.6, 4.1)
    def slit(p, x, y, w=4, h=9):
        p.oval(x + w / 2, y, w / 2 + 1, w / 2 + 1.5, "ice1"); p.rect(x - 1, y, w + 2, h, "ice1"); p.oval(x + w / 2, y, w / 2, w / 2 + .5, "gold4"); p.rect(x, y, w, h, "gold4"); p.rect(x, y + h // 2, w, h - h // 2, "gold3"); p.put(x, y, "gold5"); p.rect(x - 2, y + h, w + 4, 1, "snow5")
    def tower(p, cx, top, bot, r, tip, over_r, seed):
        cyl(p, cx, top, bot, r, r + 1, ice, 4)
        for j in (0, 1, 2): cyl(p, cx, top + 7 + j, top + 8 + j, r + 1.6, r + 1.6, lambda x, y, j=j: rgb(("snow5", "ice3", "ice1")[j]), 4)
        bell_shadow(p, cx, top + 1, over_r, 5, 4)
        q = Pic(W, H); cone(q, cx, tip, top, over_r, 5, ice_plates(tip, top + 5, seed), .86)
        for x in range(math.ceil(cx - over_r), math.floor(cx + over_r)):        # icicles and snow on the rim
            s = (x + .5 - cx) / over_r
            if abs(s) < 1:
                y = top + 5 * math.sqrt(1 - s * s); n = 2 + int(smooth(x, 0, seed, 3) * 4)
                for j in range(n): q.put(x, y - n + 1 + j, tone("snow", 5.3 - (s > .25) - (j == n - 1) * 2))
                if noise(x, 7, seed) < .3:
                    for j in range(2 + int(noise(x, 8, seed) * 4)): q.put(x, y + 1 + j, "ice5" if s < .3 else "ice3")
        e = int((top - tip) * .3)
        for j in range(e):       # a white peak
            w = over_r * ((j + 1) / (top - tip)) ** .86 + .6
            for x in range(math.floor(cx - w), math.ceil(cx + w)):
                if abs(x + .5 - cx) <= w and j < e - 5 * smooth(x, 1, seed, 2): q.put(x, tip + j, "snow5" if x < cx + w * .2 else "snow3")
        over(p, q)
    def banner(p, x, y, w, h, c="purple"):
        p.rect(x - 1, y - 1, w + 2, 1, "gold3")
        for i in range(w):
            n = h - abs(i - w // 2)
            for j in range(n): p.put(x + i, y + j, tone(c, 2.9 + (i < 2) - (i > w - 3) - (j < 2)) if 0 < i < w - 1 and j < n - 1 else "gold3" if i < w // 2 else "gold2")
    back = Pic(W, H)
    tower(back, 80, 50, 120, 21, 6, 27, 3); back.outline()
    t = Pic(W, H)
    for cx, s in ((46, 5), (114, 8)): tower(t, cx, 76, 130, 13, 34, 18, s)
    t.outline(); back.darken(lambda x, y: 60 < x < 66 and y > 78, .75); back.stamp(t, 0, 0); p = back
    for x in (67, 89): slit(p, x, 70, 4, 11)
    banner(p, 75, 67, 11, 27); flake(p, 80, 78)
    for x in (44, 112): slit(p, x, 96, 4, 9)
    # the front wall with notched top, one step before the keep
    q = Pic(W, H); fill(q, 22, 122, 116, 42, ice)
    for x in range(24, 136, 10): fill(q, x, 115, 6, 8, ice); q.rect(x, 115, 2, 7, "ice4"); q.rect(x + 5, 115, 1, 7, "ice1")
    for x in range(24, 136, 10): drape(q, x - 1, x + 7, 112, 4, x, 1, shadow=1, end=2)
    q.rect(22, 125, 116, 1, "snow5"); q.rect(22, 126, 116, 1, "ice2"); icicles(q, 24, 136, 127, 3, .5, 6)
    over(p, q)
    for x in (39, 115): slit(p, x, 139, 5, 9)
    t = Pic(W, H)
    for cx, s in ((18, 11), (142, 14)): tower(t, cx, 100, 164, 14, 62, 17, s)
    t.outline(); p.darken(lambda x, y: 33 <= x < 38 and y > 112, .75); p.stamp(t, 0, 0)
    for x in (16, 140): slit(p, x, 120, 4, 9)
    for x in (14, 138): banner(p, x, 136, 9, 18, "blue")
    # gate house: a pointed front of clear ice
    g = Pic(W, H); pr = lambda u: u * 1.15
    face(g, 80, 100, 25, pr, 166, slab_fill("ice", 11, 8, 12, 3.1, 4.6))()
    for x, y in ((55, 130), (100, 130)): g.rect(x, y, 5, 36, "ice4" if x < 80 else "ice2"); g.rect(x, y, 1, 36, "ice5" if x < 80 else "ice3"); g.rect(x + 4, y, 1, 36, "ice1")
    extrude(g, 80, 88, 10, 29, pr, lambda y, a: tone("snow", 4.2 + smooth(a, y, 4, 5)), "snow", "ice", 4, ridge=False); drape(g, 50, 110, lambda x: 96 + pr(abs(x + .5 - 80)), 4, 6, 3, shadow=3, dim=80)
    for y in range(128, 168):       # the gate stands open, warm light inside
        for x in range(60, 100):
            dx = abs(x + .5 - 80); top = 133 + dx * dx * .085
            if y >= top and dx < 16: 
                far = 143 + dx * dx * .16           # the lit hall at the far end, a carpet on the floor
                c = tone("gold", 5.2 - dx * .16 - (y - 143) * .08) if dx < 7 and far <= y < 157 else tone("crystal", 1.9 - (y < top + 4)) if y < 157 else tone("purple", 3.4 - (dx > 4 + (y - 157) * .25)) if dx < 6 + (y - 157) * .25 else tone("crystal", 2 + (y % 4 == 0))
                g.put(x, y, c)
            elif y >= top - 4 and dx < 19: g.put(x, y, tone("ice", (5.3 if x < 80 else 3.4) - (int(y * .5 + dx * .4) % 4 == 0) * 1.5))
    g.oval(80, 119, 6.5, 6.5, "gold2"); g.oval(79.6, 118.6, 5.8, 5.8, "gold4"); g.oval(80, 119, 4.8, 4.8, "blue2"); flake(g, 80, 119)
    g.outline(); p.darken(lambda x, y: 106 < x < 113 and y > 128, .75); p.stamp(g, 0, 0)
    for i in range(3): p.rect(63 - i * 2, 166 + i * 2, 34 + i * 4, 1, "snow5"); p.rect(63 - i * 2, 167 + i * 2, 34 + i * 4, 1, "ice2")
    for x, y, w, h, l, r in ((7, 168, 8, 22, -3, "crystal"), (30, 170, 7, 16, -2, "ice"), (37, 171, 8, 24, 2, "crystal"), (45, 171, 6, 13, 3, "ice"), (116, 171, 6, 14, -3, "ice"), (122, 171, 8, 26, 0, "crystal"), (131, 170, 7, 15, 3, "ice"), (153, 168, 8, 24, 2, "crystal")): shard(p, x, y, w, h, l, r)
    mound(p, 20, 38, 172, 4, 3); mound(p, 124, 142, 172, 4, 5)
    for cx, y in ((80, 6), (46, 34), (114, 34), (18, 62), (142, 62)): p.rect(cx - 1, y - 3, 2, 5, "gold3"); p.put(cx - 1, y - 3, "gold5")
    p.outline(); cast(p, 8, 152, 170, 7, 40)
    out = []
    S = [(70, 34, 0), (92, 60, 2), (41, 60, 1), (120, 58, 3), (66, 110, 3), (14, 84, 2), (147, 92, 0), (30, 133, 1), (126, 134, 2), (94, 146, 0), (37, 152, 3), (122, 150, 1), (80, 24, 2), (60, 128, 1)]
    for k in range(4):
        q = p.copy()
        for x, y, o in S: spark(q, x, y, (1, 3, 1, 0)[(k + o) % 4])
        for cx, y, c in ((80, 3, "purple"), (46, 31, "blue"), (114, 31, "blue")):     # little flags in the wind
            for i in range(8):
                d = round(math.sin(i * .9 - k * math.pi / 2) * (.3 + i * .12))
                for j in range(max(1, 5 - i // 2)): q.put(cx + 1 + i, y - 2 + j + d + i // 4, tone(c, 3.6 - j * .4 - (i % 4 == 3)))
        out.append(q)
    return out
add("Ice Castle", ice_castle_frames(), "big", HG, fps=4, solid=["^" * 10] * 4 + ["^^######^^"] + ["#" * 10] * 5 + ["####..####"], door=(4, 10), light=[(80, 152, 40), (69, 76, 22), (91, 76, 22), (46, 100, 20), (114, 100, 20), (41, 143, 22), (117, 143, 22), (18, 124, 20), (142, 124, 20)])

def igloo():
    W, H = 64, 48; p = Pic(W, H); cx, base = 36, 40
    for y in range(6, 46):
        for x in range(8, 64):
            nx = (x + .5 - cx) / 24.5
            if abs(nx) >= 1: continue
            b = 4.5 * math.sqrt(1 - nx * nx); r = math.sqrt(1 - nx * nx) * 31
            if y < base - r + b or y > base + b: continue
            ny = (base + b - y) / 31; nz = math.sqrt(max(0, 1 - nx * nx - min(1, ny) ** 2))
            v = 3.2 - nx * 1.2 + ny * 1.3 + nz * .3
            h = math.asin(min(1, ny)) * 22; row = int(h // 6); R = max(.2, math.sqrt(max(0, 1 - ny * ny)))
            u = math.asin(max(-1, min(1, nx / R))) * 24 * R + 200 + (row % 2) * 5
            if h % 6 < 1 and row: v -= 1.7
            elif u % 10 < 1: v -= 1.5
            elif h % 6 > 5 or u % 10 < 2: v += .6
            p.put(x, y, tone("snow", max(1, v)))
    q = Pic(W, H)                   # the tunnel comes towards us
    for d in range(7, -1, -1):
        yb = 44 - d
        for y in range(yb - 21, yb + 1):
            for x in range(8, 42):
                dx, dy = x + .5 - 24 - d * .5, min(0, y + .5 - (yb - 10)); m = math.hypot(dx / 12, dy / 11)
                if m > 1: continue
                if d: q.put(x, y, tone("snow", 4.4 - dx * .09 - (d % 7 == 6) * 1.6 - (dx > 8)))
                elif m > .64:
                    a = int((math.atan2(dy, dx) + 4) * 3.2); e = int((math.atan2(dy, dx) + 4) * 3.2 + .28) != a if dy else y % 5 == 0
                    q.put(x, y, tone("snow", 2.2 if e else 5.2 - (dx > 4) - (dx > 9)))
                else: q.put(x, y, tone("gold", 3.4 - math.hypot(x - 23.5, (y - 41) * .8) * .33) if y > yb - 15 else "dark0")
    for x in range(18, 30): q.put(x, 44, "gold3" if 20 < x < 28 else "gold2"); q.put(x, 43, "gold2" if 20 < x < 28 else "gold1")
    over(p, q, 0)
    p.darken(lambda x, y: 36 < x < 42 and 28 < y < 43 and p.get(x, y)[:3] != rgb("snow0"), .84)
    q = Pic(W, H); q.rect(44, 1, 1, 13, "wood3"); q.poly([(45, 1), (54, 4), (45, 8)], "red3"); q.line(45, 7, 50, 5, "red2"); q.outline(); p.behind(q)
    for x0, x1, s in ((5, 14, 2), (46, 62, 4)): mound(p, x0, x1, 45, 4, s)
    p.outline(); p.ground_shadow(40, 43, 23, 4); return p
add("Igloo", igloo(), "big", HG, solid=["^^^^", "####", "#.##"], door=(1, 2), light=[(24, 38, 22)])

# ---------------------------------------------------------------------------
# Village
# ---------------------------------------------------------------------------
VG = "Winter village"
def bough(p, x0, y0, x1, y1, w, snow=.2, seed=1, dim=0, ramp="pine"):
    """One fir branch hanging from (x0, y0) to its tip (x1, y1): snow on its back, needles below."""
    L = math.hypot(x1 - x0, y1 - y0) or 1; ux, uy = (x1 - x0) / L, (y1 - y0) / L
    for y in range(int(min(y0, y1) - w) - 2, int(max(y0, y1) + w) + 4):
        for x in range(int(min(x0, x1) - w) - 2, int(max(x0, x1) + w) + 3):
            dx, dy = x + .5 - x0, y + .5 - y0; s = dx * ux + dy * uy; t = max(0, min(1, s / L)); d = math.hypot(dx - t * L * ux, dy - t * L * uy)
            r = w * (.55 + .75 * t if t < .6 else 1 - (t - .6) * 1.1)
            up = -(dy - t * L * uy) / max(.5, r) * (1 - .4 * abs(uy)) + max(0, .72 - t) * 1.5 * uy ** 2            # 1: the back of the branch, -1: its belly
            rag = (noise(x // 2, seed, 7) - .3) * 2 if up < 0 or s > L else 0
            if d > r + rag: continue
            n = (smooth(x, y, seed, 3) - .5) * .9
            if up + n > 1 - snow * 2 and s < L * 1.05: p.put(x, y, tone("snow", 5.2 - dim - (up + n < 1.25 - snow * 2) * 1.6))
            elif d > r + rag - 1 and up < .1: p.put(x, y, ramp + "0")
            else: p.put(x, y, tone(ramp, max(1, 2.9 + up * 1.2 - dim * .9 + (noise(x, (y + x) // 2, seed) - .5) * 1.5)))

def fir(p, cx, tiers, seed=1, snow=.3, w=6, ramp="pine"):
    """tiers: (top, foot, half width, number of branches), from below to above."""
    for k, (yt, yb, half, n) in enumerate(tiers):
        q = Pic(p.w, p.h); o = sorted(range(n), key=lambda i: -abs(i - (n - 1) / 2))
        for i in o:
            s = (i / (n - 1) * 2 - 1) if n > 1 else 0
            x1 = cx + s * half + (noise(i, k, seed) - .5) * 3; y1 = yb - abs(s) ** 2 * (yb - yt) * .34 + (noise(i, k, seed + 1) - .5) * 3
            bough(q, cx + s * half * .22, yt + 1, x1, y1 - w * .5, w * (1.05 - .18 * abs(s)), snow, seed + i * 7 + k * 31, (s > .3) * .7 + (s > .75) * .4, ramp)
        a = q.a[:, :, 3] > 0; p.darken(lambda x, y: any(0 <= y - j < p.h and a[y - j, x] for j in (1, 2, 3, 4)), .6); p.stamp(q, 0, 0)

def star(p, cx, cy, r, big=False):
    pts = [(cx + math.sin(i * math.pi / 5) * (r if i % 2 == 0 else r * .46), cy - math.cos(i * math.pi / 5) * (r if i % 2 == 0 else r * .46)) for i in range(10)]
    p.poly(pts, lambda x, y: tone("gold", 4.5 - (x - cx + (y - cy) * .8) / r * 1.3)); p.put(cx - 1, cy - r * .4, "gold5"); p.put(cx - 1, cy, "gold5"); p.put(cx - 2, cy, "gold5")

def halo(p, spots):
    """A soft glow in the empty pixels around things that shine: [(x, y, radius, color), ...]."""
    h = Pic(p.w, p.h)
    for x0, y0, r, c in spots:
        for y in range(max(0, int(y0 - r)), min(p.h, int(y0 + r) + 1)):
            for x in range(max(0, int(x0 - r)), min(p.w, int(x0 + r) + 1)):
                d = math.hypot(x + .5 - x0, y + .5 - y0)
                if d < r and not h.a[y, x, 3] > 60: h.a[y, x] = (*rgb(c), 72 if d < r * .68 else 36)
    p.behind(h)

def gift(p, x, y, w, h, ramp, rib, top=4):
    """A wrapped box: its lid from above, the front, a ribbon and a bow."""
    p.rect(x, y, w, top, ramp + "4"); p.rect(x, y + top, w, h - top, ramp + "3"); p.rect(x, y + top, w, 1, ramp + "2"); p.rect(x + w - 2, y + top, 2, h - top, ramp + "2"); p.rect(x, y + h - 1, w, 1, ramp + "1"); p.rect(x, y, w, 1, ramp + "5")
    m = x + w // 2 - 1; p.rect(m, y, 2, h, rib + "3"); p.rect(m, y, 1, top, rib + "5"); p.rect(m + 1, y + top, 1, h - top, rib + "2")
    p.rect(m - 3, y - 2, 3, 3, rib + "3"); p.rect(m + 2, y - 2, 3, 3, rib + "2"); p.put(m - 3, y - 2, rib + "4"); p.put(m - 2, y - 1, rib + "1"); p.put(m + 3, y - 1, rib + "1"); p.rect(m, y - 2, 2, 2, rib + "4")

TIERS = [(86, 127, 49, 9), (66, 108, 42, 8), (48, 88, 34, 7), (31, 67, 26, 6), (18, 46, 17, 4), (9, 28, 8, 3)]
def swag(i, t):
    """Point t (0..1) of the string of lights on tier i."""
    yt, yb, half, _ = TIERS[i]; x = 56 + (t * 2 - 1) * half * .82
    return round(x), round(yb - 13 - (2 * t - 1) ** 2 * (yb - yt) * .26 + (t - .5) * 5)

def great_tree(lit):
    W, H = 112, 144; p = Pic(W, H); cx = 56
    limb(p, [(56, 134, 13), (56, 110, 11)], "wood", 1, 3)
    for j in range(13):             # a ring of stones around its foot
        hw = 22 - (j == 0) * 2; p.rect(cx - hw, 128 + j, hw * 2, 1, "stone2")
    f = fieldstones("stone", 6, 6, 2, 4); fill(p, cx - 22, 129, 44, 12, f); p.rect(cx + 18, 129, 4, 12, "stone1"); drape(p, cx - 24, cx + 24, 125, 5, 4, 3)
    fir(p, cx, TIERS, 5, .25 if lit else .34, 7.5)
    if not lit:                     # only a bare twig on top, wires and grey bulbs
        limb(p, [(56, 12, 2.4), (56, 3, 1)], "wood", 1, 3, 2)
        for i in range(5):
            n = 22 - i * 3
            for j in range(n * 4 + 1):
                x, y = swag(i, j / (n * 4)); p.put(x, y, "stone1")
            m = 6 - i + (i < 2)
            for j in range(m + 1):
                x, y = swag(i, j / m); p.rect(x - 1, y, 3, 4, "stone1"); p.rect(x - 1, y + 1, 2, 2, "stone3"); p.put(x - 1, y + 1, "stone5")
        for x, a, r in ((20, 141, 5), (94, 141, 6)): mound(p, x - 12, x + 12, a, r, x)
        p.outline(); p.ground_shadow(62, 136, 44, 7); return p
    for i in range(5):              # golden garlands in two bows, baubles under them
        for j in range(161):
            t = j / 160; x, y = swag(i, t); y += round(2.6 * abs(math.sin(t * math.pi * 2))) + 4; p.put(x, y, "gold4" if x % 3 else "gold5"); p.put(x, y + 1, "gold2" if x % 3 else "gold3")
        for j, t in enumerate((.08, .26, .5, .74, .92) if i < 3 else (.18, .82)):
            x, y = swag(i, t); c = ("red", "purple", "teal", "pink", "blue")[(j + i * 2) % 5]; r = 3.4 if i < 3 else 2.6; p.oval(x + .5, y + 10.5, r + .8, r + .8, c + "0"); p.ball(x + .5, y + 10.5, r, r, c, 2, 5); p.put(x, y + 6, "gold4"); p.put(x - 1, y + 9, "snow5")
    for x, y, w, h, a, b in ((14, 126, 15, 13, "red", "gold"), (82, 125, 17, 15, "blue", "snow"), (30, 131, 12, 10, "green", "red"), (72, 132, 12, 9, "purple", "gold")): q = Pic(W, H); gift(q, x, y, w, h, a, b); q.outline(); p.stamp(q, 0, 0)
    p.outline(); out = []
    for k in range(4):
        q = p.copy(); spots = [(cx, 10, 17 + (k % 2) * 1.5, "gold5")]
        for i in range(5):
            m = 7 - i
            for j in range(m + 1):
                x, y = swag(i, (j + .5) / (m + 1)); c = BULBS[(j + i * 2) % 5]; s = (j * 3 + i + k) % 4
                if s == 0: q.rect(x - 2, y, 5, 3, c + "3"); q.rect(x - 1, y - 1, 3, 5, c + "3"); q.rect(x - 1, y, 3, 3, c + "5"); q.put(x, y + 1, "snow5")
                else: q.rect(x - 1, y, 3, 3, c + ("3" if s == 2 else "4")); q.put(x - 1, y, c + "5"); q.put(x + 1, y + 2, c + "2")
        st = Pic(W, H); star(st, cx, 11.5, 10.5); st.outline(); q.stamp(st, 0, 0)
        if k % 2: spark(q, cx - 3, 8, 1)
        halo(q, spots + [(12, 112, 11, "gold5"), (100, 112, 11, "gold5"), (22, 72, 9, "gold5"), (90, 72, 9, "gold5")]); q.ground_shadow(62, 136, 44, 7); out.append(q)
    return out
add("Great Snowlight Tree", great_tree(False), "big", VG, foot=2, variant=True)
add("Great Snowlight Tree Lit", great_tree(True), "big", VG, foot=2, fps=4, light=[(56, 11, 40), (56, 50, 40), (30, 84, 36), (82, 84, 36), (20, 112, 32), (56, 112, 40), (92, 112, 32)])

def little_tree():
    p = Pic(32, 48); cx = 15.5
    p.rect(14, 34, 4, 6, "wood2")
    p.poly([(9, 37), (23, 37), (21, 45), (11, 45)], lambda x, y: tone("red", 4 - (x - 9) / 5)); p.rect(8, 36, 16, 2, "red4"); p.rect(8, 38, 16, 1, "red1"); p.rect(10, 41, 12, 1, "gold4"); p.rect(20, 41, 2, 1, "gold2")
    fir(p, cx, [(22, 36, 11, 5), (14, 28, 8.5, 4), (7, 19, 5.5, 3)], 8, .16, 4)
    p.outline(); out = []
    for k in range(4):
        q = p.copy()
        for i, (x, y) in enumerate(((8, 30), (14, 32), (21, 31), (11, 23), (18, 25), (22, 22), (13, 16), (18, 17))):
            c = BULBS[i % 5]; on = (i + k) % 4
            q.rect(x, y, 2, 2, c + ("5" if on == 0 else "3")); q.put(x, y, "snow5" if on == 0 else c + "4")
            if on == 0: q.put(x - 1, y, c + "3"); q.put(x + 2, y + 1, c + "3"); q.put(x, y - 1, c + "3"); q.put(x + 1, y + 2, c + "3")
        s = Pic(32, 48); star(s, 16, 6, 5); s.outline(); q.stamp(s, 0, 0); halo(q, [(16, 6, 8 + k % 2, "gold5")]); q.ground_shadow(19, 44, 10, 3); out.append(q)
    return out
add("Little Christmas Tree", little_tree(), "big", VG, fps=4, light=[(16, 8, 22), (16, 28, 30)])

def bow(p, x, y, big=1):
    p.grid(x - 4, y - 2, ["rr...rr..", "Rrr.rrd..", ".RrRrd...", "..rRd....", ".rr.dd...", ".r...d..."], dict(r="red3", R="red4", d="red2"))

def snow_lamp():
    p = Pic(32, 64)
    p.tube(8, 12, 4, 46, "roofgreen", 0, 4)
    for x in range(8, 25):          # the post bends over like a shepherd's crook
        t = (x - 8) / 16; y = 12 - math.sin(t * math.pi) * 9 + t * 3
        for j in range(3): p.put(x, round(y) + j, tone("roofgreen", 4 - j * 1.2 - t))
    for y in range(26, 52):         # a ribbon winds around the post
        for i in range(4):
            if (y + i) % 8 < 2: p.put(8 + i, y, "red3" if i < 2 else "red2")
    p.rect(6, 50, 8, 3, "roofgreen3"); p.rect(6, 52, 8, 1, "roofgreen1"); p.poly([(6, 53), (14, 53), (17, 60), (3, 60)], lambda x, y: tone("roofgreen", 3.6 - (x - 3) / 5))
    p.rect(22, 15, 2, 4, "iron3")
    p.poly([(18, 23), (28, 23), (26, 35), (20, 35)], lambda x, y: tone("gold", 5.4 - math.hypot(x - 22.5, y - 29) * .33)); p.rect(22, 27, 2, 4, "snow5")
    for a in ((18, 23, 20, 35), (27, 23, 25, 35)): p.line(*a, "iron1")
    p.rect(19, 35, 8, 2, "iron2"); p.rect(22, 37, 2, 2, "gold3"); p.poly([(16, 23), (21, 18), (25, 18), (30, 23)], "iron3"); p.rect(16, 22, 14, 1, "iron1")
    drape(p, 15, 31, 17, 4, 3, 2, shadow=1); drape(p, 7, 25, lambda x: 11 - math.sin(max(0, x - 8) / 16 * math.pi) * 9 + max(0, x - 8) / 16 * 3 - 1, 2, 5, 1.5, shadow=1); bow(p, 10, 19)
    mound(p, 2, 19, 61, 4, 2); p.outline(); p.ground_shadow(14, 60, 11, 3); halo(p, [(23, 29, 15, "gold5")]); return p
add("Snowy Street Lamp", snow_lamp(), "big", VG, foot=1, light=[(23, 29, 42)])

def snowman(full):
    p = Pic(32, 32)
    if full:
        for a in ((8, 17, 3, 11), (4, 13, 1, 13), (4, 12, 5, 9), (23, 17, 28, 12), (27, 13, 30, 13), (27, 13, 27, 9)): p.line(*a, "wood2")
        p.ball(16, 24, 9.5, 7, "snow", 2, 5); q = Pic(32, 32); q.ball(16, 16.5, 7, 5.6, "snow", 2, 5); over(p, q, 1, .8); q = Pic(32, 32); q.ball(16, 9.5, 5.6, 5, "snow", 2, 5); over(p, q, 1, .8)
        p.grid(10, 0, ["..bbbbbbb...", "..bBBbbbb...", "..bBbbbbb...", "..rrrrRRR...", "bbbbbbbbbbb."], dict(b="dark1", B="dark3", r="red3", R="red2"))
        p.put(13, 8, "ink"); p.put(13, 9, "ink"); p.put(18, 8, "ink"); p.put(18, 9, "ink"); p.grid(15, 9, ["oO..", "oooO", ".O.."], dict(o="lava3", O="lava2"))
        for x, y in ((12, 11), (13, 12), (17, 13), (18, 12), (15, 13)): p.put(x, y, "dark2")
        p.grid(9, 13, [".rrrrrrrrrrr.", "rRrRrRrRrRrd.", "..........rd.", "..........Rd.", "..........rd.", "..........gg."], dict(r="red3", R="red4", d="red2", g="gold4"))
        for y in (18, 22, 26): p.rect(15, y, 2, 2, "dark1"); p.put(15, y, "dark3")
    else:
        p.ball(16, 24, 9.5, 7, "snow", 2, 5); q = Pic(32, 32); q.ball(16, 16, 7, 6, "snow", 2, 5); over(p, q, 1, .8)
        p.a[:13] = 0; p.oval(16, 13.6, 6, 1.9, "snow4"); p.oval(15.4, 13.2, 4.6, 1.2, "snow5"); p.line(13, 14, 18, 14, "snow3")       # flat on top: a head belongs here
        p.line(23, 16, 28, 19, "wood2"); p.line(27, 18, 29, 17, "wood2"); p.line(27, 19, 28, 22, "wood2")
        for x, y, r in ((4, 27, 2.6), (27, 28, 2)): p.ball(x, y, r, r, "snow", 2, 5)
        p.rect(15, 24, 2, 2, "dark1"); p.put(15, 24, "dark3")
        for x, y in ((11, 19), (20, 21), (12, 27), (19, 28)): p.put(x, y, "snow2"); p.put(x + 1, y, "snow3")
    p.outline(); p.ground_shadow(19, 28.5, 11, 3); return p
add("Happy Snowman", snowman(True), "big", VG, solid=["^^", "##"]); add("Half Snowman", snowman(False), "big", VG, solid=["^^", "##"])

def sleigh():
    p = Pic(80, 48)
    for d, c in ((-3, 1), (0, 3)):  # two gold runners, curled up in front
        pts = [(13, 17), (9, 15), (5, 18), (4, 24), (7, 32), (14, 38), (24, 41), (72, 41), (76, 37)]
        for a, b in zip(pts, pts[1:]):
            p.line(a[0] - d, a[1] + d, b[0] - d, b[1] + d, f"gold{c}", 2)
            if c == 3: p.line(a[0], a[1], b[0], b[1], "gold5")
    for x in (25, 42, 60): p.rect(x, 33, 2, 8, "gold3"); p.rect(x + 2, 33, 1, 8, "gold1")
    q = Pic(80, 48)
    q.poly([(18, 18), (26, 20), (38, 21), (50, 17), (57, 5), (68, 4), (66, 14), (52, 20)], "dark1")           # inside
    q.poly([(52, 18), (57, 6), (67, 5), (65, 15), (60, 20)], lambda x, y: tone("green", 3.8 - (y - 5) * .12 - (x % 4 == 0) * 1.1)); q.rect(40, 17, 16, 4, "green3"); q.rect(40, 17, 16, 1, "green5")
    body = [(16, 11), (13, 14), (12, 19), (15, 27), (21, 33), (30, 35), (60, 35), (67, 31), (71, 22), (74, 8), (72, 4), (68, 5), (66, 13), (60, 19), (48, 22), (34, 22), (25, 19), (21, 13)]
    q.poly(body, lambda x, y: tone("red", 4.6 - (y - 10) * .1 - (x > 62) * .9))
    for a, b in zip(body[9:], body[10:] + body[:1]): q.line(a[0], a[1], b[0], b[1], "gold4"); q.line(a[0], a[1] + 1, b[0], b[1] + 1, "gold2")
    q.line(20, 30, 62, 31, "gold3"); q.line(62, 31, 68, 24, "gold3")
    for x in (30, 48): q.grid(x, 24, ["..g..", ".g.g.", "g.G.g", ".g.g.", "..g.."], dict(g="gold4", G="gold5"))
    q.oval(16, 13, 3, 3, "gold2"); q.oval(15.7, 12.7, 2.2, 2.2, "gold4"); q.outline(); p.stamp(q, 0, 0)
    for x in (27, 45): p.rect(x, 20, 2, 2, "gold4"); p.rect(x, 22, 2, 1, "gold2")
    p.outline(); p.ground_shadow(43, 43, 33, 3.6); return p
add("Red Sleigh", sleigh(), "big", VG, solid=["^^^^^", "#####", "#####"])

def presents():
    p = Pic(48, 32)
    for x, y, w, h, a, b in ((15, 8, 17, 14, "blue", "gold"), (29, 13, 14, 14, "purple", "snow"), (4, 14, 14, 13, "red", "snow"), (17, 19, 13, 10, "green", "red"), (33, 22, 9, 7, "gold", "red")): q = Pic(48, 32); gift(q, x, y, w, h, a, b); q.outline(); p.stamp(q, 0, 0)
    q = Pic(48, 32)                 # a bear looks over the edge
    q.grid(21, 0, ["bb...bb", "bBbbbbd", ".bbbbb.", "b#bbb#d", "bbwwwbd", ".bw#wd.", "..bbb..", "bbBbbdd"], dict(b="wood3", B="wood4", d="wood2", w="bone4", **{"#": "ink"})); q.outline(); p.stamp(q, 0, 1)
    p.outline(); p.ground_shadow(26, 28, 21, 3.4); return p
add("Present Pile", presents(), "big", VG, solid=["^^^", "###"])

def fairy_lights():
    b = Pic(48, 48)
    for x in (6, 39):
        b.tube(x, 10, 4, 35, "wood", 1, 4); b.rect(x - 1, 40, 6, 5, "stone3"); b.rect(x - 1, 40, 6, 1, "stone5"); b.rect(x + 3, 41, 2, 4, "stone1"); b.rect(x - 1, 15, 6, 2, "wood4"); b.rect(x - 1, 17, 6, 1, "wood0"); drape(b, x - 2, x + 6, 6, 4, x, 2, shadow=1)
    mound(b, 0, 16, 46, 3, 2); mound(b, 33, 48, 46, 3, 6)
    S = [(lambda t: 17 + math.sin(t * math.pi) * 8, 5), (lambda t: 24 + math.sin(t * math.pi) * 8, 4)]; out = []
    for k in range(4):
        p = b.copy(); q = Pic(48, 48); spots = []
        for f, n in S:
            for x in range(9, 41): q.put(x, round(f((x - 9) / 31)), "pine1")
        for r, (f, n) in enumerate(S):
            for i in range(n):
                t = (i + .5) / n; x = round(9 + t * 31); y = round(f(t)) + 1; c = BULBS[(i + r * 2) % 5]; on = (i + r + k) % 4 < 2
                q.rect(x - 1, y, 3, 4, c + ("4" if on else "2")); q.put(x, y + 4, c + ("4" if on else "2")); q.put(x - 1, y, "pine2"); q.put(x + 1, y, "pine2"); q.put(x, y, "gold3"); q.put(x - 1, y + 1, c + "5"); q.put(x, y + 2, "snow5" if on else c + "3")
                if on: spots.append((x + .5, y + 3, 5.5, c + "5"))
        p.behind(q); p.outline(); halo(p, spots); p.ground_shadow(11, 45, 8, 2); p.ground_shadow(43, 45, 5, 2); out.append(p)
    return out
add("Fairy Lights", fairy_lights(), "big", VG, fps=3, solid=["^^^", "^^^", "#.#"], light=[(12, 24, 22), (24, 28, 26), (36, 24, 22)])

def cane():
    p = Pic(16, 32); pts = [(5, 28), (5, 9), (5.6, 6), (7.6, 4), (10, 4), (12, 6), (12.4, 9.5)]
    for y in range(32):
        for x in range(16):
            best = 9; s0 = 0; at = 0
            for (a, b), (c, d) in zip(pts, pts[1:]):
                L = math.hypot(c - a, d - b); t = max(0, min(1, ((x + .5 - a) * (c - a) + (y + .5 - b) * (d - b)) / L / L)); e = math.hypot(x + .5 - a - t * (c - a), y + .5 - b - t * (d - b))
                if e < best: best = e; at = s0 + t * L; nx = x + .5 - a - t * (c - a) + (y + .5 - b - t * (d - b)) * .4
                s0 += L
            if best <= 2.3: p.put(x, y, tone("red", 3.6 - nx * .5) if int((at + nx * .9 + 60) // 3) % 2 else tone("snow", 4.8 - nx * .7))
    p.grid(1, 14, ["gg.gg", "GggGd", ".gGd.", "gg.dd", "g...d"], dict(g="green3", G="green4", d="green2")); mound(p, 0, 12, 30, 4, 3); p.outline(); p.ground_shadow(8, 29, 6, 2); return p
add("Candy Cane Post", cane(), "big", VG, foot=1)

def snow_fence():
    p = Pic(32, 32)
    for y in (16, 24): p.rect(0, y, 32, 3, "wood3"); p.rect(0, y, 32, 1, "wood4"); p.rect(0, y + 2, 32, 1, "wood1")
    for i, x in enumerate((1, 9, 17, 25)):
        t = 11 if i % 2 else 8; p.rect(x, t, 6, 30 - t, "brick3"); p.rect(x, t, 1, 30 - t, "brick4"); p.rect(x + 4, t, 2, 30 - t, "brick2"); p.rect(x, 29, 6, 1, "brick1")
        p.rect(x + 2, 20, 2, 2, "brick1") if i % 2 else p.grid(x + 1, 18, ["a.a", "aaa", ".a."], dict(a="brick1"))
        drape(p, x - 1, x + 7, t - 4, 5, i, 2, shadow=1, end=3)
    for x in range(32):             # snow caught on the rail and at the foot
        if x % 8 in (7, 0): p.put(x, 15, "snow5"); p.put(x, 16, "snow3")
        h = 2 + round(1.2 * math.sin(x * math.pi / 8 + 1))
        for j in range(h): p.put(x, 30 - j, "snow5" if j == h - 1 else "snow3")
    p.outline(); q = Pic(32, 32); q.a[29:32, :] = (*SHADOW, 92); p.behind(q); return p
add("Snowy Picket Fence", snow_fence(), "big", VG, solid=["^^", "##"])

def snowy_well():
    W, H = 48, 64; p = Pic(W, H); cx = 23.5
    cyl(p, cx, 42, 57, 17, 17.6, lambda x, y: fieldstones("stone", 3, 6, 2, 4)(x, y), 4)
    p.oval(cx, 42, 18.5, 6, "stone1"); p.oval(cx, 41, 18.5, 6, "snow4"); p.oval(cx, 40.4, 17.6, 5.2, "snow5"); p.oval(cx, 41.4, 13.5, 3.8, "snow1"); p.oval(cx, 42, 12.8, 3.4, "ice1"); p.oval(cx + 1, 43, 10, 2.2, "ice3"); p.line(17, 43, 22, 42, "ice5"); p.line(26, 44, 30, 43, "ice5")
    for x in range(6, 42):
        s = (x + .5 - cx) / 18.5
        if abs(s) < 1:
            y = 41 + 6 * math.sqrt(1 - s * s); n = 1 + int(smooth(x, 2, 4, 3) * 4)
            for j in range(n): p.put(x, int(y) + j, "snow4" if j < n - 1 else "snow2")
    for x in (8, 36): p.rect(x, 20, 4, 24, "wood3"); p.rect(x, 20, 1, 24, "wood4"); p.rect(x + 3, 20, 1, 24, "wood1")
    p.rect(8, 24, 32, 3, "wood3"); p.rect(8, 24, 32, 1, "wood4"); p.rect(8, 26, 32, 1, "wood1"); p.rect(19, 23, 10, 5, "straw3"); p.rect(19, 27, 10, 1, "straw1")
    for x in range(20, 29, 2): p.rect(x, 23, 1, 5, "straw2")
    p.rect(24, 28, 1, 5, "straw4"); q = Pic(W, H); q.poly([(19, 33), (30, 33), (28, 41), (21, 41)], lambda x, y: tone("wood", 4.2 - (x - 19) / 4)); q.rect(20, 36, 9, 1, "iron3"); q.rect(19, 32, 11, 2, "snow5"); q.outline(); p.stamp(q, 0, 0); icicles(p, 20, 30, 41, 3, .9, 2)
    icicles(p, 13, 35, 27, 5, .5, 3)
    snow_gable(p, cx, 2, 9, 21, lambda u: u * .62, 6, "wood", .6, lip=3, lump=3, ice=.5, long=4)
    mound(p, 2, 16, 60, 4, 2); mound(p, 30, 46, 60, 3, 5); p.outline(); p.ground_shadow(27, 58, 19, 4); return p
add("Snowy Well", snowy_well(), "big", VG, solid=["^^^", "^^^", "###", "###"])

def winter_stall():
    W, H = 64, 64; p = Pic(W, H); cx = 32
    p.rect(7, 24, 50, 24, "wood1"); fill(p, 9, 26, 46, 20, planks("dark", 5, 40, 3, lo=1, hi=2.2))
    for x in (6, 54): p.rect(x, 22, 4, 37, "wood3"); p.rect(x, 22, 1, 37, "wood4"); p.rect(x + 3, 22, 1, 37, "wood1")
    for x, r in ((17, 5), (47, 5)): wreath(p, x, 33, r)
    p.rect(26, 29, 13, 9, "wood3"); p.rect(26, 38, 13, 1, "wood0")      # a shelf with gingerbread men
    for x in (27, 33): p.grid(x, 30, [".aa.", "aaaa", ".aa.", "aaaa", ".aa.", "a..a"], dict(a="dirt4")); p.put(x + 1, 32, "red3"); p.put(x + 1, 34, "snow5")
    # counter
    p.rect(4, 44, 56, 4, "wood4"); p.rect(4, 44, 56, 1, "wood5"); fill(p, 5, 48, 54, 11, planks("roofgreen", 6, 40, 6, lo=1.6, hi=2.6)); p.rect(5, 48, 54, 1, "roofgreen0"); p.rect(5, 58, 54, 1, "roofgreen0")
    for x in range(5, 59):          # snow white cloth with points
        for j in range(5 - abs((x - 5) % 9 - 4)): p.put(x, 48 + j, "red3" if j == 4 - abs((x - 5) % 9 - 4) else "snow4")
    for x, w in ((8, 15), (41, 15)): p.rect(x, 41, w, 5, "iron3"); p.rect(x, 41, w, 1, "iron5"); p.rect(x, 45, w, 1, "iron1")
    for x in (9, 14, 19): p.oval(x + 1.5, 42.5, 2.2, 1.9, "dirt2"); p.oval(x + 1.5, 42, 2, 1.6, "dirt4"); p.put(x + 1, 41, "red3"); p.put(x + 2, 42, "dirt1")
    for x, c in ((42, "pink"), (47, "green"), (52, "gold")): p.oval(x + 1, 41, 2, 2.6, c + "3"); p.oval(x + 1, 40, 1.8, 1.4, "snow5"); p.put(x + 1, 38, "red3")
    q = Pic(W, H); q.rect(27, 39, 10, 8, "copper3"); q.rect(27, 39, 2, 8, "copper4"); q.rect(34, 39, 3, 8, "copper1"); q.rect(26, 38, 12, 2, "copper4"); q.rect(28, 38, 8, 1, "red2"); q.outline(); p.stamp(q, 0, 0)
    for x, y in ((30, 34), (32, 31), (31, 28)): p.put(x, y, "snow4"); p.put(x + 1, y - 1, "snow3")
    pr = lambda u: u * .5
    f = face(p, cx, 14, 25, pr, 27, planks("wood", 5, 30, 8)); f()
    p.oval(32, 22, 4.5, 4, "gold1"); p.grid(29, 19, ["hh.hh", "hhhhh", "hhhhh", ".hhh.", "..h.."], dict(h="red4"))
    snow_gable(p, cx, 3, 10, 30, pr, 4, "roofred", .6, lip=4, lump=5, ice=.4, long=5)
    for i, x in enumerate(range(11, 56, 6)): c = BULBS[i % 5]; y = 28 + round(2 * math.sin(i * 1.5)); p.rect(x, y, 2, 3, c + "4"); p.put(x, y, "snow5")
    mound(p, 1, 15, 61, 4, 2); mound(p, 50, 63, 61, 4, 5); p.outline(); p.poly_shadow([(59, 44), (63, 48), (63, 62), (6, 62), (6, 58), (59, 58)]); return p
add("Snowy Market Stall", winter_stall(), "big", VG, solid=["^^^^", "^^^^", "####", "####"], light=[(32, 32, 34)])

def fishing_hole():
    p = Pic(32, 32)
    p.oval(13, 23, 12, 7, "snow3"); p.oval(12.6, 22.4, 11.6, 6.4, "snow5"); p.oval(13, 23, 9, 4.8, "ice2"); p.oval(13, 23.7, 8.4, 4.1, "water0"); p.oval(13, 24.6, 7, 2.8, "water1"); p.line(8, 25, 11, 25, "water4"); p.line(15, 26, 18, 26, "water3"); p.put(17, 23, "water4")
    for x, y in ((4, 26), (22, 20), (20, 27), (7, 18)): p.oval(x, y, 2, 1.6, "ice4"); p.put(x - 1, y - 1, "ice5")
    p.line(13, 8, 13, 23, "snow4"); p.rect(12, 22, 3, 2, "red3"); p.put(12, 22, "red5"); p.rect(12, 24, 3, 1, "snow5")      # line and float
    p.line(28, 19, 13, 7, "wood3", 2); p.line(28, 18, 14, 7, "wood5"); p.rect(26, 17, 3, 3, "red2")
    p.rect(23, 18, 8, 2, "wood4"); p.rect(23, 20, 8, 1, "wood1"); p.rect(24, 21, 1, 7, "wood3"); p.rect(29, 21, 1, 7, "wood1"); p.rect(26, 21, 2, 5, "wood2")
    p.outline(); p.ground_shadow(26, 27.5, 6, 2); return p
add("Ice Fishing Hole", fishing_hole(), "big", VG, solid=["^^", "##"])

def bonfire(k):
    p = Pic(32, 32)
    p.oval(16, 25, 14, 6, "snow2"); p.oval(16, 24.8, 13, 5.2, "dirt1"); p.oval(16, 25, 10, 4, "dirt0")
    for a, b, c, d in ((5, 25, 22, 20), (27, 25, 10, 20), (9, 28, 18, 22), (23, 28, 14, 22)): p.line(a, b, c, d, "wood1", 4); p.line(a, b - 0, c, d, "wood3", 2); p.oval(a + .5, b + 1.2, 1.8, 1.8, "wood4"); p.put(a, b + 1, "wood2")
    fl = Pic(32, 32)
    for x in range(6, 27):
        s = (x + .5 - 16) / 10; h = 21 * (1 - abs(s) ** 1.5) * (.68 + .32 * math.sin(x * 1.15 + k * math.pi / 2 + (x > 16) * 1.3)) * (.82 + .3 * noise(x // 2, k, 3))
        for y in range(round(25 - h), 26):
            t = (25 - y) / max(1, h); v = 5.9 - t * 2.2 - abs(s) * 2.7
            fl.put(x, y, tone("lava", max(2, v)))
    fl.outline("lava1"); p.stamp(fl, 0, 0)
    for x, y in (((9, 6), (22, 3)), ((10, 3), (24, 8)), ((8, 9), (21, 1)), ((11, 1), (23, 5)))[k]: p.put(x, y, "lava4"); p.put(x, y + 1, "lava3")
    for i, x in enumerate((2, 7, 12, 18, 23, 27)): y = 26 + (i in (1, 4)) + (i in (2, 3)) * 2; p.oval(x + 1.5, y + 1, 2.6, 2.2, tone("stone", 2)); p.oval(x + 1.2, y + .4, 2, 1.5, "stone4" if i < 3 else "stone3"); p.put(x, y - 1, "snow5"); p.put(x + 1, y - 1, "snow4")
    p.outline(); halo(p, [(16, 15, (14, 15, 14.4, 15.4)[k], "lava5")]); return p
add("Bonfire", [bonfire(k) for k in range(4)], "big", VG, fps=7, solid=["^^", "##"], light=[(16, 18, 48)])

def bell_arch():
    W, H = 64, 64; p = Pic(W, H)
    for x in (4, 52):
        fill(p, x, 26, 8, 33, bricks("warmstone", None, 8, 5, x, lo=2.4, hi=3.8)); p.rect(x + 6, 26, 2, 33, "warmstone1"); p.rect(x - 1, 54, 10, 6, "warmstone3"); p.rect(x - 1, 54, 10, 1, "warmstone5"); p.rect(x + 7, 55, 2, 5, "warmstone1")
    q = Pic(W, H)                   # the bow of pine twigs
    for y in range(64):
        for x in range(64):
            dx, dy = (x + .5 - 32) / 25.5, (y + .5 - 31) / 23; d = math.hypot(dx, dy) if y < 31 else abs(dx)
            e = (noise(x // 2, y // 2, 4) - .5) * .12
            if .76 + e < d < 1.12 + e and y < 35 + noise(x // 2, 2, 2) * 5: q.put(x, y, tone("pine", 2.9 - dx * .6 - (d - .95) * -4 - (d < .84) * 1.6 + (noise(x, (x + y) // 2, 5) - .5) * 1.8))
    over(p, q, 2)
    for i in range(13):             # snow lies on the upper side, lights and berries all along
        a = math.pi + i / 12 * math.pi; x, y = 32 + math.cos(a) * 24, 31 + math.sin(a) * 21.5; c = BULBS[i % 5]
        if i % 2: p.oval(x, y, 1.9, 1.9, c + "2"); p.oval(x - .2, y - .2, 1.5, 1.5, c + "4"); p.put(x - 1, y - 1, "snow5")
        else: p.rect(int(x) - 1, int(y), 2, 2, "red3"); p.put(int(x) - 1, int(y), "red5")
    drape(p, 11, 53, lambda x: 31 - 25.5 * math.sqrt(max(0, 1 - ((x + .5 - 32) / 28) ** 2)) - 1, 3, 4, 3, shadow=1)
    b = Pic(W, H)                   # the bell
    b.rect(31, 11, 2, 5, "gold1")
    for y in range(15, 32):
        t = (y - 15) / 16; w = 3 + 3.6 * min(1, t * 2.4) ** .6 + max(0, t - .62) * 8.5
        for x in range(math.floor(32 - w), math.ceil(32 + w)):
            s = (x + .5 - 32) / w
            if abs(s) <= 1: b.put(x, y, tone("gold", 4.6 - abs(s + .35) * 2.6 - (y in (27,)) * 1.2 + (y == 28) * .8))
    b.oval(32, 33, 2.4, 2, "gold2"); b.put(31, 32, "gold4"); b.outline(); p.stamp(b, 0, 0); bow(p, 32, 13)
    for x0, x1, s in ((0, 16, 2), (48, 64, 5)): mound(p, x0, x1, 61, 4, s)
    p.outline(); p.ground_shadow(11, 60, 9, 3); p.ground_shadow(58, 60, 6, 3); return p
add("Bell Arch", bell_arch(), "big", VG, solid=["^^^^", "^^^^", "#^^#", "#..#"], light=[(32, 20, 30)])

# ---------------------------------------------------------------------------
# Nature
# ---------------------------------------------------------------------------
NG = "Winter nature"
def snow_tops(p, th=2, dens=.85, seed=1, test=None):
    """Snow lies on everything that has nothing above it."""
    a = p.a[:, :, 3] == 255; todo = [(x, y) for y in range(1, p.h) for x in range(p.w) if a[y, x] and not a[y - 1, x] and noise(x // 3, y // 5, seed) < dens and (test is None or test(x, y))]
    for x, y in todo:
        n = th + (noise(x // 2, y // 3, seed + 1) > .5)
        for j in range(n): p.put(x, y - 1 + j, "snow5" if j < n - 1 else "snow3")

def blob(p, cx, cy, rx, ry, seed=1, dim=0):
    """A cushion of snow with a lumpy edge, blue below."""
    for y in range(int(cy - ry) - 2, int(cy + ry) + 3):
        for x in range(int(cx - rx) - 2, int(cx + rx) + 3):
            nx, ny = (x + .5 - cx) / rx, (y + .5 - cy) / ry; d = math.hypot(nx, ny) + (noise(int(math.atan2(ny, nx) * rx / 2.4), 3, seed) - .5) * .28
            if d <= 1: p.put(x, y, tone("snow", 4.9 - dim - nx * .7 - ny * 1.5 + (noise(x // 2, y // 2, seed) - .5) * .5))

def pine_tall():
    p = Pic(64, 80)
    limb(p, [(31, 75, 7), (32, 50, 5), (33, 20, 3)], "wood", 1, 3)
    for dx in (-6, 6): limb(p, [(31 + dx * .4, 72, 3), (31 + dx, 76, 1)], "wood", 1, 3)
    # few, long, heavy branches, every one with its own cushion of snow
    B = [(60, 8, 66), (58, 56, 67), (56, 20, 70), (57, 44, 71), (46, 10, 53), (45, 54, 55), (44, 22, 58), (45, 42, 59), (33, 15, 41), (33, 50, 42), (32, 26, 46), (33, 40, 46), (21, 21, 29), (20, 45, 30), (20, 33, 33), (9, 27, 18), (9, 40, 19)]
    for k, (y0, x1, y1) in enumerate(B):
        q = Pic(64, 80); x0 = 32 + (x1 - 32) * .12
        bough(q, x0, y0, x1, y1, 6.2 - (k > 11) * 1.4, -.2, k * 5, (x1 > 40) * .8)
        blob(q, x0 + (x1 - x0) * .56, y0 + (y1 - y0) * .5 - 2, max(4, abs(x1 - x0) * .42), 3.4 - (k > 11) * .6, k, (x1 > 40) * .5); over(p, q, 3)
    q = Pic(64, 80); bough(q, 33, 4, 33, 14, 3.4, -.2, 3); blob(q, 33, 6, 2.8, 4, 4); p.stamp(q, 0, 0)
    mound(p, 18, 34, 78, 3, 2); p.outline(); p.ground_shadow(36, 75, 22, 4.5); return p
add("Snowy Pine Tall", pine_tall(), "big", NG, solid=["^^^^"] * 4 + [".##."])

def pine_small():
    p = Pic(32, 48); p.rect(13, 38, 5, 7, "wood2"); p.rect(13, 38, 1, 7, "wood3"); p.rect(17, 38, 1, 7, "wood1")
    for k, (x0, y0, x1, y1) in enumerate(((13, 28, 5, 37), (18, 28, 26, 37), (15, 28, 15, 40), (13, 17, 7, 27), (18, 17, 24, 28), (15, 18, 16, 30), (15, 9, 12, 18), (17, 9, 20, 19))): q = Pic(32, 48); bough(q, x0, y0, x1, y1, 4.6, -.2, k * 3 + 1, (x1 > 17) * .7); over(p, q, 1)
    drape(p, 2, 15, lambda x: 33 - x * .5, 4, 2, 3, shadow=2); drape(p, 17, 30, lambda x: 25 + (x - 17) * .5, 4, 7, 3, shadow=2, dim=22)
    drape(p, 5, 27, lambda x: 17 + abs(x - 15.5) * .62, 4, 4, 4, shadow=2, dim=19)
    q = Pic(32, 48)                 # a hat of snow, its tip hangs over
    for t in range(40): u = t / 39; q.oval(16 + 6 * max(0, .4 - u) * 2.2, 5 + abs(u - .16) * 13, 1.5 + u * 4.6, 1.6 + u * 1.2, lambda x, y: tone("snow", 5.1 - max(0, x - 16) * .4 - max(0, y - 14)))
    over(p, q, 3)
    mound(p, 5, 27, 46, 4, 4); p.outline(); p.ground_shadow(19, 44, 11, 3); return p
add("Snowy Pine Small", pine_small(), "big", NG, foot=1)

def snowy_oak():
    p = Pic(64, 64)
    R = "dark"
    limb(p, [(31, 59, 13), (31, 50, 8), (32, 40, 7)], R, 1, 4, 3)
    for dx, dy in ((-11, 1), (10, 1), (3, 3)): limb(p, [(31 + dx * .3, 55, 4), (31 + dx, 59 + dy, 1)], R, 1, 3)
    for a in ([(30, 46, 5), (20, 37, 4), (12, 33, 3), (4, 26, 1.5)], [(20, 38, 3), (17, 27, 2.4), (10, 18, 1.4)], [(12, 33, 2), (6, 35, 1.2)], [(33, 45, 5), (44, 37, 4), (52, 34, 2.6), (60, 28, 1.4)], [(44, 37, 3), (48, 26, 2.4), (56, 17, 1.3)], [(32, 42, 5), (31, 28, 3.6), (27, 16, 2.4), (21, 7, 1.2)], [(31, 28, 3), (38, 19, 2.2), (41, 8, 1.2)], [(27, 16, 2), (31, 8, 1.2)], [(48, 26, 2), (46, 15, 1.2)], [(17, 27, 2), (21, 20, 1.2)], [(52, 34, 2), (57, 37, 1.2)]): limb(p, a, R, 1, 4, 5)
    p.oval(33, 50, 2.2, 2.8, "dark0"); p.put(32, 48, "dark4")
    snow_tops(p, 2, .95, 4, lambda x, y: y < 54)
    for x, y, rx, ry, s in ((31, 40, 6, 2.6, 2), (18, 36, 5, 2.4, 5), (46, 35, 5, 2.4, 8), (29, 25, 4, 2, 3), (48, 25, 3.4, 2, 6)): blob(p, x, y, rx, ry, s)
    mound(p, 17, 29, 62, 3, 2); p.outline(); p.ground_shadow(36, 59, 18, 4); return p
add("Snowy Oak", snowy_oak(), "big", NG, solid=["^^^^"] * 3 + [".##."])

def frosted_birch():
    p = Pic(48, 80); W = 5
    limb(p, [(23, 75, 7), (22, 62, W), (24, 42, 4.4), (23, 24, 3.2), (25, 10, 2)], "snow", 1, 4, grain=.4)
    for x, y, n in ((21, 70, 3), (22, 64, 3), (20, 58, 2), (23, 53, 3), (21, 48, 2), (24, 43, 3), (22, 37, 2), (23, 31, 2)): p.rect(x, y, n, 1, "dark1"); p.put(x + (n if y % 2 else -1), y + (1 if y % 2 else 0), "dark3")
    # twigs hang like frozen fountains
    for k, (y0, dx, up, drop) in enumerate(((46, -17, 8, 20), (44, 18, 9, 22), (34, -14, 9, 24), (32, 15, 10, 23), (22, -10, 8, 22), (20, 12, 9, 22), (12, -6, 6, 16), (11, 8, 6, 18), (9, -2, 3, 10), (9, 3, 3, 12))):
        q = Pic(48, 80)
        for i in range(5):          # strands, the outer ones longest
            f = (i + 1) / 5
            for t in range(int(10 + (up + drop) * f)):
                u = t / (10 + (up + drop) * f); xx = 24 + dx * f * math.sin(min(1, u * 1.7) * math.pi / 2); yy = y0 - up * f * math.sin(min(1, u * 1.9) * math.pi) + max(0, u - .4) ** 1.2 * drop * f * 1.7
                v = 5 - u * 1.7 - (dx > 0) * .6 + (noise(t // 2, i, k) - .5) * 1.4
                q.put(xx, yy, tone("ice", v)); q.put(xx + 1, yy, tone("ice", v - 1.2))
                if (t + i) % 3 == 0 and u > .3: q.put(xx - 1, yy, tone("ice", v + .6)); q.put(xx + 2, yy + 1, tone("ice", v - 1.6))
        over(p, q, 1, .85)
    blob(p, 25, 5.6, 2.6, 3.6, 3); mound(p, 12, 34, 78, 3, 3); p.outline(); p.ground_shadow(27, 75, 14, 4); return p
add("Frosted Birch", frosted_birch(), "big", NG, solid=["^^^"] * 4 + [".#."])

def snowy_bush():
    p = Pic(32, 32); crown(p, [(9, 22, 7, 6.4), (23, 22, 7, 6.6), (16, 20, 9, 9)], "pine", 5, ROUND, .5, 4)
    for x, y, rx, ry, s in ((16, 12.6, 7.4, 3.8, 2), (7, 18.4, 5, 2.8, 4), (24.6, 18, 5, 2.8, 6), (15, 20.6, 4, 2, 8)): q = Pic(32, 32); blob(q, x, y, rx, ry, s); over(p, q, 2)
    for x, y in ((10, 25), (21, 24), (27, 23), (5, 24), (16, 27)): p.rect(x, y, 2, 2, "red3"); p.put(x, y, "red5")
    p.outline(); p.ground_shadow(18, 28, 13, 3); return p
add("Snowy Bush", snowy_bush(), "big", NG, solid=["^^", "##"])

def snowy_boulder():
    p = Pic(32, 32)
    p.poly([(3, 27), (2, 20), (6, 11), (13, 7), (21, 8), (28, 14), (30, 22), (27, 28), (12, 30)], lambda x, y: tone("slate", 4 - (x > 13 + (y - 7) * .3) * 1.2 - (y > 23) * 1 - (x > 24) * .8 + (noise(x // 3, y // 2, 4) - .5)))
    p.line(13, 12, 17, 22, "slate1"); p.line(17, 22, 14, 29, "slate1"); p.line(18, 22, 25, 25, "slate1"); p.line(14, 12, 18, 21, "slate4")
    q = Pic(32, 32); q.poly([(3, 17), (6, 10), (13, 5), (21, 6), (28, 12), (30, 18), (26, 17), (24, 20), (20, 15), (16, 16), (13, 20), (9, 16), (6, 19)], lambda x, y: tone("snow", 5.3 - (x - 8) * .05 - max(0, y - 9) * .12)); over(p, q, 2)
    icicles(p, 5, 28, 18, 5, .45, 4); p.outline(); p.ground_shadow(18, 28, 14, 3); return p
add("Snowy Boulder", snowy_boulder(), "big", NG, solid=["##", "##"])

def snowy_stump():
    p = Pic(32, 32); p.tube(8, 15, 16, 12, "wood", 1, 4, 2)
    for x in (10, 14, 19, 22): p.line(x, 18, x, 26, "wood1")
    for dx, dy in ((-9, 1), (9, 0), (-2, 3)): limb(p, [(16 + dx * .5, 24, 4), (16 + dx * 1.2, 27 + dy, 1.4)], "wood", 1, 3)
    p.oval(16, 16, 8.4, 4, "wood1"); p.oval(16, 15.6, 7.6, 3.4, "wood5"); p.oval(17, 16, 4, 1.8, "wood4"); p.oval(17, 16, 2, .9, "wood5")
    q = Pic(32, 32); blob(q, 14.6, 13.6, 7.2, 3.6, 3); over(p, q, 2); 
    p.grid(16, 3, ["...bbb..", "..bbbbb.", "yy#bbbbb", "..rrbbbb", "..rrrbb.", "...rrb..", "...y.y.."], {"b": "oldwood2", "r": "red3", "y": "gold3", "#": "ink"})      # a robin
    for x, y in ((25, 24), (27, 23)): p.rect(x, y, 1, 3, "bone4"); p.rect(x - 1, y - 1, 3, 1, "red3")
    mound(p, 3, 14, 30, 3, 2); p.outline(); p.ground_shadow(19, 28, 12, 3); return p
add("Snowy Stump", snowy_stump(), "big", NG, solid=["^^", "##"])

def icicle_rocks():
    p = Pic(32, 32)                 # a ledge of dark rock with a curtain of ice below
    p.poly([(4, 29), (3, 12), (8, 6), (20, 4), (28, 9), (29, 29)], lambda x, y: tone("cave", 2.8 - (x > 18) * .8 - (y > 14) * .9 + (noise(x // 3, y // 3, 3) - .5)))
    for i, x in enumerate(range(5, 28, 3)):
        L = (9, 14, 7, 12, 16, 8, 11, 6)[i]
        for j in range(L):
            w = 3 if j < L * .4 else 2 if j < L * .8 else 1
            for m in range(w): p.put(x + m, 13 + j, "ice5" if m == 0 else "ice4" if m == 1 and j < L * .5 else "ice3" if m < 2 else "ice2")
    for x, w, h in ((8, 4, 5), (14, 5, 7), (22, 5, 5)): shard(p, x, 30, w, h, 0, "ice")
    drape(p, 2, 30, lambda x: 10 - math.sin(max(0, min(1, (x - 3) / 26)) * math.pi) * 6, 5, 4, 4, shadow=2)
    p.outline(); p.ground_shadow(18, 29, 14, 2.6); return p
add("Icicle Rocks", icicle_rocks(), "big", NG, solid=["^^", "##"])

def ice_crystals():
    p = Pic(32, 48)
    for x, y, w, h, l, r in ((10, 41, 8, 24, -5, "ice"), (22, 41, 8, 27, 5, "ice"), (16, 43, 11, 39, 0, "crystal"), (6, 44, 6, 13, -2, "crystal"), (26, 44, 7, 15, 2, "crystal"), (13, 45, 6, 11, -1, "ice"), (20, 45, 5, 8, 1, "ice")): shard(p, x, y, w, h, l, r, .2)
    mound(p, 1, 15, 46, 3, 2); mound(p, 17, 31, 46, 3, 5); spark(p, 14, 14, 2); spark(p, 25, 22, 1); p.outline(); p.ground_shadow(18, 44, 13, 3); return p
add("Big Ice Crystals", ice_crystals(), "big", NG, foot=1, light=[(16, 24, 30)])

def candy_tree():
    p = Pic(64, 64)
    for y in range(26, 61):         # a thick twisted candy trunk
        w = 3.6 + max(0, y - 52) ** 1.4 * .28; c = 31.5 + math.sin(y * .12) * 1.2
        for x in range(round(c - w), round(c + w)):
            s = (x + .5 - c) / w; k = int((y - s * 3.5 + 60) // 4) % 3
            p.put(x, y, tone(("snow", "pink", "teal")[k], (4.9, 3.7, 3.7)[k] - max(0, s) * 1.8))
    for a, b, c, d in ((30, 40, 13, 30), (34, 38, 50, 32), (31, 28, 24, 14), (33, 28, 42, 13)):
        p.line(a, b, c, d, "snow4", 2); p.line(a + 1, b + 1, c + 1, d + 1, "snow2")
    for x, y, r, a, b in ((47, 14, 8.4, "teal", "snow"), (19, 14, 8, "gold", "snow"), (9, 30, 7.4, "purple", "pink"), (54, 32, 7.8, "red", "snow"), (33, 10, 9, "pink", "snow"), (40, 28, 5.6, "gold", "red"), (23, 31, 5.6, "green", "snow")): q = Pic(64, 64); lolly(q, x, y, r, a, b); over(p, q, 2)
    for x, y, r, c in ((21, 61, 3, "gold"), (43, 61, 3.4, "purple")): q = Pic(64, 64); gumdrop(q, x, y, r, c); q.outline(); p.stamp(q, 0, 0)
    p.outline(); p.ground_shadow(36, 60, 18, 3.6); return p
add("Candy Tree", candy_tree(), "big", NG, solid=["^^^^"] * 3 + [".##."])

def gumdrop_bush():
    p = Pic(32, 32)
    for x, y, r, c in ((10, 21, 6, "purple"), (21, 20, 6.4, "teal"), (15.5, 15, 5, "pink"), (6, 28, 5, "gold"), (25.5, 28, 5, "red"), (15.5, 29, 6.4, "green")): q = Pic(32, 32); gumdrop(q, x, y, r, c); over(p, q, 1)
    p.outline(); p.ground_shadow(18, 28, 13, 2.8); return p
add("Gumdrop Bush", gumdrop_bush(), "big", NG, solid=["^^", "##"])

def frosted_mushroom():
    p = Pic(64, 64)                 # three caps on one bent stem, like a cake with floors
    limb(p, [(31, 60, 12), (29, 48, 8), (34, 32, 7), (31, 16, 5)], "bone", 1, 4, 2, .5)
    limb(p, [(33, 46, 4), (46, 44, 3)], "bone", 1, 3)
    for cx, cy, rx, ry, ramp, s in ((50, 43, 10, 8, "pink", 8), (30, 40, 22, 12, "teal", 3), (34, 25, 17, 11, "teal", 5), (30, 13, 11, 10, "pink", 7)):
        q = Pic(64, 64)
        for y in range(int(cy - ry), int(cy + ry * .4) + 1):
            for x in range(int(cx - rx), int(cx + rx) + 1):
                nx = (x + .5 - cx) / rx; ny = (y + .5 - cy) / ry
                if abs(nx) >= 1: continue
                rim = .34 * math.sqrt(1 - nx * nx)
                if nx * nx + ny * ny <= 1 and ny < 0 or 0 <= ny < rim:
                    if ny >= rim - .14: c = tone("bone", 2.6 - nx - (x % 3 == 0))
                    else:
                        drip = -.42 + (smooth(x, 0, s, 3.4) - .3) * .9      # frosting runs down from the top
                        c = tone("snow", 5.2 - max(0, nx) * 1.6 - (ny > drip - .14) * 1.5) if ny < drip else tone(ramp, 3.9 - nx * 1.2 - ny * 1.4)
                        if ny < drip - .1 and noise(x, y, s) < .07: c = rgb(BULBS[(x + y) % 5] + "3")
                    q.put(x, y, c)
        over(p, q, 4)
    for x, y in ((12, 59), (46, 60)): p.rect(x, y - 2, 2, 3, "bone4"); p.oval(x + 1, y - 4, 3.6, 2.4, "pink3"); p.rect(x - 1, y - 6, 3, 2, "snow5")
    p.outline(); p.ground_shadow(35, 60, 17, 3.4); return p
add("Frosted Mushroom Tree", frosted_mushroom(), "big", NG, solid=["^^^^"] * 3 + [".##."])

def tiny(rows, leg, sh=None):
    p = Pic(16, 16); p.grid(0, 0, rows, leg); p.outline()
    if sh: p.ground_shadow(*sh)
    return p
SN = dict(w="snow5", v="snow4", s="snow3", d="snow2", e="snow1")
p = Pic(16, 16)
for a in ((5, 11, 4, 3, 2), (11, 11.4, 3.8, 2.8, 5), (8.4, 7.6, 4.6, 4.2, 3)): blob(p, *a)
for x, y in ((4, 12), (9, 12), (12, 13), (10, 8), (7, 13)): p.put(x, y, "snow2"); p.put(x + 1, y, "snow2")
p.outline(); p.ground_shadow(9.4, 13.4, 6.4, 2); add("Snow Pile", p, "big", NG, solid=["#"])
add("Holly Bush", tiny(["................", "......ww........", "....wwwwvg......", "...gvwwvgGgb....", "..gGGgvgGggbb...", ".ggbGgggrrGgb...", ".gGgbgrRrrgGbb..", ".bgGgGrrrgbgGb..", ".gbrrggrgGGgbb..", ".GgrRrbgGggrrb..", ".ggGrrgbggrRrb..", "..bgGggGgbgrbb..", "..bbggbgGggbb...", "...bbbbbbbbb....", "................", "................"], dict(SN, G="leaf4", g="leaf3", b="leaf1", r="red3", R="red5")), "big", NG, solid=["#"])
PIECES[-1]["frames"][0].ground_shadow(9, 13.4, 6.4, 2)

def deco(name, rows, leg, outline=False, shadow=None):
    p = Pic(16, 16); p.grid(0, 0, rows, leg)
    if outline: p.outline()
    if shadow: p.ground_shadow(*shadow)
    add(name, p, "deco", NG)
deco("Snow Tufts", ["................", "...g.......g....", "g..g.g...g.g..g.", ".g.Gg.....gG.g..", ".gGgGw....gGwg..", "..wwwwd..dwwwwd.", "..ddddd...dddd..", "................", "......g.........", "...g..g.g.......", "....g.Gg...g....", "....gGgGg.gG....", "...wwwwwwwwwwd..", "...dwwwwwwwddd..", ".....dddddd.....", "................"], dict(SN, g="oldwood3", G="straw3"))
deco("Snowdrops", ["................", "....ggg.........", "...g..eg........", "..eee..g..ggg...", ".ewwwe.g.g..eg..", ".ewvwe.gGg.eee..", ".ewewe.gG.ewwwe.", "..e.e..gG.ewvwe.", ".......gG.ewewe.", ".G..G..gG..e.e..", "..G.GG.gG.G.....", "..GG.G.GG.G.G...", "...GGGGGGGGG....", "..ssGGGGGGGsss..", "...dddddddddd...", "................"], dict(SN, g="leaf3", G="leaf2"))
deco("Footprints", ["................", "..........ee....", ".........eeee...", ".........edde...", "..........dd....", "..........ee....", "...ee...........", "..eeee..........", "..edde..........", "...dd.....ee....", "...ee....eeee...", ".........edde...", "..........dd....", "...ee.....ee....", "..eeee..........", "..edde.........."], SN)
deco("Winter Berries", ["................", "..rR.......rR...", "..rr..rR...rr...", "...b..rr...b.rR.", "....b..b..b..rr.", "rR...b.b.b..b...", "rr.bb.bbb..b....", "..b..bbb.bb..rR.", ".....bbbb....rr.", "......bb...bb...", "......bbbbb.....", "....wwbbww......", "...wwwwwwwwd....", "....ddddddd.....", "................", "................"], dict(SN, r="red2", R="red4", b="wood2"), True)
deco("Sugar Crystals", ["................", "....w...........", "...wpP......c...", "...pPP.....wcC..", "...pPk.....cCC..", "....kk.....cCk..", "................", ".......w........", "......wwv.......", ".....wwvvs......", "..w...vss....w..", ".wpP...s....wyY.", ".pPP........yYY.", "..Pk.........Yk.", "................", "................"], dict(SN, p="pink4", P="pink3", k="purple2", c="ice4", C="water3", y="gold4", Y="gold3"), True)

# ---------------------------------------------------------------------------
# Ground
# ---------------------------------------------------------------------------
GG = "Winter ground"
class Wrap(Pic):
    """A floor: what leaves on one side comes back on the other."""
    def put(self, x, y, c, alpha=255): Pic.put(self, int(math.floor(x)) % self.w, int(math.floor(y)) % self.h, c, alpha)
def floor_of(w, h, f):
    p = Wrap(w, h)
    for y in range(h):
        for x in range(w): p.put(x, y, f(x, y))
    return p
def fresh_snow():
    p = floor_of(16, 16, lambda x, y: "snow4")
    for y, x0, n in ((1, 3, 4), (2, 5, 3), (4, 12, 3), (7, 1, 3), (8, 2, 5), (10, 10, 4), (13, 5, 3), (14, 14, 3)): p.rect(x0, y, n, 1, "snow5")
    for y, x0, n in ((3, 7, 2), (9, 5, 2), (11, 12, 3), (15, 1, 1)): p.rect(x0, y, n, 1, "snow3")
    return p
add("Fresh Snow", fresh_snow(), "ground", GG, blend=8)
p = fresh_snow()
for x, y, s in ((5, 7, 1), (12, 3, 0), (10, 13, 0), (2, 12, 0)):
    p.put(x, y, "ice3" if s else "ice4");
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) if s else (): p.put(x + dx, y + dy, "ice4")
add("Snow Sparkle", p, "ground", GG, blend=8, variant=True)
def trodden():
    p = floor_of(16, 16, lambda x, y: "snow2")
    for x, y, rx, ry in ((3, 4, 3, 1.6), (11, 9, 3.4, 1.8), (5, 13, 2.2, 1.2)): p.oval(x, y, rx, ry, "snow3")
    for x, y, n in ((11, 2, 3), (10, 3, 5), (2, 8, 3), (2, 9, 2), (9, 14, 3), (14, 12, 3), (6, 6, 2)): p.rect(x, y, n, 1, "snow1")
    for x, y, n in ((11, 4, 3), (2, 10, 2), (10, 15, 2)): p.rect(x, y, n, 1, "snow3")
    return p
add("Trodden Snow", trodden(), "ground", GG, blend=7)
def frozen_lake():
    p = floor_of(32, 32, lambda x, y: "ice3")
    for x, y, rx, ry in ((7, 22, 8, 5), (12, 24, 7, 4), (24, 9, 7, 4), (20, 7, 6, 3)): p.oval(x, y, rx, ry, "water4")       # deep places shine through
    for x, y, n in ((3, 10, 7), (5, 10, 4), (17, 29, 9), (19, 30, 7), (27, 21, 5), (12, 3, 4)):
        for i in range(n): p.put(x + i, y - i, "ice4"); p.put(x + i + 1, y - i, "ice4")
    for a in ((10, 14, 15, 16), (15, 16, 18, 21), (18, 21, 24, 23), (15, 16, 21, 14), (18, 21, 17, 26), (2, 29, 6, 31), (28, 3, 31, 6)): p.line(a[0], a[1] + 1, a[2], a[3] + 1, "ice2"); p.line(*a, "ice5")
    for x, y in ((5, 22), (26, 10), (9, 25), (29, 27)): p.oval(x, y, 1.4, 1.2, "ice5"); p.put(x, y, "ice3")
    return p
add("Frozen Lake", frozen_lake(), "ground", GG, blend=2)
def snowy_cobbles():
    p = floor_of(16, 16, lambda x, y: "snow3")
    for x, y, rx, ry, v in ((3, 3, 3.1, 2.5, 3), (10.4, 2.6, 3.4, 2.3, 2), (7, 8, 3.3, 2.4, 3), (14.2, 7.6, 3.1, 2.4, 3), (2.6, 12.6, 3, 2.3, 2), (10.6, 13, 3.5, 2.4, 3)):
        p.oval(x, y + .5, rx, ry, "stone1"); p.oval(x, y, rx, ry - .2, f"stone{v}"); p.oval(x - .5, y - .5, rx - 1, ry - 1.1, f"stone{v + 1}")
    for x, y, n in ((1, 1, 4), (9, 11, 3), (13, 6, 2)): p.rect(x, y, n, 1, "snow5"); p.rect(x, y + 1, n - 1, 1, "snow4")
    return p
add("Snowy Cobbles", snowy_cobbles(), "ground", GG, blend=6)
def frosting_ground():
    # thick frosting, pulled into soft swirls with a spoon: light on top of a swirl, a shade under it
    p = floor_of(32, 32, lambda x, y: "pink5")
    for cx, cy, r in ((7, 7, 4.6), (23, 13, 5.4), (11, 24, 5.2), (28, 28, 3.6)):
        for k in range(int(r * 7)):
            a = 0.5 + k * .22; q = r * (1 - k / (r * 9.5)); x, y = cx + q * math.cos(a), cy + q * .62 * math.sin(a)
            p.put(round(x), round(y) + 1, "pink4")
        for k in range(int(r * 7)):
            a = 0.5 + k * .22; q = r * (1 - k / (r * 9.5)); x, y = cx + q * math.cos(a), cy + q * .62 * math.sin(a)
            p.put(round(x), round(y), "bone5")
    for x, y, n in ((15, 3, 4), (28, 5, 4), (1, 15, 4), (17, 20, 3), (2, 29, 3), (20, 30, 4), (14, 15, 3)): p.rect(x, y, n, 1, "bone5"); p.rect(x + 1, y + 1, n - 1, 1, "pink4")
    # sprinkles: lying, standing, leaning
    for x, y, dx, dy, c in ((16, 8, 1, 0, "teal4"), (2, 20, 0, 1, "red4"), (30, 20, 1, 1, "gold4"), (19, 25, 1, 0, "purple4"), (12, 13, 1, 1, "gold4"), (26, 1, 0, 1, "red4"), (6, 14, 1, 0, "purple4"), (24, 22, 1, 1, "teal4")):
        p.put(x, y, c); p.put(x + dx, y + dy, c)
    return p
add("Frosting Ground", frosting_ground(), "ground", GG, blend=6)
def cookie_path():
    def f(x, y):
        y = (y + 4) % 16; r = y // 8; u = (x + r * 4) % 8; v = y % 8
        if v == 7 or u == 7 or (u in (0, 6) and v in (0, 6)): return "dirt2"
        if v == 6 or u == 6: return "dirt3"
        if v == 0 or u == 0: return "dirt5"
        if (u, v) in ((2, 2), (4, 4), (4, 2), (2, 4)): return "dirt3"
        return "dirt4"
    p = floor_of(16, 16, f)
    for x, y in ((1, 5), (13, 11), (14, 3)): p.put(x, y, "dirt5")
    return p
add("Cookie Path", cookie_path(), "ground", GG, blend=5)

# ---------------------------------------------------------------------------
# Rooms of the ice castle
# ---------------------------------------------------------------------------
def shift(p, test, d):
    for y in range(p.h):
        for x in range(p.w):
            if test(x, y): p.put(x, y, lv(p.get(x, y), d))
def frost_top():
    p = Wrap(16, 16); p.rect(0, 0, 16, 16, "ice1")
    p.poly([(3, 8), (7, 3), (12, 2), (9, 8), (5, 12)], "ice2"); p.line(4, 8, 8, 4, "ice3"); p.put(10, 4, "ice3")
    for a in ((13, 9, 10, 13), (14, 9, 17, 12), (10, 14, 12, 16)): p.line(*a, "ice0")
    p.line(14, 10, 16, 12, "ice2"); p.line(1, 2, 2, 1, "ice2"); return p
def frost_face():
    p = Pic(16, 16)
    for x in range(16):             # tall blocks of clear ice, under a ledge of snow
        for y in range(16):
            u = x % 8; h = 9 if x < 8 else 11
            v = 2.9 - (u == 6) * .9 + (u == 1) * 1.1 - (y > 12) * .9 - (y == h + 1) * 1.4 + (y == h + 2) * .9 + (u in (3, 4) and (y + u) % 9 < 3) * .8
            p.put(x, y, "ice1" if u == 7 else tone("ice", v))
        p.put(x, 0, "snow5"); p.put(x, 1, "snow4"); n = (2, 3, 3, 2, 2, 4, 3, 2, 2, 2, 3, 4, 2, 2, 3, 2)[x]
        for y in range(2, n): p.put(x, y, "snow3")
        p.put(x, n, "ice1"); p.put(x, 15, "ice0")
    return p
def frost_face_detail():
    p = frost_face(); p.oval(8, 8.5, 5.6, 5.6, "ice1"); p.oval(8, 8.7, 4.8, 4.8, "ice2"); flake(p, 8, 8, "snow5"); p.put(8, 8, "crystal4"); p.line(5, 13, 10, 13, "ice4"); return p
def frost_window():
    p = frost_face(); p.poly([(3, 14), (3, 6), (8, 1), (13, 6), (13, 14)], "snow5")
    p.poly([(4, 13), (4, 6.6), (8, 2.6), (12, 6.6), (12, 13)], lambda x, y: ("blue0", "blue1", "teal2", "teal3", "blue2")[min(4, max(0, int((y + math.sin(x) * 1.2 - 2) / 2.4)))])
    for x, y in ((6, 5), (9, 4), (10, 7)): p.put(x, y, "snow5")
    p.line(8, 3, 8, 12, "ice3"); p.line(4, 9, 11, 9, "ice3"); p.rect(2, 13, 12, 1, "snow5"); p.rect(2, 14, 12, 1, "ice1"); p.rect(13, 7, 1, 6, "ice2"); return p
def frost_floor():
    def f(x, y):
        a, b = (x + y) % 16, (x - y) % 16
        if a == 0 or b == 0: return "ice3"
        if a == 1 or b == 15: return "ice5"
        return "ice4"
    p = floor_of(16, 16, f); p.put(8, 3, "ice5"); p.put(7, 4, "ice5"); p.put(0, 11, "ice5"); return p
def frost_floor_detail():
    p = frost_floor(); flake(p, 8, 8, "ice2"); p.put(8, 8, "water3"); return p
for f, n, kd in zip((frost_top, frost_face, frost_face_detail, frost_window, frost_floor, frost_floor_detail), ("Wall Top", "Wall Face", "Wall Face Detail", "Window", "Floor", "Floor Detail"), ("wall", "wall", "big", "big", "ground", "ground")):
    add(f"Frost {n}", f(), kd, "Rooms", variant="Detail" in n, **(dict(solid=["#"]) if kd == "big" else {}))

def frost_torch(k):
    p = frost_face(); shift(p, lambda x, y: 2 < y < 14 and math.hypot(x - 7.5, y - 6) < (6, 7, 6.4)[k], 1)
    p.grid(5, 9, ["sSSSSd", ".sSSd.", "..sd..", "..sd.."], dict(s="iron4", S="iron3", d="iron1"))
    p.grid(5, 2, (("..b...", "..bb..", ".bcb..", ".bcwb.", "bcwwcb", "bcwwcb", ".bccb."), ("...b..", "..bb..", "..bcb.", ".bwcb.", "bcwwcb", "bcwwcb", ".bccb."), (".b....", ".bb.b.", ".bcbb.", "bcwcb.", "bcwwcb", "bcwwcb", ".bccb."))[k], dict(b="blue3", c="crystal4", w="snow5")); return p
add("Frost Torch Wall", [frost_torch(k) for k in range(3)], "big", "Rooms", fps=6, solid=["#"], light=[(8, 6, 36)])
def frost_north():
    p = frost_face(); p.poly([(1, 16), (1, 7), (8, -1), (15, 7), (15, 16)], lambda x, y: "ice5" if x < 8 else "ice3")
    p.poly([(3, 16), (3, 7.6), (8, 1.8), (13, 7.6), (13, 16)], "ice0"); p.poly([(4, 16), (4, 8), (8, 3.6), (12, 8), (12, 16)], "crystal0"); p.rect(4, 11, 8, 2, "ice1"); p.rect(4, 13, 8, 1, "ice2"); p.rect(4, 14, 8, 2, "ice3")
    for x, n in ((4, 2), (6, 3), (9, 2), (11, 3)): y = 5 + round(abs(x - 7.5) * .9); p.rect(x, y, 1, n, "ice5")
    p.rect(0, 14, 3, 2, "snow5"); p.rect(13, 14, 3, 2, "snow3"); p.put(8, 0, "crystal4"); p.put(7, 0, "crystal5"); return p
def frost_way(d):
    p = frost_floor(); face = frost_face(); P = Pic(16, 16); P.stamp(p, 0, 0); p = P
    if d == "south":
        p.rect(0, 0, 16, 2, "ice5"); p.rect(0, 2, 16, 1, "ice2"); shift(p, lambda x, y: y > 8, -1); shift(p, lambda x, y: y > 12, -1)
        for x, c in ((0, "ice3"), (1, "ice5"), (2, "ice1"), (13, "ice2"), (14, "ice5"), (15, "ice3")): p.rect(x, 0, 1, 16, c)
        for y in (4, 9, 14): p.put(1, y, "ice3"); p.put(14, y, "ice3")
        for x in (0, 13): p.rect(x, 0, 3, 2, "snow5"); p.rect(x, 2, 3, 1, "snow2")
        return p
    far = (lambda x: x) if d == "east" else (lambda x: 15 - x)
    shift(p, lambda x, y: far(x) > 8, -1); shift(p, lambda x, y: far(x) > 12, -1)
    for y, s in enumerate((0, 1, 4, 6, 9, 13, 15)):
        for x in range(16): p.put(x, y, lv(face.get(x, s), -(far(x) > 10)))
    p.darken(lambda x, y: 7 <= y < 9, .78); a = 0 if d == "east" else 13
    p.rect(0, 13, 16, 1, "ice1"); p.rect(0, 14, 16, 1, "snow5"); p.rect(0, 15, 16, 1, "ice2")
    p.rect(a, 7, 3, 6, "ice5"); p.rect(a + (2 if d == "east" else 0), 7, 1, 6, "ice3")
    p.rect(a, 0, 3, 7, "ice3"); p.rect(a, 0, 3, 2, "snow5"); p.rect(a + 2, 2, 1, 5, "ice1"); p.put(a + 1, 4, "crystal4"); p.rect(a, 13, 3, 3, "ice4"); p.rect(a, 13, 3, 1, "snow5"); p.put(a + 1, 14, "crystal3"); return p
add("Frost Doorway North", frost_north(), "big", "Rooms", solid=["."])
for d in ("south", "east", "west"): add(f"Frost Doorway {d.title()}", frost_way(d), "big", "Rooms", solid=["."])
