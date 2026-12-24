"""A Christmas snow adventure: people, animals, monsters, bosses, items, worn gear, things and furniture."""
from kit import *
from kit import _OWNER as _OWNER_OF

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
def quad(ramp, body, head, tail, leg, hips, gy=28, fl=1, shadow=(11, 2.6), low=0):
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
            out.append(p.ground_shadow(17.5, gy - .6, shadow[0] if v == "left" else shadow[0] * .75, shadow[1]) if shadow else p)
    return out

# ---------------------------------------------------------------------------
# People
# ---------------------------------------------------------------------------
MORE = {"A": "wood1", "B": "wood2", "C": "wood3", "D": "wood4", "6": "iron2", "7": "iron3", "8": "iron4", "9": "iron5",
        "-": "gold2", "+": "gold3", "*": "gold4", "$": "gold5", "R": "red2", "S": "red3", "T": "red4", "G": "leaf2", "H": "leaf3", "I": "leaf4",
        "=": "lava5", "~": "lava3", "J": "snow3", "L": "snow4", "M": "snow2", "X": "crystal3", "V": "crystal4", "W": "crystal5"}

def who(name, mats, down, up, left, group="People", more=None, **kw):
    person(name, mats, down, up, left, group=group, extra=dict(MORE, **(more or {})), **kw)

def hem(shoe="wood", lo=4, hi=11, side=(5, 10)):
    """Walking in a long robe: the shoes peep out in turn and the hem swings."""
    def f(p, view, k, x, y):
        if view == "left":
            a, b = side
            if k:
                p.put(x + a - 1, y + 14, p.get(x + a, y + 14)[:3]); p.put(x + b + 1, y + 14, p.get(x + b, y + 14)[:3])
                cells = [(a - 1, 3), (a, 3), (b, 1), (b + 1, 1)]
            else: cells = [(a + 1, 3), (a + 2, 2)]
        else:
            m = (lambda i: lo + hi - i) if k else (lambda i: i)
            p.a[y + 14, x + m(hi)] = 0
            cells = [(m(lo + 1), 3), (m(lo + 2), 2)]
        for i, t in cells: p.put(x + i, y + 15, shoe + str(t))
    return f

# a long red scarf: its two ends fly behind, higher and lower with every step
_hd = (2, -3, """
.....yxw....
....yyxwwv..
....xyxwwv..
....xxwwv...
..45443322..
.4544433322.
.yxyyxyxxwv.
yyxyxyxxwxwv
xxwxxwxwwvwv
.rrqqrdcrqp.
.rr#dddd#qp.
.rr#dddd#qp.
.rrSddddSqp.
.nonnnmmmll.
.43nonmml32.
d4433nm4322c
.4433om3322.""")
_hu = (2, -3, """
.....yxw....
....yyxwwv..
....xyxwwv..
....xxwwv...
..45443322..
.4544433322.
.yxyyxyxxwv.
yyxyxyxxwxwv
xxwxxwxwwvwv
.srsrrqrqqp.
.rrqsrqrqqp.
.rrrrrqqpqp.
.rrqrqqqqpp.
.nonnnmmmll.
.4443333222.
d4443333222c
.4443333222.""")
_hl = (2, -3, """
......yxw...
.....yyxwwv.
.....xyxwwv.
.....xxwwv..
...4544332..
..454443332.
.yxyyxyxxwv.
yyxyxyxxwxwv
xxwxxwxwwvwv
.dddrqrrqqp.
.d#ddrsrqqp.
.d#ddcrrqqp.
.cSddcbrqp..
..onnnmmmll.
...443332...
...454332...
...44dc32...""")
who("Holly the Brave", "green skin red autumn snow",
 [(11, 9, "...no.\n..nnml\nmnmml.\n.ll..."), _hd],
 [_hu, (8, 10, "nnl.\nonml\n.nnm\n.onm\n..nl")],
 [(11, 8, ".....no\n..nonml\nnnmmml.\nmll..."), _hl],
 step={"down": [(11, 9, "......\nnnm...\nmnnnm.\n.lmmml\n...ll."), _hd],
       "up": [_hu, (4, 10, ".onm\nonml\nonm.\nonl.\nml..")],
       "left": [(11, 9, "nnm....\nmmnnm..\n.lmmnnl\n...llml"), _hl]}, group="Heroes", pants="wood", boots="dark")

_SACK = """
....rq....
...BsrA...
..rstsrq..
.rsttssrq.
rsttssrsrq
rsttsssrrq
rstssrrrrq
rsssrrrrqp
rssrrrrqqp
.rrrrrqqp.
..rrqqqp.."""
who("Father Winter", "red skin gold straw snow", [(9, -4, _SACK), (0, -5, """
.......4........
.....45433......
....4544332.....
...454443322....
..45444333322...
..yxyyxyxxwxv...
.yyxyyxyxxwxwv..
.yxxddddddddwv..
.yxdyydddyyxwv..
.yxdd#ddd#dcwv..
.xxSd#ddd#dSwv..
.xyycddccddyxw..
.yyyxyyyyyxyyw..
3yyyyyxyxyyyxw3.
45yyyyyyyyyxxw32
454yxyyyyyxxw322
xyx4yxyyxxww3xwv
wxwBByxyxwBA2wvv
d.4443xyw3322.c.
.yxyyxywxxwxwwv.""")],
 [(0, -5, """
.......4........
.....45433......
....4544332.....
...454443322....
..45444333322...
..yxyyxyxxwxv...
.yyxyyxyxxwxwv..
.4544443333222..
.4544443333222..
.4444433332222..
.4444333332221..
.4443333322221..
.4443333222221..
34443333222222 .
454433332222232.
454433332222322.
xyx3333222213xwv
wxwBBBBAAAAA2wvv
d.4443333222.c..
.yxyyxywxxwxwwv."""), (3, -1, _SACK.replace("....rq....\n", "...rssq...\n"))],
 [(8, -3, _SACK), (1, -5, """
.......4433.....
.....4544332....
....454443332...
...4544433322...
...yxyyxyxwv....
..yyxyyxyxxwv...
..ddddyxy4432...
.yyddcxyx4332...
.d#dddcyx4332...
.d#ddSdyw4332...
cdcddyyxw3322...
.yyyxyyxw332....
.yyyyyxyxw32....
yyyyxyyxxw332...
yyyyyyxxw4332...
.yxyxyxw54332...
..xyxxw4433322..
..BBxwBxywAAA...
..4443wdc3322...
..yxyyxywxxwv...""")], after=hem("dark", 3, 12, (4, 10)))

_td = (0, -4, """
.........$*.....
........4*-.....
.......5432.....
......54432.....
.....5544332....
....554443322...
...BCBBBBBBAB...
...89VBBBB8VA...
d..7VX7BB7VX7.c.
cd.xd#dddd#dv.cb
.cdxd#dccd#cvcb.
..cwSddddddSwb..
....wcdbbdcv....
...45CDCCBB32...
..4543CCBB3322..
..dc3CC*CBB2cb..
....3BCCBBA2....""")
_tu = (0, -4, """
......$*........
......*-4.......
......5432......
......54432.....
.....5544332....
....554443322...
...BCBBBBBBAB...
...BCBBBBBBAB...
d..BBBBBBAAAA.c.
cd.xxwxwwvwvv.cb
.cdxwxwwvwvvucb.
..cxwwwvvvvuub..
....wwvvvuuu....
...45433B332....
..4544BB333322..
..dc33BB33 2cb..
....4BBAA322....""")
_tl = (0, -4, """
..........$*....
.........43*....
.......55432....
......554432....
.....5544332....
....554443322...
...CBBBBBBBAA...
...9VBBBBBBBA...
...VX7BBBAAAA.cb
...ddddxxwvv.cb.
...d#ddcwdccb...
...d#ddccwbv....
...cddddbwvv....
....CCB4332.....
....CCB43322....
....CBC.dc2.....
....CBBA322.....""")
_HAM = "8998\n7887\n.CB.\n.CB.\n.CB.\n.CB."
who("Elf Tinker", "teal skin wood gold autumn", [(0, 6, _HAM), _td], [_tu, (12, 6, _HAM)], [_tl, (4, 5, _HAM)],
 step={"down": [(0, 7, _HAM), _td], "up": [_tu, (12, 5, _HAM)], "left": [_tl, (3, 6, _HAM)]}, pants="moss", boots="wood")

# a sagging baker's cap with a point, flour on the nose, a tray of star cookies
_TRAY = "..D..C..D...\n.DCD.DC.CDC.\n898888887777\n.7777766666."
who("Elf Baker", "pink skin snow gold dark", [(0, -4, """
...nmm..........
..onnnnm........
...mnoonnm......
....nooonnnm....
...noonnnnmml...
...onnnmnnmml...
...mnnmnmmmll...
...SSSRSRRRRR...
d..rsrrrrrrqq.c.
cd.rd#dddd#dq.cb
.cdrd#dnnd#cqcb.
..crSdddddd4qb..
....rcdbbdcq....
...45oonnnm32...
..454oonnmm322..
..dc.......3cb..
....onnnnmml...."""), (2, 10, _TRAY)],
 [(0, -4, """
..........mml...
........onnnnm..
......nonnnm....
....nooonnnm....
...noonnnnmml...
...onnnmnnmml...
...mnnmnmmmll...
...SSSRSRRRRR...
d..rrsrrrrqqq.c.
cd.srsrrrqrqq.cb
.cdrrsrrqrqqqcb.
..crsrrrqqqqpb..
....rsrrqqqp....
...454on43322...
..4544nn33322...
..dc4onmm322cb..
....nn.nm.ml....""")],
 [(0, -4, """
..........mm....
.......nnnnnnm..
......noonnm.mm.
....nooonnnm....
...noonnnnmml...
...onnnmnnmml...
...mnnmnmmmll...
...SSSRSRRRRR...
...rrrrsrrqqq.cb
...dddrrrrqq.cb.
...d#ddcrdccb...
...d#ddccrbq....
...ndddSbrqq....
....oonm432.....
....onnm4332....
....oddcc322....
....onnm.22....."""), (-3, 10, "..D..C..\n.DCD.DC.\n89888877\n.777766.")], pants="pink", boots="red")

_STR = {"n": "red4", "m": "red3", "l": "red2", "y": "snow5", "x": "snow3", "w": "snow2"}
_kd = (2, 2, """
...CDCBBB...
..CDDCCBBA..
.CDDCCBCBBA.
.CCDCBBBBBA.
H+Bdddddc+GG
IHB#dddd#BHG
IHB#dddd#AHG
.mnynmyxlxl.
.ynnxymlxml.
..ynmmxmlx..
d4545443322c
.454443322..""")
_ku = (2, 2, """
...CDCBBB...
..CDDCCBBA..
.CDDCCBCBBA.
.CCDCBBBBBA.
H+CCDBCBA+GG
IHCDCBBBAAHG
IHCCBBBAAAHG
.mnynmyxlxl.
.ynnxymlxml.
..ynmmxmlx..
d4545443322c
.454443322..""")
_kl = (2, 2, """
...CDCCBB...
..CDDCCBBA..
.CDDC+CBBBA.
.CCCB+CBBBA.
.dddHIHGBBA.
.d#dHIHGBBA.
.d#dcHGBBA..
..ynmyxmlx..
.nnymyxlxm..
..ynmxmlxl..
...45d432...
...44c322...""")
who("Scarf Kid", "blue skin red wood snow", [(11, 8, "...nm.\n.ynmx.\nmynxl."), _kd],
 [_ku, (8, 11, "mxn.\nnynm\n.xml\n.ynm")], [(11, 7, ".....yn\n..mxnyn\nmynynxl\nnxml..."), _kl],
 step={"down": [(11, 9, "nm....\nymnyn.\n.lxmly\n....ml"), _kd], "up": [_ku, (4, 11, ".nxm\nmyn.\nnxm.\nyml.")],
       "left": [(11, 9, "nyn....\nmxmnyn.\n.lxmlxm\n....lxl"), _kl]}, pants="blue", boots="red")

who("Mitten Granny", "purple skin red stone gold", [(0, -1, """
......rss.......
.....rsttr......
.....qrssq......
....rsttssr.....
...rsttsssrq....
..rssrdddrsrq...
..rsddddddcrq...
..rr+++d+++rq...
..r.+#+d+#+cq...
..r.+++c+++cq...
...cSdbbbdSc....
...544cdcb332...
..54553c3 4332..
.n5x44x43x33nm..
nno44x43x32onml.
onnm4x3x32nonml.
.nml445433.nml..""")],
 [(0, -1, """
......rss.......
.....rsttr......
.....qrssq......
....rsttssr.....
...rsttsssrq....
..rsttsssrrrq...
..rstsssrrrqq...
..rstssrrrqqq...
..rrssrrrqqqp...
..rrrrrrqqqpp...
...rrrrqqqqp....
...5454433322...
..5454x433 322..
.n55x44x43x3nm..
nno5454x433onml.
onnm545433nonml.
.nml.4543..nml..""")],
 [(0, -1, """
.........ss.....
........sttr....
........rssq....
.....rsttsr.....
....rsttssrq....
...ddrssssrrq...
...dddrsssrqq...
..+++ddrssrqq...
..+#+++srrrqq...
..+++ddcrrqq....
..cdddSbrqq.....
...dcb543322....
....454x4332....
..nm45x43x32....
.nnomm443322....
.onnml5433222...
..nml.443322....""")], more={"x": "purple5", "+": "ice4"}, pants="purple", boots="dark")

_FISH = "J\nJ\nJ\nJ\nJ\nJM.\nXVX\nWVX\nWVX\n.X.\nX.X"
_fd = (0, -2, """
......4444......
....45544333....
...4554443332...
..455444433322..
..5n54n44m33m2..
.4nonnnmnmmmlm3.
.5nnmnmmmlmlml3.
.54ddddddddc432.
.44d#dddd#dc332.
.43d#dccd#dc322.
..3sssrrrrrq32..
...ssrrbbrqq....
...rssrrrrqp....
..xxsrrrrqqwv...
.xyxwsrrqwwwvv..
.dcxwwxwwvwwvc..""")
_fu = (0, -2, """
......4444......
....45544333....
...4554443332...
..455444433322..
..5n54n44m33m2..
.4nonnnmnmmmlm3.
.5nnmnmmmlmlml3.
.54544443333232.
.44544443333222.
.43444433332322.
..3.4333332.32..
....333222......
..nnonnmnmml....
.xxnnmnmmmlwv...
.xyxxwwwwwvvvv..
.dcxwwwwwvwwvc..""")
_fl = (1, -2, """
......4444.....
....45544333...
...4554443332..
..455444433322.
..5n54n44m33m..
.nonnnmnmmmlml.
.nnmnmmmlmlml..
..ddddd5443....
..d#ddd5443....
.cd#ddc4433....
..dsssr4332....
..ssrrrr32.....
..srrrrqml.....
...rrrxwwv.....
...xyxwwwvv....
...xwwdcvv.....""")
_ROD = "D\nD\nC\nC\nC\nC\nB\nB\nB\nB"
who("Ice Fisher", "wood skin bone autumn blue", [(13, -5, "..JJ.\n.D..J\nD...J\nD...J\nC...\nC..\nC\nC\nC\nB\nB\nB\nB\nB\nB\nB\nB"), (15, -2, _FISH), _fd],
 [_fu, (-2, -5, ".JJ..\nJ..D\nJ...D\nJ...D\n....C\n....C\n....C\n....C\n....C\n....B\n....B\n....B\n....B\n....B\n....B\n....B\n....B"), (-3, -2, _FISH)],
 [_fl, (-3, -5, ".JJ..\nJ..D\nJ...D\nJ...D\n....C\n.....C\n.....C\n.....C\n......C\n......B\n......B\n.......B\n.......B\n.......B\n........B\n........B"), (-4, -2, _FISH)],
 step={"down": [(13, -5, "..JJ.\n.D..J\nD...J\nD...J\nC...\nC..\nC\nC\nC\nB\nB\nB\nB\nB\nB\nB\nB"), (16, -2, _FISH), _fd]}, pants="dark", boots="iron")

def _singer(k):
    fl = ["=.=.=", ".=.=.="][0] if k == 0 else "~.~.~"
    cr = f"\n....{fl}...\n....y.y.y...\n....x.x.x...\n..HIHSHGHG..\n"
    book = "JLLLJJLLLJJ\nJLMLLJLMLLJ\nRLLMLJMLLMR\nRRRRRRRRRRR"
    d = [(2, -4, cr + """..stsrrrrq..
.ssrrrrqrqq.
.srddddddrq.
.sd#dddd#cq.
.sd#dddd#cq.
.sSdd##ddSq.
.rrdd##dcqq.
..yyxyxyxw..
.4xy444xw33.
454444433332
.4444433322.
.4544333322.
.4544333322.
454443333222"""), (2, 9 if k else 10, book)]
    u = [(2, -4, cr + """..stsrrrrq..
.ssrrrrqrqq.
.ssrsrrrqqq.
.srrsrrqrqq.
.srrrrrqrqq.
.srrrrqqrqp.
.rrrrrqqqqp.
..yyxyxyxw..
.4xyyxxwwv3.
454444433332
.4444433322.
.4544333322.
.4544333322.
454443333222""")]
    l = [(2, -4, cr + """..stsrrrrq..
..srrsrrrqq.
..ddrrrrrqq.
.d#ddrrrrqq.
.d#ddcrrrqq.
.ddddSrrqqq.
.##dcbrrqq..
..yyxyxyw...
.4xyyxxwv3..
..44444332..
...44443322.
..45443332..
..454433322.
..454433322."""), (-1, 9 if k else 10, "JL...\nJLL..\nJMLJ.\nRJLLd\n.RRRc\n...R.")]
    return d, u, l
_a, _b = _singer(0), _singer(1)
who("Choir Singer", "red skin gold dark snow", *_a, more={"J": "bone4", "L": "bone5", "M": "bone2"}, step=dict(down=_b[0], up=_b[1], left=_b[2]), after=hem("dark", 2, 13, (5, 10)))

_gd = (1, -3, """
......9.......
......8.......
.....998......
...9988877....
..998887776...
..988+$+7776..
.yxyyxyxyxwv..
.xyxyxxwxwwv..
.xd#dddd#dcv..
.xd#dddd#dcv..
.xyddddddcxv..
..xydbbbcxw...
.yx55xyxw3yxw.
yxy5454433xywv
.x44$xyx+32wv.
d5544xWx3322c.
.5443xyx3222..""")
_gu = (1, -3, """
......9.......
......8.......
.....998......
...9988877....
..998887776...
..9888877766..
.yxyyxyxyxwv..
.xyxyxxwxwwv..
.x9888777665..
.y8887777667..
.xy87777666v..
..xyxyxxwxw...
.yx5454433yxw.
yxy5444333xywv
.x44$$++--2wv.
d5544443332 c.
.54444333222..""")
_gl = (1, -3, """
......9......
......8......
.....998.....
...9988877...
..998887776..
..988+877766.
.yxyyxyxyxwv.
.xyxyxxwxwwv.
..dddd877766.
..d#dd877766.
.cd#ddc7766..
..cddcbxww...
...xyxyxywv..
...5yxywv32..
...$$*+--2...
...55dc3222..
...54443222..""")
_HALB = "..W..\n..WV.\n.WVX.\nWVVXX\nWVX.X\nWV.C.\n.X.C.\n...C\n...B\n...C\n...B\n...C\n...B\n...C\n...B\n...C\n...B\n...B\n...A"
_HALR = "\n".join(r.ljust(5, ".")[::-1] for r in _HALB.split("\n"))
who("Snow Guard", "blue skin iron gold snow", [(-3, -4, _HALB), _gd], [_gu, (13, -4, _HALR)], [_gl, (-2, -4, _HALB)],
 step={"down": [(-3, -5, _HALB), _gd], "up": [_gu, (13, -5, _HALR)], "left": [_gl, (-3, -5, _HALB)]}, pants="slate", boots="dark")

def _ginger(k):
    lg = ["..xyyx..yyxw..\n..4554..4432..\n..4443........", "..yyxw..xyyx..\n..5544..4432..\n........3332.."][k]
    hd = """
....45444 3...
...45555443...
..4555554443..
..55#5544#43..
..55#5544#43..
..5S555444S3..
..45y5544y43..
...45yyyy43...
""".replace("4 3", "43").strip("\n")
    arms = [".4544mnlm4433.\n55y455nm443y32\n5.y455444433.2", "..544mnlm44333\n.5y455nm443y32\n55y455444433.."][k]
    d = (1, 0, hd + "\n" + arms + "\n...45HH4432...\n...45544432...\n" + lg)
    hb = """
....454443....
...45555443...
..4555554443..
..5555554443..
..5555544443..
..5555444433..
..4554444433..
...44444333...
""".strip("\n")
    u = (1, 0, hb + "\n" + arms.replace("mnlm", "4444").replace("nm", "44") + "\n...45544432...\n...45544432...\n" + lg)
    ls = ["...yyxyxw.....\n...4443332....\n...444.322....", "...yyxyxw.....\n..45443332....\n..444...322..."][k]
    s = (1, 0, """
....45443.....
...4555443....
..455554443...
..4#5554443...
..4#5554443...
..45555S443...
..yy5554433...
...yyy4433....
....nm4432....
...5n5y432....
..%%5yy432....
...5HyD432....
...545443.....
""".strip("\n").replace("%%", "55" if k else ".5") + "\n" + ls)
    return d, u, s
_a, _b = _ginger(0), _ginger(1)
who("Gingerbread Friend", "wood skin red snow snow", *_a, step=dict(down=_b[0], up=_b[1], left=_b[2]))

# ---------------------------------------------------------------------------
# Animals
# ---------------------------------------------------------------------------
def _peng(k):
    fd = ["..+*+..++...", "...++..+*+.."][k]
    d = (2, 1, """
....2322....
...233221...
..23332211..
..2y322y11..
..yy#yy#yw..
..yy#**#yw..
..Syy*+yxS..
..2yyyyxx1..
.22yyyyxw11.
""".strip("\n") + "\n" + ["332yyyyxw211\n3.2yyyyxw2.1\n..1yyyxxw1..\n..11xxww11..\n...111100...", ".32yyyyxw21.\n.32yyyyxw21.\n.21yyyxxw11.\n..11xxww11..\n...111100..."][k] + "\n" + fd)
    u = (2, 1, """
....2322....
...233221...
..23332211..
..23332211..
..23322211..
..23322211..
..22322111..
..22222111..
.2233222111.
""".strip("\n") + "\n" + ["332332221211\n3.23322212.1\n..22322111..\n..12222111..\n...112100...", ".32332221 1.\n.32332221 1.\n.2222221111.\n..12222111..\n...112100..."][k].replace(" ", "2") + "\n" + fd)
    s = (2, 1, """
....2332....
...233321...
..2y33321...
..y#y3321...
+*y#y3321...
.+yySy321...
..yyyy3221..
..yyy33221..
.yyyy23321..
""".strip("\n") + "\n" + [".yyyy2332211\n.yyyx2332111\n.yyyxx23211.\n..yxxx2211..\n...xx11111..\n...+*++.....", ".yyyy33221..\n.yyyx332211.\n.yyyx3221111\n..yxx221111.\n...xx1111...\n..+*+..++..."][k])
    return d, u, s
_a, _b = _peng(0), _peng(1)
who("Penguin", "slate skin red pink snow", *_a, step=dict(down=_b[0], up=_b[1], left=_b[2]), group="Animals")

def _reindeer():
    l = legend("wood snow red gold dark")
    ANT = ["4....4", "44.4.4", ".4.4.4", ".44444", "..443.", "...43."]
    def horned(q, x, y, rows, l, n):       # the first n rows are antlers, lighter than the fur
        t = str.maketrans("2345", "wxyz"); q.grid(x, y, [r.translate(t) if i < n else r for i, r in enumerate(rows)], dict(l, w="straw1", x="straw2", y="straw3", z="straw4"))
    def body(q, v, k):
        if v == "left":
            limb(q, [(24, 21.5), (18, 22), (12, 21)], 4.4, 5, "wood", 1, 4)
            q.oval(11, 24, 3.4, 3, "snow3"); q.oval(10.6, 23.6, 2.4, 2.4, "snow4")
            for x, y in ((19, 18), (22, 19), (20, 20)): q.put(x, y, "wood5")
            for y in range(16, 28):
                for x in (14, 15): q.put(x + (y > 24), y, "red3" if x == 14 else "red2") if q.solid(x, y) else None
            for i in range(8): q.put(8 + i, 21 + (i < 4) + (i < 2), "red3")
            q.put(14, 22, "gold4"); q.put(15, 22, "gold3")
        else:
            q.ball(16, 21.5, 5.6, 6, "wood", 1, 4)
            if v == "down":
                q.oval(16, 22.5, 3.8, 4.4, "snow3"); q.oval(15.6, 22, 2.8, 3.6, "snow4")
                for x in range(11, 22): q.put(x, 21 + (abs(x - 16) < 3), "red3" if x < 17 else "red2"); q.put(x, 22 + (abs(x - 16) < 3), "red2" if x < 17 else "red1")
                q.grid(15, 23, ["4*", "*3"], {"4": "gold4", "*": "gold5", "3": "gold2"})
            else:
                q.rect(10, 19, 12, 2, "red3"); q.rect(10, 20, 12, 1, "red2")
    def head(q, v, k):
        if v == "left":
            horned(q, 1, 1, ["........4..4....", "....4...4..4.3..", "....4.4.44.4.33.", "....44444.44.3..", ".....333.44333..", ".......33.33....", ".......3333.32..", ".....344443322..", "...3444444332...", "..44#54443322...", "..44#44443322...", "1344444433322...", "1145444333321...", ".33433..33322...", "........33332...", "........333332..", ".........33332.."], l, 7)
        else:
            horned(q, 6, 1, ["..4..............3..", "4.4..............3.3", "4.44.4........3.33.3", ".444.4........3.333.", "..44444......33333..", "....3344....3322....", "......33.44.22......", "..32..34444332..21..", "...443454433322221..", "....4454444332211...", ".....444444332......"] + (["....44#4444#332.....", "....44#4444#332.....", "....4445555 332.....".replace(" ", "4"), ".....45555554 2.....".replace(" ", "3"), ".....45522554 2.....".replace(" ", "3"), "......5211243.......", ".......5443........."] if v == "down" else [".....344443322......", ".....344433222......", ".....333333222......", "......3333222.......", ".......33322........"]), l, 6)
    def tail(q, v, k):
        if v == "left": q.ball(28, 18 - k, 2, 1.8, "snow", 2, 5)
        elif v == "up": q.ball(16 + (k * 2 - 1), 21, 2.4, 2.8, "snow", 2, 5)
    fr = quad("wood", body, head, tail, (1.2, "wood", "dark"), {"left": (11, 23, 23), "down": (3.2, 4.6, 23)}, gy=32, shadow=None)
    return fr
add("Reindeer", walker(_reindeer()), "person", "Animals")

# ---------------------------------------------------------------------------
# Monsters
# ---------------------------------------------------------------------------
def snowman(k):
    p = Pic(32, 32); b = k; s = -1 if k else 1
    def arm(q, d):
        up = (d < 0) == (k == 0); x0 = 16 + d * 7; y0 = 17 + b; x1 = 16 + d * 11.6; y1 = 10 if up else 17
        q.line(x0, y0, x1, y1, "wood2", 2); q.line(x0, y0, x1, y1, "wood3"); q.line(x1, y1, x1 + d * 1, y1 - 4, "wood3"); q.line(x1, y1, x1 - d * 2, y1 - 3, "wood3"); q.line(x1, y1, x1 + d * 2, y1 - 1, "wood2")
    layer(p, lambda q: arm(q, -1)); layer(p, lambda q: arm(q, 1))
    layer(p, lambda q: q.ball(16, 24 + b * .4, 9.6 + b * .6, 6 - b * .4, "snow", 1, 5))
    layer(p, lambda q: q.ball(16, 16.6 + b, 7, 5, "snow", 1, 5))
    for x, y in ((16, 18), (16, 22), (15, 25)): p.rect(x, y + b, 2, 2, "dark1"); p.put(x, y + b, "dark3")
    layer(p, lambda q: q.ball(16 + s * .5, 10 + b, 6.4, 5.2, "snow", 2, 5))
    o = 0 if k else 1; y = 7 + b
    p.grid(10 + o, y, ["#........#", ".##....##.", "..##..##..", ".###..###.", "..#....#.."], legend("dark"))
    p.put(12 + o, y + 3, "lava4"); p.put(17 + o, y + 3, "lava4"); p.put(11 + o, y + 3, "ink"); p.put(18 + o, y + 3, "ink")
    layer(p, lambda q: q.grid(14 + o, y + 4, [".4.", "543", ".32", "..2"], legend("autumn")))
    for i, d in enumerate((1, 0, 0, 1)): p.rect(12 + o + i * 2 + (i > 1), y + 7 + d - (0 if 0 < i < 3 else 0), 1, 1, "ink")
    def bucket(q):           # a dented bucket for a hat, worn askew
        q.poly([(10, 6), (13, 0.5), (21, 1.5), (23, 8), (16, 8)], lambda x, y: tone("iron", 5 - (x - 10) * .28 - (y == 3) * 1.2)); q.poly([(9, 5), (24, 7.6), (24, 9), (9, 7)], lambda x, y: "iron4" if x < 15 else "iron3")
        q.line(22, 3, 25, 6, "iron4"); q.put(25, 7, "iron3")
    layer(p, bucket, s if k else 0, 1)
    return p.ground_shadow(17.5, 28.6, 11, 2.6)
monster("Grumpy Snowman", both(snowman))

def frost_bat(k):
    p = Pic(16, 16); l = legend("ice crystal snow", r="red4")
    p.grid(0, 1 + k, (["...............", ".4...2..2....4.", "534..43.32..322", "5434.45432.3321", "454333ddc33322 1".replace(" ", ""), "5.443rdcr3222.1", "4.3.4dddc32.2.1", "3.2..5@@@2..1..", "..2..45442..1..", ".....3433......", "......3.2......"],
                      [".....2..2......", ".....43.32.....", ".....45432.....", "..443dddc332...", ".5443rdcr3321..", "54433dddc33221.", "543.35@@@22.321", "53.3.45442.2.21", "5..3.3433..2..1", "4..3..3.2..1..1", "4...........1.."])[k], l)
    return p.outline()
monster("Frost Bat", both(frost_bat))

def ice_slime(k):
    p = Pic(16, 16); t = k * 2; l = legend("ice crystal")
    p.grid(1, 2 + t, ["....5...4.....", "...54..54..3..", "...543.543.43.", "..5544354324 2".replace(" ", "3")], l)
    rows = ["..554444433...", ".5544444433322"[:14], ".54444443333 2".replace(" ", "3"), "5444#444#33322", "544@#44@#33332", "544444444333 2".replace(" ", "3"), "5444#@#@#33322", "44444####33222", ".443333333222."]
    if k: rows = [".555444444333.", "55444444433332", "5444#444#33322", "544@#44@#33332", "54444####33332", "4443333333222 ".strip() + "2"]
    p.grid(1, 14 - len(rows), rows, l)
    p.put(4, 8 + t, "ice5"); p.put(11, 10 + k, "crystal3"); p.put(12, 11, "crystal3")
    p.outline(); return p.ground_shadow(9, 13.8, 7, 1.7)
monster("Ice Slime", both(ice_slime))

def naughty(k):
    p = Pic(16, 16); l = legend("wood snow", r="red3", R="red4", g="leaf3")
    p.grid(2, 0, ["...4444.....", "..45555.....", ".455555.....", ".5#5555.4...", ".5##5##4443.", ".55R55R5443.", ".4555555443.", ".4e#e#e#443.", "..4#e#e443.."], l)
    p.grid(1, 9, ([".e54444433.e..", "445445r444344.", "43.45444443.43", "...455r4443...", "..4554..443...", "..edd....332..", "..........dd.."],
                  ["..544444433...", ".4544r44434.ee", "e4.45444443344", ".e.455r4443.3.", "...455..4432..", "...454...ded..", "..edd........."])[k], l)
    p.outline(); return p.ground_shadow(9, 14.4, 5.6, 1.4)
monster("Naughty Gingerbread", both(naughty))

def icicle_imp():
    l = legend("crystal ice snow", y="lava4", r="lava3")
    def head(q, v, k):
        hornf = ["....e..........e....", "....ed........ed....", "....edd......edc....", ".....edd....edc....."]
        if v == "left":
            q.grid(7, 4, ["........e.....e..", ".......ed....ed..", "......edd...edc..", ".....4ed433edc...", "....4444333322...", "...44444333322d..", "...#yy4443322edd.", "...4##444332eddc.", "..5444444332.cc..", ".4454444332......", "...4@#@#332......", "....44#3321......", ".....33322......."], l); return
        rows = hornf + [".....ed444433dc.....", "e....5444433322....d", "ded.544444333322.ddc", ".dde4#444433#322dcc.", "..dd4##4443##32dcc..", "...d44yy44yy332cb...", "....444444433322....", ".....4@#@#@#322.....", ".....44#@#@3322.....", "......44433322......", "........3322........"]
        if v == "up": rows = hornf + [".....ed444433dc.....", "e....5444433322....d", "ded.544444333322.ddc", ".dde444444333322dcc.", "..dd44444433332dcc..", "...d44444333322cb...", "....444433333222....", ".....4433333222.....", "......33332222......", ".......333222......."]
        q.grid(6, 4, rows, l)
    def body(q, v, k):
        w = 3.6 if v == "left" else 4.4
        q.ball(16, 21, w, 4.4, "crystal", 1, 4)
        if v == "down": q.oval(15.6, 21.6, 2.6, 3, "crystal4"); q.put(14, 20, "crystal5")
        q.grid(12 if v != "left" else 13, 23, ["edddcccb", ".edcdcb.", ".e.d.c.."][: 3], l)
    def spear(q, x, y, v, k):
        tx = x - 5 if v == "left" else x + (2 if v == "up" else -2); ty = y - 12
        q.line(x, y + 4, tx, ty + 5, "wood3"); q.line(x + 1, y + 4, tx + 1, ty + 5, "wood1")
        q.poly([(tx - .6, ty - 2), (tx + 1.6, ty - 2), (tx + 3.4, ty + 4), (tx + .7, ty + 7), (tx - 2, ty + 4)], lambda a, b: "ice5" if a < tx else "ice4" if a < tx + 1 else "ice2")
    def tail(q, v, k):
        d = 1 if k else -1
        if v == "left": limb(q, [(18, 23), (23, 25), (26, 21 + d)], 1.1, .6, "crystal", 1, 4); q.poly([(26, 16 + d), (29, 20 + d), (26, 23 + d), (24, 20 + d)], "ice4")
        else: limb(q, [(16, 24), (21, 26), (25, 22 + d)], 1.1, .6, "crystal", 1, 4); q.poly([(25, 17 + d), (28, 21 + d), (25, 24 + d), (23, 21 + d)], "ice4")
    return biped(body, head, hip=(2.6, 23.5), leg=(1.1, "crystal"), sh=(4, 19), arm=(1, "crystal"), al=4, ao=4, weapon=spear, behind=tail, footw=1.5, stride=3, shadow=(8, 2.2))
monster("Icicle Imp", icicle_imp())

def snow_wolf():
    l = legend("snow ice", y="crystal4")
    def spikes(q, pts):
        for x, y, h in pts: q.poly([(x - 1.6, y + 2), (x + 1.2 + h * .25, y - h), (x + 2.2, y + 2)], lambda a, b: "crystal5" if a < x else "crystal4" if a < x + 1 else "crystal2")
    def body(q, v, k):
        if v == "left":
            spikes(q, [(13, 13, 5), (17, 14, 6), (21, 15, 4)])
            limb(q, [(24, 19), (18, 19), (12, 18)], 4, 5.4, "snow", 1, 5)
            for x, y in ((7, 18), (9, 21), (12, 23), (16, 22), (10, 17)): q.poly([(x, y - 2), (x + 4, y - 1), (x + 2, y + 4)], "snow2" if y > 20 else "snow4")
        else:
            if v == "up": spikes(q, [(12, 15, 4), (19, 15, 4)])
            q.ball(16, 19.5, 6.4, 6.4, "snow", 1, 5)
            if v == "down":
                for x in range(10, 22, 3): q.poly([(x, 16), (x + 4, 16), (x + 2, 22 + (x % 2) * 2)], "snow4" if x < 15 else "snow3"); q.line(x + 4, 18, x + 2, 22 + (x % 2) * 2, "snow2")
            else: spikes(q, [(15, 14, 6), (15, 20, 4)])
    def head(q, v, k):
        if v == "left": q.grid(1, 6, ["..........4..3..", ".........45.42..", "........4554322.", "......3455544322", ".....4555544 4322".replace(" ", ""), "...455#y54443 322".replace(" ", ""), "##55555555443 32.".replace(" ", ""), "#4555554443 3322.".replace(" ", ""), ".@#@#54433333 2..".replace(" ", ""), "...4#@443.3.2...", "....333.2......."], l)
        elif v == "down": q.grid(8, 5, ["..4..........3..", "..45........32..", "..4d5.4554.3b2..", "..4dd455544bb2..", "..455555544432..", ".45555555444332.", "455#y5554y#43322", "4555#5554#443322", ".45555554444332.", "4.355#55#4433.2.", "..4455##544332..", "...3@#55#@32....", "....3@##@32.....", ".....33322......"], l)
        else: q.grid(8, 7, ["..4..........3..", "..45........32..", "..455.4554.332..", "..455455544332..", ".4555555444332 .".replace(" ", "3")[:16], "4555555444433322", ".45555544443332.", "4.344444333322.2", "...3.333322.2..."], l)
    def tail(q, v, k):
        if v == "left": limb(q, [(24, 19), (27, 15 + k), (27.6, 10 + k * 3)], 1.6, 2.6, "snow", 2, 5); q.oval(27.6, 9 + k * 3, 1.4, 1.6, "ice3")
        elif v == "up": limb(q, [(16, 21), (16 + (2 if k else -2), 24), (16 + (4 if k else -4), 27)], 1.6, 2.6, "snow", 2, 5); q.oval(16 + (4 if k else -4), 28, 1.2, 1, "ice3")
    return quad("snow", body, head, tail, (1.5, "snow", "ice"), {"left": (11, 23, 21), "down": (3.6, 5, 21)})
monster("Snow Wolf", snow_wolf())

def key(q, cx, cy, k, side=False):
    """The wind-up key, turning: wide, then narrow."""
    r = 1.4 if k else 2.6
    if side: q.rect(cx, cy, 4, 2, "gold2"); q.rect(cx, cy, 4, 1, "gold3"); cx += 5; cy += 1; pts = [(cx, cy - 3), (cx, cy + 3)]
    else: pts = [(cx - r - .6, cy), (cx + r + .6, cy)]
    for x, y in pts: q.oval(x, y, 1.8 if side and k else 2.6 if not side and not k else 1.7, 2.5, lambda a, b: "gold5" if a < x and b < y else "gold3"); q.put(x, y, "gold0")

def nutcracker():
    l = legend("red plaster dark gold snow")
    def head(q, v, k):
        if v == "down": q.grid(10, 2, ["...mmmllk...", "..nmmmlllk..", "..nmmmlllk..", "..nmmsslkk..", "..nmsttqlk..", "..nmmsslkk..", "..rssssrrq..", ".mmmmmmllll.", ".lcddddddcl.", ".ld##dd##cl.", ".kd#4dd4#ck.", ".xcddccddcw.", ".yx##xx##xw.", ".yk@#@@#@kw.", "..x@#@@#@w..", "..yxyxxwxw..", "...yxyxww..."], l)
        elif v == "up": q.grid(10, 2, ["...mmmllk...", "..nmmmlllk..", "..nmmmlllk..", "..nmmmllkk..", "..nmmmllkk..", "..nmmmllkk..", "..rssssrrq..", ".mmmmmmllll.", ".yyxyxxxwww.", ".yxyxxwxwww.", ".yxyxxwxwww.", ".yxyxwxwwvw.", ".yxxxwxwwvw.", "..xyxwxwvw..", "...xxwwwv..."], l)
        else: q.grid(10, 2, ["...mmmllk...", "..nmmmlllk..", "..nmmmlllk..", "..ssmmllkk..", "..tsmmllkk..", "..ssmmllkk..", "..rssssrrq..", ".nmmmmmllll.", "..dddddxwwv.", "..d##ddxwwv.", ".dd#4dcxwwv.", ".cddddcxwwv.", ".x##xxxwwwv.", ".y@#@kxwwv..", "..@#@kxww...", ".yxyxxww....", "..yxxw......"], l)
    def body(q, v, k):
        w = 4 if v == "left" else 5.6
        for y in range(18, 26):
            for x in range(int(16 - w), int(16 + w)): q.put(x, y, tone("red", 4.4 - (x - 16 + w) * .28 - (y == 25)))
        if v == "down": q.rect(15, 18, 2, 7, "red1"); [q.put(x, y, "gold4") for y in (19, 21, 23) for x in (13, 18)]
        q.rect(int(16 - w), 23, int(2 * w) + (v != "left"), 2, "dark1"); q.rect(15 if v != "left" else 12, 23, 2, 2, "gold4")
    def back(q, v, k):
        if v == "left": key(q, 20, 20, k, True)
        elif v == "up": q.rect(15, 20, 2, 3, "gold2"); key(q, 16, 19, k)
        else: q.line(20, 16, 24, 12, "gold2", 2); key(q, 24.4, 11, k)
    def over(p, v, k, by):
        for x in ((10, 21) if v != "left" else (15,)): layer(p, lambda q: (q.rect(x - 1, 17, 4, 2, "gold4"), q.rect(x - 1, 18, 4, 1, "gold2")), 0, by)
    return biped(body, head, hip=(3, 24.5), leg=(1.7, "snow"), foot="dark", sh=(6, 19), arm=(1.5, "red"), hand="plaster", al=6, ao=1, behind=back, over=over, stride=3.6, shadow=(8, 2.4))
monster("Windup Nutcracker", nutcracker())

def present(k):
    p = Pic(32, 32); o = 3 if k else 0; t = 11 - o       # t: the top of the lid
    def ribbon(q, s):       # arms of ribbon with a curl for a hand
        up = (s < 0) == (k == 0); y = 8 if up else 20
        a = [(16 + s * 9, 20), (16 + s * 12, 22 if up else 15), (16 + s * 12.6, y + 4), (16 + s * 10.6, y)]
        limb(q, a, 1.5, 1.2, "gold", 1, 5, bands=4); q.oval(16 + s * 10.6, y, 2.4, 2.2, "gold4"); q.oval(16 + s * 10.4, y + .2, 1, 1, "gold1")
    layer(p, lambda q: ribbon(q, -1)); layer(p, lambda q: ribbon(q, 1))
    p.rect(8, t + 4, 16, 18 - t, "dark0"); p.oval(16, 18, 6, 2.6, "flesh1")
    for x in (10, 18): p.rect(x, t + 7, 4, 3, "bone5"); p.rect(x + 1 + (x == 10), t + 8, 2, 2, "ink"); p.put(x + 1 + (x == 10), t + 8, "red3")
    def box(q):
        for y in range(19, 29):
            for x in range(6, 26):
                d = (x * 2 + y) % 8
                q.put(x, y, tone("teal", 3.8 - (x - 6) * .08 - (y == 28)) if d > 2 else tone("snow", 4.6 - (x - 6) * .1 - (y == 28)))
        q.rect(14, 19, 4, 10, "gold3"); q.rect(14, 19, 1, 10, "gold5"); q.rect(17, 19, 1, 10, "gold2"); q.rect(6, 19, 20, 1, "teal4")
    layer(p, box)
    def lid(q):
        q.poly([(6, t), (26, t), (27, t + 3), (5, t + 3)], "teal4"); q.rect(5, t + 3, 22, 3, "teal3"); q.rect(5, t + 5, 22, 1, "teal2"); q.rect(22, t + 3, 5, 3, "teal2")
        q.rect(14, t, 4, 6, "gold3"); q.rect(14, t, 1, 6, "gold5")
    layer(p, lid)
    layer(p, lambda q: q.grid(9, t - 6, [".444.....333..", "45544...44322.", "45.244.443.22.", ".4424554432 2 ".replace(" ", "."), "..444552333...", ".43.4332.32..."], legend("gold")))
    for i in range(5): p.rect(7 + i * 4, t + 6, 2, 1, "bone5"); p.put(7 + i * 4 + (i % 2), t + 7, "bone5"); p.rect(8 + i * 4, 18, 3, 1, "bone5"); p.rect(9 + i * 4, 16, 1, 2, "bone4")
    layer(p, lambda q: limb(q, [(17, 18), (18, 21), (20 + k * 2, 24 - k)], 2, 1.4, "flesh", 2, 5))
    return p.ground_shadow(17.5, 28.6, 12, 2.4)
monster("Living Present", both(present))

def frozen_ghost(k):
    p = Pic(32, 32); b = k * -1; w = 1 if k else -1
    def arm(q, s):
        y = 13 + b - (2 if (s < 0) == (k == 0) else -1)
        limb(q, [(16 + s * 6, 15 + b), (16 + s * 10, y + 3), (16 + s * 10.8, y)], 2.6, 2, "ice", 1, 4)
        for d in (-1.8, 0, 1.8): q.line(16 + s * 10.8 + d, y - 1, 16 + s * 11.2 + d * 1.2, y - 4, "crystal5")
    def sheet(q):
        q.poly([(16, 3 + b), (20, 4 + b), (23, 8 + b), (24, 14 + b), (25 + w, 21), (26 + w, 25), (23, 23), (22 + w, 29), (18, 24), (15 + w, 30), (12, 24), (9 + w, 28), (8, 23), (5 + w, 25), (7, 20), (8, 14 + b), (9, 8 + b), (12, 4 + b)],
               lambda x, y: tone("ice", 4.7 - (x - 7) * .13 - max(0, y - 18) * .16 - (.9 if y > 16 and (x + (y // 4) * w) % 5 == 0 else 0)))
    layer(p, lambda q: arm(q, 1)); layer(p, sheet); layer(p, lambda q: arm(q, -1))
    e = 10 + b
    for x, s in ((11, 1), (18, -1)): p.oval(x + 1.5, e + 1.5, 2.2, 2.8, "ice0"); p.rect(x + 1, e + 1, 2, 2, "lava4"); p.put(x + 1, e + 1, "lava5"); p.line(x - (s < 0), e - 2 + (s < 0) * 2, x + 3, e - (s < 0) * 2, "ice1")
    p.oval(16, e + 6.5, 2.4, 2.4 if k else 1.7, "ice0"); p.put(15, e + 5, "ice5"); p.put(17, e + 5, "ice5")
    layer(p, lambda q: [q.poly([(x - 1.6, 6 + b), (x + lean, 6 + b - h), (x + 2, 6 + b)], lambda a, c: "crystal5" if a < x else "crystal3") for x, h, lean in ((11, 2.6, -1), (15.5, 4, 0), (20, 2.6, 1.6))])
    for x, y in ((5, 8), (27, 20), (4, 18)): p.put(x, y + k, "ice4"); p.put(x + 1, y + k, "ice5"); p.put(x, y + 1 + k, "ice2")
    return p.ground_shadow(17, 29.4, 8, 1.8, 60)
monster("Frozen Ghost", both(frozen_ghost))

def yeti():
    l = legend("ice snow", y="lava4", t="bone5")
    def tufts(q, pts, c):
        for x, y, d in pts: q.poly([(x - 2, y), (x + 2, y), (x + d, y + 4)], c)
    def body(q, v, k):
        w = 7.4 if v == "left" else 9
        q.ball(16, 18, w, 7.6, "snow", 1, 5)
        tufts(q, [(10, 20, -1), (14, 22, 0), (18, 22, 1), (21, 20, 1)], "snow3"); tufts(q, [(12, 18, 0), (17, 19, 0)], "snow5" if v != "down" else "snow4")
        if v == "down": q.oval(16, 20, 4.4, 4, "ice2"); q.oval(15.6, 19.6, 3.6, 3.2, "ice3"); q.line(16, 17, 16, 20, "ice2")
        tufts(q, [(11, 24, 0), (16, 25, 0), (20, 24, 0)], "snow2")
    def head(q, v, k):
        if v == "down": q.grid(8, 3, ["......c.d.......", "....c.ded.d.....", "...dceeeddc.b...", "..deeeeeeddcb...", ".deeeeeeeedddcb.", ".deee4433ddddcb.", "deee43333322ddcb", "dee40033300 2dcb".replace(" ", ""), "ded3#y323y#22dcb", ".dd43332333 2cb.".replace(" ", "2"), "ded400000002dcb.", ".dd4t0000t02cb..", "..dt3t33t322b...", "..dd433332cb....", "...d.ddc.b......"], l)
        elif v == "up": q.grid(8, 3, ["......c.d.......", "....c.ded.d.....", "...dceeeddc.b...", "..deeeeeeddcb...", ".deeeeeeeedddcb.", ".deeeeeddddddcb.", "deeedeeeddddddcb", "deeeeeddddcddccb", "deeddeedddddcccb", ".ddeedddcdddccb.", "deddddddddcccbb.", ".ddddcdddccccb..", "..dcdddcccbcb...", "...d.ccb.cb....."], l)
        else: q.grid(6, 4, ["......d.c.......", "....dceed.d.....", "...deeeedddc....", "..4433eeeddcb...", ".443332eeddcb...", ".00033 2eeddccb.".replace(" ", ""), ".#y333 2eedddcb.".replace(" ", ""), "4433332eeddccb..", "43333 22edddcb..".replace(" ", ""), ".000002eddccb...", ".t00t2edddcb....", ".3t3t2ddccb.....", "..3322dcb......."], l)
    def claws(p, v, k, by): pass
    return biped(body, head, hip=(4.4, 23.5), leg=(2.4, "snow"), foot="ice", sh=(8, 14), arm=(2.5, "snow"), hand="ice", al=11, ao=2.6, over=claws, stride=4, shadow=(12, 2.8), lift=2)
monster("Snow Yeti", yeti())

# ---------------------------------------------------------------------------
# Bosses
# ---------------------------------------------------------------------------
def nut_general():
    def head(q, v, k):
        # tall bearskin hat with a plume and a gold plate
        for y in range(3, 14):
            w = 6.6 + math.sin((y - 3) / 10 * math.pi) * 1.1
            for x in range(int(24 - w), int(24 + w) + 1): q.put(x, y, tone("dark", 3.6 - (x - 24 + w) * .17 - (noise(x, y // 2, 5) < .3) * .9 + (y < 5) * .6))
        q.rect(16, 13, 16, 2, "gold3"); q.rect(16, 13, 13, 1, "gold5")
        if v == "down": q.poly([(21, 6), (27, 6), (27, 10), (24, 13), (21, 10)], lambda x, y: "gold4" if x < 24 else "gold2"); q.rect(23, 7, 2, 4, "red3"); q.rect(22, 8, 4, 2, "red3"); q.put(23, 8, "red4")
        if v == "up":
            for y in range(15, 25):
                for x in range(17, 31): q.put(x, y, tone("snow", 4.8 - (x - 17) * .13 - (x % 3 == 0) * .8)) if y < 23 or x % 3 else None
            return
        if v == "left":
            q.rect(16, 15, 9, 9, "plaster3"); q.rect(16, 15, 4, 8, "plaster4"); q.rect(25, 15, 6, 9, "snow3"); [q.rect(x, 15, 1, 9, "snow2") for x in (27, 30)]
            q.rect(15, 18, 2, 3, "plaster4"); q.put(15, 20, "red4"); q.rect(17, 17, 3, 2, "ink"); q.put(18, 17, "lava4"); q.line(16, 15, 21, 16, "dark1"); q.rect(15, 21, 8, 2, "dark1"); q.put(14, 20, "dark1")
            return
        for y in range(15, 23):
            for x in range(17, 31): q.put(x, y, tone("plaster", 4.6 - (x - 17) * .14))
        for x in (16, 30): q.rect(x, 15, 2, 8, "snow4" if x < 20 else "snow2")
        q.line(18, 15, 22, 17, "dark0", 2); q.line(29, 15, 26, 17, "dark0", 2)
        for x in (19, 26): q.rect(x, 17, 3, 2, "ink"); q.put(x + 1, 17, "lava4"); q.put(x + 1, 18, "lava3")
        q.rect(18, 20, 2, 2, "red4"); q.rect(28, 20, 2, 2, "red3"); q.rect(23, 18, 2, 3, "plaster5"); q.put(24, 20, "plaster2")
        q.poly([(24, 20), (28, 21), (31, 19), (29, 23), (24, 22.6), (19, 23), (17, 19), (20, 21)], "dark1")
    def jaw(p, v, k, by):
        if v == "up": return
        o = 3 if k else 0
        if v == "down":
            p.rect(18, 23 + by, 12, 4 + o, "dark0"); p.rect(19, 23 + by, 10, 2, "bone5"); [p.put(x, 24 + by, "bone2") for x in (21, 24, 27)]; [p.put(x, 23 + by, "bone3") for x in (21, 24, 27)]
            def d(q):
                q.poly([(17, 26 + o), (31, 26 + o), (30, 31 + o), (27, 34 + o), (21, 34 + o), (18, 31 + o)], lambda x, y: tone("snow", 5 - (x - 17) * .12 - (x % 3 == 0) * .9)); q.rect(18, 24 + o, 12, 2, "plaster3"); q.rect(18, 24 + o, 12, 1, "plaster5"); q.rect(19, 23 + o, 10, 2, "bone5"); [q.rect(x, 23 + o, 1, 2, "bone2") for x in (21, 24, 27)]
            layer(p, d)
        else:
            p.rect(16, 23 + by, 7, 4 + o, "dark0"); p.rect(15, 23 + by, 7, 2, "bone5"); p.put(17, 23 + by, "bone2"); p.put(19, 24 + by, "bone2")
            layer(p, lambda q: (q.poly([(14, 26 + o), (25, 26 + o), (24, 31 + o), (18, 33 + o)], lambda x, y: tone("snow", 5 - (x - 14) * .16 - (x % 3 == 0) * .9)), q.rect(14, 24 + o, 11, 2, "plaster4"), q.rect(15, 23 + o, 7, 1, "bone5")), 0, by)
    def body(q, v, k):
        w = 6 if v == "left" else 9
        for y in range(24, 39):
            ww = w - (1.4 if y > 32 else 0)
            for x in range(int(24 - ww), int(24 + ww)): q.put(x, y, tone("blue", 3.7 - (x - 24 + ww) * .15 - (y > 35) * .5))
        if v == "down":
            q.rect(20, 25, 8, 10, "red2"); q.rect(20, 25, 1, 10, "gold4"); q.rect(27, 25, 1, 10, "gold3")
            for y in (33,): q.rect(21, y, 6, 1, "gold3")
            q.line(15, 25, 29, 35, "snow4", 2)
        elif v == "up":
            q.rect(23, 25, 2, 12, "blue1"); q.line(32, 25, 17, 35, "snow4", 2); q.rect(21, 33, 1, 1, "gold4"); q.rect(26, 33, 1, 1, "gold4")
        else: q.line(19, 26, 28, 34, "snow4", 2)
        q.rect(int(24 - w) + 1, 35, int(2 * w) - 2, 2, "dark1"); q.rect(22 if v != "left" else 18, 34, 4, 4, "gold4"); q.rect(23 if v != "left" else 19, 35, 2, 2, "gold1")
    def lever(q, v, k):          # the long lever in his back that moves the jaw
        d = 3 if k else 0
        if v == "up": q.rect(22, 20, 4, 22 - d, "wood3"); q.rect(22, 20, 1, 22 - d, "wood4"); q.rect(25, 20, 1, 22 - d, "wood1"); q.rect(21, 40 - d, 6, 3, "gold3"); q.rect(21, 40 - d, 6, 1, "gold5")
        elif v == "left": q.poly([(29, 20), (33, 22), (39 + d, 37 - d), (36 + d, 39 - d)], lambda x, y: "wood4" if x < 33 else "wood3"); q.ball(38 + d, 39 - d, 2.4, 2.4, "gold", 2, 5)
    def sabre(q, x, y, v, k):
        d = 1 if v == "up" else -1
        if v == "left": pts = [(x - 1, y - 2), (x - 6, y - 8), (x - 9, y - 16), (x - 8, y - 22)]
        else: pts = [(x, y - 2), (x + d * 3, y - 10), (x + d * 4, y - 19), (x + d * 1, y - 27)]
        limb(q, pts, 2.1, .8, "iron", 3, 5)
        for a in curve(pts): q.put(a[0] + (.9 if d < 0 or v == "left" else -1.5), a[1], "iron2")
        q.rect(x - 3, y - 3, 7, 2, "gold4"); q.rect(x - 3, y - 2, 7, 1, "gold2"); q.line(x + 3, y - 2, x + 3, y + 2, "gold3"); q.rect(x, y, 2, 3, "wood2"); q.line(x + 2, y + 3, x + 2, y + 6, "red3")
    def over(p, v, k, by):
        for s in ((-1, 1) if v != "left" else (0,)):
            def ep(q):
                cx = 24 + s * 10.4 + (s == 0)
                q.ball(cx, 26, 4.2, 2.6, "gold", 2, 5)
                for i in range(-3, 4): q.rect(round(cx + i), 28, 1, 2 + (i % 2), "gold4" if i % 2 else "gold2")
            layer(p, ep, 0, by)
        jaw(p, v, k, by)
        pl = (24, 4) if v != "left" else (25, 4)
        layer(p, lambda q: q.grid(21 + (v == "left") * 2, 1, ["..44..", ".5443.", ".4432.", ".4332.", "..32.."], legend("red")))
    return biped(body, head, cx=24, gy=45, S=48, hip=(4.2, 37), leg=(2.3, "snow"), foot="dark", sh=(9.6, 27), arm=(2, "blue"), hand="snow", al=9, ao=2, front=True, weapon=sabre, behind=lever, over=over, stride=5, lift=3, footw=1.4, shadow=(14, 3))
monster("Nutcracker General", nut_general(), "Bosses")

def candy_witch(k):
    p = Pic(48, 48); b = 1 - k; w = 1 if k else -1
    stripe = lambda t: "red" if t % 2 < 1 else "snow"
    # cotton candy hair behind her
    layer(p, lambda q: [q.ball(x + w * .4, y + b, r, r, "pink", 1, 5, seed=3) for x, y, r in ((14, 24, 4.6), (33, 24, 4.6), (13, 29, 3.6), (34.6, 29, 3.8), (16, 19, 4.6), (31, 19, 4.6))])
    def dress(q):
        q.poly([(19, 25 + b), (28, 25 + b), (31, 33), (36, 40), (38 + w, 44), (33, 43), (29 + w, 45.6), (24, 43.4), (19 + w, 45.6), (15, 43), (9 + w, 44), (12, 39), (17, 33)],
               lambda x, y: tone("purple", 3.2 - (x - 23.5) * .07 - (y > 41) * .5 + math.sin(x * .7 + w * .6) * .6) if y < 38 + math.sin(x * .9) * 1.2 else tone(stripe((x + y * .4 + 40) / 2.6), 3.6 - (x - 23) * .05))
        q.rect(19, 32 + b, 10, 2, "gold3"); q.rect(19, 32 + b, 10, 1, "gold5"); q.oval(24, 33 + b, 2, 2, "red3"); q.put(23, 32 + b, "red5")
        for y in (27, 29): q.rect(23, y + b, 2, 1, "pink4")
    layer(p, dress)
    # the lollipop staff: a big spiral
    def staff(q):
        q.line(40, 17 + b, 40, 43 + b, "snow4"); q.line(41, 17 + b, 41, 43 + b, "snow2")
        for y in range(18, 44): 
            if (y // 2) % 2: q.put(40, y + b, "red3"); q.put(41, y + b, "red2")
    layer(p, staff)
    def lolly(q):
        for y in range(0, 21):
            for x in range(32, 48):
                dx, dy = x + .5 - 39.6, y + .5 - 9.4 - b; d = math.hypot(dx, dy)
                if d < 6.7: q.put(x, y, tone(("pink", "snow", "teal", "snow")[int((math.atan2(dy, dx) / math.tau * 4 + d * .42 + k * .8)) % 4], 4 - (dx + dy) * .16))
        q.line(36, 5 + b, 38, 4 + b, "snow5")
        q.grid(38, 16 + b, ["4.43", "4433", "3.22"], legend("red"))
    layer(p, lolly)
    def sleeve(s, hx, hy):
        layer(p, lambda q: q.poly([(23.5 + s * 4, 25 + b), (23.5 + s * 8, 26 + b), (hx + s, hy - 2), (hx - s, hy + 4), (hx - s * 4, hy + 9), (23.5 + s * 5, 31 + b)], lambda x, y: tone("purple", 3 - (x - 23.5) * .05) if y < hy + 4 else "pink4"))
        layer(p, lambda q: q.ball(hx, hy, 1.9, 1.9, "plaster", 2, 5))
    sleeve(1, 40.4, 27 + b); hy = 22 - k * 3; sleeve(-1, 8, hy)
    layer(p, lambda q: [q.poly([(a, hy - 6), (a + 2, hy - 4), (a, hy - 2), (a - 2, hy - 4)], "lava4") for a in (8,)] + [q.oval(8, hy - 5, 2.4, 2.4, lambda x, y: "leaf5" if x < 8 and y < hy - 5 else "leaf3"), q.put(4, hy - 5, "leaf4"), q.put(5, hy - 5, "leaf4"), q.put(11, hy - 5, "leaf4"), q.put(12, hy - 5, "leaf4"), q.put(4, hy - 6, "leaf4"), q.put(12, hy - 4, "leaf4")])
    B = b; b += 2
    def face(q):
        q.poly([(17, 12 + b), (30, 12 + b), (30, 19 + b), (27, 23 + b), (23.5, 25 + b), (20, 23 + b), (17, 19 + b)], lambda x, y: tone("leaf", 5.4 - (x - 17) * .12 ))
    layer(p, face)
    for x in (18, 25): p.rect(x, 16 + b, 4, 3, "ink"); p.rect(x + 1, 16 + b, 2, 2, "pink4"); p.put(x + 1, 16 + b, "pink5")
    p.line(17, 14 + b, 21, 15 + b, "pine0"); p.line(29, 14 + b, 25, 15 + b, "pine0"); p.grid(22, 16 + b, ["54", "54", "543", "222"], legend("leaf"))
    p.line(19, 21 + b, 27, 21 + b, "ink"); p.put(18, 20 + b, "ink"); p.put(28, 20 + b, "ink"); p.put(21, 21 + b, "bone5"); p.put(25, 21 + b, "bone5"); p.put(18, 19 + b, "pink3"); p.put(29, 19 + b, "pink3")
    b = B
    for x in (15, 32): layer(p, lambda q: q.ball(x, 25 + b, 2.6, 3, "pink", 2, 5))
    def hat(q):
        q.poly([(17, 13 + b), (30, 13 + b), (26, 6 + b), (24, 3.4 + b), (18 + w, 1.8 + b), (14 + w, 3.6 + b), (18, 4 + b), (19, 7 + b)], lambda x, y: tone(stripe((y * 1 + (x * .45) - b) / 2.4), 4.4 - (x - 18) * .17))
        q.oval(23.5, 13.6 + b, 12.5, 2.8, lambda x, y: tone("purple", 4.4 - (x - 11) * .09 - (y > 13 + b) * .8)); q.rect(17, 11 + b, 13, 2, "gold4"); q.rect(17, 12 + b, 13, 1, "gold2")
    layer(p, hat); layer(p, lambda q: q.ball(13 + w, 4.4 + b, 2.2, 2.2, "gold", 2, 5)); layer(p, lambda q: q.grid(21, 9 + b, ["4.3", "434", "323"], legend("pink")))
    for i, (x, y) in enumerate(((2, 34), (43, 36), (3, 8))):     # sweets float around her
        yy = y + (k if i % 2 else -k); layer(p, lambda q: q.grid(x, yy, (["4.43.", ".4432", "4.32."], [".44.", "4432", ".32."], ["3.3", ".43", "43."])[i], legend(("teal", "gold", "red")[i])))
    return p.ground_shadow(25, 44.6, 15, 2.8)
monster("Candy Witch", both(candy_witch), "Bosses")

# ---------------------------------------------------------------------------
# Items
# ---------------------------------------------------------------------------
def item(name, group, mats, rows, light=None, steam=None, **more):
    """Hand-drawn pixels, set in the middle of the square, with one dark line around them."""
    rows = rows.split(); w, h = max(map(len, rows)), len(rows)
    if w > 14 or h > 14: print("too big:", name, w, h)
    p = Pic(16, 16); p.grid((16 - w) // 2, (16 - h) // 2, rows, legend(mats, **dict(MORE, **more))); p.outline()
    if steam:
        for x, y in ((5, 1), (5, 2), (6, 0), (9, 1), (9, 2), (8, 0)): p.put(x, y, steam)
    add(name, p, "item", group, light=light)

item("Candy Cane Sword", "Weapons", "red snow leaf gold", """
........eed44.
.......ed4433.
......44...3cc
.....443....cb
....4ee....32.
....edd.......
...44c........
m.443.........
nmee..........
.nmd..........
..nml.........
.rq.ml........
rq...l........
q.............""")
item("Icicle Blade", "Weapons", "ice crystal dark gold", """
............5
..........554
.........5543
........5543.
......55543..
.....e5432...
...5.543c....
....5543.....
r..5542......
rs.e42.......
.rsqc........
.bars........
nma.qr.......
ml...........""")
item("Snowball", "Weapons", "snow ice", """
....4555....
..44555544..
.4555555443.
.4555555443.
455555544433
455555444332
455554443332
.44544443322
.3444333322.
..33333222..
....2222....""")
item("Hot Cocoa", "Food", "red snow brick leaf", """
..ccccccc...
.ceedmeedc..
.kdedldmmk..
.5444433322.
.54ded33324.
.5dedd33..3.
.54ded33..2.
.5444333222.
.44443332...
..2222222...""", steam="snow4")
item("Gingerbread Cookie", "Food", "wood snow red leaf", """
....4554....
...455543...
...5#5#43...
...4eee43...
....4443....
.4554mm4443.
e55544443332
.4d.5r43.d3.
....4433....
...455443...
..455..443..
..eed..ddc..
..44....33..""")
item("Candy Cane", "Food", "red snow leaf", """
....eed44..
...ed44433.
..444..3cc.
..44....cb.
..ee....32.
..dd....22.
..44.......
on44.lm....
nnmeemlm...
.nommml....
..n43.l....
...dd......
...dd......
...33......""")
item("Christmas Pudding", "Food", "wood snow red leaf", """
....r..qr...
....rrnqq...
.....nmm....
....eemd....
..eeeeeddd..
.eeeeeedddd.
.eddeeddcdd.
.ed4de43d3c.
4444d44333d2
4b4433b33222
.43333332a2.
.3b33222221.
edddddcccccc
.ddcccccbb..""")
# three lights: a flame bulb, a star bulb and a drop bulb, each with its own socket and glow
def star_light(name, ramp, mats, rows, spark):
    p = Pic(16, 16); p.grid(2, 1, rows, legend(mats)); p.outline()
    for x, y in spark: p.put(x, y, ramp + "5")
    add(name, p, "item", "Treasure", light=[(8, 8, 26)])
star_light("Red Star Light", "red", "red gold lava", ["....dd......", "....dc......", "...eddc.....", "...dccb.....", "...edcb.....", "...o443.....", "..no4433....", "..oo54432...", "..oon4432...", "..4on4332...", "...44332....", "....332.....", ".....2......"], [(1, 4), (12, 5), (2, 13), (12, 12), (13, 5), (12, 4)])
star_light("Gold Star Light", "gold", "gold iron lava", ["....edcb....", "....dccb....", ".....54.....", ".....54.....", "....5543....", "555555544433", ".5555555443.", "..45oo5443..", "..45oo5433..", ".4555544332.", ".4554.44332.", "444.....3322", "44........32"], [(1, 4), (14, 3), (8, 14), (13, 3)])
star_light("Blue Star Light", "crystal", "blue gold crystal", [".....dd.....", ".....dc.....", "....eddc....", "....dccb....", ".....44.....", "....5443....", "...55443....", "..5o54433...", ".5oo544332..", ".5oo544332..", ".5o5444332..", "..44444322..", "...333322..."], [(1, 5), (13, 5), (14, 12), (2, 3), (1, 4)])
item("Snow Globe", "Treasure", "ice wood snow pine", """
...555544...
..5dee4443..
.5e4q44d443.
.54qrq44443.
5d4rqp4d4432
54qrqqp44432
4e4rqqp4d432
44qqqppp4332
4nnommnnmm32
.nonnnnmmml.
..bcccbbbb..
.dcccbbbbaa.
.dcc+cbbbaa.
.ccbbbbaaaa.""")
item("Sleigh Bell", "Treasure", "gold red leaf", """
.eed....ddc.
.edcd..dccb.
..dccddccb..
....deec....
...544443...
.5554444332.
.5544444332.
555444443322
544444433322
dddddddccccb
333332222211
.4443002221.
.4332001221.
...332221...""")
item("Red Present", "Treasure", "red gold", """
...dd...cc..
..d.ed.dc.c.
..dc.dec.cb.
...dddccbb..
555554dc4333
544444dc3332
333333cb2221
.44444dc332.
.44444dc332.
.dddddedccb.
.44444dc332.
.44444dc332.
.33333cb221.""")
item("Striped Present", "Treasure", "green snow red", """
.......no.nn..
......n.no.m..
.......nommm..
....44eeommlk.
..44ee44omee2.
.4ee44eeomd22.
.5544eenmd3322
..54dd4nm33cc.
..5dd44nmcc22.
..ndnmmnlllkk.
..454ddnmc332.
..4ddd4nm3322.
...dd44ml32c..
.....33ll.....""")
item("Round Present", "Treasure", "purple pink", """
.....ee.cd..
....e.dec.c.
.....ddcc...
...5554d3...
..554ed4433.
.554e44d4332
.54e4444d332
.dedcdddccbb
.54e4444c332
.44d4444c322
..4d444c322.
..33d33c22..
....3222....""")
item("Bobble Hat", "Armor", "blue snow red", """
.....ee.....
....eeddd...
....eddcc...
....4ddc3...
...554433...
..5e44d4c3..
..54444332..
.5n4on4nm32.
.5onnmnmml2.
.5544433322.
eeddeeddccdc
eededdcdccbc
.ddcdcccbbb.""")
item("Snowflake Shield", "Armor", "blue iron snow", """
..eeeedddc..
.e55o444o3c.
e54oo44oo32c
eoo54oo43oob
e54o4oo4o32b
d54oonnoo32b
eooooomooonb
d44oonnoo32b
d44n4nn4n32b
doo43nn32nnb
.d4nn33nn2b.
..c4n33n2b..
...ccccbb...
.....bb.....""")
item("Warm Coat", "Armor", "red snow gold", """
...eeeedd...
..eedeeddd..
.45eedddc32.
5544eedc3332
544n4dc33222
54444dc33322
54.4ndcm3.32
44.44dc33.22
ee.44dcm3.dc
dd.kkmokk.cb
...44dc332..
..544dc3322.
..eeedddccc.
..dddcccbbb.""")
item("Magic Mittens", "Armor", "teal snow gold", """
......+.....
.....+*+....
.555..+.....
55443...4433
554433.44332
55*433544*32
5***33444***
45*4334434*2
.54433.43332
.55443.4432.
.eedddeddcc.
.edddcedccb.
*.dcc.dccb..""")
item("Ice Skates", "Armor", "snow iron red", """
.nm.........
..nm........
.ddcc.......
.5544.......
.5n43.......
.5443n......
.5n433......
.554443 ....
.5544444433.
.5444443332.
.kkkkkkkkkk.
..b..b...b..
eeeeddddddde
.cccccccccb.""".replace(" ", ""))
item("Mistletoe", "Materials", "leaf snow red", """
.....nm.....
...nm.nnm...
..nnmmnnnm..
...mlnnlm...
....n43l....
.4..343..33.
554.ede.4433
5544ddd44332
.554e43d332.
..55ded32...
.544.ee.332.
.54..dd..32.
5........ .2""".replace(" ", "."))
item("Top Hat", "Materials", "dark red leaf", """
...444333...
..55444333..
..54443332..
..54443332..
..54443332..
..5444333o..
..544433on..
..ddcccb.om.
..ddcccmnnm.
.5.22222.n2.
554433333222
.4444333322.
...222222...""".replace(".om.", "nom."))
item("Wool Scarf", "Materials", "green snow red", """
...5544433..
..5eed44dc3.
.54ed...dd32
.4443....322
.5443....332
.ee443..3cc.
..dd44433cb.
...44ed332..
..444dd33...
.5443.332...
.ee...443...
.4dd..eed...
.443..4dc...
.e.d..3.3...""")
item("Coal Lump", "Materials", "cave slate", """
....554.....
...5e4433...
..55443332..
.5544433322.
.54433e2221.
555433332221
54443d322211
4443332221 1
.443322c211.
..33322211..
....2211....""".replace(" ", "1"))

# ---------------------------------------------------------------------------
# Worn by the hero: 8 pictures over the 16x16 figure
# ---------------------------------------------------------------------------
def worn(name, slot, ramps, down, up, left):
    leg = {"o": "ink", "k": "dark0", "m": "skin4", "n": "skin3", "i": "iron5"}
    for r, letters in zip(ramps, ("012345", "abcdef", "uvwxyz")):
        for k, ch in enumerate(letters): leg[ch] = f"{r}{k}"
    def view(v, dy=0, flip=False):
        p = Pic(32, 32)
        for x, y, rows in (v if isinstance(v, list) else [v]): p.grid(8 + x, 16 + y + dy, rows, leg)
        if flip: p.a = p.a[:, ::-1].copy()
        return p
    bob = 1 if slot in ("weapon", "shield") else 0
    add(name + " (worn)", [view(down), view(down, bob), view(up), view(up, bob), view(left), view(left, bob), view(left, 0, True), view(left, bob, True)], "worn", "Worn " + slot)
def held(name, ramps, rows, hand):
    """`rows`: the weapon upright, leaning a little outwards to the left. `hand`: the pixel in `rows` the hand holds."""
    hx, hy = hand
    worn(name, "weapon", ramps, (3 - hx, 12 - hy, rows), (12 - (len(rows[0]) - 1 - hx), 12 - hy, [r[::-1] for r in rows]), (6 - hx, 12 - hy, rows))

held("Candy Cane Sword", ["red", "snow", "leaf"], ["..oooo..", ".offe4o.", "o44oo33o", "ofeo.oco", "oeeo..o.", "o44o....", ".o4fo...", "..ofeo..", "..o443o.", "...o4eo.", "...ozyoo", "..ozyxwo", "...o4ooo", "....oeo."], (5, 12))
held("Icicle Blade", ["ice", "crystal", "gold"], ["oo.....", "o5oo...", "o5543o.", "o5543o.", "o55c43o", ".o5543o", ".o55c3o", ".o5543o", ".o5543o", "..o543o", ".oyyxwo", "..oobbo", "....ob.", "....oo."], (4, 12))
worn("Bobble Hat", "head", ["blue", "snow", "red"],
 (1, -7, ["......oo......", "....oofeoo....", "....offeeo....", "....ofeedo....", "....oodcoo....", "..oo554433oo..", ".o5f54e433d2o.", ".o5544433332o.", "o5yxzyxyxywx2o", "o4xyxxxxwxww1o", "offeffeeefeddo", "ofefeeedeedeco", ".oddcdcccbcbo."]),
 (1, -7, ["......oo......", "....oofeoo....", "....offeeo....", "....ofeedo....", "....oodcoo....", "..oo554433oo..", ".o54f443d332o.", ".o5544433332o.", "o5xyxzyxyxwx2o", "o4xxyxxwxxwv1o", "offeffeeefeddo", "ofefeeedeedeco", ".oddcdcccbcbo."]),
 (1, -7, [".......oo.....", ".....oofeoo...", ".....offeeo...", ".....ofeedo...", ".....oodcoo...", "..oo554433oo..", ".o5f544e332do.", ".o5544433332o.", "o5yxzyxyxywx2o", "o4xyxxxxwxww1o", "offeffeeefeddo", "ofefeeedeedeco", ".oddcdcccbcbo."]))
worn("Snowflake Shield", "shield", ["blue", "iron", "snow"],
 (8, 7, ["..ooooo..", ".ofeeddo.", "ofz4z3zdo", "oe4zzz3co", "ozzzxzzyo", "oe4zzz3co", "odz3z2yco", "od43z32bo", ".odcccbo.", "..ooooo.."]),
 (-1, 7, ["..oo", ".obb", "ob12", "ob22", "ovvv", "ob22", "ob12", "ob11", ".obb", "..oo"]),
 (-1, 7, [".oooo.", "ofeedo", "ez4zdo", "e4zz3o", "ozzxzo", "e4zz3o", "dz3zco", "d43z2o", "odccbo", ".oooo."]))
worn("Warm Coat", "body", ["red", "snow", "gold"],
 (1, 9, ["..ooooooooo...", ".ofefeeedddoo.", "o5offeedddoo2o", "o4o554de3322o1", "ofeo54ed332odc", ".ooyxzxxwxwoo.", ".ofefeeeddcdo."]),
 (1, 9, ["..oooooooooo..", ".offefeededco.", "o54oeeedddo32o", "o4o544433322o1", "ofeo11311121dc", ".oo5444333 2o.".replace(" ", "2"), ".ofefeeeddcdo."]),
 (2, 9, ["...oooooo...", "..ofeeddco..", "..oe54433o..", "..od4o332o..", "..oy4fedwo..", "..od4oo32o..", ".ofeeeeddco."]))

# ---------------------------------------------------------------------------
# Things and furniture
# ---------------------------------------------------------------------------
def lv(c, d):
    """The same material, d steps lighter or darker."""
    c = rgb(c); r = _OWNER_OF.get(c)
    return c if r is None else RAMPS[r][max(0, min(5, RAMPS[r].index(c) + int(d)))]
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

def wrapped_present():
    p = Pic(16, 16)
    p.grid(2, 1, ["...nn..nm...", "..no.nmm.l..", "..nnmnmlll..", ".55.nnml.44.", "5555onnm4443", "5d55onnm4443", "ooooonnmmmmm", "nnnnnmmlllll", "4444nnml3332", "4d44nnml3d32", "4444nnml3332", "44d4nnml33d2", "3333mmll2221"], legend("teal snow gold", d="teal5"))
    p.outline(); return p.ground_shadow(9.4, 13.4, 7, 2.2)
add("Wrapped Present", wrapped_present(), "thing", "Things", solid=["#"])

def opened_present():
    p = Pic(16, 16)
    p.grid(1, 4, ["4444nm3333", "4000000002", "40ed0de0c2", "4eddeddcd2", "dee4ddccdc", "4d4nnm33c2", "444nnm3332", "nnnnnmmmml", "444nnm3332", "333mml2221"], legend("teal snow gold"))
    layer(p, lambda q: q.grid(9, 3, ["...55.", "..5nn4", ".54nn4", "n5nn43", "nnn443", "5nm432", "44432.", ".332.."], legend("teal snow gold")), 0, 3)
    layer(p, lambda q: q.grid(5, 1, ["n..m", ".nm.", "m..n"], legend("teal snow gold")), 5, 3)
    p.outline(); return p.ground_shadow(9, 13.6, 7.4, 2)
add("Opened Present", opened_present(), "thing", "Things", solid=["#"])

def frozen_pot():
    p = Pic(16, 16)
    p.grid(2, 2, ["..eeeeeee...", ".eeddddeedc.", ".d544443dcc.", "..b333221b..", ".55ed4d33d2.", "555dc4c332c2", "5545m4433322", "544mn443m322", "444nm4433m21", ".4434433321.", ".4433333221.", "..33322211.."], legend("crystal snow ice"))
    p.grid(12, 9, ["..o", ".on", "onm", "nml"], legend("ice snow crystal")); p.grid(1, 10, ["o..", "on.", "nm."], legend("ice snow crystal"))
    p.outline(); return p.ground_shadow(9, 13.6, 7, 1.9)
add("Frozen Pot", frozen_pot(), "thing", "Things", solid=["#"])

def snow_lever():
    p = Pic(16, 16)
    def stick(q):
        for i in range(8): q.rect(4 + i // 2, 4 + i, 2, 1, "red3" if i // 2 % 2 else "snow5"); q.put(5 + i // 2, 4 + i, "red2" if i // 2 % 2 else "snow3")
        q.ball(4, 3, 2.4, 2.4, "gold", 2, 5)
    p.grid(2, 9, ["...eeedddd..", "..ed01110dc.", ".eeedddddccb", "445444333322", "444d44333c22", "333222222111"], legend("slate snow"))
    layer(p, stick); p.grid(5, 11, ["edddd"], legend("slate snow")); p.grid(12, 11, ["dc", "cb"], legend("slate snow"))
    p.outline(); return p.ground_shadow(9, 13.8, 7, 1.7)
add("Snow Lever", snow_lever(), "thing", "Things", solid=["#"])

def F(name, pic, solid, **kw): add(name, pic, "big", "Furniture", solid=solid, **kw)

def garland(p, pts, seed=1, lights=None, k=0, r=2):
    """A fir branch hanging along the points, with berries or lights."""
    c = curve(pts)
    for i, (x, y) in enumerate(c):
        for dy in range(-r + 1, r + 1):
            n = noise(i, dy, seed)
            if abs(dy) < r or n > .45: p.put(x, y + dy, tone("pine", 3.6 - dy * .9 + n * 1.2))
    for i in range(2, len(c), 5):
        x, y = c[i]; col = ("red", "gold", "blue")[i // 5 % 3] if lights else "red"
        on = not lights or (i // 5 + k) % 3
        p.put(x, y, col + ("4" if on else "2")); p.put(x + 1, y, col + ("5" if on and lights else "2"))

def stocking(q, x, y, r, trim, pat):
    """A stocking on its hook: every one with another pattern."""
    for j in range(10):
        w = 5 if j < 6 else 7; o = 0
        for i in range(w if j < 9 else 6):
            v = 4 - i * .4 - (j == 9)
            c = r
            if pat == 1 and j % 3 == 1: c = "snow"
            if pat == 2 and (i, j) in ((1, 4), (3, 3), (2, 6), (4, 7)): c = "gold"; v = 4.5
            if pat == 3 and (j > 7 or i > 5): c = "gold"
            q.put(x + i, y + 2 + j, tone(c, v))
    q.rect(x - 1, y, 7, 3, trim + "5"); q.rect(x - 1, y + 2, 7, 1, trim + "3"); q.rect(x + 4, y, 2, 3, trim + "3")

def stocking_fire(k):
    p = Pic(48, 48)
    def br(x, y):
        row = y // 4; xx = x + (row % 2) * 4; n = noise(xx // 8, row, 8)
        return tone("stone" if n > .86 else "brick", 1 if y % 4 == 3 or xx % 8 == 7 else 2.6 + n * 1.3 + (y % 4 == 0) * .5)
    p.poly([(9, 14), (9, 4), (12, 4), (12, 0), (36, 0), (36, 4), (39, 4), (39, 14)], lambda x, y: lv(br(x, y), -(x > 34)))
    p.rect(4, 18, 40, 25, "brick2"); [p.put(x, y, br(x, y)) for y in range(18, 43) for x in range(4, 42)]; p.rect(42, 18, 2, 25, "brick1")
    p.poly([(14, 43), (14, 28), (18, 24), (30, 24), (34, 28), (34, 43)], "dark0")
    for x in range(13, 35):
        if not p.get(x, 24)[:3] == rgb("dark0"): pass
    for a in ((13, 28, 13, 42), (34, 28, 34, 42)): p.line(*a, "stone3")
    p.line(13, 27, 18, 23, "stone4"); p.line(18, 23, 30, 23, "stone4"); p.line(30, 23, 34, 27, "stone3"); p.rect(22, 22, 5, 3, "stone5"); p.rect(26, 22, 1, 3, "stone3")
    for y in range(26, 42):
        for x in range(15, 33):
            if math.hypot(x - 23.5, (y - 41) * .8) < (9, 10.4, 9.8)[k]: p.put(x, y, "brick1")
    for x, y, w in ((16, 40, 15), (18, 38, 12)): p.rect(x, y, w, 3, "wood2"); p.rect(x, y, w, 1, "wood4"); p.rect(x + w - 2, y, 2, 3, "straw3")
    flame(p, 20, 40, 7, 10, k); flame(p, 28, 40, 7, 9, (k + 1) % 3); flame(p, 24, 41, 9, 14, (k + 2) % 3)
    p.oval(24, 9, 5.6, 5.6, lambda x, y: tone("pine", 4.4 - (x - 18) * .16 - (y - 4) * .16 + noise(x, y, 3)) if math.hypot(x - 23.5, y - 8.5) > 2.8 else br(x, y))
    for x, y in ((20, 6), (27, 7), (21, 12), (27, 11)): p.put(x, y, "red4")
    slab(p, 1, 13, 46, 4, 3)
    candle(p, 5, 9, 5, k); candle(p, 9, 11, 3, (k + 1) % 3); candle(p, 41, 9, 5, (k + 2) % 3)
    layer(p, lambda q: (q.ball(36.5, 12.4, 2.4, 2.2, "snow", 2, 5), q.ball(36.5, 9.2, 1.7, 1.7, "snow", 3, 5), q.rect(35, 7, 4, 1, "dark2")))
    garland(p, [(2, 18), (12, 21), (24, 18), (36, 21), (45, 18)], 4)
    for x, r, pat in ((5, "red", 1), (36, "green", 2)): layer(p, lambda q: stocking(q, x, 22 + (pat == 2), r, "snow", pat))
    layer(p, lambda q: q.grid(21, 18, ["44..43", ".4443.", "4.33.2", "3....2"], legend("gold")))
    for x in range(1, 47): p.rect(x, 43, 1, 2, tone("stone", 4 - (x % 9 == 8) * 2)); p.put(x, 45, "stone2")
    for x in range(14, 34): p.put(x, 43, tone("gold", 3 + (abs(x - 24) < (7, 9, 8)[k])))
    p.outline(); return sh(p, 1, 45, 46, 1)
F("Stocking Fireplace", [stocking_fire(k) for k in range(3)], ["^^^", "###", "###"], fps=6, light=[(24, 36, 52), (6, 7, 14), (42, 7, 14)])

def parlor_tree(k):
    p = Pic(32, 48)
    layer(p, lambda q: q.tube(14, 36, 4, 6, "wood", 1, 4))
    tiers = [(39, 13.6, 14), (30, 11.4, 13), (21.5, 9, 12), (14, 6.2, 10)]
    for n, (yb, w, h) in enumerate(tiers):
        def tier(q):
            for y in range(int(yb - h), int(yb) + 2):
                t = (y - yb + h) / h; hw = max(.6, w * max(0, t) ** 1.1)
                for x in range(int(15.5 - hw), int(16.5 + hw)):
                    u = (x + .5 - 16) / hw
                    edge = yb - 1 + (1.4 if x % 4 in (1, 2) else 0) - abs(u) * 1.2 * (1 if abs(u) < .8 else 2)
                    if y <= edge: q.put(x, y, tone("pine", 4.4 - u * 1.3 - t * 1.5 + (noise(x // 2, y // 2, n) - .5) * 1.3 - (y > edge - 1.2) * .8))
        layer(p, tier)
        for i in range(int(-w) + 2, int(w) - 1):          # a chain of beads across each tier
            y = yb - 5 + 2.2 * (1 - (i / w) ** 2) - 0
            if p.solid(16 + i, y): p.put(16 + i, y, "gold4" if i % 2 else "gold2")
    L = [(16, 14, "red"), (11, 19, "blue"), (20, 20, "gold"), (15, 23, "gold"), (8, 28, "red"), (22, 27, "blue"), (14, 30, "pink"), (24, 32, "red"), (5, 37, "gold"), (11, 37, "blue"), (19, 36, "red"), (26, 38, "pink"), (17, 8, "blue")]
    for i, (x, y, c) in enumerate(L):
        on = (i + k) % 3
        if on: p.put(x, y, c + "5"); p.put(x + 1, y, c + "4"); p.put(x, y + 1, c + "4"); p.put(x + 1, y + 1, c + "3"); p.put(x - 1, y, c + "4") if on == 2 else None
        else: p.put(x, y, c + "3"); p.put(x + 1, y, c + "2"); p.put(x, y + 1, c + "2"); p.put(x + 1, y + 1, c + "1")
    layer(p, lambda q: q.grid(12, 0, ["....5....", "...554...", "555544443", ".5554443.", "..54433..", ".54..33.."][0:6], legend("gold")))
    layer(p, lambda q: (q.tube(11, 41, 10, 4, "red", 1, 4, 1), q.rect(11, 41, 10, 1, "gold4")))
    layer(p, lambda q: q.grid(3, 40, ["..4.3..", ".eeeec.", "4444443", "dddeccc", "4443332"], legend("gold blue")))
    layer(p, lambda q: q.grid(22, 41, [".nm.", "4434", "4n32", "4n32"], legend("purple red snow")))
    p.outline(); return p.ground_shadow(18, 44.4, 13, 3)
F("Parlor Christmas Tree", [parlor_tree(k) for k in range(3)], ["^^", "^^", "##"], fps=3, light=[(16, 26, 44), (16, 4, 18)])

def cookie_table():
    p = Pic(32, 32)
    for x in (4, 25): p.rect(x, 19, 3, 10, "wood3"); p.rect(x, 19, 1, 10, "wood4"); p.rect(x + 2, 19, 1, 10, "wood1")
    p.rect(2, 6, 28, 13, "snow4"); p.rect(2, 6, 28, 1, "snow5"); p.rect(2, 18, 28, 1, "snow5")
    for x in range(2, 30):                     # checked cloth with a scalloped hem
        n = 4 + (x % 6 in (1, 2, 3, 4)) ; p.rect(x, 19, 1, n, tone("snow", 3.4 - (x > 24)))
        for y in range(7, 19 + n):
            a, b = x // 3 % 2, y // 3 % 2
            if a and b: p.put(x, y, "red3" if y < 19 else "red2")
            elif a or b: p.put(x, y, "red5" if y < 19 else "red4")
        p.put(x, 18 + n, "red1")
    layer(p, lambda q: (q.oval(10, 12.5, 7, 4, "iron4"), q.oval(10, 12, 5.8, 3, "iron5")))
    for x, y, r in ((5, 9, "wood4"), (10, 8, "straw3"), (8, 12, "wood4"), (12, 11, "straw3")):
        p.grid(x, y, [".a.", "aba", ".c."], {"a": r, "b": "snow5", "c": r[:-1] + "2"})
    layer(p, lambda q: (q.tube(22, 9, 5, 6, "blue", 2, 5, 1), q.oval(24.5, 9.6, 2.5, 1.2, "wood2"), q.rect(27, 11, 1, 3, "blue3"), q.put(24, 13, "snow5")))
    layer(p, lambda q: q.grid(13, 2, ["...r....", "..eed...", ".eeddd..", "eeddddcc", ".444332.", ".4g43g2.", ".44A432."], legend("wood snow", r="red4", g="gold5", A="wood1")))
    for x, y in ((24, 6), (25, 5)): p.put(x, y, "snow4", 150)
    p.outline(); return sh(p, 2, 28, 29, 2)
F("Cookie Table", cookie_table(), ["##", "##"])

def toy_shelf():
    p = Pic(32, 32)
    p.poly([(2, 5), (6, 1), (25, 1), (29, 5), (29, 29), (2, 29)], "green2"); p.rect(4, 5, 23, 22, "green0")
    p.poly([(2, 5), (6, 1), (25, 1), (29, 5)], lambda x, y: "green4" if y < 2 else "green3"); p.rect(2, 5, 2, 24, "green3"); p.rect(2, 5, 1, 24, "green4"); p.rect(27, 5, 2, 24, "green1")
    for y in (15, 26): p.rect(3, y, 25, 2, "green3"); p.rect(3, y, 25, 1, "green4")
    p.grid(14, 2, ["4.4", "444", ".3."], legend("red"))
    layer(p, lambda q: q.grid(5, 7, ["3...3.", "43443.", "4#4#3.", ".4e43.", "434434", ".4443.", ".4.43.", "43.43."], legend("wood bone")))          # teddy
    layer(p, lambda q: q.grid(13, 9, ["..44..", "nnnnnm", "e4444b", "e4ee4b", "eeeeec", "nmmmml"], legend("red snow gold")))                                # drum
    layer(p, lambda q: q.grid(21, 6, ["..44..", ".4432.", ".dddc.", ".d#dc.", "eeeeee", ".n44m.", "nn44mm", ".n33m.", ".0..0."], legend("blue skin red", e="snow5")))        # doll
    layer(p, lambda q: q.grid(4, 19, ["4..33.....", "44.22.ddc.", "444444dbdc", "n4444ndddc", "nnnnnnnnnm", "#4#.#4##3#", ".#...#..#."], legend("teal red gold", **{"#": "iron2"})))     # train
    layer(p, lambda q: q.ball(18, 22.6, 3, 3, "red", 2, 5)); p.line(15, 22, 20, 23, "snow5"); p.line(16, 23, 20, 24, "snow3")
    for x, y, c in ((22, 22, "blue"), (24, 22, "gold"), (23, 18, "pink")): p.rect(x, y, 4, 4, c + "3"); p.rect(x, y, 4, 1, c + "5"); p.rect(x + 3, y, 1, 4, c + "1"); p.put(x + 1, y + 2, c + "5")
    p.outline(); return sh(p, 2, 28, 29, 2)
F("Toy Shelf", toy_shelf(), ["##", "##"])

def toy_bench():
    p = Pic(48, 32)
    p.rect(4, 1, 40, 10, "wood2"); [p.rect(x, 1, 1, 10, "wood1") for x in range(11, 44, 8)]; p.rect(4, 1, 40, 1, "wood4")            # tool board
    p.grid(7, 2, ["9998", ".77.", ".C.", ".C.", ".B."], MORE); p.grid(14, 2, ["CC......", "C9999999", "C88888.8", "CC......"], MORE); p.grid(25, 2, ["8.9", "889", ".8.", ".S.", ".S.", ".R."], MORE); p.grid(31, 2, [".TT.", "T..S", "S..R", ".SR."], MORE)
    p.line(37, 3, 37, 8, "iron4"); p.line(40, 3, 40, 7, "gold4"); p.rect(37, 7, 1, 2, "wood4"); p.rect(40, 6, 1, 3, "red3")
    slab(p, 1, 10, 45, 8, 2); panel(p, 3, 20, 12, 9, "wood", 2); panel(p, 33, 20, 11, 9, "wood", 2); p.rect(15, 20, 18, 9, "dark0"); p.rect(15, 27, 18, 2, "wood1")
    for x, y in ((4, 21), (34, 21), (34, 25), (4, 25)): sunk(p, x, y, 9 + (x < 9), 3, "wood", 3); p.rect(x + 4, y + 1, 2, 1, "gold4")
    layer(p, lambda q: q.grid(17, 20, ["4.4.3..", "4554433", "5443332", "4433322", "3332221"], legend("straw")))                                # shavings box
    layer(p, lambda q: q.grid(25, 21, ["44433", "4e4e2", "44432", "33321"], legend("red snow")))
    layer(p, lambda q: q.grid(18, 5, ["....433...", "...4#443..", "...3444443", ".....4432.", "4...44433.", "44444443..", ".4443343..", ".4..3..3..", "n4..n..n3m", ".nnmmmmml."], legend("bone snow red")))     # half painted little horse
    for x, y, c in ((4, 10, "red"), (9, 12, "green"), (4, 14, "blue")): layer(p, lambda q: (q.tube(x, y, 4, 4, "iron", 2, 5), q.oval(x + 2, y + .8, 2, 1, c + "4")))
    p.line(8, 10, 12, 8, "wood4"); p.put(12, 8, "green4")
    layer(p, lambda q: q.grid(33, 9, ["..+.+...", ".*+++*..", "+++6+++.", ".*+++*..", "..+.+..."], MORE)); layer(p, lambda q: q.grid(40, 12, ["443", "e4e", "432"], legend("blue snow")))
    for x, y in ((14, 16), (30, 15), (31, 16), (36, 15), (28, 11), (29, 10)): p.put(x, y, "straw5")
    p.outline(); return sh(p, 1, 45, 29, 1)
F("Toy Workbench", toy_bench(), ["###", "###"])

def rocking_horse():
    p = Pic(32, 32)
    def rocker(dy, v):
        c = curve([(3, 23 + dy), (8, 27 + dy), (16, 28.6 + dy), (24, 27 + dy), (29, 22 + dy)])
        return lambda q: [q.rect(x, y, 2, 2, tone("red", v - (j % 2) * 0)) for j, (x, y) in enumerate(c)]
    layer(p, rocker(-2, 2))
    for a in ((11, 18, 9, 25), (21, 18, 23, 24)): layer(p, lambda q: q.line(*a, "wood2", 2))
    layer(p, lambda q: limb(q, [(23, 14), (27, 15), (28, 21)], 1.6, 1, "straw", 2, 5))
    layer(p, lambda q: (limb(q, [(9, 15.5), (16, 16.4), (22, 15.5)], 4.2, 4.4, "wood", 2, 5), [q.oval(x, y, 1.1, .9, "wood5") for x, y in ((20, 14), (23, 17), (18, 18))]))
    for a in ((9, 19, 7, 26), (22, 19, 25, 26)): layer(p, lambda q: limb(q, [(a[0], a[1]), (a[2], a[3])], 1.6, 1.2, "wood", 2, 5))
    layer(p, rocker(0, 4)); layer(p, lambda q: (q.poly([(12, 11), (19, 11), (20, 17), (12, 17)], lambda x, y: tone("blue", 4 - (x > 17))), q.rect(12, 16, 8, 1, "gold4"), q.rect(13, 10, 6, 2, "red3"), q.rect(13, 10, 6, 1, "red4")))
    layer(p, lambda q: limb(q, [(10, 15), (9, 10), (7, 6)], 3.6, 2.8, "wood", 2, 5))
    layer(p, lambda q: q.grid(1, 2, [".....4.3.", "....4443.", "...44#443", ".55444433", "555544332", "3r554432.", ".rrr4rr..", "..44.3..."], legend("wood", r="red3")))
    layer(p, lambda q: q.grid(7, 2, ["44....", "5443..", ".4432.", ".54332", ".44332", "..4432", ".54332", "..4432", "...432"], legend("straw")))
    p.outline(); return p.ground_shadow(18, 28.4, 13, 2.6)
F("Rocking Horse", rocking_horse(), ["^^", "##"])

def frozen_throne():
    p = Pic(32, 48)
    def shard(q, x, yb, w, h, lean=0):
        tip = (x + w / 2 + lean, yb - h)
        q.poly([(x, yb), (x + lean * .6, yb - h * .62), tip, (x + w + lean * .6, yb - h * .55), (x + w, yb)], lambda a, b: "crystal5" if a < x + w * .28 + lean * (yb - b) / h else "crystal4" if a < x + w * .6 + lean * (yb - b) / h else "crystal3" if b < yb - h * .3 else "crystal2")
    for a in ((3, 30, 6, 22, -2), (23, 30, 6, 22, 2), (6, 26, 6, 22, -1), (20, 26, 6, 22, 1), (12, 24, 8, 23.4, 0)): layer(p, lambda q: shard(q, *a))
    layer(p, lambda q: q.poly([(9, 32), (9, 16), (12, 12), (20, 12), (23, 16), (23, 32)], lambda x, y: tone("blue", 3.2 - (x - 9) * .08 - (y > 27) * .8)))
    for x, y in ((13, 16), (18, 16), (15, 20), (13, 24), (18, 24)): p.put(x, y, "blue5"); p.put(x + 1, y + 1, "blue1")
    layer(p, lambda q: q.grid(13, 11, ["..5..", ".545.", "54f54", ".434.", "..4.."], legend("ice", f="lava5")))
    layer(p, lambda q: (q.poly([(8, 29), (24, 29), (25, 34), (7, 34)], lambda x, y: tone("snow", 5 - (y > 31) - (x > 20))), q.rect(7, 34, 18, 6, "ice3"), q.rect(7, 34, 18, 1, "ice5"), q.rect(21, 35, 4, 5, "ice2")))
    for x in (10, 14, 18, 22): p.poly([(x - 1, 35), (x + 2, 35), (x, 39)], "ice5"); p.put(x + 1, 35, "ice1")
    for x in (3, 24): layer(p, lambda q: (q.rect(x, 26, 5, 15, "ice3"), q.rect(x, 26, 1, 15, "ice5"), q.rect(x + 4, 26, 1, 15, "ice1"), q.oval(x + 2.5, 26, 3.2, 2.2, "snow5"), q.line(x + 1, 31, x + 3, 35, "ice4")))
    layer(p, lambda q: (q.rect(3, 40, 26, 2, "ice5"), q.rect(1, 42, 30, 3, "ice3"), q.rect(1, 42, 30, 1, "ice4"), q.rect(1, 44, 30, 1, "ice1")))
    p.oval(6, 42, 4, 1.6, "snow5"); p.oval(26, 43.4, 4, 1.4, "snow4")
    p.outline(); return sh(p, 1, 30, 45, 1)
F("Frozen Throne", frozen_throne(), ["^^", "##", "##"], light=[(16, 13, 24)])

def wreath():
    p = Pic(16, 16)
    for y in range(1, 15):
        for x in range(1, 15):
            dx, dy = x + .5 - 8, y + .5 - 7.6; d = math.hypot(dx, dy); a = int((math.atan2(dy, dx) + 4) * 4.2)
            if 2.6 < d < 6.2 + (a % 2) * .7: p.put(x, y, tone("pine", 3.6 - (dx + dy) * .16 + (a % 3 == 0) * 1.1 - (d < 3.6)))
    for x, y in ((4, 4), (11, 5), (3, 9), (12, 9), (8, 2)): p.put(x, y, "red4"); p.put(x + 1, y, "red3")
    p.outline(); layer(p, lambda q: q.grid(4, 10, ["44.4.33.", "4443332.", ".4.43.2.", "..4.32..", ".44..22."], legend("red"))); p.grid(7, 11, ["43"], legend("gold"))
    return p
F("Holiday Wreath", wreath(), ["#"])

def candle_arch(k):
    p = Pic(32, 16)
    for x in range(3, 29):
        h = 6.4 * math.sqrt(max(0, 1 - ((x + .5 - 16) / 13.2) ** 2))
        p.rect(x, round(11 - h), 1, 2, "wood4" if x < 18 else "wood3"); p.put(x, round(11 - h) + 1, "wood2")
    p.rect(2, 11, 28, 2, "wood4"); p.rect(2, 11, 28, 1, "wood5"); p.rect(2, 13, 28, 1, "wood2")
    p.grid(12, 8, ["..4..4..", ".443333.", "43d22d32"], legend("wood gold"))                 # a tiny carved village
    p.grid(6, 8, [".3.", ".33", "333"], legend("pine")); p.grid(23, 8, [".3.", "33.", "333"], legend("pine"))
    for i, x in enumerate((4, 9, 15, 21, 26)):
        y = (7, 4, 3, 4, 7)[i]; p.rect(x, y, 2, 3, "snow5"); p.rect(x + 1, y, 1, 3, "snow3")
    p.outline()
    for i, x in enumerate((4, 9, 15, 21, 26)):
        y = (7, 4, 3, 4, 7)[i]; j = (i + k) % 3
        p.put(x, y - 1, "lava3"); p.put(x + 1, y - 1, "lava4"); p.put(x + (j == 1), y - 2, "lava5")
        if j != 2: p.put(x + (j == 1), y - 3, "lava4")
    return p.ground_shadow(17, 13.6, 14, 1.6)
F("Candle Arch", [candle_arch(k) for k in range(3)], ["##"], fps=5, light=[(5, 6, 16), (10, 3, 16), (16, 2, 18), (22, 3, 16), (27, 6, 16)])
