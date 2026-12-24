"""Doors and gates for passages (one square), and the things heroes pick up."""
from kit import *

def arch(x, top=1, rise=5, l=1, r=14):
    """Highest row of a door with a round top at column x."""
    m, w = (l + r) / 2, (r - l) / 2 + .5
    return top + rise - rise * math.sqrt(max(0, 1 - ((x - m) / w) ** 2))

def frame(p, ramp, rise=5, l=0, r=15):
    """Stone or wooden surround with a dark opening."""
    for x in range(l, r + 1):
        for y in range(math.floor(arch(x, 0, rise, l, r) + .4), 16):
            k = x - l < 2 or r - x < 2 or y < arch(x, 0, rise, l, r) + 2.4
            v = 3.6 - (x > r - 2) * 1.6 + (y < 2) * .9 - (y % 5 == 4) * 1.3
            p.put(x, y, tone(ramp, v) if k else "dark0")

def oak_door(opened=False):
    p = Pic(16, 16); frame(p, "warmstone")
    if opened:
        for x in range(2, 5):
            for y in range(math.floor(arch(x, 2, 4, 2, 13)), 15): p.put(x, y, f"wood{4 - x + 1}")
        for y in (5, 11): p.put(2, y, "iron4"); p.put(3, y, "iron2")
        for x in range(5, 14):
            for y in range(13, 16): p.put(x, y, f"warmstone{2 if y == 13 else 3}")
        return p
    for x in range(2, 14):
        for y in range(math.ceil(arch(x, 2, 4, 2, 13)), 16):
            k = (x - 2) % 3
            p.put(x, y, f"wood{4 if k == 0 else 3 if k == 1 else 1}")
    for x in range(2, 14): p.put(x, 15, "wood1")
    for y in (6, 12):
        for x in range(2, 11): p.put(x, y, "iron4" if x < 9 else "iron2"); p.put(x, y + 1, "iron0")
        p.put(3, y, "iron5"); p.put(7, y, "iron5")
    for x, y, c in ((11, 9, "gold5"), (12, 9, "gold3"), (11, 10, "gold3"), (12, 10, "gold1")): p.put(x, y, c)
    return p

def cottage_door():
    p = Pic(16, 16)
    p.rect(1, 0, 14, 16, "wood4"); p.rect(13, 1, 2, 15, "wood2"); p.rect(1, 0, 14, 1, "wood5"); p.rect(2, 2, 11, 14, "green0")
    p.rect(3, 2, 10, 13, "green3"); p.rect(3, 2, 10, 1, "green4"); p.rect(3, 2, 1, 13, "green4"); p.rect(12, 3, 1, 12, "green1")
    p.rect(5, 4, 6, 4, "wood1")                                                     # window with a cross
    for x, y, c in ((5, 4, "gold5"), (6, 4, "gold4"), (5, 5, "gold4"), (6, 5, "gold3"), (9, 4, "gold4"), (10, 4, "gold3"), (9, 5, "gold3"), (10, 5, "gold3"),
                    (5, 7, "gold3"), (6, 7, "gold3"), (9, 7, "gold3"), (10, 7, "gold2")): p.put(x, y, c)
    for x, y in ((5, 10), (9, 10)):
        p.rect(x, y, 2, 4, "green2"); p.rect(x, y, 2, 1, "green1"); p.put(x + 1, y + 3, "green4")
    p.put(11, 9, "gold5"); p.put(11, 10, "gold2"); p.rect(2, 15, 12, 1, "green0")
    return p

def chained_door():
    p = Pic(16, 16); frame(p, "stone", 3)
    for x in range(2, 14):
        for y in range(3, 16): p.put(x, y, tone("oldwood", (3.4, 2.5, 2.5, 1)[(x - 2) % 4] - (y > 13)))
    for k in range(12):                                                             # two crossing chains
        for x in (2 + k, 13 - k):
            p.put(x, 3 + k, "iron5" if k % 2 else "iron3"); p.put(x, 4 + k, "iron0" if k % 2 else "iron1")
    p.grid(5, 6, ["..33..", ".3..3.", ".2..1.", "445432", "443332", "43KK31", "33KK21", "222111"], {**{str(i): f"gold{i}" for i in range(6)}, "K": "ink"})
    return p

def iron_door():
    p = Pic(16, 16)
    p.rect(0, 0, 16, 16, "iron1"); p.rect(1, 1, 14, 15, "iron3"); p.rect(1, 1, 14, 1, "iron5"); p.rect(1, 1, 1, 14, "iron4"); p.rect(14, 2, 1, 14, "iron2")
    p.rect(4, 3, 8, 4, "dark0")
    for x in (5, 7, 9): p.rect(x, 3, 1, 4, "iron4"); p.put(x, 3, "iron2")
    p.rect(4, 7, 8, 1, "iron5"); p.rect(1, 9, 14, 1, "iron1"); p.rect(1, 10, 14, 1, "iron4")
    for x in (2, 13):
        for y in (3, 7, 12, 14): p.put(x, y, "iron5"); p.put(x, y + 1, "iron1")
    p.rect(3, 12, 3, 3, "iron2"); p.put(4, 13, "ink"); p.put(4, 14, "ink"); p.rect(7, 12, 6, 1, "iron5"); p.rect(7, 13, 6, 1, "iron1")
    return p

def great_door():
    """The door before a big fight: dark leaves, a golden sun with a keyhole."""
    p = Pic(16, 16)
    for x in range(16):
        for y in range(16): p.put(x, y, tone("purple", 1.9 - (x in (0, 15)) - (y == 15) + (y < 2) * .6 + (x % 8 == 1) * .7))
    p.rect(0, 0, 16, 1, "gold4"); p.rect(0, 1, 16, 1, "gold2"); p.rect(0, 0, 1, 16, "gold4"); p.rect(15, 0, 1, 16, "gold1")
    p.rect(7, 2, 1, 14, "purple0"); p.rect(8, 2, 1, 14, "purple3")
    for x, y in ((7.5, 2.5), (3, 4), (12, 4), (2, 8), (13, 8), (3, 12), (12, 12), (7.5, 13.5)): p.line(7.5, 8, x, y, "gold2" if x > 8 or y > 8 else "gold4")
    p.ball(8, 8, 4, 4, "gold", 2, 5)
    p.rect(7, 6, 2, 2, "ink"); p.rect(7, 8, 1, 3, "ink"); p.rect(8, 8, 1, 3, "gold1")
    for x, y in ((2, 2), (13, 2), (2, 14), (13, 14)): p.put(x, y, "gold5"); p.put(x, y + 1, "gold1")
    return p

def portcullis():
    """Iron bars that rise from the floor. They fit a passage in any direction."""
    p = Pic(16, 16)
    for k, x in enumerate((1, 4, 7, 10, 13)):
        t = 1 if k % 2 else 0
        p.put(x, t, "iron5"); p.put(x, t + 1, "iron4"); p.put(x + 1, t + 1, "iron2")
        for y in range(t + 2, 15): p.put(x, y, "iron4" if y < 10 else "iron3"); p.put(x + 1, y, "iron1")
    for y in (5, 11):
        p.rect(0, y, 16, 1, "iron5"); p.rect(0, y + 1, 16, 1, "iron2"); p.rect(0, y + 2, 16, 1, "iron0")
        for x in (1, 4, 7, 10, 13): p.put(x, y + 1, "gold3")
    p.rect(0, 14, 16, 1, "iron1")
    for x in (2, 5, 8, 11): p.put(x + 1, 14, "iron0")
    p.darken(lambda x, y: y >= 13, .8)
    return p

def slab_door():
    p = Pic(16, 16)
    for x in range(1, 15):
        for y in range(16):
            v = 3.3 + smooth(x, y, 4, 5) * .9 + (y == 0) * 1.2 + (x == 1) * .8 - (x >= 13) * 1.4 - (y >= 14) * 1.2
            p.put(x, y, tone("stone", v))
    for x, y in ((5, 4), (6, 3), (7, 3), (8, 3), (9, 4), (10, 5), (10, 6), (10, 7), (9, 8), (8, 9), (7, 9), (6, 8), (5, 7), (6, 6), (7, 6), (8, 6)):   # a spiral, cut in
        p.put(x, y, "stone1"); 
        if p.get(x, y + 1)[:3] != rgb("stone1"): p.put(x, y + 1, "stone5")
    for x, y in ((11, 9), (11, 10), (10, 11), (10, 12), (9, 13), (12, 8), (4, 12), (3, 13)): p.put(x, y, "stone0")
    for x, y in ((1, 12), (2, 12), (1, 13), (2, 13), (3, 14), (2, 14), (13, 1), (12, 1), (12, 2)): p.put(x, y, "moss3" if y < 13 else "moss2")
    for y in range(16): p.put(0, y, "stone0"); p.put(15, y, "stone0")
    return p

def prison_door():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "dark0")
    for x in (2, 5, 8, 11): p.rect(x, 2, 1, 13, "copper3"); p.rect(x + 1, 2, 1, 13, "copper1"); p.put(x, 3, "copper5")
    p.rect(0, 0, 16, 2, "iron3"); p.rect(0, 0, 16, 1, "iron4"); p.rect(0, 0, 2, 16, "iron3"); p.rect(14, 0, 2, 16, "iron1"); p.rect(0, 14, 16, 2, "iron1"); p.rect(2, 14, 12, 1, "iron3")
    p.rect(10, 6, 5, 5, "iron2"); p.rect(10, 6, 5, 1, "iron5"); p.rect(10, 6, 1, 5, "iron4"); p.put(12, 8, "ink"); p.put(12, 9, "ink")
    return p

def hatch_door():
    """A round door of a burrow."""
    p = Pic(16, 16)
    p.oval(8, 8.5, 8, 7.8, "stone2"); p.oval(7.6, 8, 7.4, 7.2, "stone4"); p.oval(8, 8.5, 6.2, 6.2, "red0")
    p.oval(8, 8.5, 5.6, 5.7, lambda x, y: tone("red", 3.5 - ((x - 3) % 3 == 2) * 1.6 - (x > 10) * .8 + (y < 5) * .8))
    p.rect(3, 8, 10, 1, "gold3"); p.rect(3, 9, 10, 1, "red0"); p.put(8, 6, "gold5"); p.put(8, 7, "gold3"); p.put(9, 7, "gold2"); p.put(9, 6, "gold4")
    for a in range(0, 360, 45): p.put(7.7 + 6.9 * math.cos(math.radians(a)), 8 + 6.6 * math.sin(math.radians(a)), "stone1")
    return p

def palace_door():
    p = Pic(16, 16); p.rect(0, 0, 16, 16, "gold1"); p.rect(0, 0, 16, 1, "gold5"); p.rect(0, 1, 1, 15, "gold4")
    for x0 in (1, 8):
        p.rect(x0, 1, 7, 15, "red2"); p.rect(x0, 1, 7, 1, "red4"); p.rect(x0, 1, 1, 15, "red3"); p.rect(x0 + 6, 2, 1, 14, "red0")
        p.grid(x0 + 1, 3, [".44.", "4224", "4224", ".33."], {"2": "red1", "3": "gold2", "4": "gold4"})
        p.grid(x0 + 1, 9, ["4444", "4223", "4223", "4223", "3332"], {"2": "red1", "3": "gold2", "4": "gold3"})
    p.put(6, 8, "gold5"); p.put(9, 8, "gold5"); p.put(6, 7, "gold3"); p.put(9, 7, "gold3")
    return p

def barrier(k):
    p = Pic(16, 16)
    for n, (x, h, w) in enumerate(((1, 9, 3), (4, 13, 3), (7, 15, 4), (11, 11, 3), (13, 8, 3))):
        h -= (n + k) % 2
        for xx in range(w):
            for y in range(16 - h + abs(xx - w // 2), 16):
                p.put(x + xx, y, tone("crystal", 4.2 - xx * 1.1 + (y < 18 - h) * .9 + ((y + k * 3 + x) % 7 == 0) * .8))
    p.outline(inside=False)
    return p

def thorn_gate():
    p = Pic(16, 16)
    def stem(x0, bend, ramp):
        for y in range(1, 16):
            x = round(x0 + bend * math.sin(y / 15 * math.pi * 1.5))
            p.put(x - 1, y, f"{ramp}4"); p.put(x, y, f"{ramp}3"); p.put(x + 1, y, f"{ramp}1")
            if y % 5 == 2: p.put(x - 2, y, "bone4"); p.put(x - 3, y - 1, "bone5")
            if y % 5 == 4: p.put(x + 2, y, "bone3"); p.put(x + 3, y - 1, "bone4")
    stem(4, 2.4, "leaf"); stem(12, -2.4, "leaf"); stem(8, 2.2, "moss")
    for x, y in ((3, 6), (11, 11)):
        p.grid(x, y, [".45.", "4K34", ".32."], {"2": "pink1", "3": "pink2", "4": "pink3", "5": "pink4", "K": "gold4"})
    return p.outline()

D = lambda n, f: add(n, f, "thing", "Doors")
D("Oak Arch Door", [oak_door(), oak_door(True)]); D("Green Cottage Door", cottage_door()); D("Chained Door", chained_door()); D("Iron Guard Door", iron_door())
D("Great Sun Door", great_door()); D("Iron Portcullis", portcullis()); D("Carved Slab Door", slab_door()); D("Prison Door", prison_door()); D("Round Burrow Door", hatch_door())
D("Palace Double Door", palace_door()); add("Crystal Barrier", [barrier(0), barrier(1)], "thing", "Doors", fps=2); D("Thorn Gate", thorn_gate())

# ---- what heroes pick up ------------------------------------------------------
def G(rows, mats, x=0, y=0, **extra):
    p = Pic(16, 16); p.grid(x, y, rows, legend(mats, **extra)); return p.outline()

add("Red Heart", G(["..343..233..", ".45543.4432.", "455444344321", "454444443321", "444443333321", ".4433333321.", "..33332221..", "...332221...", "....3221....", ".....21....."], "red", 2, 3), "item", "Pickups")

def heart_jar():
    p = Pic(16, 16)
    p.grid(1, 1, ["...dccb..ccb...", "..decccbcccbb..", ".de44334432bba.", "de4555433322bba", "dc4554433322bba", "cc4444333322bba", "cb4433333321baa", ".cb43333221ba..", "..cb332221ba...", "...cb3221ba....", "....cb21ba.....", ".....cbba......", "......ba......."], legend("red gold"))
    return p.outline()
add("Heart Crest", heart_jar(), "item", "Pickups")

def ember(k):
    p = Pic(16, 16)
    for a in range(8):
        r = 7 if (a + k) % 2 else 5.6; an = math.radians(a * 45 + 22)
        p.line(8, 8, 7.6 + r * math.cos(an), 7.6 + r * math.sin(an), "lava3" if (a + k) % 2 else "lava2")
    p.ball(8, 8, 4.6, 4.6, "lava", 2, 5); p.ball(7.4, 7.2, 2.4, 2.4, "gold", 4, 5); p.put(6, 6, "snow5"); p.put(7, 5, "snow5")
    return p.outline("lava0")
add("Burning Sunstone", [ember(0), ember(1)], "item", "Pickups", fps=4)

add("White Quill", G(["............55.", ".........55454.", ".......5545443.", ".....555554433.", "....5555544432.", "...55545443332.", "..455554443.3..", "..4554444332...", ".4545443.32....", ".444443332.....", ".44d3.332......", "..d.2232.......", ".d.............", "c.............."], "snow wood", 1, 1), "item", "Pickups")
add("Lion Key", G(["..4432....", ".4K44K2...", ".444432...", ".34KK32...", "..3332....", "...42.....", "...42.....", "...42.....", "...4224...", "...4222...", "...42.....", "...42243..", "...32222.."], "gold", 3, 1, K="gold0"), "item", "Pickups")
add("Star Shard", G([".....5.....", "....554....", "....543....", "55555443333", ".555444332.", "..5544332..", "..5444332..", ".554433322.", ".544..2221.", "54.......21"], "teal", 2, 3), "item", "Pickups")
add("Golden Feather Boots", G(["..4443......", "..5443......", "..5443.e....", "..5443edd...", "..54ededcb..", "..544dddcb..", "..54443ccb..", "..554443b...", "..5544433332", ".dd5444433321", ".cbb22211111.", "..bb...aaaa."], "gold snow", 1, 2), "item", "Pickups")

# ---- small things a game needs everywhere ---------------------------------------
def leafy_bush():
    """Fits one square, so it can be cut away with one swing."""
    p = Pic(16, 16)
    canopy(p, [(4.6, 9.6, 3.4), (11.4, 9.4, 3.6), (8, 6, 4.4), (5.6, 11.6, 3), (10.6, 12, 3), (8, 10.4, 3.6)], "leaf", 11, 1, 5)
    for x, y in ((5, 5), (10, 7), (6, 11), (12, 11)):
        p.put(x, y, "red4"); p.put(x + 1, y, "red3"); p.put(x, y + 1, "red2"); p.put(x + 1, y + 1, "red1")
    p.outline(); return p.ground_shadow(9, 14, 7, 1.9)
add("Berry Shrub", leafy_bush(), "thing", "Things")

def doormat():
    p = Pic(16, 16)
    for x in range(1, 15):
        for y in range(5, 15):
            e = x in (1, 14) or y in (5, 14)
            p.put(x, y, "straw1" if e else tone("straw", 2.2 + ((x + y) % 4 < 2) * 1.1 + (y < 8) * .4))
    for x in range(1, 15, 2): p.put(x, 4, "straw4"); p.put(x, 15, "straw3")
    p.grid(5, 8, [".rr.rr.", "rrrrrrr", ".rrrrr.", "..rrr..", "...r..."][:5], {"r": "red2"})
    return p
add("Woven Doormat", doormat(), "deco", "Furniture")

def rowboat():
    p = Pic(32, 16)
    p.poly([(1, 4), (5, 3), (26, 3), (31, 5), (27, 13), (6, 13)], lambda x, y: tone("wood", 3.4 - (y > 8) * 1.1 - (y > 11) * 1 + (y % 3 == 0) * .6))
    p.poly([(4, 5), (27, 5), (24, 9), (6, 9)], lambda x, y: tone("wood", 1.6 - (y < 7) * .9))
    for x in (9, 18): p.rect(x, 5, 3, 4, "wood4"); p.rect(x, 5, 3, 1, "wood5"); p.rect(x + 2, 6, 1, 3, "wood2")
    p.line(1, 4, 30, 4, "wood5"); p.line(6, 10, 26, 10, "wood5"); p.rect(27, 4, 2, 3, "red3")
    p.line(12, 8, 24, 1, "straw4"); p.rect(23, 0, 4, 2, "straw5")
    p.outline(); return p.ground_shadow(17, 13.4, 14, 2)
add("Little Rowboat", rowboat(), "big", "Village", solid=["##"])

def night_sky():
    """What you see past the edge of a high tower. 48x48, so that the stars don't line up."""
    p = Pic(48, 48)
    def wrap(x, y): return (smooth(x, y, 3, 12) * (48 - x) + smooth(x - 48, y, 3, 12) * x) / 48
    for y in range(48):
        for x in range(48):
            v = (wrap(x, y) * (48 - y) + wrap(x, y - 48) * y) / 48
            p.put(x, y, "#141a3c" if v < .47 else "#182046" if v < .58 else "#1d2852")
    for x, y, c in ((5, 7, 4), (19, 3, 3), (33, 11, 5), (44, 5, 3), (12, 20, 3), (27, 24, 4), (40, 29, 3), (3, 33, 5), (20, 38, 3), (35, 43, 4), (9, 45, 3), (46, 18, 3)):
        p.put(x, y, f"ice{c}")
    for x, y in ((33, 11), (3, 33)):
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)): p.put(x + dx, y + dy, "ice2")
    return p
add("Night Sky", night_sky(), "ground", "Floors")
