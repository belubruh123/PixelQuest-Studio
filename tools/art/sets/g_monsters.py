"""Monsters and bosses: every one with its own shape and its own movement."""
from kit import *

# ---------------------------------------------------------------------------
# Tools
# ---------------------------------------------------------------------------
def layer(p, draw, dx=0, dy=0, line=None):
    """Draw one body part on its own sheet, give it its own outline, put it on top."""
    q = Pic(p.w, p.h); draw(q); q.outline(line); p.stamp(q, dx, dy)

def curve(pts, n=8):
    """A soft curve through the points."""
    if len(pts) < 3: return pts
    P = [pts[0]] + list(pts) + [pts[-1]]; out = []
    for a, b, c, d in zip(P, P[1:], P[2:], P[3:]):
        for i in range(n):
            t = i / n
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out + [pts[-1]]

def limb(q, pts, r0, r1, ramp, lo=1, hi=4, bands=None, band_ramp=None):
    """A round limb, neck, tail, horn or tentacle along the points, r0 thick at the start, r1 at the end.
    bands: every so many pixels a darker ring (scales, joints, bark), or a ring of band_ramp."""
    pts = curve(pts); seg = []; total = 0
    for a, b in zip(pts, pts[1:]):
        l = math.hypot(b[0] - a[0], b[1] - a[1]); seg.append((a, b, total, l)); total += l
    R = max(r0, r1) + 1
    for y in range(int(min(p[1] for p in pts) - R) - 1, int(max(p[1] for p in pts) + R) + 2):
        for x in range(int(min(p[0] for p in pts) - R) - 1, int(max(p[0] for p in pts) + R) + 2):
            best = None
            for a, b, s, l in seg:
                t = 0 if l == 0 else max(0, min(1, ((x + .5 - a[0]) * (b[0] - a[0]) + (y + .5 - a[1]) * (b[1] - a[1])) / (l * l)))
                dx, dy = x + .5 - a[0] - (b[0] - a[0]) * t, y + .5 - a[1] - (b[1] - a[1]) * t
                at = s + t * l; r = r0 + (r1 - r0) * at / max(total, .01); d = math.hypot(dx, dy) / max(r, .3)
                if d <= 1 and (best is None or d < best[0]): best = (d, dx / max(r, .3), dy / max(r, .3), at)
            if best:
                v = max(0, min(1, .55 - .42 * best[1] - .5 * best[2])); rr = ramp
                if bands and int(best[3]) % bands == bands - 1:
                    if band_ramp: rr = band_ramp
                    else: v -= .35
                q.put(x, y, tone(rr, max(lo - 1, lo + v * (hi - lo + .99))))

def eye(p, x, y, c, w=2, h=2, glow=None):
    """A glowing eye: bright, with a lighter corner."""
    p.rect(x, y, w, h, c); p.put(x, y, glow or c[:-1] + "5")

def both(f): return [f(0), f(1)]

def biped(body, head, cx=16, gy=29, S=32, hip=(3, 20), leg=(1.5, "wood"), foot=None, sh=(5, 14), arm=(1.4, "wood"), hand=None, al=6, ao=1,
          weapon=None, off=None, behind=None, over=None, hands=None, lift=2, stride=3.5, shadow=None, footw=1.2, front=False):
    """A walker on two legs: 6 pictures. body(q, view, k), head(q, view, k) draw at fixed places; the limbs swing.
    front: the weapon covers the shoulder armor.
    weapon/off(q, x, y, view, k): what the two hands hold. behind/over: wings, capes, tails. hands(view, k): own places for both hands."""
    out = []
    for view in ("down", "up", "left"):
        for k in (0, 1):
            p = Pic(S, S); side = view == "left"; by = 1 if side and k else 0
            # places of the feet
            if side:
                d = stride if k else 1
                feet = [((cx + 1, hip[1]), (cx + d, gy - (1 if k else 0))), ((cx, hip[1]), (cx - d, gy))]
            else:
                feet = [((cx + s * hip[0] * .85, hip[1]), (cx + s * hip[0], gy - (lift if (s < 0) == (k == 0) else 0))) for s in (-1, 1)]
            def one_leg(i):
                a, b = feet[i]
                def d(q):
                    limb(q, [a, ((a[0] + b[0]) / 2 - (.8 if side else 0), (a[1] + b[1]) / 2), (b[0], b[1] - 1.2)], leg[0] * 1.15, leg[0], leg[1], 1 if i or not side else 0, 4 if i or not side else 2)
                    fr = foot or leg[1]
                    q.oval(b[0] - (1.2 if side else 0), b[1] - .9, leg[0] + footw, 1.6, lambda x, y: tone(fr, 3 if y < b[1] - 1 else 2))
                return d
            # hands: the first one holds the weapon
            sw = -1 if k else 1
            if hands: H = hands(view, k)
            elif side: H = [(cx - 4.5 - sw * 1.2, sh[1] + al - 2), (cx - 4 + sw * 2, sh[1] + al - 1)]
            else:
                m = -1 if view == "down" else 1
                H = [(cx + m * (sh[0] + ao), sh[1] + al + sw * .9), (cx - m * (sh[0] + ao), sh[1] + al - sw * .9)]
            def one_arm(i):
                hx, hy = H[i]
                if side: sx, sy = cx + (0 if i == 0 else -1), sh[1]
                else: sx, sy = cx + (sh[0] if hx > cx else -sh[0]), sh[1]
                bend = (1.2 if side else (1 if hx > cx else -1)) * 1.1
                def d(q):
                    limb(q, [(sx, sy), ((sx + hx) / 2 + bend, (sy + hy) / 2), (hx, hy)], arm[0] * 1.15, arm[0], arm[1], 1, 4 if i == 0 or not side else 2)
                    q.ball(hx, hy, arm[0] + .6, arm[0] + .6, hand or arm[1], 2, 5)
                return d
            def hold(i, fn):
                if fn: layer(p, lambda q: fn(q, round(H[i][0]), round(H[i][1]), view, k), 0, by)
            B = lambda: layer(p, lambda q: body(q, view, k), 0, by)
            if view == "down":
                if behind: layer(p, lambda q: behind(q, view, k))
                layer(p, one_leg(0)); layer(p, one_leg(1)); B()
                for i, f in ((0, weapon), (1, off)):
                    if i == 0: hold(0, f)
                    layer(p, one_arm(i))
                    if i == 1: hold(1, f)
                layer(p, lambda q: head(q, view, k), 0, by)
            elif view == "up":
                hold(0, weapon); hold(1, off); layer(p, one_leg(0)); layer(p, one_leg(1)); layer(p, one_arm(0)); layer(p, one_arm(1)); B()
                layer(p, lambda q: head(q, view, k), 0, by)
                if behind: layer(p, lambda q: behind(q, view, k))
            else:
                layer(p, one_arm(1), 0, by); hold(1, off); layer(p, one_leg(0)); layer(p, one_leg(1))
                if behind: layer(p, lambda q: behind(q, view, k), 0, by)
                B(); layer(p, lambda q: head(q, view, k), 0, by); hold(0, weapon); layer(p, one_arm(0), 0, by)
            if over: over(p, view, k, by)
            if front and view == "down":       # the weapon before the shoulder armor, the hand around it
                hold(0, weapon); layer(p, lambda q: q.ball(*H[0], arm[0] + .8, arm[0] + .8, hand or arm[1], 2, 5))
            sr = shadow or (S * .27, S * .075)
            p.ground_shadow(cx + 1, gy - .4, *sr); out.append(p)
    return out

# ---------------------------------------------------------------------------
# Group 1: slimes, bat, crab, plant, skeleton, wisp, mushroom
# ---------------------------------------------------------------------------
def ember_slime(k):
    p = Pic(16, 16); w, h = (6.3, 3.9) if k else (5.6, 4.5); cy = 13.9 - h; top = int(cy - h)
    flame = (["...3...", "...43..", "..443..", ".34543.", ".345543", "..4554."], ["..3....", ".3.4...", "..443..", "..3543.", "345543.", ".4554.."])[k]
    p.grid(4, top - 4, flame, legend("lava"))
    p.ball(8, cy, w, h, "lava", 1, 4)
    for x, y in ((3, 0), (4, 0), (4, 1), (11, -1), (12, 0), (11, 0), (7, 3), (8, 3), (8, 2)): p.put(x, int(cy) + y, "lava1")
    e = int(cy) + (0 if k else -1)
    for x in (5, 9): p.put(x, e, "lava5"); p.put(x + 1, e, "ink"); p.put(x, e + 1, "lava5"); p.put(x + 1, e + 1, "ink")
    p.put(5, top + 2, "lava5"); p.put(6, top + 1, "lava5")
    p.outline(); return p.ground_shadow(8.8, 13.8, 6.8, 1.7)
monster("Ember Slime", both(ember_slime))

def slime_king(k):
    p = Pic(32, 32); w, h = (13.6, 8.2) if k else (12.2, 9.8); cy = 28.4 - h; top = int(cy - h)
    p.ball(16, cy, w, h, "purple", 1, 5)
    p.oval(16, 26.6, w - .6, 2.4, lambda x, y: tone("purple", 3.2 - x * .06 - (y - 24) * .3))
    # swallowed things shine through
    p.line(21, int(cy) + 2, 25, int(cy) - 3, "purple1", 2); p.line(20, int(cy) - 1, 23, int(cy) + 2, "purple1")
    for x, y in ((6, 4), (7, 3), (8, 3), (6, 5), (9, 2)): p.put(x, top + y + 1, "purple5")
    e = int(cy) - 2
    for x, s in ((10, 1), (18, -1)):
        p.rect(x, e, 4, 4, "bone5"); p.rect(x + (1 if s > 0 else 1), e + 1, 2, 3, "ink"); p.put(x + 1, e + 1, "red4")
        p.line(x - 1, e - 1 + (s < 0) * 2, x + 4, e + 1 - (s < 0) * 2, "purple0")
    p.grid(10, e + 5, ["0..........0", "0@0@00@00@0.", ".0000000000.", "..00@00@00.."], legend("purple"))
    layer(p, lambda q: q.grid(9, top - 4, ["4.....4.....3", "45...454...33", "454.45543.332", "4544554433332", "44r444b443r32", "3333333322221"], legend("gold", r="red3", b="water4")), 0, 0)
    p.outline(); return p.ground_shadow(17.5, 28, w + 1, 2.8)
monster("Slime King", both(slime_king))

def cave_bat(k):
    p = Pic(16, 16); l = legend("purple", r="lava4")
    p.grid(1, 3 + k, (["3............2", "33..4....3..22", "323.44..33.212", "31234443332112", "21123r44r32111", "1.1.34433321.1", "....3@33@2....", ".....3322.....", "......2.1....."],
                  ["....4....3....", "....44..33....", "..33444333322.", ".3223r44r3211.", "32113443332111", "321.3@33@2.111", "31...3322...11", "2....2..1....1", "2............1"])[k], l)
    return p.outline()
monster("Cave Bat", both(cave_bat))

def shore_crab(k):
    p = Pic(32, 32); b = 17 + k
    for s in (-1, 1):
        for i in range(3):
            up = (i + k + (s > 0)) % 2; x = 16 + s * (7 + i * 1.2)
            layer(p, lambda q: limb(q, [(16 + s * 6, b + 3 + i), (x + s * 3, b + 2 + i * 2), (x + s * (4.5 - i), b + 7 + i * 1.5 - up * 2)], 1.1, .6, "red", 1, 3))
        cy = 11 + (k if s < 0 else 1 - k) * 2
        layer(p, lambda q: limb(q, [(16 + s * 8, b), (16 + s * 11.5, b - 1), (16 + s * 11, cy + 2)], 1.5, 1.5, "red", 1, 4))
        def claw(q):
            q.ball(16 + s * 10.5, cy, 4, 4.2, "red", 1, 5)
            o = 1 if (s < 0) == (k == 0) else 0
            for j in range(5): q.rect(16 + s * 9.6 - o + j * 0, cy - 5 + j, 1 + (4 - j) // 2 * o + o, 1, None); 
            for yy in range(int(cy - 5), int(cy + 1)):
                for xx in range(int(16 + s * 10 - 1 - o), int(16 + s * 10 + 1 + o)): q.a[yy, xx] = 0
        layer(p, claw)
    for x in (13, 18): p.line(x, b - 7, x, b - 3, "red2"); p.rect(x - 1, b - 8, 2, 2, "bone5"); p.put(x, b - 7, "ink")
    for x in (12, 19): p.put(x - (x < 16) * 0, b - 9, "red0")
    layer(p, lambda q: q.ball(16, b + 2, 9, 5.8, "red", 1, 5))
    p.oval(16, b + 5.6, 6.4, 2, "bone3"); p.oval(15.5, b + 5, 5.6, 1.3, "bone4"); p.line(13, b + 5, 18, b + 5, "bone1")
    for x, y in ((9, 2), (11, 3), (20, 2), (22, 3), (15, -1), (17, 0)): p.put(x, b + y, "red1" if x > 16 else "red2")
    return p.ground_shadow(17.5, 26.5, 12, 2.8)
monster("Shore Crab", both(shore_crab))

def snoutbloom(k):
    p = Pic(32, 32); hx, hy = (17, 12) if k == 0 else (15, 13)
    for a in ([(15, 27), (8, 24), (4, 27)], [(17, 27), (24, 23), (28, 27)], [(14, 28), (10, 28), (7, 30)], [(18, 28), (22, 28), (25, 30)]):
        layer(p, lambda q: limb(q, a, 2.6, .6, "leaf", 1, 4))
    layer(p, lambda q: limb(q, [(16, 28), (18 if k else 14, 23), (hx, hy + 5)], 1.8, 1.6, "grass", 1, 4, bands=4))
    def petals(q):
        for i in range(8):
            a = i * math.pi / 4 + .39 + k * .12; r = 10.6
            x, y = hx + math.cos(a) * r, hy + math.sin(a) * r * .92
            q.poly([(x, y), (hx + math.cos(a + .55) * 6.5, hy + math.sin(a + .55) * 6.2), (hx + math.cos(a - .55) * 6.5, hy + math.sin(a - .55) * 6.2)], tone("autumn", 3.8 - math.cos(a) * .8 - math.sin(a) * 1.2))
    layer(p, petals)
    layer(p, lambda q: q.ball(hx, hy, 7 + k * .6, 6.6, "grass", 1, 5))
    mx, my = (hx - 8, hy + 5) if k == 0 else (hx - 6, hy + 5)
    def snout(q):
        limb(q, [(hx - 1, hy + 2), (hx - 4, hy + 3), (mx, my)], 3.2 + k * .5, 2.2, "grass", 2, 5); q.ball(mx, my, 3, 3.4, "blossom", 2, 5)
    layer(p, snout); p.oval(mx - .4, my + .2, 1.7, 2.2, "blossom0")
    if k: layer(p, lambda q: q.ball(mx - 2, my + .4, 2.2, 2.2, "wood", 3, 5))
    for x, s in ((hx - 5, 1), (hx + 1, -1)):
        p.rect(x, hy - 3, 3, 2, "straw5"); p.put(x + 1, hy - 3, "ink"); p.put(x + 1, hy - 2, "ink"); p.line(x - (s < 0), hy - 5 + (s < 0), x + 3 - (s < 0), hy - 4 - (s < 0), "grass0")
    return p.ground_shadow(17.5, 28.6, 12, 2.6)
monster("Snoutbloom", both(snoutbloom))

SKULL = {"down": ["..344432..", ".34554432.", "3455544332", "3444443332", "2##43##321", "2#r43r#321", ".34##3321.", "..444332..", "..3#3#21.."],
         "up": ["..344432..", ".34554432.", "3455544332", "3444414332", "3444143321", "2444413321", ".24433321.", "..233321..", "...2221..."],
         "left": ["..344432..", ".34554432.", "3455544332", "3444444332", "##44443332", "#r44444321", "3444433321", ".444322...", ".3#3#1...."]}
def skeleton():
    l = legend("bone red", r="lava4", g="dark0")
    def body(q, v, k):
        q.grid(12, 13, {"down": ["34444332", ".gg43gg.", "34444332", ".gg43gg.", ".344332.", "...32...", "..bccb..", ".bcccbb.", ".bc.bab."],
                       "up": ["34444332", "34433432", ".gg43gg.", ".344332.", ".gg43gg.", "...32...", "..bccb..", ".bccccb.", ".bab.bb."],
                       "left": [".34443..", ".3g4g32.", ".344432.", ".3g4g2..", "..3432..", "...32...", "..bcb...", "..bccb..", "..bc.b.."]}[v], l)
    def head(q, v, k):
        q.grid(11, 4, SKULL[v], l)
    def sword(q, x, y, v, k):
        d = -1 if v != "up" else 1
        if v == "left": q.line(x, y, x - 8, y - 7, "iron3", 2); q.line(x, y, x - 8, y - 7, "iron5"); q.line(x - 3, y, x, y - 4, "copper3"); return
        q.line(x, y, x + d * 4, y - 11, "iron3", 2); q.line(x, y, x + d * 4, y - 11, "iron5"); q.put(x + d * 2, y - 5, "copper2"); q.put(x + d * 3, y - 9, "copper3")
        q.line(x - 3, y - 2, x + 3, y - 1, "copper3"); q.put(x - d, y + 2, "copper2")
    def shield(q, x, y, v, k):
        if v == "left": q.ball(x - 1, y - 1, 2.6, 4.4, "wood", 1, 4); q.line(x - 1, y - 4, x - 1, y + 2, "wood1"); return
        q.ball(x + (1 if v == "down" else -1), y - 1, 4.2, 4.4, "wood", 1, 4)
        if v == "down": q.line(x - 1, y - 4, x - 1, y + 2, "wood1"); q.line(x + 2, y - 4, x + 2, y + 2, "wood1"); q.ball(x + 1, y - 1, 1.6, 1.6, "iron", 2, 5)
        q.put(x + 4, y - 4, None)
    return biped(body, head, hip=(2.6, 21), leg=(.9, "bone"), sh=(4.6, 14.5), arm=(.8, "bone"), al=6, ao=1.6, weapon=sword, off=shield, footw=1)
monster("Skeleton Warrior", skeleton())

def ghost_wisp(k):
    p = Pic(16, 16); l = legend("crystal")
    p.grid(2, 1 + k, (["....2.......", "....33......", ".3...43...2.", "....3443....", "...345443...", "..34555443..", ".3455555443.", ".345##5##43.", ".345##5##43.", ".3445555433.", "..34400443..", "...344433...", "....2.32...."],
                  ["......2.....", ".2...33.....", "....34......", "...3443...3.", "...345443...", "..34555443..", ".3455555443.", ".345##5##43.", ".345##5##43.", "..345555433.", "..34400443..", "...23443....", "..2..33....."])[k], l)
    return p.outline("crystal1")
monster("Ghost Wisp", both(ghost_wisp))

def mushroom_brute(k):
    p = Pic(32, 32); d = k * 2
    for x, up in ((11, k), (20, 1 - k)): layer(p, lambda q: q.ball(x + .5, 27.6 - up, 3.2, 1.9, "wood", 1, 4))
    layer(p, lambda q: q.ball(16, 20.5 + d * .5, 7, 7 - d * .3, "plaster", 1, 5))
    for s in (-1, 1):
        up = (s < 0) == (k == 0)
        layer(p, lambda q: (limb(q, [(16 + s * 6, 19 + d * .5), (16 + s * 10, 21), (16 + s * 11.5, 17 if up else 24)], 1.5, 2.3, "plaster", 1, 4)))
    def cap(q):
        q.ball(16, 13 + d, 13.4, 11 - d * .5, "red", 1, 5)
        for y in range(32):
            for x in range(32):
                if y > 14 + d + (1 - ((x - 15.5) / 14) ** 2) * 2.2: q.a[y, x] = 0
        for x, y, rx, ry in ((10, 7, 3, 2.2), (19, 5.5, 2.2, 1.5), (21, 11.5, 2.6, 2), (5.5, 13, 1.5, 1.6), (13.5, 13, 2, 1.4)):
            q.oval(x, y + d + .6, rx, ry, "plaster2"); q.oval(x, y + d, rx, ry, "plaster5" if x < 18 else "plaster4")
    layer(p, cap)
    for y in range(15 + d, 19 + d):
        for x in range(8, 24):
            if p.solid(x, y) and p.get(x, y)[:3] in RAMPS["plaster"] and y < 18 + d: p.put(x, y, "plaster1" if x % 3 else "plaster0")
    e = 19 + d
    for x in (12, 18): p.rect(x, e, 2, 2, "lava4"); p.put(x + (x < 16), e + 1, "ink"); p.line(x - 1, e - 1, x + 2, e - 1, "plaster0")
    p.grid(12, e + 3, [".000000.", "0@00@0@0"], legend("plaster"))
    return p.ground_shadow(17, 28, 10, 2.5)
monster("Mushroom Brute", both(mushroom_brute))

# ---------------------------------------------------------------------------
# Group 2: insects, snake, goblin, orc, wolf, boar
# ---------------------------------------------------------------------------
def thin_legs(p, paths, c="dark0"):
    """Legs one pixel thin, behind the finished body, without an outline."""
    q = Pic(p.w, p.h)
    for pts in paths:
        for a, b in zip(pts, pts[1:]): q.line(*a, *b, c)
    p.behind(q)

def stag_beetle(k):
    p = Pic(16, 16)
    p.ball(8, 6.8, 5.2, 4.8, "teal", 1, 5); p.line(8, 2, 8, 11, "teal0")
    for x, y in ((5, 4), (6, 3), (5, 5)): p.put(x, y, "teal5")
    p.put(10, 6, "teal4"); p.put(11, 8, "teal3")
    p.grid(3, 10, (["..123321..", ".1r2332r1.", "4..2221..3", "44......32", ".444..322."], ["..123321..", ".1r2332r1.", "4..2221..3", "44......32", "44......32"])[k], legend("gold", r="lava4", **{"1": "dark1", "2": "dark2", "3": "gold3"}))
    p.outline(); L = []
    for s in (-1, 1):
        for i in range(3):
            up = (i + k + (s > 0)) % 2; x = 7.5 + s * 5
            L.append([(x, 5 + i * 3), (x + s * 2.4, 4 + i * 4 - up)])
    thin_legs(p, L); return p.ground_shadow(9, 12.6, 6.5, 2)
monster("Stag Beetle", both(stag_beetle))

def scorpion(k):
    p = Pic(32, 32); t = k * 2
    for s in (-1, 1):
        for i in range(3):
            up = (i + k + (s > 0)) % 2
            layer(p, lambda q: limb(q, [(16 + s * 4, 19 + i * 2), (16 + s * (9 + i * .5), 17.5 + i * 2.4 - up), (16 + s * (12 - i), 23 + i * 2 - up * 1.5)], .9, .5, "autumn", 1, 3))
    layer(p, lambda q: limb(q, [(17, 17), (23, 13), (23, 6), (17 - t, 3.5 + t * .5), (14 - t, 6 + t)], 2.9, 1.7, "autumn", 1, 5, bands=4))
    layer(p, lambda q: q.poly([(12.5 - t, 5 + t), (16.5 - t, 6 + t), (13 - t, 12 + t)], lambda x, y: "purple4" if x < 14 - t else "purple2"))
    layer(p, lambda q: limb(q, [(16, 16), (16, 24)], 4.6, 5, "autumn", 1, 5, bands=3))
    for s in (-1, 1):
        y = 24 - (2 if (s < 0) == (k == 0) else 0)
        layer(p, lambda q: limb(q, [(16 + s * 4, 23), (16 + s * 9, 24), (16 + s * 9, y + 1)], 1.3, 1.5, "autumn", 1, 4))
        def claw(q):
            q.ball(16 + s * 9.5, y + 1, 3.6, 3.2, "autumn", 1, 5); q.line(16 + s * 9 - (s < 0), y + 2, 16 + s * 9 - (s < 0), y + 5, None)
            for yy in range(y + 2, y + 5): q.a[yy, 15 + s * 9 + (s > 0)] = 0
        layer(p, claw)
    for x in (13, 17): p.rect(x, 24, 2, 2, "ink"); p.put(x, 24, "purple4")
    p.put(14, 27, "bone4"); p.put(17, 27, "bone4")
    return p.ground_shadow(18, 27, 12, 3.2)
monster("Dune Scorpion", both(scorpion))

def web_spider(k):
    """A jumping spider: short striped legs, huge front eyes."""
    p = Pic(32, 32); y = 19 + k
    for s in (-1, 1):
        for i, (kx, ky, fx, fy) in enumerate(((9, -9, 12, -3), (11, -5, 13.4, 3), (10.5, -1, 12.5, 8))):
            up = ((i + k + (s > 0)) % 2) * 2
            layer(p, lambda q: limb(q, [(16 + s * 4, y - 1 + i), (16 + s * kx, y + ky - up * .5), (16 + s * fx, 18 + fy - up)], 1.6, .8, "copper", 1, 4, bands=4, band_ramp="dark"))
    def back(q):
        q.ball(16, y - 6, 7.4, 6.6, "dark", 2, 5)
        for j, w in ((-11, 2), (-9, 4), (-6, 5)): q.line(16 - w, y + j + 1, 15.5, y + j, "copper4"); q.line(16, y + j, 15 + w, y + j + 1, "copper3")
    layer(p, back)
    layer(p, lambda q: q.ball(16, y + 2, 6.8, 5, "copper", 1, 5))
    for s in (-1, 1): up = k if s < 0 else 1 - k; layer(p, lambda q: limb(q, [(16 + s * 4, y + 5), (16 + s * 6, y + 6 - up), (16 + s * 5.5, 27.6 - up * 2)], 1.5, 1.1, "copper", 1, 4, bands=3, band_ramp="dark"))
    for x in (12, 17): p.oval(x + 1.5, y + 2.5, 2, 2, "ink"); p.put(x + 1, y + 1, "snow5"); p.put(x + 2, y + 3, "red3")
    for x in (10, 21): p.rect(x, y, 1, 2, "ink"); p.put(x, y, "red4")
    p.line(14, y + 6, 14, y + 7, "bone5"); p.line(17, y + 6, 17, y + 7, "bone4")
    return p.ground_shadow(17.4, 27.4, 11.5, 2.7)
monster("Web Spider", both(web_spider))

def hood_snake(k):
    p = Pic(32, 32); w = k * 2
    layer(p, lambda q: limb(q, [(24, 22), (29, 20), (28, 16 + w), (30, 14 + w)], 1.7, .5, "sand", 1, 4))
    layer(p, lambda q: limb(q, [(7, 25), (12, 28), (20, 28), (25, 25), (21, 21.5), (12, 21.5), (7, 25)], 2.6, 2.6, "sand", 1, 4, bands=5, band_ramp="teal"))
    layer(p, lambda q: limb(q, [(20, 23), (12, 24), (11, 20), (18, 17), (16 - w, 11)], 2.8, 2.4, "sand", 1, 4, bands=5, band_ramp="teal"))
    hx = 15 - w
    def hood(q):
        q.poly([(hx - 3, 4), (hx + 4, 4), (hx + 8, 9), (hx + 7, 14), (hx + 2.5, 18), (hx - 1.5, 18), (hx - 6, 14), (hx - 7, 9)], lambda x, y: tone("teal", 3.6 - (x - hx) * .16 - (y - 4) * .06))
    layer(p, hood)
    for y in range(9, 18):
        p.rect(hx - 2 + (y > 15), y, 5 - 2 * (y > 15), 1, "sand3" if y % 2 else "sand2"); 
    for x in (hx - 5, hx + 5): p.rect(x, 10, 1, 3, "straw4")
    layer(p, lambda q: q.ball(hx + .5, 6, 4.6, 3.4, "sand", 1, 5))
    for x in (hx - 3, hx + 2): p.rect(x, 5, 2, 2, "red3"); p.put(x + (x < hx), 6, "ink")
    if k: p.line(hx, 9, hx, 11, "red3"); p.put(hx - 1, 12, "red3"); p.put(hx + 1, 12, "red3")
    else: p.put(hx - 1, 8, "bone5"); p.put(hx + 1, 8, "bone5")
    return p.ground_shadow(17.5, 27.5, 12.5, 3)
monster("Hooded Viper", both(hood_snake))

def goblin():
    l = legend("moss red wood", y="straw5", g="moss0")
    def head(q, v, k):
        if v == "left":
            q.grid(8, 8, ["....1111......", "...344332.....", "..34554332....", "..34444433.332", "..3yy44333221.", "..#y4433221...", "4454443321....", "34444433......", ".0@00332......", "...33322......"], l); return
        rows = [".......344332.......", "43....34554332....32", "3443.3455443332.3321", ".3344444443333333221", "..2234yy44yy332211..", ".....3y#44#y332.....", ".....2445443321.....", "......30@00@01......", ".......333221......."]
        if v == "up": rows = rows[:4] + ["..2234444433332211..", ".....3444333322.....", ".....2443333221.....", "......23333221......", "........2221........"]
        q.grid(6, 9, rows, l); q.grid(13, 7, [".1.21.", "112211", ".1221."], legend("red"))
    def body(q, v, k):
        q.grid(11 if v != "left" else 12, 17, {"down": ["..344432..", ".nno33lll.", ".nnn43lll.", ".mnn33llk.", ".KKKyKKKK.", ".bccccbbb.", "..b.cb.b.."], "up": ["..344432..", ".nnnnmlll.", ".nnnmmlll.", ".mnmmmllk.", ".KKKKKKKK.", ".bccccbbb.", "..bcb.bb.."], "left": [".3443...", ".nnmll..", ".nnmll..", ".nmmlk..", ".KKKKK..", ".cccbb..", ".b.cb..."]}[v], l)
    def club(q, x, y, v, k):
        d = 1 if v == "up" else -1
        ex, ey = (x - 5, y - 8) if v == "left" else (x + d * 3, y - 9)
        limb(q, [(x + .5, y + 2), (ex, ey)], .9, 2.7, "wood", 1, 4)
        for a, b in ((0, -2), (2, 1), (-2, 1)): q.put(ex + a, ey + b, "iron5"); q.put(ex + a, ey + b + 1, "iron3")
    return biped(body, head, hip=(2.7, 23), leg=(1.2, "moss"), sh=(4.4, 18.5), arm=(1.1, "moss"), al=5, ao=2, weapon=club, footw=1.4, stride=3)
monster("Goblin Clubber", goblin())

def orc():
    l = legend("roofgreen dark iron red", y="lava4")
    def head(q, v, k):
        q.grid(11, 4, {"down": ["....Zb....", "...abb....", "..344432..", ".34554332.", "3344433322", "3000330022", "32y#3#y322", "3344433221", "@233332@21", "@100001@1.", ".2333221.."],
                       "up": ["....Zb....", "...abb....", "..3abb32..", ".345ab332.", "3344ab3322", "3344333322", "3443333222", "3333332221", "2333322211", ".23322211.", "..222221.."],
                       "left": ["....bb....", "...Zabb...", "..344abb..", ".34554332.", "3344433322", "0003433322", "#y44333222", "4444332221", "3@33332221", "0@00322211", ".333222..."]}[v], l)
    def body(q, v, k):
        w = 6 if v == "left" else 8
        q.ball(16, 18.5, w, 6, "roofgreen", 1, 5)
        if v != "left": q.line(10, 14, 21, 22, "wood1", 2); q.line(10, 14, 21, 21, "wood3")
        for y in range(21, 24): q.rect(16 - w + 1, y, w * 2 - 2, 1, ("wood3", "wood2", "wood1")[y - 21])
        q.rect(15, 21, 3, 3, "gold3"); q.put(15, 21, "gold5"); q.put(17, 23, "gold2")
        q.poly([(12, 24), (20, 24), (19, 28), (16, 27), (13, 28)], lambda x, y: "red2" if x < 16 else "red1")
    def axe(q, x, y, v, k):
        d = 1 if v == "up" else -1
        tx = x - 4 if v == "left" else x + d; ty = y - 8 if v == "left" else y - 11
        q.line(x, y + 3, tx, ty, "wood3"); q.line(x + 1, y + 3, tx + 1, ty, "wood2")
        q.poly([(tx + d, ty), (tx + d * 3.6, ty - 2), (tx + d * 4.2, ty + 3), (tx + d * 3.4, ty + 7), (tx + d, ty + 4)], lambda x, y: "iron5" if abs(x + .5 - tx) > 2.6 else "iron3"); q.rect(tx + (d < 0), ty + 1, 2, 2, "iron2")
    def over(p, v, k, by):
        if v == "left": return
        x = 22 if v == "down" else 9
        layer(p, lambda q: (q.ball(x + .5, 15, 3.2, 2.8, "iron", 1, 5), q.line(x + .5, 11, x + .5, 12, "bone4")))
    return biped(body, head, hip=(3.6, 24), leg=(2, "dark"), foot="wood", sh=(7, 16), arm=(1.9, "roofgreen"), al=7, ao=1, weapon=axe, over=over, shadow=(10, 2.6))
monster("Orc Axeman", orc())

def quad(ramp, body, head, tail, leg, hips, gy=28, fl=1, shadow=(11, 2.6), chest=None):
    """A four-legged walker: 6 pictures. leg: (r, ramp, foot ramp); hips: {'left': (front x, back x, y), 'down': (front dx, back dx, y)}."""
    out = []
    for v in ("down", "up", "left"):
        for k in (0, 1):
            p = Pic(32, 32)
            def paw(x, y0, up, dark, sx=0):
                def d(q):
                    limb(q, [(x, y0), (x + sx * .3 + (.6 if v == "left" else 0), (y0 + gy) / 2), (x + sx, gy - 1.4 - up)], leg[0] * 1.35, leg[0], leg[1], 0 if dark else 1, 2 if dark else 4)
                    q.oval(x + sx - (.8 if v == "left" else 0), gy - 1 - up, leg[0] + .9, 1.3, leg[2] + ("2" if dark else "3"))
                layer(p, d)
            if v == "left":
                f, b, y = hips["left"]; s = 2.6 if k else -.8
                paw(f + 2, y, 0, True, s); paw(b + 2, y, 1 if k else 0, True, -s)
                layer(p, lambda q: tail(q, v, k)); layer(p, lambda q: body(q, v, k))
                paw(f, y, 0, False, -s); paw(b, y, 0, False, s); layer(p, lambda q: head(q, v, k), 0, k)
            else:
                f, b, y = hips["down"]; A, B = (b, f) if v == "down" else (f, b)
                for i in (-1, 1): paw(16 + i * A, y, 2 if (i > 0) == (k == 0) else 1, True)
                if v == "down": layer(p, lambda q: tail(q, v, k))
                else: layer(p, lambda q: head(q, v, k), 0, k)
                layer(p, lambda q: body(q, v, k))
                for i in (-1, 1): paw(16 + i * B, y + 1, 2 if (i < 0) == (k == 0) else 0, False)
                if v == "down": layer(p, lambda q: head(q, v, k), 0, k)
                else: layer(p, lambda q: tail(q, v, k))
            p.ground_shadow(17.5, gy - .6, shadow[0] if v == "left" else shadow[0] * .75, shadow[1]); out.append(p)
    return out

def wolf():
    l = legend("slate snow", r="lava4")
    def body(q, v, k):
        if v == "left":
            limb(q, [(24, 18), (18, 18.4), (12, 17.5)], 4.2, 5.4, "slate", 1, 4)
            for x, y in ((9, 12), (11, 11), (13, 12), (15, 12), (18, 13)): q.poly([(x, y + 3), (x + 4, y - .5), (x + 4, y + 4)], "slate3" if x < 14 else "slate2")
            for x in range(12, 22): q.put(x, 22, "snow1") if q.solid(x, 22) else None
        else:
            q.ball(16, 18.5, 5.8, 6.4, "slate", 1, 4)
            if v == "down": q.poly([(12, 17), (20, 17), (18, 23), (16, 25), (14, 23)], "snow2"); q.poly([(13, 17), (16, 17), (16, 23)], "snow3")
            else: q.line(16, 13, 16, 20, "slate1"); q.line(14, 14, 14, 18, "slate4")
    def head(q, v, k):
        if v == "left": q.grid(2, 7, [".......3..2..", "......34.32..", ".....3443322.", "...3444443332", "..34r#4443332", "##34444433322", "#b3344433332.", ".@c@bb33322..", "..bccb33221..", "...bbb.22...."], l)
        elif v == "down": q.grid(10, 7, ["3..........2", "34........32", "3b3.3443.3a2", "3b4344443322", "344454443322", "30r44443r022", "34#r433r#321", ".3344433321.", "..bcc3bba2..", "...c##bb....", "...@b#a@....", "....bba....."], l)
        else: q.grid(10, 8, ["3..........2", "34........32", "343.3443.322", "344344443322", "344444433322", "344443333221", ".3443333221.", "..33332221.."], l)
    def tail(q, v, k):
        if v == "left": limb(q, [(24, 17), (27, 17 + k), (28.6, 21 - k * 5)], 2, .9, "slate", 1, 4); q.put(28, 21 - k * 5, "snow3")
        elif v == "up": limb(q, [(16, 18), (16 + (2 if k else -2), 22), (16 + (3 if k else -3), 26)], 2.2, 1, "slate", 2, 5); q.oval(16 + (3 if k else -3), 26, 1.2, 1.2, "snow3")
    return quad("slate", body, head, tail, (1.3, "slate", "slate"), {"left": (11, 23, 20), "down": (3.4, 4.8, 20)})
monster("Grey Wolf", wolf())

def boar():
    l = legend("wood dark bone flesh", r="lava4")
    def bristle(q, pts):
        for i, (x, y) in enumerate(pts): q.poly([(x - 1.5, y + 3), (x + 1 + i * .3, y - 2.2), (x + 2.5, y + 3)], "dark2" if i % 2 else "dark3")
    def body(q, v, k):
        if v == "left":
            bristle(q, [(9, 8), (12, 7), (15, 6.5), (18, 7), (21, 9), (24, 11)])
            limb(q, [(23, 18), (18, 16.5), (13, 16)], 5.6, 7.4, "wood", 1, 4); q.line(16, 22, 24, 22, "wood1")
            for a in ((15, 13, 17, 14), (19, 16, 21, 17), (22, 14, 24, 15), (17, 19, 19, 20)): q.line(*a, "wood1")
        else:
            q.ball(16, 16, 9, 8.4, "wood", 1, 4); bristle(q, [(12, 9), (14, 8), (16, 7.5), (18, 8), (20, 9)] if v == "down" else [(13, 8), (15, 7), (16, 11), (16, 14)])
    def head(q, v, k):
        if v == "left":
            q.poly([(10, 13), (13, 8), (14, 14)], "wood2"); limb(q, [(12, 18), (8, 20), (5, 21.5)], 5, 2.4, "wood", 1, 4); q.oval(4, 21.8, 1.5, 2.2, "flesh4"); q.put(3, 21, "flesh1"); q.put(3, 23, "flesh1")
            q.grid(6, 19, ["o.", "o.", "no", ".m"], l); q.put(8, 17, "ink"); q.put(9, 17, "lava4"); q.line(7, 15, 10, 16, "wood0")
        elif v == "down":
            for s in (-1, 1): q.poly([(16 + s * 3, 13), (16 + s * 8, 9), (16 + s * 6, 16)], "wood3" if s < 0 else "wood1")
            q.ball(16, 17, 6.2, 5.6, "wood", 1, 4); q.ball(16, 21.5, 3.8, 2.6, "flesh", 2, 5); q.rect(14, 21, 1, 2, "flesh1"); q.rect(17, 21, 1, 2, "flesh1")
            for x in (12, 18): q.rect(x, 16, 2, 1, "lava4"); q.put(x + (x < 16), 16, "ink"); q.line(x - 1 + (x > 16) * 3, 14, x + 2 - (x > 16) * 3, 15, "wood0")
            q.grid(9, 19, ["o...........o", "oo.........on", ".on.......on.", "..n.......m.."], l)
        else: q.ball(16, 13, 5, 5, "wood", 1, 3)
    def tail(q, v, k):
        if v == "left": limb(q, [(26, 15), (28.6, 14 + k * 2), (28.4, 18 + k)], .9, .7, "wood", 1, 4)
        elif v == "up": limb(q, [(16, 16), (17 - k * 2, 18), (16 + (2 if k else -1), 21)], .9, .9, "wood", 2, 5)
    return quad("wood", body, head, tail, (1.5, "wood", "dark"), {"left": (11, 23, 21), "down": (4.6, 5.8, 21)}, shadow=(13, 2.8))
monster("Tusk Boar", boar())

# ---------------------------------------------------------------------------
# Group 3: lizard, harpy, mummy, armor, mimic, candle, eye, golem, ice
# ---------------------------------------------------------------------------
def feathers(q, x, y, s, lift, ramp, L, n=6, r=1.7, spread=1.5):
    """A feathered wing from the shoulder. s: side (-1 left), lift: angle of the first feather (radians, up)."""
    for i in reversed(range(n)):
        a = lift - spread * i / (n - 1); l = L * (1 - .085 * i)
        limb(q, [(x, y), (x + s * math.cos(a + .25) * l * .55, y - math.sin(a + .25) * l * .55), (x + s * math.cos(a) * l, y - math.sin(a) * l)], r * 1.3, r * .7, ramp, 1 + (i % 2) * .6, 4 if s < 0 else 3)

def skin_wing(q, root, joint, tips, ramp, lo=1):
    """A bat or dragon wing: skin between long fingers."""
    pts = [root, joint]
    for i, t in enumerate(tips):
        pts.append(t)
        if i + 1 < len(tips): u = tips[i + 1]; pts.append(((t[0] + u[0]) / 2 * .78 + joint[0] * .22, (t[1] + u[1]) / 2 * .78 + joint[1] * .22))
    span = max(abs(t[0] - joint[0]) + abs(t[1] - joint[1]) for t in tips)
    q.poly(pts, lambda x, y: tone(ramp, lo + 2 - (abs(x - joint[0]) + abs(y - joint[1])) / span * 1.6))
    for t in tips: q.line(*joint, *t, tone(ramp, lo + 2))
    limb(q, [root, joint], 1.3, 1, ramp, lo + 1, 5)

def lizard():
    l = legend("leaf straw iron red", r="red3", y="lava4")
    def head(q, v, k):
        if v == "left": q.grid(6, 5, ["......rrr....", ".....344rr...", "....345443r..", "..3344y#443r.", "34444444433r.", "4#44444333rr.", "@30@0@3332r..", ".222223332...", "......2332..."], l)
        else: q.grid(11, 3, {"down": ["....rr....", "...3rr2...", "..344432..", ".34554432.", "3y#443#y32", "3444443332", ".34544332.", ".34444332.", "..3#44#2..", "..@3333@..", "...2222..."],
                             "up": ["....rr....", "...3rr2...", "..34rr32..", ".345rr432.", "3444rr3332", "3443rr3322", ".344rr332.", ".343rr322.", "..33rr22..", "...3rr2..."]}[v], l)
    def body(q, v, k):
        w = 4.4 if v == "left" else 5.6
        q.ball(16, 18, w, 5.6, "leaf", 1, 4)
        for y in range(13, 22):
            for x in range(10, 23):
                if q.solid(x, y) and y < 19: q.put(x, y, tone("iron", 4.6 - (x - 10) * .24 - (y == 18) * 1.4 + (y == 13) * .5))
        if v == "down": q.line(16, 14, 16, 17, "iron2"); q.put(14, 15, "iron5")
        q.rect(11, 19, 10, 1, "wood2"); q.rect(15, 19, 2, 1, "gold4")
        for x in range(11, 21):
            if q.solid(x, 18): q.rect(x, 20, 1, 3 + (x % 3 == 0), ("wood3", "wood2", "wood2")[x % 3])
    def tail(q, v, k):
        w = 2 if k else -2
        if v == "left": limb(q, [(18, 21), (23, 24), (28, 23 + w)], 2.4, .7, "leaf", 1, 4, bands=3)
        elif v == "up": limb(q, [(16, 20), (16 + w, 25), (16 - w * 1.5, 28.5)], 2.2, .8, "leaf", 1, 4, bands=3)
        else: limb(q, [(18, 22), (24, 25), (26 + w * .7, 21)], 2, .7, "leaf", 1, 3, bands=3)
    def spear(q, x, y, v, k):
        dx = -3 if v == "left" else 0; top = y - 13
        q.line(x, y + 6, x + dx, top + 3, "wood3"); x += dx
        q.grid(x - 1, top - 2, [".5.", ".5.", "543", "543", ".4.", "rrr"], l if 0 else legend("iron", r="red3"))
    def shield(q, x, y, v, k):
        x += {"down": 1, "up": -1, "left": -2}[v]; w = 2.6 if v == "left" else 3.6
        q.poly([(x - w, y - 5), (x + w, y - 5), (x + w, y), (x, y + 5), (x - w, y)], lambda a, b: "gold3" if a < x else "gold2")
        if v != "up": q.poly([(x - w + 1.4, y - 3.6), (x + w - 1.4, y - 3.6), (x + w - 1.4, y - .6), (x, y + 3), (x - w + 1.4, y - .6)], "teal2"); q.put(x - 1, y - 3, "teal4")
    return biped(body, head, hip=(3, 23), leg=(1.5, "leaf"), sh=(5.4, 15), arm=(1.3, "leaf"), al=6, ao=1.6, weapon=spear, off=shield, behind=tail, footw=1.7)
monster("Lizard Guard", lizard())

def harpy(k):
    p = Pic(32, 32); y = 13 + k * 2
    for s in (-1, 1): layer(p, lambda q: feathers(q, 16 + s * 2.5, y + 2, s, -.15 if k else 1.0, "teal", 11.6, 7, 1.6, 1.0 if k else 1.45))
    for s in (-1, 1): layer(p, lambda q: limb(q, [(16, y + 10), (16 + s * 2, y + 15)], 1.5, 1, "teal", 1, 3, bands=2))
    layer(p, lambda q: limb(q, [(16, y + 3), (16, y + 8)], 3.5, 3.8, "teal", 1, 5))
    for s in (-1, 1): layer(p, lambda q: (limb(q, [(16 + s * 2.4, y + 9), (16 + s * 3.2, y + 13)], 1.2, .8, "straw", 2, 4), q.grid(16 + s * 3 - 2, y + 13, ["3434", "3.4.", "2.2."], legend("straw"))))
    for x, yy in ((14, 5), (17, 5), (15, 7), (13, 8), (18, 8), (16, 9)): p.line(x, y + yy, x + 1, y + yy, "teal5" if x < 16 else "teal3")
    layer(p, lambda q: q.grid(10, y - 9, ["...3...32...", ".3.44.332.2.", "..45443322..", ".4554433221.", "344bccba3221", "34bcddcba321", "3b#rcc#rb221", "34dcccbba21.", ".4c@00@a22..", "3..bccb..2..", "2........1.."] if k else ["..3...3..2..", "..44.433.2..", ".4544433321.", ".4554433221.", "344bccba3221", "34bcddcba321", "3b#rcc#rb221", "34dcccbba21.", "34c@00@a221.", ".3.bccb.21..", "..2.....1..."], legend("red skin", r="straw5")))
    return p
monster("Storm Harpy", both(harpy))

def mummy():
    l = legend("bone dark", g="crystal4")
    def head(q, v, k):
        d = {"down": ["..455433..", ".45544332.", "3222222221", "4555443332", "abbbab2332", "agbbag3221", "3332222111", "4554443332", ".44433321.", "..222211.."],
             "up": ["..455433..", ".45544332.", "2222333321", "4554443332", "4443322221", "2223344332", "4554443321", "3322222111", ".44433321.", "..222211.."],
             "left": ["..455433..", ".45544332.", "3222222221", "4554443332", "aabbb44332", "agbbb33221", "2222244332", "4554443321", ".44333221.", "..222211.."]}[v]
        q.grid(11, 5, d, l)
        if v != "left": q.line(21, 12, 23, 14 + k * 2, "bone3"); q.put(23, 15 + k * 2, "bone2")
        else: q.line(20, 12, 23, 13 + k, "bone3")
    def body(q, v, k):
        limb(q, [(16, 16), (16, 22)], 4 if v == "left" else 5, 4 if v == "left" else 4.4, "bone", 1, 5, bands=3)
        q.line(12, 20, 19, 16, "bone1"); q.line(13, 19, 19, 15, "bone4")
        if v == "down": q.grid(14, 17, ["g4", "3g"], l); q.put(14, 17, "gold4"); q.put(15, 18, "gold3")
    def hands(v, k):
        if v == "left": return [(8 + k, 17), (7.5 - k, 15)]
        m = -1 if v == "down" else 1; y = 18 if v == "down" else 17
        return [(16 + m * 7, y + k * 2), (16 - m * 7, y + 2 - k * 2)]
    def strip(q, x, y, v, k):
        if v == "left": x += 1
        q.line(x, y, x + (1 if k else -1), y + 7, "bone3"); q.put(x + (1 if k else -1), y + 7, "bone4")
    return biped(body, head, hip=(2.6, 23), leg=(1.5, "bone"), sh=(5, 16), arm=(1.4, "bone"), hands=hands, off=strip, stride=2.6, lift=1, footw=1)
monster("Tomb Mummy", mummy())

def armor():
    l = legend("iron blue", g="crystal4", w="crystal5")
    def head(q, v, k):
        d = {"down": ["....cb....", "...dccb...", "..45dc43..", ".4554c332.", "4555443332", "5000000002", "40wg00wg02", "4555443332", "4505040321", ".45443321.", "..333221.."],
             "up": ["....cb....", "...dccb...", "..45dc43..", ".455dc332.", "4554dc3332", "4554dc3332", "4444cb3322", "4443cb3321", "3333bb2221", ".33322221.", "..222211.."],
             "left": ["...dccba..", "..dcccbba.", "..4554.cba", ".45544332b", "4555443332", "0000044332", "wg00443332", "4444443322", "5050433321", ".44433321.", "..333221.."]}[v]
        q.grid(11, 3 - k, d, l)
    def body(q, v, k):
        w = 4.6 if v == "left" else 6
        q.oval(16, 14.6, 3.4, 1.4, "crystal1"); q.oval(16, 14.6, 2, .8, "crystal4")
        q.ball(16, 18, w, 3.8, "iron", 1, 5); q.poly([(12, 20), (20, 20), (21, 25), (11, 25)] if v != "left" else [(13, 20), (19, 20), (20, 25), (12, 25)], lambda x, y: tone("iron", 4 - (x - 11) * .3 - (y % 2) * .9))
        q.rect(13, 20, 7, 1, "gold3")
        if v == "down": q.grid(14, 16, ["5.3", ".5.", ".4."], legend("gold"))
    def sword(q, x, y, v, k):
        d = 1 if v == "up" else -1
        if v == "left": q.line(x, y, x - 6, y - 10, "iron4", 2); q.line(x, y, x - 6, y - 10, "iron5"); q.line(x - 4, y - 1, x + 1, y - 3, "gold3"); return
        q.line(x, y, x + d, y - 14, "iron3", 2); q.line(x, y, x + d, y - 14, "iron5"); q.rect(x - 2, y - 2, 6, 1, "gold3"); q.rect(x, y + 1, 2, 2, "gold2")
    def over(p, v, k, by):
        for s in ((-1, 1) if v != "left" else (0,)): layer(p, lambda q: (q.ball(16 + s * 7 + (s == 0), 15.5, 3, 2.6, "iron", 2, 5), q.put(16 + s * 7, 13, "gold4")), 0, by)
    return biped(body, head, hip=(3.2, 24), leg=(1.7, "iron"), sh=(6.6, 16), arm=(1.5, "iron"), hand="blue", al=6, ao=1.4, weapon=sword, over=over, footw=1.1, stride=3)
monster("Hollow Armor", armor())

def mimic(k):
    p = Pic(32, 32); o = 0 if k == 0 else 4; t = 9 - o
    p.rect(5, t + 5, 22, 20 - t - 4, "dark0"); p.oval(16, 17, 8, 3, "flesh1")
    for x in (10, 19): p.rect(x, t + 8 - (k == 0), 3, 2 + k, "lava4"); p.put(x + 1 , t + 8 - (k == 0) + k, "lava1")
    def lid(q):
        for x in range(4, 28):
            c = (x - 15.5) / 12; h = round(2.2 * c * c)
            for y in range(t - 3 + h, t + 6): q.put(x, y, tone("wood", 4.6 - (y - t + 3) * .35 - (x - 4) * .05 - (1.6 if (y - t) % 4 == 2 else 0)))
        q.rect(4, t + 4, 24, 2, "gold3"); q.rect(4, t + 4, 24, 1, "gold4")
        for x in (6, 23): q.rect(x, t - 1, 3, 6, "gold3"); q.rect(x, t - 1, 1, 6, "gold5")
    layer(p, lid)
    for i, x in enumerate(range(6, 26, 4)): p.rect(x, t + 6, 3, 1, "bone5"); p.put(x + 1, t + 7, "bone4"); p.put(x + 1, t + 8, "bone3")
    def box(q):
        for y in range(19, 28):
            for x in range(5, 27): q.put(x, y, tone("wood", 3.7 - (x - 5) * .06 - (1.5 if (y - 19) % 3 == 2 else 0)))
        q.rect(4, 19, 24, 2, "gold3"); q.rect(4, 19, 24, 1, "gold5")
        for x in (6, 23): q.rect(x, 20, 3, 8, "gold2"); q.rect(x, 20, 1, 8, "gold4")
        for x in (5, 22): q.grid(x, 27, ["5454", "3.3."], legend("bone"))
    layer(p, box)
    for x in range(8, 26, 4): p.rect(x, 18, 3, 1, "bone4"); p.put(x + 1, 17, "bone5"); p.put(x + 1, 16, "bone5" if k else "bone4")
    layer(p, lambda q: limb(q, [(16, 17), (17, 21), (18 + k * 3, 24), (20 + k * 5, 25 - k * 2)], 2.4, 1.6, "flesh", 2, 5))
    return p.ground_shadow(18, 28, 13, 2.8)
monster("Mimic Chest", both(mimic))

def candle(k):
    p = Pic(16, 16); l = legend("plaster lava", r="red2", **{"#": "ink"})
    p.grid(4, 0 + k, (["...d....", "..dc....", "..dec...", "..eed...", "...#...."], ["....c...", "...cd...", "..ced...", "..dee...", "...#...."])[k], legend("plaster lava"))
    h = 13 - (5 + k)
    p.tube(4, 5 + k, 7, h, "plaster", 2, 5); p.rect(5, 5 + k, 5, 1, "plaster5")
    for x, n in ((4, 4), (6, 2), (9, 5), (10, 3)): p.rect(x, 5 + k, 1, n, "plaster4" if x < 8 else "plaster3"); p.put(x, 5 + k + n, "plaster2")
    e = 8 + k
    p.put(5, e, "ink"); p.put(8, e, "ink"); p.put(5, e + 1, "ink"); p.put(8, e + 1, "ink"); p.grid(5, e + 3 - k, ["####", ".##."] if k else [".##."], l)
    for s, x in ((-1, 3), (1, 11)): up = (s < 0) == (k == 0); p.put(x, 9 + k, "plaster4"); p.put(x + s, 8 + k if up else 10 + k, "plaster3")
    p.grid(2, 12, ["33444322222"[:11], ".323332221."], legend("gold")); p.outline()
    return p.ground_shadow(8.6, 13.6, 6.4, 1.7)
monster("Candle Creep", both(candle))

def gazer(k):
    p = Pic(32, 32); y = 15 + k * 2
    for s in (-1, 1):
        j = (16 + s * 10, y - 10) if not k else (16 + s * 11, y - 4)
        T = [(16 + s * 13.2, y - 5), (16 + s * 12.8, y + 1), (16 + s * 10, y + 3)] if not k else [(16 + s * 13.2, y + 3), (16 + s * 12, y + 8), (16 + s * 8.5, y + 8)]
        layer(p, lambda q: skin_wing(q, (16 + s * 5, y - 3), j, T, "blossom", 1 if s > 0 else 1.6))
    for i, x in enumerate((12, 16, 20)): layer(p, lambda q: limb(q, [(x, y + 6), (x + (1 if (i + k) % 2 else -1.5), y + 10), (x + (-1.5 if (i + k) % 2 else 1.5), y + 13 - (i != 1) * 2)], 1.2, .6, "blossom", 1, 4))
    layer(p, lambda q: q.ball(16, y, 8.4, 8, "snow", 1, 5))
    for a in ((9, 2, 11, 1), (10, 5, 12, 3), (22, 3, 20, 2), (21, 6, 19, 4), (14, 7, 14, 5)): p.line(a[0], y + a[1], a[2], y + a[3], "red4")
    p.ball(15.5, y + .6, 4.6, 4.6, "lava", 2, 5); p.oval(15.5, y + .6, 1.3, 3.5, "ink"); p.rect(13, y - 2, 2, 2, "snow5")
    def lid(q):
        q.ball(16, y - .4, 8.9, 8.4, "blossom", 1, 5)
        for yy in range(32):
            for x in range(32):
                if yy > y - 4 + k * 1.5 + abs(x - 15.5) * .18: q.a[yy, x] = 0
    layer(p, lid)
    for s in (-1, 1): p.line(16 + s * 3, y - 8, 16 + s * 5, y - 11, "blossom1")
    return p
monster("Winged Gazer", both(gazer))

def rock(q, pts, ramp="stone", seed=1):
    """A cut stone: lit top left, dark bottom right, a few chips."""
    cx = sum(a[0] for a in pts) / len(pts); cy = sum(a[1] for a in pts) / len(pts); r = max(max(abs(a[0] - cx), abs(a[1] - cy)) for a in pts)
    q.poly(pts, lambda x, y: tone(ramp, 3.1 - (x - cx) / r * .9 - (y - cy) / r * 1.5 + (noise(x // 2, y // 2, seed) - .5) * .8))

def golem(k):
    p = Pic(32, 32); b = k
    for s in (-1, 1): up = (2 if (s < 0) == (k == 0) else 0); layer(p, lambda q: rock(q, [(16 + s * 2, 22), (16 + s * 7, 22), (16 + s * 8.5, 28 - up), (16 + s * 2, 28 - up)], "warmstone", 3))
    layer(p, lambda q: rock(q, [(9, 10 + b), (16, 8 + b), (24, 10 + b), (25, 16 + b), (21, 23), (11, 23), (7, 16 + b)], "warmstone", 2))
    for a in ((19, 14, 21, 17), (21, 17, 19, 20), (11, 18, 13, 20)): p.line(a[0], a[1] + b, a[2], a[3] + b, "warmstone0")
    p.poly([(13, 17 + b), (15, 14 + b), (18, 17 + b), (15.5, 20 + b)], "lava3"); p.poly([(14, 17 + b), (15.5, 15.4 + b), (17, 17 + b), (15.5, 18.6 + b)], "lava5")
    for s in (-1, 1):
        u = (s < 0) == (k == 0); hy = 13 if u else 22
        layer(p, lambda q: rock(q, [(16 + s * 8, 12 + b), (16 + s * 12, 11 + b), (16 + s * 13, hy - 1 if not u else 16), (16 + s * 9, hy if not u else 17)], "warmstone", 5))
        layer(p, lambda q: rock(q, [(16 + s * 7.5, hy - 3), (16 + s * 11, hy - 5), (16 + s * 14.2, hy - 3), (16 + s * 14, hy + 2), (16 + s * 11, hy + 4), (16 + s * 8, hy + 2)], "warmstone", 7))
    layer(p, lambda q: rock(q, [(11, 5 + b), (14, 2 + b), (19, 3 + b), (21, 7 + b), (19, 12 + b), (13, 12 + b)], "warmstone", 9))
    p.rect(12, 7 + b, 8, 1, "warmstone0"); p.rect(13, 8 + b, 2, 1, "lava4"); p.rect(17, 8 + b, 2, 1, "lava4")
    for x, y, n in ((12, 4, 4), (13, 3, 4), (10, 10, 5), (21, 11, 3), (9, 11, 3)): p.rect(x, y + b, n, 1, "moss4" if x < 15 else "moss3"); p.put(x + 1, y + b + 1, "moss3")
    return p.ground_shadow(17.5, 27.8, 12, 3)
monster("Rubble Golem", both(golem))

def ice_crawler(k):
    p = Pic(32, 32); y = 19 + k
    def shard(x0, y0, x1, y1, w):
        def d(q):
            a = math.atan2(y1 - y0, x1 - x0); nx, ny = -math.sin(a) * w, math.cos(a) * w; mx, my = x0 + (x1 - x0) * .65, y0 + (y1 - y0) * .65
            q.poly([(x0 + nx, y0 + ny), (mx + nx, my + ny), (x1, y1), (mx - nx, my - ny), (x0 - nx, y0 - ny)], "ice3" )
            lft = 1 if nx < 0 else -1
            q.poly([(x0, y0), (x0 + nx * lft, y0 + ny * lft), (mx + nx * lft, my + ny * lft), (x1, y1)], "ice5"); q.poly([(x0, y0), (x0 - nx * lft, y0 - ny * lft), (mx - nx * lft, my - ny * lft), (x1, y1)], "ice2"); q.line(x0, y0, x1, y1, "ice4")
        layer(p, d)
    g = k * 1.5
    for a in ((16, y, 6 - g, 8 + k, 2.4), (16, y, 26 + g, 9 + k, 2.4), (16, y, 11 - g * .6, 3 + k * 2, 2.8), (16, y, 22 + g * .6, 4 + k * 2, 2.6), (16, y, 16, 2 + k, 3)): shard(*a)
    for s in (-1, 1):
        for i, (dx, f) in enumerate(((7, 26), (10.5, 24))):
            up = ((i + k + (s > 0)) % 2) * 2
            layer(p, lambda q: limb(q, [(16 + s * 5, y + 1), (16 + s * dx, y - 1 - up * .5), (16 + s * (dx + 2), f + 1 - up)], 1.7, .9, "ice", 1, 4))
    layer(p, lambda q: q.ball(16, y + 2, 7.6, 6.2, "ice", 1, 5))
    for x, s in ((11, 1), (18, -1)): p.rect(x, y, 3, 2, "ink"); p.put(x + (s > 0) * 1 + (s < 0), y + 1, "crystal5"); p.put(x + 1, y, "crystal4"); p.line(x - (s < 0) * 0, y - 2 + (s < 0), x + 2, y - 1 - (s < 0), "ice0")
    p.rect(13, y + 4, 6, 2, "ice0"); 
    for x in (13, 15, 17): p.put(x, y + 4, "ice5"); p.put(x + 1, y + 5, "ice5")
    return p.ground_shadow(17.5, 27, 12, 2.8)
monster("Icicle Crawler", both(ice_crawler))

# ---------------------------------------------------------------------------
# Group 4: fire spirit, cactus, jellyfish, imp, zombie, mask doctor, worm
# ---------------------------------------------------------------------------
def burn(q, ramp="lava", steps=(1, 2, 3, 4, 4, 5)):
    """Colors a shape from its edge inwards: fire, light and mist."""
    s = q.a[:, :, 3] == 255; d = np.zeros((q.h, q.w), int); m = s.copy()
    while m.any():
        d[m] += 1; n = np.pad(m, 1); m = m & n[:-2, 1:-1] & n[2:, 1:-1] & n[1:-1, :-2] & n[1:-1, 2:]
    for y in range(q.h):
        for x in range(q.w):
            if d[y, x]: q.put(x, y, ramp + str(steps[min(d[y, x], len(steps)) - 1]))

def fire_spirit(k):
    p = Pic(32, 32); w = 1 if k else -1; q = Pic(32, 32)
    limb(q, [(16, 13), (16 + w, 19), (16 - w * 2, 24), (16 + w * 2, 28.6)], 5.6, .8, "lava")
    q.ball(16, 10.5, 5.6, 5.4, "lava")
    for a in ([(12, 8), (10 + w, 5), (12 + w * 2, 2)], [(16, 7), (16 - w, 4), (17 + w, 1.6)], [(20, 8), (22 + w, 6), (21 + w * 2, 3)]): limb(q, a, 2.6, .5, "lava")
    for s in (-1, 1):
        u = (s < 0) == (k == 0); y = 8 if u else 20
        limb(q, [(16 + s * 4, 16), (16 + s * 9, 17.5), (16 + s * 11, y + 2)], 2.3, 2.6, "lava"); limb(q, [(16 + s * 11, y + 2), (16 + s * 11 - w, y - 2.5)], 2.2, .5, "lava")
    burn(q, steps=(2, 3, 4, 4, 5)); p.stamp(q, 0, 0); p.outline("lava1")
    for x, d in ((12, 1), (18, -1)): p.rect(x, 10, 2, 2, "lava0"); p.put(x + (d > 0), 12, "lava0"); p.put(x - d + (d < 0), 9, "lava0")
    p.grid(13, 14, ["0....0", ".0000."], legend("lava"))
    for x, y in ((5 + k * 2, 25), (26 - k * 3, 26), (24, 27 - k * 3), (8, 22 + k * 5)): p.put(x, y, "lava4"); p.put(x, y - 1, "lava3")
    return p
monster("Blaze Spirit", both(fire_spirit))

def cactus(k):
    p = Pic(32, 32)
    for s in (-1, 1): layer(p, lambda q: q.ball(16 + s * 3.6, 28 - (1 if (s < 0) == (k == 0) else 0), 3, 1.7, "leaf", 1, 4))
    for s in (-1, 1):
        u = (s < 0) == (k == 0)
        layer(p, lambda q: limb(q, [(16 + s * 4, 19), (16 + s * 10, 19 + (0 if u else 1)), (16 + s * 11, 11 if u else 25)], 2.4, 2.5, "leaf", 1, 5))
        for j in range(3): p.put(16 + s * 12, (12 + j * 3) if u else 20 + j * 2, "bone5")
    layer(p, lambda q: limb(q, [(16, 10), (16 + (1 if k else -1) * .5, 18), (16, 24)], 5.8, 6.2, "leaf", 1, 5))
    for x in (11, 14, 18, 21):
        for y in range(7, 29):
            if p.solid(x, y) and p.get(x, y)[:3] in RAMPS["leaf"][1:] and not 11 <= y <= 20: p.put(x, y, "leaf1")
    for x, y in ((12, 8), (16, 8), (20, 9), (12, 23), (16, 22), (20, 23), (14, 26), (18, 26)): p.put(x, y, "bone5"); p.put(x + 1, y + 1, "leaf1")
    for x, s in ((12, 1), (18, -1)): p.rect(x, 12, 3, 3, "ink"); p.put(x + 1, 13, "lava4"); p.line(x - (s > 0), 10 + (s < 0) * 2, x + 2 + (s < 0), 12 - (s < 0) * 2, "leaf0")
    p.grid(12, 17, ["########", "#@#@#@##", ".######."] if k else ["########", ".@#@#@#."], legend("leaf"))
    layer(p, lambda q: q.grid(13, 2, [".34.43.", "3454543", ".34g43.", "..333.."], legend("blossom", g="gold4")))
    return p.ground_shadow(17.5, 28.2, 9, 2.4)
monster("Prickle Brute", both(cactus))

def jelly(k):
    p = Pic(32, 32); w, h, y = (12.2, 8.4, 12) if k else (10, 10.4, 12.5)
    for i, x in enumerate((-7, -3.6, 0, 3.6, 7)):
        g = (1 if (i + k) % 2 else -1) * 2; L = 14 if i % 2 else 11; x *= w / 11
        layer(p, lambda q: limb(q, [(16 + x, y + 2), (16 + x + g, y + 2 + L * .4), (16 + x - g, y + 2 + L * .75), (16 + x + g * .6, y + 3 + L - k * 2)], 1.5 if i % 2 else 1, .6, "blossom" if i % 2 else "blue", 2, 5))
    def bell(q):
        q.ball(16, y, w, h, "blue", 1, 5)
        for yy in range(32):
            for x in range(32):
                if yy > y + 2 + (2 if (x + 1) % 5 < 3 else 1): q.a[yy, x] = 0
        for x in range(32):
            if q.solid(x, int(y + 2)): q.put(x, int(y + 2), "blossom4" if x < 18 else "blossom3")
    layer(p, bell)
    for x, yy in ((10, -3), (14, -6), (19, -5), (22, -1)): p.oval(x + .5, y + yy + .5, 1.3, 1.3, "blue5" if x < 18 else "blue4")
    for x in (12, 18): p.rect(x, int(y) - 1, 2, 3, "blue0"); p.put(x, int(y) - 1, "crystal5")
    return p
monster("Drift Jelly", both(jelly))

def imp(k):
    p = Pic(32, 32); y = 14 - k * 2
    for s in (-1, 1):
        j = (16 + s * 8, y - 5 if not k else y + 2)
        T = [(16 + s * 13.4, y - 7), (16 + s * 13.2, y + 1), (16 + s * 9, y + 7)] if not k else [(16 + s * 13.4, y + 5), (16 + s * 11.5, y + 11), (16 + s * 7, y + 11)]
        layer(p, lambda q: skin_wing(q, (16 + s * 2, y + 4), j, T, "purple", 0 if s > 0 else 1))
    layer(p, lambda q: limb(q, [(17, y + 11), (22, y + 14), (25, y + 11), (24 + k, y + 8)], .9, .6, "red", 1, 4)); p.grid(22 + k, y + 5, ["..0..", ".030.", "03330", ".000."], legend("red"))
    for s in (-1, 1): layer(p, lambda q: limb(q, [(16 + s * 1.8, y + 10), (16 + s * 4, y + 12), (16 + s * (2 + k), y + 15)], 1.5, 1, "red", 1, 4))
    layer(p, lambda q: q.ball(16, y + 8, 3.8, 4.4, "red", 1, 5)); p.oval(16, y + 9, 2, 2.4, "red4")
    layer(p, lambda q: limb(q, [(19, y + 6), (22, y + 8), (21, y + 10)], 1.1, 1.2, "red", 1, 4))
    def fork(q):
        q.line(6, y + 14, 8, y - 1, "iron3"); q.line(7, y + 14, 9, y - 1, "iron2"); q.grid(5, y - 6, ["5..5..4", "5..5..4", "44.4.33", ".44433."], legend("iron"))
    layer(p, fork); layer(p, lambda q: limb(q, [(13, y + 6), (10, y + 8), (7.8, y + 6)], 1.1, 1.4, "red", 1, 4))
    layer(p, lambda q: q.grid(8, y - 8, [".o............n.", "oo............nm", "on............nm", ".on..344443..nm.", ".onn45554433nnm.", "..n4555444332m..", "3..4554444332..2", "3344#y44y#333322", ".3334#44#333322.", "...3444433322...", "...34@00@0321...", "....34@0332.....", "......2221......"], legend("red dark bone", y="straw5")))
    return p
monster("Ember Imp", both(imp))

def zombie():
    l = legend("teal wood flesh roofblue", r="red2", e="bone5", y="lava4", q="flesh4")
    def head(q, v, k):
        d = {"down": [".ab.qrq...", "abbqrqrq2.", "bb3q4qq332", "b444443332", "44eee33y32", "43e#e3#332", "34eee33321", ".343330221", ".300@0@21.", "..40@0021.", "...3322..."],
             "up": [".qrq.bba..", "qrqrqbbba.", "bqqrqbbbaa", "bbqqbbbbaa", "bbbbabbbaa", "abbbabbaaZ", "3abbaba221", ".3ab2a221.", ".33332221.", "..333221..", "...2221..."],
             "left": ["..qrqbb...", ".qrqrqbba.", ".4qqqbbbba", "3444433bba", "4eee4333ba", "4e#e443322", "3eee433321", "4443433221", "@0@0433221", ".0@033222.", "..33222..."]}[v]
        q.grid(10 + k, 4 + k, d, l)
    def body(q, v, k):
        if v == "left": rows = ["..stt..", ".sttsr.", ".rt2sr.", ".ttssr.", ".sst3r.", "bbbbba.", "bcb.ba.", "b.b.b.."]; x = 12
        else: rows = [".sttttssr.", "sttttsssrr", "stt34ssrqr", ".sts32srr.", ".sstts3r..", ".ccbbbbba.", ".bcbbabba.", ".b.bb.b.a."] if v == "down" else [".sttttssr.", "stttssssrr", "sttsss2rqr", ".stss33rr.", ".sssssr2..", ".ccbbbbba.", ".bcbbabba.", ".b.bb.b.a."]; x = 11
        q.grid(x, 15, rows, l)
    def hands(v, k):
        if v == "left": return [(6 - k, 16 + k), (12, 22)]
        m = -1 if v == "down" else 1
        return [(16 + m * 8, 13 + k * 2 if v == "up" else 18 + k), (16 - m * 6.5, 22 - k)]
    return biped(body, head, hip=(2.6, 23), leg=(1.3, "wood"), foot="teal", sh=(4.8, 17), arm=(1.2, "teal"), hands=hands, stride=3, lift=1, footw=1.2)
monster("Moor Zombie", zombie())

def mask_doctor(k):
    p = Pic(32, 32); t = -1 if k else 1; y = 2 * k
    for s in (-1, 1): layer(p, lambda q: q.ball(16 + s * 3, 28 - (1 if (s < 0) == (k == 0) else 0), 2.6, 1.6, "copper", 1, 4))
    layer(p, lambda q: q.poly([(12, 21), (20, 21), (23, 27), (9, 27)], lambda x, yy: ("straw3", "straw4", "straw2")[x % 3] if yy < 26 or x % 2 else None))
    def staff(q):
        x = 26; yy = 6 + (0 if k else 3); q.line(x, yy, x, yy + 18, "wood3"); q.line(x + 1, yy, x + 1, yy + 18, "wood1"); q.grid(x - 2, yy - 4, [".4443.", "444433", "4#4#32", ".4332.", ".4#32."], legend("bone")); q.grid(x - 3, yy + 1, ["r.....b", ".r...b."], legend("bone", r="red3", b="blue3"))
    layer(p, staff); layer(p, lambda q: limb(q, [(20, 20), (24, 21), (26.6, 17 + (0 if k else 3))], 1.2, 1.5, "copper", 1, 4))
    layer(p, lambda q: limb(q, [(12, 20), (6, 21), (4.6, 16 + y * 2)], 1.2, 1.5, "copper", 1, 4))
    for i, (a, c) in enumerate(((-1.05, "blue"), (1.05, "red"), (-.55, "autumn"), (.55, "autumn"), (0, "red"))):
        a += t * .07; layer(p, lambda q: limb(q, [(15.5 + math.sin(a) * 5, 9 - math.cos(a) * 3), (15.5 + math.sin(a) * 11, 10.6 - math.cos(a) * 8)], 1.5, 1.2, c, 1, 5))
    def mask(q):
        q.poly([(9, 7), (12, 5), (20, 5), (23, 7), (24, 13), (21, 21), (18, 25), (14, 25), (11, 21), (8, 13)], lambda x, yy: tone("wood", 4.9 - (x - 8) * .17 - (yy - 5) * .05 - (.8 if (x + yy // 4) % 5 == 0 else 0)))
        q.rect(15, 6, 2, 10, "teal3"); q.put(15, 6, "teal4"); q.poly([(14, 14), (18, 14), (19, 18), (13, 18)], "wood2"); q.line(14, 14, 13, 17, "wood5")
        for x, s in ((10, 1), (18, -1)):
            q.oval(x + 2, 12, 2.9, 2.5, "bone4"); q.oval(x + 2, 12.2, 1.9, 1.6, "ink"); q.rect(x + 1 + (s > 0) * 1, 12, 1, 1, "crystal4")
            q.line(x + (s < 0) * 4 - (s > 0), 8, x + 1.5 + s * 1.5, 10, "red3", 2); q.rect(x + 1 - s, 16, 2, 1, "snow4"); q.rect(x + 1, 18, 2, 1, "snow4")
        q.rect(12, 20, 8, 3, "ink")
        for x in (12, 14, 16, 18): q.put(x, 20, "bone5"); q.put(x + 1, 22, "bone4")
    layer(p, mask, 0, k - 1 + 1)
    return p.ground_shadow(17.5, 28.2, 10, 2.4)
monster("Mask Shaman", both(mask_doctor))

def worm(k):
    p = Pic(32, 32); w = 2 if k else -2
    layer(p, lambda q: q.ball(16, 26, 13, 4.2, "dirt", 1, 4)); p.oval(16, 25, 8.4, 2.4, "dirt0")
    b = Pic(32, 32); hx = 15 + w; hy = 9 + k
    layer(b, lambda q: limb(q, [(16, 29), (18 + w, 22), (19 - w * .5, 15), (hx + 1, hy + 1)], 6, 5.4, "flesh", 1, 5, bands=4))
    b.a[27:, :] = 0; p.stamp(b, 0, 0)
    layer(p, lambda q: q.ball(hx, hy + .6, 6.8, 6.4, "flesh", 2, 5)); p.oval(hx, hy + 1, 4.8, 4.5 - k * .6, "flesh0"); p.oval(hx + .3, hy + 1.6, 2.4, 2, "lava2")
    for i in range(9):
        a = i * math.tau / 9 + k * .3; x, y = hx + math.cos(a) * 4.2, hy + 1 + math.sin(a) * (4 - k * .6); p.put(x, y, "bone5"); p.put(hx + math.cos(a) * 3.1, hy + 1 + math.sin(a) * 2.9, "bone4")
    for x, y, r in ((5, 26, 2), (9, 28, 2.2), (24, 28, 2.4), (28, 26, 1.8), (17, 29, 2)): layer(p, lambda q: q.ball(x, y - k * (x % 2), r, r * .8, "dirt", 2, 5))
    for x, y in ((4, 20 - k * 3), (27, 19 + k * 2), (25, 15 - k * 2)): p.rect(x, y, 2, 2, "dirt3"); p.put(x + 1, y + 1, "dirt1")
    return p.ground_shadow(17.5, 27.6, 13.5, 3)
monster("Burrow Worm", both(worm))

# ---------------------------------------------------------------------------
# Bosses
# ---------------------------------------------------------------------------
def bog_toad(k):
    p = Pic(48, 48); y = 28 + k; puff = k * 2
    for s in (-1, 1):      # thighs and long feet
        layer(p, lambda q: limb(q, [(24 + s * 14, 41), (24 + s * 20, 43.4)], 2, 1.4, "moss", 1, 3))
        layer(p, lambda q: q.ball(24 + s * 14.5, 35, 7.2, 8, "moss", 1, 4 if s < 0 else 3))
    layer(p, lambda q: q.ball(24, y, 17.6, 14, "moss", 1, 4))
    layer(p, lambda q: q.ball(24, y + 8 - puff * .4, 12.5 + puff * .6, 7.4 + puff * .5, "straw", 2, 5))
    for j in (4, 7, 10): p.line(17 + j // 3, y + j + 3, 30 - j // 3, y + j + 3, "straw3")
    # mouth: wide, with a lip and a bubble of slime
    for x in range(8, 40):
        c = (x - 23.5) / 16; m = round(y + 1 + 2.6 * (1 - c * c) - (abs(c) > .85) * 2)
        p.put(x, m, "moss0"); p.put(x, m + 1, "moss0" if abs(c) < .7 else "moss1"); p.put(x, m - 1, "moss5" if x < 22 else "moss4")
        if x % 7 == 4 and abs(c) < .75: p.put(x, m + 1, "bone5"); p.put(x, m + 2, "bone4")
    layer(p, lambda q: limb(q, [(33, y + 3), (33, y + 6 + k * 3)], 1.4, 1.6, "green", 3, 5))
    for s in (-1, 1):      # eyes stand high on the head
        ex = 24 + s * 9.5; ey = y - 12
        layer(p, lambda q: q.ball(ex, ey + 1, 6, 6, "moss", 1, 5)); layer(p, lambda q: q.ball(ex, ey + 1.4, 4.2, 4, "lava", 3, 5), line="lava1")
        p.rect(int(ex) - 2, ey + 1, 5, 2, "ink"); p.put(int(ex) - 2, ey, "snow5"); p.put(int(ex) - 1, ey - 1, "snow5")
        def lid(q):
            q.ball(ex, ey + .6, 5.6, 5.8, "moss", 1, 5)
            for yy in range(48):
                for x in range(48):
                    if yy > ey - 2 + k - (x - ex) * s * .3: q.a[yy, x] = 0
        layer(p, lid)
    for x, yy, rr in ((13, -5, 2.1), (19, -8, 1.5), (27, -9, 1.9), (33, -5, 2), (37, -1, 1.6), (9, 0, 1.7), (23, -4, 1.7), (29, -3, 1.2), (6, 8, 1.6), (41, 8, 1.6), (40, 13, 1.2)):
        p.oval(x + .6, y + yy + .8, rr + .4, rr + .4, "moss1"); p.ball(x, y + yy, rr, rr, "purple", 2, 5)
    # swamp weed and a lily hang over its back
    layer(p, lambda q: q.oval(24, y - 13, 4.6, 1.9, lambda x, yy: "leaf4" if x < 25 else "leaf3")); layer(p, lambda q: q.grid(22, y - 18, ["..5..", ".454.", "45g43", ".343."], legend("blossom", g="gold4")))
    for x, n in ((20, 3), (22, 5), (28, 4)): p.line(x, y - 9, x, y - 9 + n, "leaf3"); p.put(x, y - 9 + n, "leaf2")
    for s in (-1, 1):      # front arms with round toes
        up = 2 * k if s < 0 else 0
        layer(p, lambda q: limb(q, [(24 + s * 12, y + 7), (24 + s * 14.5, y + 11), (24 + s * 11, 42 - up)], 3.4, 2.4, "moss", 1, 5))
        for j in (-1, 0, 1): layer(p, lambda q: q.ball(24 + s * 11 + j * 3.2, 43 - up + (j == 0), 1.7, 1.5, "moss", 2, 5))
    return p.ground_shadow(26, 43, 20.5, 3.8)
monster("Bog Toad", both(bog_toad), "Bosses")

def fog_wraith(k):
    p = Pic(48, 48); w = 2 if k else -2; b = k
    def cloth(x, y):
        f = math.sin(x * .75 + math.sin(y * .16 + k) * 1.6 + (x - 24) * y * .004)
        return tone("slate", 2.5 - (x - 24) * .055 + f * 1.15 - max(0, y - 30) * .02)
    for s in (-1, 1):      # torn cloak ends fly out behind
        for j, (x, y) in enumerate(((19, 34), (17, 41), (11, 44))): layer(p, lambda q: limb(q, [(24 + s * 8, 24 + j * 3), (24 + s * (x - 3), y - 3 - w * s * .5), (24 + s * x + w * .6, y + w * s * .6)], 3.4, .5, "slate", 0, 2))
    def cloak(q):
        hem = [(37, 33), (39 + w, 43), (35, 39), (32 + w, 45.5), (28, 40), (24 + w, 46), (20, 40), (16 + w, 45), (13, 39), (9 + w, 43.6), (11, 33)]
        q.poly([(24, 10), (33, 15 + b), (36, 22)] + hem + [(12, 22), (15, 15 + b)], cloth)
    layer(p, cloak)
    for s in (-1, 1):      # wide sleeves, bone claws
        u = (s < 0) == (k == 0); hx, hy = 24 + s * 16, (17 if u else 24)
        def claw(q):
            for j in (-1, 0, 1): limb(q, [(hx, hy), (hx + s * 2.4 + j * 1.6, hy - 2 - (j == 0)), (hx + s * 3 + j * 2.4, hy + 3.4)], 1, .6, "bone", 2, 5)
        layer(p, claw)
        def sleeve(q):
            q.poly([(24 + s * 6, 15 + b), (24 + s * 12, 17 + b), (hx + s * 1, hy - 3), (hx + s * 1.5, hy + 3), (hx - s * 2, hy + 11), (hx - s * 4.5, hy + 7), (24 + s * 7, 27)], cloth); q.oval(hx + s * .2, hy + .6, 1.6, 3, "slate0")
        layer(p, sleeve)
    def hood(q):
        q.poly([(22 + w * .5, 1 + b), (28, 4 + b), (33, 11 + b), (34, 19 + b), (29, 24 + b), (24, 27 + b), (19, 24 + b), (14, 19 + b), (15, 11 + b), (19, 5 + b)], lambda x, y: tone("slate", 4.3 - (x - 15) * .16 - (y - 3 - b) * .05 + ((x * 2 + y) % 9 < 2) * -.8))
    layer(p, hood); p.line(17, 11 + b, 21, 5 + b, "slate5")
    p.poly([(24, 8 + b), (29, 12 + b), (30, 18 + b), (24, 24 + b), (18, 18 + b), (19, 12 + b)], "slate0"); p.poly([(24, 10 + b), (28, 13 + b), (28, 18 + b), (24, 22 + b), (20, 18 + b), (20, 13 + b)], "cave0")
    for s in (-1, 1):      # eyes burn and trail light
        x = 24 + s * 3 - (s < 0); p.grid(x - 1, 14 + b, ["4..", "354", ".43"] if s < 0 else ["..4", "453", "34."], legend("crystal")); p.put(x + s * 3, 12 + b - k, "crystal3")
    p.grid(21, 20 + b, ["2.2.2.", ".1.1.."], legend("crystal"))
    layer(p, lambda q: (q.oval(24, 27.6 + b, 2.6, 2.4, "iron3"), q.oval(24, 27.6 + b, 1.5, 1.4, "crystal4"), q.put(23, 26.6 + b, "crystal5")))
    for s in (-1, 1): p.line(24 + s * 3, 26 + b, 24 + s * 8, 20 + b, "iron4")
    m = Pic(48, 48)        # fog creeps around it, half see-through
    for j, (x, y, r) in enumerate(((8, 43, 6), (17, 44.5, 7), (28, 44.4, 8), (39, 43, 6), (33, 41, 5), (12, 41, 4))):
        x += w * (1 if j % 2 else -1)
        for yy in range(48):
            for xx in range(48):
                d = ((xx + .5 - x) / r) ** 2 + ((yy + .5 - y) / (r * .42)) ** 2
                if d <= 1: m.a[yy, xx] = (*rgb("slate5" if yy < y - .5 else "slate4"), 190 if d < .5 else 120)
    p.stamp(m, 0, 0)
    for x, y in ((4, 33), (43, 30), (41, 9), (6, 12)): p.put(x + w, y - k * 2, "slate4", 150); p.put(x + w + 1, y - k * 2, "slate5", 150); p.put(x + w + 1, y + 1 - k * 2, "slate4", 150)
    return p.ground_shadow(25, 44.5, 18, 3)
monster("Fog Wraith", both(fog_wraith), "Bosses")

def big_rock(p, pts, ramp="stone", seed=1, cracks=()):
    layer(p, lambda q: (rock(q, pts, ramp, seed), [q.line(*c, ramp + "1") for c in cracks]))

def colossus(k):
    p = Pic(48, 48); b = k
    for s in (-1, 1): big_rock(p, [(24 + s * 2, 34), (24 + s * 10, 34), (24 + s * 11, 45), (24 + s * 2, 45)], "stone", 3, [(24 + s * 4, 40, 24 + s * 9, 40)])
    big_rock(p, [(15, 25 + b), (33, 25 + b), (32, 37), (16, 37)], "stone", 4, [(16, 31, 31, 31), (21, 31, 21, 36), (28, 26, 28, 31)])
    big_rock(p, [(8, 12 + b), (14, 9 + b), (34, 9 + b), (40, 12 + b), (38, 22 + b), (33, 28 + b), (15, 28 + b), (10, 22 + b)], "stone", 2, [(12, 17 + b, 15, 21 + b), (35, 14 + b, 32, 19 + b), (32, 19 + b, 34, 22 + b)])
    # a sun of old runes burns in the chest
    p.grid(17, 15 + b, ["......4.......", "..4...5...4...", "...3.444.3....", "....45554.....", "4345555555434.", "....45554.....", "...3.444.3....", "..4...5...4...", "......4......."], legend("teal", **{"4": "teal4", "5": "teal5", "3": "teal3"}))
    for s in (-1, 1):
        u = (s < 0) == (k == 0); X = lambda v: 24 + s * v * .9
        if u:          # the fist goes up
            big_rock(p, [(X(14), 13), (X(21), 12), (X(21.4), 19), (X(16), 22)], "stone", 6); big_rock(p, [(X(15), 3), (X(20), 2), (X(22.4), 5), (X(22), 12), (X(15.5), 13), (X(14.4), 8)], "stone", 8, [(X(17), 3, X(17), 6), (X(20), 3, X(20), 6)])
            p.line(X(16), 16, X(19), 15, "teal4"); p.line(X(17), 18, X(18), 18, "teal3")
        else:          # the other is a pillar on the ground
            big_rock(p, [(X(13), 13), (X(21), 13), (X(21.6), 22), (X(15), 24)], "stone", 6); big_rock(p, [(X(14.6), 24), (X(21.6), 23), (X(22.4), 36), (X(14.4), 37)], "stone", 7, [(X(16), 30, X(21), 30)]); big_rock(p, [(X(13.4), 37), (X(22.6), 36), (X(22.8), 44), (X(13.4), 45)], "stone", 8, [(X(16.4), 41, X(16.4), 44), (X(19.4), 41, X(19.4), 44)])
            p.line(X(16), 18, X(19), 17, "teal4"); p.line(X(18), 26, X(18), 28, "teal4"); p.line(X(17), 33, X(19), 33, "teal3")
    # carved head: heavy brow, long nose, square jaw
    big_rock(p, [(17, 5 + b), (20, 2 + b), (28, 2 + b), (31, 5 + b), (31, 13 + b), (28, 17 + b), (20, 17 + b), (17, 13 + b)], "stone", 11)
    p.rect(18, 6 + b, 12, 2, "stone4"); p.rect(18, 8 + b, 12, 2, "stone0"); p.rect(19, 8 + b, 3, 2, "teal5"); p.rect(26, 8 + b, 3, 2, "teal5"); p.put(19, 9 + b, "teal3"); p.put(28, 9 + b, "teal3")
    p.rect(23, 7 + b, 2, 6, "stone4"); p.rect(25, 8 + b, 1, 5, "stone1"); p.rect(20, 14 + b, 8, 1, "stone0"); p.rect(20, 15 + b, 8, 1, "stone3")
    for x in (21, 23, 26): p.put(x, 14 + b, "stone4")
    for x, y, n, d in ((9, 12, 6, 2), (13, 10, 5, 3), (32, 10, 5, 2), (20, 2, 5, 1), (36, 12, 3, 4), (16, 27, 4, 1)):
        p.rect(x, y + b, n, 1, "moss4"); p.rect(x + 1, y + 1 + b, n - 2, 1, "moss3"); p.rect(x + 1, y + 2 + b, 1, d, "moss2")
    return p.ground_shadow(26, 44.4, 21, 3)
monster("Stone Colossus", both(colossus), "Bosses")

def dragon(k):
    p = Pic(48, 48); b = k
    for s in (-1, 1):
        X = lambda v: 24 + s * v
        j = (X(12), 4) if not k else (X(15), 13)
        T = [(X(21.4), 6), (X(21.6), 16), (X(18), 24), (X(11), 27)] if not k else [(X(21.6), 20), (X(21), 30), (X(16), 34), (X(10), 31)]
        layer(p, lambda q: skin_wing(q, (X(4), 21 + b), j, T, "autumn", .4 if s > 0 else 1.2))
        layer(p, lambda q: limb(q, [j, (X(12.4), 1.6) if not k else (X(16), 10)], 1, .4, "bone", 2, 5))
    layer(p, lambda q: limb(q, [(30, 38), (39, 42), (43, 37), (41 + k, 31 + k)], 3.4, .9, "red", 1, 4, bands=4))
    layer(p, lambda q: q.poly([(38.6 + k, 32 + k), (42 + k, 25 + k), (44.6 + k * .5, 32 + k)], lambda x, y: "autumn4" if x < 42 + k else "autumn2"))
    for s in (-1, 1): layer(p, lambda q: q.ball(24 + s * 9, 37, 5.6, 6.6, "red", 1, 4 if s < 0 else 3))
    layer(p, lambda q: limb(q, [(24, 24 + b), (24, 36)], 7.4, 8.6, "red", 1, 4))
    def belly(q):
        for y in range(22 + b, 44):
            w = 3.4 + (y - 22) * .12 - max(0, y - 40) * .8
            for x in range(48):
                if abs(x + .5 - 24) < w: q.put(x, y, tone("straw", (1.4 if (y - b) % 4 == 1 else 4.6) - (x - 20) * .2))
    layer(p, belly)
    for s in (-1, 1):
        up = 2 if (s < 0) == (k == 0) else 0
        layer(p, lambda q: limb(q, [(24 + s * 7.5, 28 + b), (24 + s * 10.5, 33), (24 + s * 8, 37 - up)], 2.7, 1.9, "red", 1, 5))
        for i in (-1, 0, 1): p.grid(int(24 + s * 8) + i * 2 - (s < 0), 38 - up + (i == 0), ["5", "4", "2"], legend("bone"))
        layer(p, lambda q: q.ball(24 + s * 9.5, 43.4, 4.6, 2, "red", 1, 4))
        for i in (-1, 0, 1): p.rect(int(24 + s * 9.5 + i * 3), 44, 1, 2, "bone4")
    hy = 14 + b
    layer(p, lambda q: limb(q, [(24, 27 + b), (23, 21 + b), (24, hy + 1)], 5.4, 4.6, "red", 1, 4, bands=4))
    for s in (-1, 1):
        layer(p, lambda q: limb(q, [(24 + s * 4, hy - 4), (24 + s * 8.5, hy - 6), (24 + s * 9, hy - 11)], 2, .5, "bone", 1, 5, bands=3))
        layer(p, lambda q: q.poly([(24 + s * 5, hy - 2), (24 + s * 11, hy - 1), (24 + s * 7, hy + 1), (24 + s * 9.4, hy + 4), (24 + s * 4, hy + 4)], "autumn4" if s < 0 else "autumn2"))
    layer(p, lambda q: q.ball(24, hy - 1, 6.8, 5.6, "red", 1, 5))
    if k:       # the jaw opens, fire glows inside
        layer(p, lambda q: q.ball(24, hy + 8, 4, 2.6, "red", 1, 4)); p.oval(24, hy + 7, 3.4, 2.4, "lava3"); p.oval(24, hy + 7, 2, 1.6, "lava5")
    layer(p, lambda q: q.ball(24, hy + 4, 5, 3.6, "red", 2, 5))
    for x in (20, 22, 25, 27): p.put(x, hy + 7, "bone5"); p.put(x, hy + 8, "bone4" if k or x in (20, 27) else "red1")
    for x in (22, 25): p.put(x, hy + 3, "red0"); p.put(x, hy + 2, "red4")
    for s in (-1, 1):
        x = 19 if s < 0 else 26; p.rect(x, hy - 1, 3, 2, "lava5"); p.put(x + 1, hy - 1, "ink"); p.put(x + 1, hy, "ink"); p.line(24 + s * 6, hy - 4, 24 + s * 2 - (s > 0), hy - 2, "red0"); p.put(x if s > 0 else x + 2, hy - 1, "red1")
    for y in (-6, -4, -2): p.rect(23, hy + y, 2, 1, "autumn5"); p.rect(23, hy + y + 1, 2, 1, "autumn2")
    if k:
        for x, y in ((20, 13), (28, 14), (24, 12), (22, 16)): p.put(x, hy + y - 1, "lava4"); p.put(x, hy + y, "lava3")
    return p.ground_shadow(26, 44, 19, 3.4)
monster("Cinder Dragon", both(dragon), "Bosses")

def spider_queen(k):
    p = Pic(48, 48); b = k
    L = ((8, 2, 17, 21, 1), (12, 6, 21, 31, 2), (13, 14, 21.6, 41, 2), (9, 22, 15, 45, 1.4))
    for s in (-1, 1):
        for i, (kx, ky, fx, fy, _) in enumerate(L[:3]):
            up = ((i + k + (s > 0)) % 2) * 2.4
            layer(p, lambda q: limb(q, [(24 + s * 5, 27 + i * 2), (24 + s * (kx + 3), 8 + ky - up * .4), (24 + s * (fx - .6), 17 + ky * .8), (24 + s * (fx - i * .3), fy - up)], 2, .7, "purple", 0 if s > 0 else 1, 3 if s > 0 else 4, bands=6, band_ramp="gold"))
    layer(p, lambda q: q.ball(24, 16 + b, 12.6, 12.4, "purple", 0, 3))
    def mark(q):      # a pale skull-like pattern on the back
        q.poly([(24, 5 + b), (30, 9 + b), (31, 15 + b), (27, 19 + b), (27, 23 + b), (21, 23 + b), (21, 19 + b), (17, 15 + b), (18, 9 + b)], lambda x, y: tone("red", 4.4 - (x - 18) * .12 - (y - 6) * .04))
    mark(p); p.oval(21.2, 13.5 + b, 2, 2.4, "purple0"); p.oval(26.8, 13.5 + b, 2, 2.4, "purple0"); p.rect(23, 17 + b, 2, 2, "purple0"); p.line(24, 5 + b, 24, 9 + b, "red1")
    for x, y in ((14, 11), (15, 9), (17, 7), (13, 14)): p.put(x, y + b, "purple4"); p.put(x + 1, y + b - 1, "purple4")
    for s in (-1, 1):
        for j in (0, 1, 2): p.line(24 + s * (9 + j), 18 + b + j * 2 - j, 24 + s * (11 - j), 20 + b + j * 2, "purple1" if s < 0 else "purple0")
    layer(p, lambda q: q.ball(24, 31 + b, 8.4, 6.6, "purple", 1, 4))
    for s in (-1, 1):      # front legs reach out to grab
        up = 3 if (s < 0) == (k == 0) else 0
        layer(p, lambda q: limb(q, [(24 + s * 6, 34), (24 + s * 12, 33 - up), (24 + s * 10, 44 - up)], 2.2, .8, "purple", 1, 5 if s < 0 else 4, bands=5, band_ramp="gold"))
    layer(p, lambda q: q.ball(24, 36 + b, 7.2, 5.6, "purple", 1, 5))
    for s in (-1, 1): layer(p, lambda q: limb(q, [(24 + s * 2.6, 40 + b), (24 + s * 3.6, 43), (24 + s * (1.4 + k), 45.4)], 1.7, .6, "bone", 2, 5))
    for x, y, w in ((20, 36, 3), (25, 36, 3)): p.rect(x, y + b, w, 3, "lava3"); p.rect(x, y + b, 2, 2, "lava5"); p.put(x + 2, y + b + 2, "lava1")
    for x, y in ((18, 34), (21, 33), (26, 33), (29, 34), (18, 37), (29, 37)): p.rect(x, y + b, 1 if y == 37 else 2, 2 if y < 37 else 1, "lava3"); p.put(x, y + b, "lava5")
    layer(p, lambda q: q.grid(17, 25 + b, ["4......4......3", "44....454....33", "454..45554..332", "4454445b5443322", "444r44444443r32", ".3333333322222."], legend("gold", r="red3", b="crystal4")))
    return p.ground_shadow(26, 44, 20, 3.4)
monster("Spider Queen", both(spider_queen), "Bosses")

def skeleton_king():
    def head(q, v, k):
        q.ball(24, 13, 7, 6.4, "bone", 2, 5)
        if v == "down":
            q.poly([(19, 17), (29, 17), (28, 22), (20, 22)], lambda x, y: tone("bone", 4.4 - (x - 19) * .22))
            for x in (21, 27): q.oval(x, 13.6, 2.3, 2.4, "ink"); q.put(x - 1, 13, "crystal4"); q.put(x, 13, "crystal5"); q.put(x - 1, 14, "crystal3"); q.put(x, 14, "crystal4")
            q.put(23, 16, "bone0"); q.put(24, 16, "bone0"); q.rect(20, 19, 8, 1, "bone0")
            for x in (21, 23, 25, 27): q.put(x, 18, "bone0"); q.put(x, 20, "bone1")
            q.line(27, 9, 28, 11, "bone2")
        elif v == "left":
            q.poly([(17, 16), (25, 17), (24, 22), (18, 22)], "bone4"); q.poly([(22, 17), (27, 17), (24, 21)], "bone2"); q.oval(19.4, 13.6, 2, 2.4, "ink"); q.put(18, 13, "crystal5"); q.put(19, 13, "crystal4"); q.put(18, 14, "crystal4"); q.put(17, 16, "bone0"); q.rect(17, 19, 6, 1, "bone0"); q.put(18, 18, "bone0"); q.put(20, 18, "bone0"); q.put(18, 20, "bone1"); q.put(20, 20, "bone1")
        else: q.line(22, 11, 24, 14, "bone2"); q.line(24, 14, 23, 16, "bone2"); q.rect(21, 18, 6, 2, "bone2")
        q.grid(17, 3, ["4.....44.....3", "44...4554...33", "454.44bb44.332", "44544554443332", "4r4444rr4444r2", "33333333322222", ".222222222211."] if v != "left" else ["4....4.....33.", "44..455...333.", "45444554.3332.", "4454455443332.", "r44444r443r322", "33333333322221", ".222222222211."], legend("gold", r="red3", b="crystal4"))
    def body(q, v, k):
        w = 5 if v == "left" else 7
        q.ball(24, 27, w - .6, 7, "dark", 0, 0)
        for i in range(4):
            y = 21 + i * 3
            for x in range(24 - w, 24 + w):
                d = round(abs(x + .5 - 24) / w * (1.6 if v == "down" else -.6)); ww = w - (i == 3) * 1.6
                if abs(x + .5 - 24) < ww: q.put(x, y + d, tone("bone", 5 - (x - 24 + w) / w * 1.2)); q.put(x, y + d + 1, tone("bone", 3.4 - (x - 24 + w) / w * .9))
        q.rect(23, 20, 2, 13, "bone4"); q.rect(24, 20, 1, 13, "bone3")
        for x in range(24 - w, 24 + w): q.rect(x, 33, 1, 2, tone("gold", 4.6 - (x - 24 + w) * .14))
        q.rect(22, 33, 4, 3, "gold4"); q.rect(23, 34, 2, 1, "red3")
        for x in range(24 - w + 1, 24 + w - 1):
            n = 35 + (4 if v == "left" else 5) + (x * 5 + k * 2) % 4
            for y in range(35, n):
                if not (v != "left" and 22 <= x < 26 and y < 36): q.put(x, y, tone("purple", 3.3 - (x % 4) * .55 - (x - 18) * .06))
    def cape(q, v, k):
        w = 2 if k else -1
        if v == "left": pts = [(25, 21), (31, 22), (37 + w, 40), (35 + w, 43), (32 + w, 40), (28, 42)]
        else: pts = [(16, 20), (32, 20), (36, 41 + (k == 0)), (33, 43), (29, 40), (25, 43.6), (21, 40), (16, 43), (12, 41 + k)]
        q.poly(pts, lambda x, y: tone("red", (2.6 if v == "up" else 1.8) - (x - 24) * .06 + math.sin(x * .9 + (1 if k else 0)) * .9))
        if v == "up": q.rect(16, 20, 16, 2, "gold4"); q.rect(16, 22, 16, 1, "gold2")
    def sword(q, x, y, v, k):
        d = 1 if v == "up" else -1
        tx, ty = (x - 9, y - 16) if v == "left" else (x + d * 5, y - 25)
        for j in range(26):
            t = j / 25; a, b = x + (tx - x) * t, y + (ty - y) * t; w = 2 if t < .9 else 1
            for i in range(-w + 1, w + 1): q.put(round(a + i), round(b), ("iron5", "iron4", "crystal3", "iron2")[min(3, i + 1)] if w == 2 else "iron5")
        if v == "left": q.line(x - 5, y - 1, x + 2, y - 5, "gold3", 2)
        else: q.rect(x - 4, y - 4, 10, 2, "gold3"); q.rect(x - 4, y - 4, 10, 1, "gold5"); q.rect(x, y - 4, 2, 2, "red3")
        q.rect(x, y + 1, 2, 3, "wood2"); q.rect(x - 1, y + 4, 4, 2, "gold3")
    def over(p, v, k, by):
        for s in ((-1, 1) if v != "left" else (0,)):
            layer(p, lambda q: (q.ball(24 + s * 9 + (s == 0), 22, 4.2, 3.4, "gold", 1, 5), q.line(24 + s * 11, 19, 24 + s * 13, 15, "bone4", 2), q.line(24 + s * 8, 24, 24 + s * 11, 24, "gold1")), 0, by)
    return biped(body, head, cx=24, gy=45, S=48, hip=(3.6, 35), leg=(1.4, "bone"), sh=(8, 23), arm=(1.2, "bone"), al=10, ao=3, front=True, weapon=sword, behind=cape, over=over, stride=5, lift=3, footw=1.6, shadow=(13, 3))
monster("Skeleton King", skeleton_king(), "Bosses")

def bull_warrior():
    def head(q, v, k):
        for s in ((-1, 1) if v != "left" else (1,)):
            X = (lambda a: 24 + s * a) if v != "left" else (lambda a: 26 - a)
            limb(q, [(X(4), 11), (X(10), 11.5), (X(13.4), 7), (X(12), 2.6)] if v != "left" else [(24, 9), (19, 8.5), (15.6, 5), (17, 1.8)], 2.2, .6, "bone", 1, 5, bands=4)
            if v != "left": q.poly([(X(5), 13), (X(11), 14), (X(9), 17), (X(5), 16)], "wood3" if s < 0 else "wood1")
        if v == "left":
            q.ball(24, 13, 6.4, 6.4, "wood", 1, 5); limb(q, [(21, 14), (15.4, 17.4)], 4.2, 3.2, "wood", 2, 5); q.oval(13.8, 17.4, 2, 2.6, "flesh3"); q.put(13, 17, "flesh0"); q.grid(12, 19, ["4.4", ".4."], legend("gold")); q.rect(18, 11, 2, 2, "lava4"); q.put(18, 12, "ink"); q.line(17, 9, 21, 11, "wood0"); q.line(14, 20, 19, 20, "wood0"); q.poly([(25, 12), (30, 11), (28, 15)], "wood2")
        else:
            q.ball(24, 12, 6.8, 6.6, "wood", 1, 5)
            for x in range(19, 29): q.rect(x, 6, 1, 2 + (x * 3) % 4, "dark3" if x < 24 else "dark2")
            if v == "down":
                q.ball(24, 17.6, 4.8, 3.6, "flesh", 2, 5); q.rect(21, 17, 2, 1, "flesh0"); q.rect(25, 17, 2, 1, "flesh0"); q.rect(21, 20, 6, 1, "flesh0"); q.grid(22, 18, ["4..4", "4..3", ".43."], legend("gold"))
                for x, s in ((19, 1), (26, -1)): q.rect(x, 12, 3, 2, "lava4"); q.put(x + (1 if s > 0 else 1), 13, "ink"); q.put(x + 1, 12, "ink"); q.line(x - (s > 0), 10 + (s < 0) * 2, x + 3 - (s > 0), 12 - (s < 0) * 2, "wood0")
            else:
                for x in range(20, 28): q.rect(x, 8, 1, 10 + (x * 5) % 4, ("dark3", "dark2", "dark1")[x % 3])
    def body(q, v, k):
        w = 7 if v == "left" else 10
        q.ball(24, 25, w, 8, "copper", 1, 5); q.ball(24, 32, w - 2.4, 5, "copper", 1, 4)
        if v == "down": q.line(24, 22, 24, 33, "copper2"); q.line(17, 26, 22, 27, "copper2"); q.line(26, 27, 31, 26, "copper1"); q.line(20, 31, 27, 31, "copper2"); q.line(28, 19, 31, 23, "red4"); q.line(29, 19, 32, 22, "red2")
        elif v == "up": q.line(24, 20, 24, 33, "copper1")
        if v != "left": q.line(15, 20, 30, 33, "dark3", 2); q.line(15, 20, 30, 32, "dark4")
        for x in range(24 - w + 2, 24 + w - 2): q.rect(x, 34, 1, 3, tone("dark", 4.2 - (x - 16) * .14)); q.rect(x, 37, 1, 3 + (x * 3) % 3, tone("red", 3.2 - (x % 4) * .5 - (x - 16) * .05))
        q.ball(24, 35.4, 2.4, 2.2, "gold", 2, 5)
    def axe(q, x, y, v, k):
        d = 1 if v == "up" else -1
        tx, ty = (x - 8, y - 8) if v == "left" else (x, y - 18)
        e = x + (7 if v == "left" else 0); q.line(e, y + 8, tx, ty, "wood3"); q.line(e + 1, y + 8, tx + 1, ty, "wood1")
        for s in (-1, 1):
            m = 5.6
            q.poly([(tx + .5 + s, ty + 1), (tx + .5 + s * (m - 1), ty - 3), (tx + .5 + s * m, ty + 3.5), (tx + .5 + s * (m - 1), ty + 10), (tx + .5 + s, ty + 6)], lambda a, b: "iron5" if abs(a - tx) > 3.6 else ("iron4" if s < 0 else "iron2"))
        q.rect(tx - 1, ty + 1, 4, 5, "gold3"); q.put(tx, ty + 2, "gold5"); q.line(tx, ty - 1, tx, ty - 3, "iron4")
    def over(p, v, k, by):
        for s in ((-1, 1) if v != "left" else (0,)):
            layer(p, lambda q: [limb(q, [(24 + s * 9 - 3 + i * 3, 20), (24 + s * 9 - 4 + i * 4, 24 + i % 2)], 2.2, .6, "dark", 2, 5) for i in range(3)], 0, by)
    return biped(body, head, cx=25, gy=45, S=48, hip=(5, 37), leg=(2.7, "wood"), foot="dark", sh=(9.4, 23), arm=(2.5, "copper"), hand="copper", al=11, ao=3.4, front=True, weapon=axe, over=over, stride=4.5, lift=3, footw=1.2, shadow=(15, 3.2))
monster("Bull Warrior", bull_warrior(), "Bosses")

def kraken(k):
    p = Pic(48, 48); b = k * 2; w = 2 if k else -2
    p.oval(24, 41, 21.6, 5.2, "water4"); p.oval(24, 41.4, 20.4, 4.4, "water2"); p.oval(24, 40.6, 14, 2.8, "water1")
    def arm(pts, r0, ramp_hi, side):
        def d(q):
            limb(q, pts, r0, 1, "blossom", 0, ramp_hi); C = curve(pts)
            for i in range(3, len(C) - 1, 4):
                (x0, y0), (x1, y1) = C[i - 1], C[i + 1]; l = math.hypot(x1 - x0, y1 - y0) or 1; rr = (r0 + (1 - r0) * i / len(C)) * .45
                q.put(C[i][0] - (y1 - y0) / l * rr * side, C[i][1] + (x1 - x0) / l * rr * side, "blossom5")
        layer(p, d)
    for s in (-1, 1):
        X = lambda v: 24 + s * v; m = w * s
        arm([(X(9), 38), (X(13), 26), (X(11) + m, 15), (X(16) + m, 7), (X(19), 8 + m), (X(17.4), 12 + m)], 2.8, 3, s)
    def head(q):
        q.poly([(24, 2 + b), (33, 8 + b), (37, 14 + b), (33, 15 + b), (31, 10 + b), (17, 10 + b), (15, 15 + b), (11, 14 + b), (15, 8 + b)], lambda x, y: tone("blossom", 3.4 - (x - 14) * .1))
        limb(q, [(24, 8 + b), (24, 18 + b), (24, 30 + b)], 5.8, 10.4, "blossom", 0, 4)
    layer(p, head)
    for x, y, rr in ((20, 8, 1.6), (26, 6, 1.2), (28, 12, 1.5), (22, 14, 1.1), (19, 19, 1.2)): p.oval(x, y + b, rr, rr, "blossom1"); p.put(x - 1, y + b - 1, "blossom4")
    for s in (-1, 1):
        ex = 24 + s * 6; layer(p, lambda q: q.ball(ex, 26 + b, 4, 3.8, "gold", 3, 5)); p.rect(int(ex) - 2, 26 + b, 4, 2, "ink"); p.put(int(ex) - 2, 25 + b, "snow5")
        layer(p, lambda q: q.poly([(ex - s * 5, 25 + b), (ex + s * 5, 20 + b), (ex + s * 5.4, 24 + b)], "blossom2" if s < 0 else "blossom1"))
    layer(p, lambda q: (q.poly([(20, 32 + b), (24, 30 + b), (28, 32 + b), (24, 38 + b - k)], lambda x, y: "straw4" if x < 24 else "straw2"),))
    p.line(21, 33 + b, 27, 33 + b, "straw0")
    for s in (-1, 1):
        X = lambda v: 24 + s * v; m = w * s; up = (s < 0) == (k == 0)
        arm([(X(7), 41), (X(10), 34), (X(16), 34 + m), (X(19), 27 + m), (X(17.6), 21 + m), (X(14.6), 23 + m)], 2.9, 4, s)
        arm([(X(3), 42), (X(5), 39), (X(10), 42), (X(13), 39 if up else 43), (X(17), 40 if up else 43.4)], 2.4, 4, -s)
    for x, y, n in ((4, 42, 5), (12, 44, 6), (21, 45, 7), (32, 44, 5), (39, 42, 5), (17, 38, 3), (29, 38, 3)): x += w // 2; p.rect(x, y, n, 1, "water5"); p.rect(x + 1, y + 1, n - 1, 1, "water3")
    return p
monster("Kraken", both(kraken), "Bosses")

def sorcerer(k):
    p = Pic(48, 48); b = -k; w = 1 if k else -1
    def robe(x, y): return tone("purple", 1.9 - (x - 24) * .05 + math.sin(x * .8 + w * .7 * (y > 34)) * .95)
    layer(p, lambda q: q.poly([(12, 5 + b), (19, 14 + b), (29, 14 + b), (36, 5 + b), (36, 17 + b), (30, 26 + b), (18, 26 + b), (12, 17 + b)], lambda x, y: tone("red", 3.4 - (x - 12) * .06 - abs(x - 23.5) * -.05 - (y - 5) * .06)))
    layer(p, lambda q: q.poly([(19, 19 + b), (29, 19 + b), (33, 30 + b), (35, 38), (38 + w, 44), (31, 43), (27 + w, 45.6), (23, 43), (18 + w, 45.4), (15, 43), (10 + w, 44), (13, 38), (15, 30 + b)], robe))
    def trim(q):
        for y in range(21 + b, 43): ww = 1 + (y - 20) // 9; q.rect(24 - ww - 1, y, 1, 1, "gold4"); q.rect(24 + ww, y, 1, 1, "gold3"); q.rect(24 - ww, y, 2 * ww, 1, "purple0")
        q.rect(18, 29 + b, 12, 2, "gold3"); q.rect(18, 29 + b, 12, 1, "gold4"); q.rect(22, 28 + b, 4, 4, "gold4"); q.rect(23, 29 + b, 2, 2, "red3")
    trim(p)
    # staff with a crescent around a floating crystal
    def staff(q):
        x = 40; q.line(x, 12 + b, x, 43 + b, "dark4"); q.line(x + 1, 12 + b, x + 1, 43 + b, "dark2"); q.rect(x - 1, 13 + b, 4, 2, "gold3")
        for yy in range(1, 14):
            for xx in range(33, 48):
                d = math.hypot(xx + .5 - 40.5, yy + .5 - 7); e = math.hypot(xx + .5 - 40.5, yy + .5 - 4.6)
                if d < 5.8 and e > 4.6: q.put(xx, yy + b, "gold5" if xx < 38 else "gold3")
    layer(p, staff); layer(p, lambda q: q.poly([(40.5, 1.5 + k), (43, 5 + k), (40.5, 9 + k), (38, 5 + k)], lambda x, y: "blossom5" if x < 40 and y < 5 + k else ("blossom4" if x < 41 else "blossom2")))
    def sleeve(s, hx, hy):
        def d(q): q.poly([(24 + s * 5, 19 + b), (24 + s * 9, 20 + b), (hx + s, hy - 2), (hx - s * 1, hy + 4), (hx - s * 3, hy + 11), (hx - s * 6, hy + 6), (24 + s * 6, 28 + b)], lambda x, y: robe(x, y) if y < hy + 7 else "gold3")
        layer(p, d); layer(p, lambda q: (q.ball(hx, hy, 2, 2, "plaster", 2, 5), [q.put(hx + i, hy - 2 - (i == 0), "plaster4") for i in (-1, 0, 1)] if s < 0 else None))
    sleeve(1, 40.5, 23 + b); hy = 17 - k * 2; sleeve(-1, 9, hy + 1)
    fl = Pic(48, 48)
    for a in ([(9, hy - 5), (9 + w, hy - 10), (9 - w, hy - 14)], [(7, hy - 5), (5 + w, hy - 9)], [(11, hy - 5), (13 + w, hy - 10)]): limb(fl, a, 3, .5, "green")
    burn(fl, "green", (2, 3, 4, 5)); p.stamp(fl, 0, 0)
    def head(q):
        q.poly([(17, 9 + b), (31, 9 + b), (32, 22 + b), (30 + w * .5, 27 + b), (28, 20 + b), (20, 20 + b), (18 + w * .5, 27 + b), (16, 22 + b)], lambda x, y: ("dark2", "dark3", "dark2", "dark1")[x % 4])
    layer(p, head)
    layer(p, lambda q: q.poly([(19, 9 + b), (29, 9 + b), (29, 16 + b), (26, 20 + b), (24, 21 + b), (22, 20 + b), (19, 16 + b)], lambda x, y: tone("plaster", 4.8 - (x - 18) * .2 - (y > 17 + b))))
    for x in (20, 25): p.rect(x, 13 + b, 3, 2, "ink"); p.put(x + 1, 13 + b, "green5"); p.put(x + 1, 14 + b, "green4")
    p.line(19, 11 + b, 22, 12 + b, "dark0"); p.line(28, 11 + b, 25, 12 + b, "dark0"); p.rect(24, 15 + b, 1, 2, "plaster2"); p.line(22, 18 + b, 25, 18 + b, "red1")
    layer(p, lambda q: q.poly([(22, 20 + b), (26, 20 + b), (24.6, 26 + b)], "dark3"))
    layer(p, lambda q: q.grid(16, 2 + b, ["4..............3", "44.....4......33", ".44...454....33.", ".444.45b54.3333.", "..4444bbb433332.", "..333333322222.."], legend("gold", b="green4")))
    for i in range(5):      # runes circle around
        a = i * math.tau / 5 + k * .6; x, y = round(24 + math.cos(a) * 20), round(36 + math.sin(a) * 6)
        if not p.solid(x, y): p.grid(x - 1, y - 1, (["4.4", ".5.", "4.."], ["454", ".4.", ".4."], ["44.", ".54", "4.."])[i % 3], legend("green"))
    return p.ground_shadow(25, 44.6, 14, 2.8)
monster("Dark Sorcerer", both(sorcerer), "Bosses")

def ancient_tree(k):
    p = Pic(48, 48); w = 1 if k else -1
    for s in (-1, 1):
        u = (s < 0) == (k == 0); X = lambda v: 24 + s * v
        if u: hand = [(X(7), 27), (X(14), 29), (X(17), 22), (X(18), 17)]; f = ((-3, -5), (1, -6), (3.6, -3)); h = (X(18), 17)
        else: hand = [(X(7), 27), (X(14), 28), (X(18), 33), (X(17), 37)]; f = ((-3, 4.6), (.6, 5.6), (3.6, 3.6)); h = (X(17), 37)
        def branch(q):
            limb(q, hand, 3, 2, "wood", 0, 4, bands=5)
            for dx, dy in f: limb(q, [h, (h[0] + s * dx, h[1] + dy)], 1.3, .6, "wood", 1, 4)
        layer(p, branch)
    for s in (-1, 1):
        for x, y, r in ((19, 43.5, 2.4), (13, 45, 2.2), (6, 45.4, 2)):
            x += (w * s > 0) * 1.4; layer(p, lambda q: limb(q, [(24 + s * 5, 37), (24 + s * (x * .6 + 2), 41), (24 + s * x, y)], 3.4, r * .4, "wood", 0, 4 if s < 0 else 3))
    def trunk(q):
        for y in range(14, 45):
            ww = 8.6 + max(0, y - 35) * .42 + (y < 20) * 1
            for x in range(int(24 - ww), int(24 + ww) + 1):
                t = (x + .5 - 24 + ww) / (2 * ww); g = math.sin(x * 1.35 + math.sin(y * .22 + x * .3) * 1.5)
                q.put(x, y, tone("wood", 4.5 - t * 2.9 + g * .75 - (1 if noise(x, y // 4, 8) < .2 else 0)))
    layer(p, trunk)
    for s in (-1, 1):      # hollow eyes with embers, heavy bark brows
        x = 24 + s * 4.4; p.oval(x, 25, 2.9, 2.6, "wood0"); p.oval(x, 25.4, 1.6, 1.6, "lava4"); p.put(int(x), 25, "lava5")
        layer(p, lambda q: limb(q, [(24 + s * 1.4, 24), (24 + s * 8, 20.6)], 1.5, 1.1, "wood", 2, 5))
    layer(p, lambda q: limb(q, [(24, 25), (24.4, 30)], 1.2, 1.9, "wood", 2, 5))
    for x in range(17, 32):
        c = abs(x - 24) / 7; t = round(34 + c * 2.6 - (x % 3 == 0)); n = round((4.6 + k * 1.6) * (1 - c * c)) + 1; p.rect(x, t, 1, n, "wood0")
        if n > 3: p.put(x, t + n - 1, "lava2" if x % 2 else "wood0")
    for x in (20, 23, 27): p.rect(x, 34, 1, 2, "wood4")
    c = Pic(48, 48); canopy(c, [(11 + w, 15, 7), (36 + w, 15, 7), (17, 18, 5.6), (31, 18, 5.6), (24, 14, 8), (15 + w, 9, 6.6), (33 + w, 9, 6.6), (24 + w, 9.4, 6.6)], "leaf", 4); c.outline()
    p.darken(lambda x, y: 18 <= y <= 25 and abs(x - 24) < 10 and p.get(x, y)[:3] in RAMPS["wood"], .72); p.stamp(c, 0, 0)
    for x, y in ((11, 14), (19, 8), (30, 12), (37, 16), (26, 18)): layer(p, lambda q: q.ball(x + w, y, 1.8, 1.8, "red", 2, 5))
    for x, y, n in ((16, 38, 4), (28, 41, 5), (14, 42, 3)): p.rect(x, y, n, 1, "moss4"); p.rect(x + 1, y + 1, n - 1, 1, "moss3")
    return p.ground_shadow(26, 44.6, 20, 3)
monster("Ancient Tree", both(ancient_tree), "Bosses")

def ice_giant(k):
    p = Pic(48, 48); b = k
    for s in (-1, 1):
        up = 2 if (s < 0) == (k == 0) else 0
        layer(p, lambda q: limb(q, [(24 + s * 5, 35), (24 + s * 6.4, 42 - up)], 4.4, 3.8, "ice", 0, 3)); layer(p, lambda q: (q.ball(24 + s * 7, 43.4 - up, 5, 2.2, "oldwood", 1, 4), q.rect(int(24 + s * 6.4) - 4, 38 - up, 9, 2, "snow3"), q.rect(int(24 + s * 6.4) - 4, 38 - up, 8, 1, "snow5")))
    layer(p, lambda q: limb(q, [(33, 21 + b), (39.6, 26 + b), (39, 34 + b)], 4.2, 3, "ice", 0, 3)); layer(p, lambda q: q.ball(39, 36 + b, 3.6, 3.4, "ice", 1, 4))
    layer(p, lambda q: limb(q, [(24, 21 + b), (24, 30 + b * .5)], 11.4, 10.4, "ice", 0, 4))
    p.line(16, 27 + b, 18, 29 + b, "ice1"); p.line(30, 29 + b, 33, 26 + b, "ice1"); p.oval(24, 34, 1.4, 1, "ice0")
    def fur(q):
        for x in range(13, 36): q.rect(x, 35, 1, 5 + (x * 7) % 3 - abs(x - 24) // 5, tone("oldwood", 4.2 - (x - 13) * .1 - (x % 3) * .6))
        for x in range(13, 36): q.rect(x, 34, 1, 2, "wood3" if x < 25 else "wood1")
        q.ball(24, 35.4, 2.6, 2.2, "bone", 2, 5); q.put(23, 35, "bone0"); q.put(25, 35, "bone0")
    layer(p, fur)
    def mantle(q):      # a snow-covered fur on the shoulders
        for x in range(10, 39):
            c = (x - 24) / 14.5; t = round(15 + b + 4.5 * c * c); q.rect(x, t, 1, 6 + (x * 5) % 4, tone("oldwood", 4.2 - (x - 10) * .08 - (x % 3) * .5)); q.rect(x, t, 1, 2 + (x * 3) % 2, "snow5" if x < 27 else "snow3")
    layer(p, mantle)
    hx, hy = (7.5, 25) if k == 0 else (8, 32)
    def club(q):      # a pillar of ice with spikes
        tx, ty = (8, 8) if k == 0 else (7, 16)
        q.line(hx, hy + 6, tx, ty + 6, "wood2", 2)
        q.poly([(tx - 3, ty + 8), (tx - 5, ty - 2), (tx - 2.4, ty - 6), (tx + 2.4, ty - 6), (tx + 5, ty - 2), (tx + 3, ty + 8)], "crystal3"); q.poly([(tx - 3, ty + 8), (tx - 5, ty - 2), (tx - 2.4, ty - 6), (tx - 1, ty - 2), (tx - 1, ty + 8)], "crystal5"); q.poly([(tx + 2, ty - 2), (tx + 2.4, ty - 6), (tx + 5, ty - 2), (tx + 3, ty + 8), (tx + 1.4, ty + 8)], "crystal2"); q.poly([(tx - 2.4, ty - 6), (tx + 2.4, ty - 6), (tx + 1.6, ty - 2.6), (tx - 1, ty - 2.6)], "crystal5")
        q.poly([(tx + 3, ty), (tx + 8, ty - 1), (tx + 4, ty + 4)], "crystal3")
    layer(p, club); layer(p, lambda q: limb(q, [(14, 21 + b), (8.5, 25 if k == 0 else 26), (hx + .6, hy)], 4.2, 3, "ice", 1, 5)); layer(p, lambda q: q.ball(hx + .6, hy + 1, 3.4, 3.2, "ice", 2, 5))
    for s in (-1, 1): layer(p, lambda q: limb(q, [(24 + s * 5, 8 + b), (24 + s * 10, 8 + b), (24 + s * 11.6, 2 + b)], 2.1, .5, "crystal", 2, 5))
    layer(p, lambda q: q.ball(24, 11 + b, 6.8, 6.6, "ice", 1, 5))
    layer(p, lambda q: q.poly([(16.6, 13 + b), (20, 15 + b), (28, 15 + b), (31.4, 13 + b), (31, 21 + b), (28, 24 + b), (26.6, 28 + b), (24, 25 + b), (22, 31 + b), (20, 25 + b), (17, 22 + b)], lambda x, y: tone("snow", 5.4 - (x - 16) * .12 - (x % 3 == 0) * 1.2 - (y - 13) * .06)))
    p.rect(21, 17 + b, 6, 2, "ice0"); p.put(22, 17 + b, "snow5"); p.put(25, 17 + b, "snow5")
    layer(p, lambda q: q.ball(24, 13.4 + b, 1.9, 1.8, "ice", 2, 5))
    for x, s in ((19, 1), (26, -1)): p.rect(x, 11 + b, 3, 3, "ice0"); p.rect(x + (s > 0), 12 + b, 2, 1, "lava4"); p.line(x - (s > 0), 9 + b + (s < 0), x + 3 - (s > 0), 10 + b - (s < 0), "snow5", 2); p.line(x, 8 + b, x + 2, 8 + b, "ice2")
    p.line(22, 5 + b, 26, 6 + b, "ice5")
    return p.ground_shadow(26, 44, 18, 3.2)
monster("Frost Giant", both(ice_giant), "Bosses")

def demon_knight():
    def head(q, v, k):
        for s in ((-1, 1) if v != "left" else (1,)):
            limb(q, [(24 + s * 4, 12), (24 + s * 9, 13), (24 + s * 12, 9), (24 + s * 9.6, 3)] if v != "left" else [(26, 11), (31, 11), (33, 6), (29, 2)], 2.1, .6, "lava", 0, 3, bands=3)
        q.poly([(24, 4), (29, 7), (31, 13), (29, 20), (24, 23), (19, 20), (17, 13), (19, 7)] if v != "left" else [(23, 4), (29, 6), (31, 13), (29, 20), (22, 21), (17, 18), (17, 10), (19, 6)], lambda x, y: tone("dark", 4.6 - (x - 17) * .2 - (y - 5) * .07))
        if v == "down":
            q.line(24, 5, 24, 12, "dark5"); q.poly([(18, 11), (23, 14), (23, 16), (19, 14.6)], "lava0"); q.poly([(30, 11), (25, 14), (25, 16), (29, 14.6)], "lava0")
            for x in (20, 26): q.rect(x, 13, 2, 1, "lava5"); q.put(x + (1 if x < 24 else 0), 14, "lava4")
            for x in (21, 23, 25, 27): q.rect(x, 17, 1, 4 - abs(x - 24) // 2, "lava2" if x in (23, 25) else "lava1")
        elif v == "left":
            q.poly([(17, 11), (23, 13), (22, 15), (17, 14)], "lava0"); q.rect(18, 12, 2, 2, "lava5"); q.put(20, 13, "lava3")
            for x in (18, 20, 22): q.rect(x, 17, 1, 3, "lava2")
        else: q.line(24, 5, 24, 20, "dark1"); q.line(23, 5, 23, 20, "dark5")
    def body(q, v, k):
        w = 6.4 if v == "left" else 9
        q.poly([(24 - w, 20), (24 + w, 20), (24 + w - 2, 31), (24 + w, 36), (24 - w, 36), (24 - w + 2, 31)], lambda x, y: tone("dark", 4.2 - (x - 24 + w) / w * 1.4 - (y - 20) * .04))
        if v == "down":
            q.poly([(24, 22), (28, 25), (24, 31), (20, 25)], "lava1"); q.poly([(24, 23.4), (26.6, 25.4), (24, 29), (21.4, 25.4)], "lava3"); q.rect(23, 25, 2, 2, "lava5")
            for a in ((20, 25, 17, 22), (28, 25, 31, 23), (22, 29, 20, 32), (26, 29, 28, 32)): q.line(*a, "lava2")
        q.rect(24 - int(w) + 2, 31, int(w) * 2 - 4, 2, "lava1"); q.rect(24 - int(w) + 2, 31, int(w) * 2 - 5, 1, "lava3")
        for x in range(24 - int(w), 24 + int(w)): q.rect(x, 33, 1, 5 + (x % 5 < 3) * 2, tone("dark", 3.9 - (x % 5) * .5 - (x - 15) * .05))
    def cape(q, v, k):
        w = 2 if k else -1
        if v == "left": pts = [(26, 20), (31, 20), (39 + w, 37), (36 + w, 38), (38 + w, 43), (33 + w, 39), (30, 43), (28, 36)]
        else: pts = [(15, 19), (33, 19), (38, 36), (35, 37), (36, 43), (31, 39), (28 + w, 44), (24, 39), (19 + w, 44), (17, 39), (12, 43), (13, 37), (10, 36)]
        q.poly(pts, lambda x, y: tone("purple", (2.2 if v == "up" else 1.4) - (x - 24) * .05 + math.sin(x * .85 + k) * .8))
    def blade(q, x, y, v, k):      # a saw-toothed sword that burns inside
        d = 1 if v == "up" else -1; tx, ty = (x - 10, y - 15) if v == "left" else (x + d * 3, y - 25)
        l = math.hypot(tx - x, ty - y); nx, ny = -(ty - y) / l, (tx - x) / l; P = lambda t, o: (x + .5 + (tx - x) * t + nx * o, y + (ty - y) * t + ny * o)
        side = [P(.2 + i * .1, 3.4 if i % 2 else 2.2) for i in range(8)]
        q.poly([P(.12, 2)] + side + [P(1.04, 0)] + [P(.2 + i * .1, -(3.4 if i % 2 else 2.2)) for i in reversed(range(8))] + [P(.12, -2)], lambda a, c: "slate4" if (a - x) * nx + (c - y) * ny < 0 else "slate2")
        for i in range(3, 19): a = P(i / 20, 0); q.put(a[0], a[1], "lava5" if i % 5 < 2 else "lava4")
        q.line(*P(.14, 4.4), *P(.14, -4.4), "lava2", 2); q.line(x, y, x + (2 if v == "left" else 0), y + 4, "dark3", 2)
    def shield(q, x, y, v, k):
        x += {"down": 2, "up": -2, "left": -2}[v]; w = 3.4 if v == "left" else 5.6
        q.poly([(x - w, y - 8), (x, y - 6), (x + w, y - 8), (x + w * .9, y + 2), (x, y + 9), (x - w * .9, y + 2)], lambda a, c: tone("dark", 4.4 - (a - x + w) / w * 1.1 - (c - y + 8) * .05))
        if v != "up": q.oval(x, y - 1, w * .62, 2.4, "lava1"); q.oval(x, y - 1, w * .44, 1.7, "lava4"); q.rect(x - .5, y - 2.4, 1, 3, "ink"); q.line(x, y + 3, x, y + 6, "lava2")
    def over(p, v, k, by):
        for s in ((-1, 1) if v != "left" else (0,)):
            c = 24 + s * 10 + (s == 0)
            layer(p, lambda q: ([limb(q, [(c + i * 3, 20), (c + i * 4 + s * 2, 14.6 - (i == 0) * 2)], 1.4, .5, "bone", 1, 4) for i in (-1, 0, 1)], q.ball(c, 22, 5, 3.8, "dark", 2, 5), q.line(c - 3, 24, c + 3, 24, "lava2")), 0, by)
    return biped(body, head, cx=24, gy=45, S=48, hip=(4.4, 36), leg=(2.4, "dark"), sh=(9, 23), arm=(2, "dark"), hand="dark", al=10, ao=3, front=True, weapon=blade, off=shield, behind=cape, over=over, stride=5, lift=3, footw=1.6, shadow=(15, 3.2))
monster("Demon Knight", demon_knight(), "Bosses")
