"""Drawing kit for the PixelQuest texture pack.

Style rules (every set follows them):
  * Light comes from the top left. Tops are light, fronts are middle, right sides and undersides dark.
  * Outlines are a very dark version of the material, never pure black.
  * Colors come from RAMPS (dark -> light, shadows lean to blue/purple, lights to yellow).
  * Things stand on the ground: they have a soft shadow (see `ground_shadow`).
  * Nothing fills its whole square unless it is a floor or a wall you can repeat.

A picture is a `Pic`: w x h pixels, RGBA. Register finished ones with `add(...)`.
"""
import math, os, sys, time

def wait_for_turn(need=970, most=600):
    """Only one drawing program at a time, and only while enough memory is free (Windows): other
    work on this computer goes first. Gives up after `most` seconds."""
    if sys.platform != "win32":
        return None
    import ctypes, msvcrt
    class Mem(ctypes.Structure):
        _fields_ = [("size", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [(n, ctypes.c_ulonglong) for n in ("total", "free", "a", "b", "c", "d", "e")]
    def free():
        m = Mem(); m.size = ctypes.sizeof(m); ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(m)); return m.free >> 20
    ctypes.windll.kernel32.SetPriorityClass(ctypes.c_void_p(ctypes.windll.kernel32.GetCurrentProcess()), 0x4000)      # below normal
    import tempfile
    turn = open(os.path.join(tempfile.gettempdir(), "pixelquest_art.lock"), "a+"); t0 = time.time(); mine = False
    while time.time() - t0 < most:
        if not mine:
            try: turn.seek(0); msvcrt.locking(turn.fileno(), msvcrt.LK_NBLCK, 1); mine = True
            except OSError: pass
        if mine and free() >= need:
            return turn                      # Windows gives the turn back when this program ends
        time.sleep(.5)
    sys.exit(f"Not enough free memory ({free()} MB) or another drawing program is busy. Wait a few minutes, then try again.")
_turn = wait_for_turn()

import numpy as np

TS = 16

def _hex(s):
    return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4))

# dark -> light
RAMPS = {k: [_hex(c) for c in v.split()] for k, v in {
    "grass":   "1f4a3a 2c6a3e 3f8a40 5aa845 7cc250 a4da66",
    "leaf":    "12332f 1c4f38 2a7040 429246 6ab54c 9cd65e",
    "pine":    "0e2a33 143f3f 1e5a49 2f7a52 4d9a5a 7cbc6a",
    "autumn":  "43192a 742a2c a8442c d46a30 ee9a40 fbcb62",
    "blossom": "4d2350 84386c b95688 e27fa4 f6aec0 ffdbe0",
    "moss":    "23402f 37602f 548036 78a03e a0c04c c8dc70",
    "wood":    "2e1a24 4e2c2a 754430 9c623c c08650 e0b070",
    "oldwood": "26222e 403842 5e5254 80706a a39384 c8baa0",
    "dark":    "1a1424 2c2032 443040 60444c 80605c a4846e",
    "straw":   "4a2c26 7c4e2e ac7a38 d2a448 ecc868 fbe89c",
    "plaster": "5c4a58 8c7478 b89c90 dac2a8 f0e0c4 fdf6e4",
    "stone":   "262a3e 40465e 626a80 8a92a2 b2bac0 dce0dc",
    "warmstone": "30262e 504246 766460 9c8a7c c2b29a e4d8bc",
    "cave":    "1c1628 30263e 4a3c54 6a586c 8e7c88 b4a4a6",
    "brick":   "3a1626 66262e 963c36 bc5a44 d88060 f0ae88",
    "roofred": "3c1430 6c1e36 a03038 cc4c40 e87a54 faae78",
    "roofblue": "18204a 26386e 385896 5080b8 78aad4 aed4ea",
    "roofgreen": "12303a 1e4c48 307052 4e945e 7eb872 b4d890",
    "slate":   "1c2036 30364e 4a526c 6a748c 929cac bec6cc",
    "dirt":    "3c2430 5e3a38 865840 ac7c50 caa068 e4c48c",
    "sand":    "7a5244 a87c56 d0a66c e8c888 f6e0aa fff4d0",
    "water":   "16255a 20408a 3064b4 4a90d2 7abce6 c0e8f6",
    "ice":     "2c4276 4a70a4 74a2ca a2cce4 ceeaf4 f6feff",
    "snow":    "56689a 869cc4 b4c8e0 d8e6f0 eff6fa ffffff",
    "lava":    "3c0e1e 7c1a1e c03420 ee6a22 fcae34 ffec84",
    "iron":    "1e2234 383e54 5a627a 848ea2 b4bec8 e8eef0",
    "gold":    "46261e 805022 bc8228 e8b434 fadc5c fff8b4",
    "copper":  "3c1c24 6c322c a0523a cc7a4c e8a870 fad6a4",
    "red":     "3e1030 741c38 b02c3c dc4a46 f27e66 fcb898",
    "blue":    "181c4e 283a88 3a60c0 5690e0 86bef0 c4e4fa",
    "green":   "10323a 1a5646 2c804e 4aaa56 80cc66 bee88c",
    "purple":  "28164a 46287a 6a42a8 9468cc be98e4 e4caf6",
    "pink":    "54204c 903868 c85a84 ee86a0 faB4bc ffdcdc".lower(),
    "teal":    "0e2c44 16505e 24807a 42ac92 7cd0a8 bcecc4",
    "bone":    "4a3c4a 7c6a6c ae9c8e d4c6aa ece2c6 fcf8e6",
    "skin":    "5a2a34 8e4a42 c47a5c e6a67e f8cca0 fee8c8",
    "crystal": "2a1c60 4a3ca4 5a74d8 64b0ee 98e2f4 e6fcfa",
    "flesh":   "40162e 702840 a44452 cc6e68 e89e8a f8ccae",
}.items()}
SHADOW = (22, 20, 52)          # ground shadow color, used half see-through
INK = (28, 18, 36)             # the darkest outline, for tiny details

def rgb(c):
    """'stone3' -> (138,146,162). Also takes (r,g,b) and '#rrggbb'."""
    if isinstance(c, str):
        if c.startswith("#"):
            return _hex(c[1:])
        if c == "ink":
            return INK
        return RAMPS[c.rstrip("0123456789")][int(c[-1])]
    return tuple(c[:3])

def noise(x, y, seed=0):
    """The same 'random' number 0..1 every time for this x, y, seed."""
    v = (int(x) * 374761393 ^ int(y) * 668265263 ^ int(seed) * 2246822519) & 0xffffffff
    v = ((v ^ (v >> 13)) * 1274126177) & 0xffffffff
    return ((v ^ (v >> 16)) & 0xffff) / 65536.0

def smooth(x, y, seed=0, size=4.0):
    """Soft noise 0..1 with lumps of about `size` pixels."""
    fx, fy = x / size, y / size
    ix, iy = math.floor(fx), math.floor(fy)
    tx, ty = fx - ix, fy - iy
    tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
    a = noise(ix, iy, seed) * (1 - tx) + noise(ix + 1, iy, seed) * tx
    b = noise(ix, iy + 1, seed) * (1 - tx) + noise(ix + 1, iy + 1, seed) * tx
    return a * (1 - ty) + b * ty

class Pic:
    def __init__(self, w, h):
        self.w, self.h = int(w), int(h)
        self.a = np.zeros((self.h, self.w, 4), np.uint8)

    # ---- pixels -------------------------------------------------------------
    def inside(self, x, y):
        return 0 <= x < self.w and 0 <= y < self.h
    def put(self, x, y, c, alpha=255):
        x, y = int(x), int(y)
        if c is not None and self.inside(x, y):
            self.a[y, x] = (*rgb(c), alpha)
    def get(self, x, y):
        return tuple(int(v) for v in self.a[int(y), int(x)]) if self.inside(x, y) else (0, 0, 0, 0)
    def solid(self, x, y):
        return self.inside(x, y) and self.a[int(y), int(x), 3] == 255
    def copy(self):
        p = Pic(self.w, self.h); p.a = self.a.copy(); return p

    # ---- simple shapes ------------------------------------------------------
    def rect(self, x, y, w, h, c):
        for yy in range(int(y), int(y + h)):
            for xx in range(int(x), int(x + w)):
                self.put(xx, yy, c)
    def line(self, x0, y0, x1, y1, c, thick=1):
        n = int(max(abs(x1 - x0), abs(y1 - y0), 1))
        for i in range(n + 1):
            x, y = round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n)
            for t in range(thick):
                self.put(x + (t if abs(y1 - y0) >= abs(x1 - x0) else 0), y + (0 if abs(y1 - y0) >= abs(x1 - x0) else t), c)
    def poly(self, pts, c):
        """Filled polygon. `c` is a color, or a function (x, y) -> color."""
        for x, y in poly_pixels(pts, self.w, self.h):
            self.put(x, y, c(x, y) if callable(c) else c)
    def oval(self, cx, cy, rx, ry, c):
        for y in range(int(cy - ry) - 1, int(cy + ry) + 2):
            for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
                if ((x + .5 - cx) / rx) ** 2 + ((y + .5 - cy) / ry) ** 2 <= 1:
                    self.put(x, y, c(x, y) if callable(c) else c)
    def ball(self, cx, cy, rx, ry, ramp, lo=1, hi=5, seed=None):
        """A round thing lit from the top left."""
        def col(x, y):
            nx, ny = (x + .5 - cx) / rx, (y + .5 - cy) / ry
            nz = math.sqrt(max(0, 1 - nx * nx - ny * ny))
            v = max(0, -.5 * nx - .62 * ny + .6 * nz)
            if seed is not None:
                v += (noise(x // 2, y // 2, seed) - .5) * .22
            return tone(ramp, lo + v * (hi - lo + .99))
        self.oval(cx, cy, rx, ry, col)
    def tube(self, x, y, w, h, ramp, lo=1, hi=4, curve=0):
        """An upright post or barrel: light left of the middle, dark on the right. `curve` bends top and bottom down."""
        for xx in range(w):
            t = (xx + .5) / w
            v = 1 - abs(t - .32) / .68
            dip = round(curve * math.sqrt(max(0, 1 - (2 * t - 1) ** 2)))
            for yy in range(dip, h + dip):
                self.put(x + xx, y + yy, tone(ramp, lo + v * (hi - lo + .6)))
    def grid(self, x, y, rows, legend):
        """Hand-drawn pixels: rows of letters. legend: {'a': 'stone3', ...}; '.' and ' ' stay empty."""
        if isinstance(rows, str):
            rows = [r for r in rows.strip("\n").split("\n")]
        for j, r in enumerate(rows):
            for i, ch in enumerate(r):
                if ch not in ". ":
                    self.put(x + i, y + j, legend[ch])
    def stamp(self, other, x, y, flip=False):
        """Put another picture on top (see-through parts stay see-through)."""
        src = other.a[:, ::-1] if flip else other.a
        for j in range(other.h):
            for i in range(other.w):
                r, g, b, al = (int(v) for v in src[j, i])
                xx, yy = int(x) + i, int(y) + j
                if al == 0 or not self.inside(xx, yy):
                    continue
                if al == 255 or self.a[yy, xx, 3] == 0:
                    self.a[yy, xx] = (r, g, b, al)
                else:
                    d = self.a[yy, xx].astype(int); k = al / 255
                    self.a[yy, xx, :3] = [round(v * k + w * (1 - k)) for v, w in zip((r, g, b), d[:3])]
                    self.a[yy, xx, 3] = max(d[3], al)
    def behind(self, other, x=0, y=0):
        """Put another picture under this one."""
        p = Pic(self.w, self.h); p.stamp(other, x, y); p.stamp(self, 0, 0); self.a = p.a

    # ---- finishing ----------------------------------------------------------
    def darken(self, test, k=.72):
        """Cast a shadow on finished pixels where test(x, y) is true: darker and a bit bluer."""
        for y in range(self.h):
            for x in range(self.w):
                if self.a[y, x, 3] == 255 and test(x, y):
                    r, g, b = (int(v) for v in self.a[y, x, :3])
                    self.a[y, x, :3] = (int(r * k * .94), int(g * k * .95), int(min(255, b * k * 1.06 + 4)))
    def outline(self, c=None, inside=False, bottom=True):
        """One dark line around the whole shape. Without `c` each part gets a dark version of its own color."""
        src = self.a.copy()
        s = src[:, :, 3] == 255
        for y in range(self.h):
            for x in range(self.w):
                if s[y, x] != inside:
                    continue
                for dx, dy in ((0, 1), (1, 0), (-1, 0), (0, -1)):
                    X, Y = x + dx, y + dy
                    if not (0 <= X < self.w and 0 <= Y < self.h):
                        continue
                    if s[Y, X] != inside and (bottom or dy != -1):
                        q = src[y, x] if inside else src[Y, X]
                        self.a[y, x] = (*(rgb(c) if c else darkest(q[:3])), 255)
                        break
        return self
    def ground_shadow(self, cx, cy, rx, ry, alpha=92):
        """A soft oval shadow on the ground, under everything drawn so far. Put it a bit to the right."""
        p = Pic(self.w, self.h)
        for y in range(self.h):
            for x in range(self.w):
                if ((x + .5 - cx) / rx) ** 2 + ((y + .5 - cy) / ry) ** 2 <= 1:
                    p.a[y, x] = (*SHADOW, alpha)
        self.behind(p)
        return self
    def poly_shadow(self, pts, alpha=92):
        """A ground shadow with corners (houses, walls, fences)."""
        p = Pic(self.w, self.h)
        for x, y in poly_pixels(pts, self.w, self.h):
            p.a[y, x] = (*SHADOW, alpha)
        self.behind(p)
        return self

def poly_pixels(pts, w, h):
    ys = [p[1] for p in pts]
    for y in range(max(0, math.floor(min(ys))), min(h, math.ceil(max(ys)) + 1)):
        yc, hits = y + .5, []
        for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
            if (y0 <= yc) != (y1 <= yc):
                hits.append(x0 + (yc - y0) * (x1 - x0) / (y1 - y0))
        hits.sort()
        for a, b in zip(hits[::2], hits[1::2]):
            for x in range(max(0, math.ceil(a - .5)), min(w, math.floor(b - .5) + 1)):
                yield x, y

def tone(ramp, v):
    """Color of a ramp at level v (0 = darkest .. 5 = lightest), clamped."""
    return RAMPS[ramp][max(0, min(5, int(v)))]

def darkest(c):
    """The outline color for a color: the dark end of the ramp it belongs to."""
    c = tuple(int(v) for v in c)
    r = _OWNER.get(c)
    if r:
        return RAMPS[r][0]
    return tuple(int(v * .3) + k for v, k in zip(c, (6, 2, 14)))
_OWNER = {c: k for k, v in RAMPS.items() for c in v}

# ---------------------------------------------------------------------------
# Materials: functions (x, y) -> color to fill any shape with
# ---------------------------------------------------------------------------
def shingles(ramp, top, bottom, seed=1, rh=5, sw=6, mid=None, spread=0., lo=1, hi=4, shape="round"):
    """Roof tiles on a slope: light at the ridge (y=top), darker at the eave (y=bottom).
    `mid`/`spread`: the rows fan out from x=mid towards the eave."""
    def f(x, y):
        row = (y - top) // rh
        v = (y - top) % rh
        t = (y - top) / max(1, bottom - top)
        u = x if mid is None else mid + (x - mid) / (1 + spread * t)
        u += (sw / 2 if row % 2 else 0) + 1000 * sw
        col = int(u // sw); k = u - col * sw
        base = hi - t * (hi - lo) * .75
        base += (noise(col, row, seed) - .5) * 1.5
        edge = min(k, sw - k)
        if shape == "round" and v == rh - 1 and edge < 1.2:
            return tone(ramp, lo - 1)
        if v == rh - 1:
            return tone(ramp, base - 1.5)
        if v == 0:
            return tone(ramp, lo - 1 + (0 if edge < 1 else .99)) if row > 0 else tone(ramp, hi + 1)
        if k < 1:
            return tone(ramp, base - 1)
        if v == rh - 2 and 1 <= k < sw - 2:
            return tone(ramp, base + 1)
        return tone(ramp, base)
    return f

def thatch(top, bottom, seed=1, ramp="straw", layer=9):
    """Straw roof: long strands in layers."""
    def f(x, y):
        t = (y - top) / max(1, bottom - top)
        wave = round(smooth(x, 0, seed + 5, 5) * 3)
        v = (y - top + wave) % layer
        n = noise(x, (y + int(noise(x, 0, seed) * 7)) // 4, seed)
        base = 4.2 - t * 1.6 + (n - .5) * 2.0
        if v == layer - 1:
            base = 1 + n
        elif v == 0 and y > top + 3:
            base += .9
        return tone(ramp, max(1, base))
    return f

def bricks(ramp, mortar=None, bw=8, bh=4, seed=1, worn=.0, lo=2, hi=4, moss=0.):
    """Brick or cut-stone wall. Every brick has its own tone, a light top and a dark foot."""
    m = rgb(mortar) if mortar else tone(ramp, 0)
    def f(x, y):
        row = y // bh; v = y % bh
        if moss:    # moss creeps: thick along the joints, ragged at its edge
            k = smooth(x, y, seed + 9, 7) + (noise(x, y, seed + 2) - .5) * .22 + (0 if v == 0 or v == bh - 1 else .1)
            if k < moss:
                return tone("moss", 1.3 + (moss - k) * 9 + (v == 0))
        xx = x + (bw // 2 if row % 2 else 0)
        col = xx // bw; u = xx % bw
        n = noise(col % 64, row, seed)
        if v == bh - 1 or u == bw - 1:
            return m
        if n < worn and not (v == 0 and u < bw // 2):
            return tone(ramp, .5 + (v > 0))
        base = lo + n * (hi - lo + .3)
        if v == 0: base += .9
        if v == bh - 2 and bh > 3: base -= .8
        if u == bw - 2: base -= .5
        if noise(x, y, seed + 3) < .06: base -= 1
        return tone(ramp, base)
    return f

def fieldstones(ramp, seed=1, size=6.5, lo=2, hi=4, gap=0, jitter=.75, moss=0., tile=None):
    """Round stones of all sizes fitted together (walls, paths). `tile`: repeat every n pixels."""
    def cell(i, j):
        if tile:
            n = round(tile / size); i, j = i % n, j % n
        return noise(i, j, seed), noise(i, j, seed + 1), noise(i, j, seed + 2)
    def f(x, y):
        gx, gy = x / size, y / size
        best = []
        for j in range(math.floor(gy) - 1, math.floor(gy) + 2):
            for i in range(math.floor(gx) - 1, math.floor(gx) + 2):
                a, b, c = cell(i, j)
                px, py = i + .5 + (a - .5) * jitter, j + .5 + (b - .5) * jitter
                best.append((math.hypot(gx - px, (gy - py) * 1.12), c, gx - px, gy - py, i, j))
        best.sort(key=lambda t: t[0])
        d0, c, dx, dy, i, j = best[0]
        if best[1][0] - d0 < .17:
            if moss and smooth(x, y, seed + 9, 7) < moss:
                return tone("moss", 1.5 + noise(x, y, seed) * 1.6)
            return tone(ramp, gap)
        v = lo + c * (hi - lo) + (-dx * .9 - dy * 1.7) * 1.5
        return tone(ramp, max(gap + 1, v))
    return f

def planks(ramp, pw=5, length=26, seed=1, upright=True, lo=2, hi=3.6):
    """Wooden boards with grain, nails and dark gaps."""
    def f(x, y):
        a, b = (x, y) if upright else (y, x)
        col = a // pw; u = a % pw
        off = int(noise(col, 0, seed) * length)
        seg = (b + off) // length
        n = noise(col, seg, seed + 1)
        if u == pw - 1 or (b + off) % length == 0:
            return tone(ramp, 0.5 + (n > .5) * .6)
        base = lo + n * (hi - lo)
        if u == 0: base += .9
        g = smooth(a * 3, b, seed + 2 + col, 5)
        if g < .3: base -= .9
        if (b + off) % length in (2, length - 2) and u == pw // 2:
            return tone(ramp, 0)
        return tone(ramp, base)
    return f

def plaster(ramp="plaster", seed=1, lo=3.1, hi=4.6):
    """Whitewashed wall with soft stains."""
    def f(x, y):
        n = smooth(x, y * 1.6, seed, 7)
        v = lo + n * (hi - lo)
        if noise(x, y, seed + 4) < .03: v -= 1
        return tone(ramp, v)
    return f

# ---------------------------------------------------------------------------
# Big shared shapes
# ---------------------------------------------------------------------------
def canopy(p, clumps, ramp, seed=1, lo=1, hi=5, leaf=2):
    """Leaves: overlapping round clumps [(cx, cy, r), ...], back to front. Bumpy edge, light top left."""
    xs = [c[0] - c[2] for c in clumps] + [c[0] + c[2] for c in clumps]
    ys = [c[1] - c[2] for c in clumps] + [c[1] + c[2] for c in clumps]
    gx, gy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
    gw, gh = (max(xs) - min(xs)) / 2, (max(ys) - min(ys)) / 2
    for k, (cx, cy, r) in enumerate(clumps):
        for y in range(int(cy - r) - 2, int(cy + r) + 3):
            for x in range(int(cx - r) - 2, int(cx + r) + 3):
                dx, dy = x + .5 - cx, y + .5 - cy
                ang = math.atan2(dy, dx)
                rr = r + (noise(int((ang + 4) * r / 2.6), k, seed) - .45) * 2.2
                d = math.hypot(dx, dy)
                if d > rr:
                    continue
                nx, ny = dx / r, dy / r
                v = (-nx * .55 - ny * .8) * 1.15 + (-(x - gx) / gw * .35 - (y - gy) / gh * 1.0) * 1.1
                v += (noise(x // leaf + (y // leaf) % 2 * 7, y // leaf, seed + 3) - .5) * 1.5
                lvl = (lo + hi) / 2 + .2 + v
                if d > rr - 1.1 and (nx * .5 + ny) > .1:
                    lvl = lo - .5
                p.put(x, y, tone(ramp, max(lo - 1, min(hi, lvl))))

# ---------------------------------------------------------------------------
# People and monsters
# ---------------------------------------------------------------------------
# One set of letters for hand-drawn rows: the first material is 0-5 (dark to light), the second Z a-e, and so on.
LETTERS = ("012345", "Zabcde", "Kklmno", "Ppqrst", "Uuvwxy", "Ffghij")

def legend(mats, **extra):
    """legend("copper skin teal") -> {'0': 'copper0', ..., 'Z': 'skin0', 'a': 'skin1', ...}. '#' is ink (eyes)."""
    d = {"#": "ink", "@": "snow5"}
    for m, letters in zip(mats.split(), LETTERS):
        for i, ch in enumerate(letters): d[ch] = m + str(i)
    d.update(extra)
    return d

def legs(p, view, step, pants, boots, x=0, y=0):
    """The walking legs of a person of normal size. view: 'down', 'up' or 'left'; step: 0 or 1. (x, y): the person's square."""
    def r(cells, c):
        for xx, yy in cells: p.put(x + xx, y + yy, c)
    if view == "left":
        r([(i, 13) for i in range(5, 10)], pants + "2"); r([(5, 13), (6, 13)], pants + "3")
        if step == 0:
            r([(5, 14), (6, 14)], pants + "2"); r([(7, 14), (8, 14)], pants + "1"); r([(5, 15), (6, 15)], boots + "3"); r([(8, 15), (9, 15)], boots + "1")
        else:
            r([(4, 14), (5, 14)], pants + "2"); r([(9, 14), (10, 14)], pants + "1"); r([(4, 15), (5, 15)], boots + "3"); r([(9, 15), (10, 15)], boots + "1")
        return
    m = (lambda i: 15 - i) if step else (lambda i: i)          # the other step is the mirror picture
    r([(i, 13) for i in range(4, 12)], pants + "2"); r([(7, 13), (8, 13)], pants + "1"); r([(4, 13), (5, 13)], pants + "3")
    r([(m(4), 14), (m(5), 14)], boots + "1"); r([(m(10), 14), (m(11), 14)], pants + "2"); r([(m(10), 15), (m(11), 15)], boots + "3" if not step else boots + "2")

def walker(views, flip_right=True):
    """8 pictures (down, down, up, up, left, left, right, right) from 6: down 1-2, up 1-2, left 1-2.
    Right is left in the mirror."""
    out = list(views)
    for q in views[4:6]:
        m = Pic(q.w, q.h); m.a = q.a[:, ::-1].copy(); out.append(m)
    return out

def person(name, mats, down, up, left, pants=None, boots="wood", group="People", step=None, extra=None, after=None):
    """A person from hand-drawn rows, without outline (it is added).
    down, up, left: (x, y, rows) or a list of those; x and y count from the person's 16x16 square, so hats, hair and
      things they carry may stick out (x from -8, y from -16). Draw back to front.
    pants: a material: walking legs are added at rows 13-15 (kit.legs). None: the rows draw everything, like a long robe.
    step: {'down': ..., 'up': ..., 'left': ...} other rows for the second step (else the same, with the other foot).
    after(p, view, step, x, y): paint more by code before the outline (x, y: the square's corner)."""
    leg = legend(mats, **(extra or {}))
    pics = []
    for view, rows in (("down", down), ("up", up), ("left", left)):
        for k in (0, 1):
            p = Pic(32, 32)
            if pants: legs(p, view, k, pants, boots, 8, 16)
            use = (step or {}).get(view, rows) if k else rows
            for x, y, g in (use if isinstance(use, list) else [use]): p.grid(8 + x, 16 + y, g, leg)
            if after: after(p, view, k, 8, 16)
            p.outline(); pics.append(p)
    fr = walker(pics)
    if not any(q.a[:16, :, 3].any() or q.a[:, :8, 3].any() or q.a[:, 24:, 3].any() for q in fr):
        for q in fr: q.a = q.a[16:, 8:24].copy(); q.w = q.h = 16
    add(name, fr, "person", group)

def monster(name, frames, group="Monsters"):
    """frames: 2 pictures (looks the same from all sides: blobs, flyers) or 6 (down 1-2, up 1-2, left 1-2).
    Sizes 16x16, 32x32 or 48x48 (bosses). It stands in the middle of the bottom edge. No ground shadow for flyers."""
    add(name, walker(frames) if len(frames) == 6 else list(frames) * 4, "monster", group)

# ---------------------------------------------------------------------------
# Registry
# ---------------------------------------------------------------------------
PIECES = []
KINDS = ("ground", "wall", "big", "deco", "item", "thing", "worn", "person", "monster")

def add(name, frames, kind, group, foot=None, fps=0, blend=0, above=None, solid=None, door=None, variant=False, repeat="xy", light=None):
    """Put a finished picture in the pack.
    frames: a Pic or a list of Pics (animation). Sizes are multiples of 16.
    kind: ground (floor you walk on, repeats), wall (solid, repeats), big (tree, house: several squares),
          deco (one small see-through thing on the ground), item (16x16 picture of something you carry),
          thing (something you can use or break: chest, pot, lever).
    foot: for `big`: how many rows of squares at the bottom are solid. The rows above are drawn over the player.
    solid: a list of strings, one per row, to say it exactly: '#' solid, '^' drawn over the player, '.' walk on it.
    door: (column, row) of the square with the door.
    variant: a second version of a floor or wall (worn, mossy) that has to look like the plain one next to it.
        It goes in the pack, but it does not count as a different picture.
    repeat: the directions a floor or wall goes on in: "x" for a bridge from left to right, "y" for one from top to bottom.
    light: things that shine at night: a list of (x, y, radius) in pixels from the top left of the picture.
    """
    fr = frames if isinstance(frames, (list, tuple)) else [frames]
    p = fr[0]
    assert kind in KINDS, f"{name}: kind {kind}"
    assert p.w % TS == 0 and p.h % TS == 0, f"{name}: size {p.w}x{p.h} is not a multiple of 16"
    assert all(q.w == p.w and q.h == p.h for q in fr), f"{name}: frames differ in size"
    tw, th = p.w // TS, p.h // TS
    if solid is None:
        if kind == "wall":
            solid = ["#" * tw] * th
        elif kind == "big":
            f = 1 if foot is None else foot
            solid = ["^" * tw] * (th - f) + ["#" * tw] * f
        else:
            solid = [("^" if above else ".") * tw] * th
    assert len(solid) == th and all(len(r) == tw for r in solid), f"{name}: solid map must be {tw}x{th}"
    PIECES.append(dict(name=name, frames=fr, kind=kind, group=group, fps=fps, blend=blend, solid=list(solid), door=door, variant=variant, repeat=repeat, light=[list(l) for l in (light or [])]))
    return p
