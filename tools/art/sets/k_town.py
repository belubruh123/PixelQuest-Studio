"""What new games and the sample villages need: a fountain, a small bed, a plank bridge, a crystal switch."""
from kit import *

def fountain(k):
    """A town fountain with two bowls. The water runs: 4 pictures."""
    p = Pic(64, 64)
    def wall(cx, cy, rx, ry, h, ramp, hi):                       # the round side of a bowl, as big blocks
        for x in range(int(cx - rx), int(cx + rx) + 1):
            t = (x + .5 - cx) / rx
            if abs(t) >= 1: continue
            y0 = cy + ry * math.sqrt(1 - t * t); a = math.asin(t)
            for y in range(int(y0), int(y0 + h) + 1):
                row = int((y - y0) // (h / 2)); joint = abs(((a * 3.2 + row * .5) % 1) - .5) < .07
                p.put(x, y, tone(ramp, hi - max(0, t + .35) * 1.9 - (t < -.8) * .6 - joint * 1.2 - (y - y0 > h - 1.6) * 1.1 - ((y - y0) % (h / 2) < 1) * .6))
    wall(32, 45, 29, 10.5, 8, "stone", 4)
    p.oval(32, 45, 29, 10.5, lambda x, y: tone("stone", 4.6 - (x > 46) * .8 + (y < 40) * .3 - (noise(x // 5, y // 3, 2) < .16) * .8))
    p.oval(32, 45.4, 25.5, 8.4, "stone1")                        # the inner edge, in shadow at the back
    def pool(x, y):
        d = math.hypot((x - 32) / 2.6, y - 46); wave = (d - k * 1.25) % 5 < 1.1 and d > 2
        return tone("water", 3 - (y < 41) * 1.1 + wave * 1.2 + (noise(x, y, 9 + k) < .02) * 2)
    p.oval(32, 46.2, 24.5, 7.8, pool)
    p.tube(27, 24, 10, 22, "stone", 1, 4); p.rect(26, 44, 12, 3, "stone3"); p.rect(26, 44, 12, 1, "stone4"); p.rect(36, 45, 2, 2, "stone2")
    for y in (30, 36): p.rect(27, y, 10, 1, "stone1"); p.rect(27, y + 1, 7, 1, "stone5")
    wall(32, 22, 14, 4.6, 3.6, "stone", 4.2)
    p.oval(32, 22, 14, 4.8, lambda x, y: tone("stone", 4.8 - (x > 39) * .8)); p.oval(32, 22.2, 11.6, 3.5, "stone1")
    p.oval(32, 22.6, 11, 3, lambda x, y: tone("water", 3.2 + ((x + k) % 4 == 0) * 1 - (y < 21) * .8))
    p.rect(30, 14, 4, 8, "stone3"); p.rect(30, 14, 1, 8, "stone5"); p.rect(33, 14, 1, 8, "stone1"); p.ball(32, 13, 3.4, 2.6, "gold", 1, 5)
    p.outline()
    for n, (x0, side) in enumerate(((19, -1), (45, 1), (24, -1), (40, 1))):        # sheets of water fall from the bowl
        top, bot = (24, 45) if n < 2 else (27, 48)
        for y in range(top, bot):
            t = (y - top) / (bot - top); x = x0 + side * t * t * 4
            for i in range(3 if n < 2 else 2):
                p.put(x + i - 1, y, "water5" if (y - k * 1.5 + n * 3 + i * 2) % 6 < 2.2 else "water4" if i != 2 else "water3")
        for dx, dy in ((-3, 0), (2, 1), (0, -1), (4, -1), (-5, 1)):
            if (dx + dy + k + n) % 3: p.put(x0 + side * 4 + dx, bot + dy, "water5")
    for a in range(5):                                           # the jet on top
        for t in range(0, 16):
            u = t / 15; x = 32 + (a - 2) * u * 5; y = 11 - (9.5 - abs(a - 2) * 1.4) * math.sin(u * 2.75)
            p.put(x, y, "water5" if (t - k * 2 + a) % 4 < 2 else "water4")
            if a == 2 and t < 8: p.put(x - 1, y, "water5")
    return p.ground_shadow(37, 54.5, 26, 7)
add("Stone Fountain", [fountain(k) for k in range(4)], "big", "Village", solid=["^^^^", "^^^^", "####", "####"], fps=7)

def small_bed():
    """A bed for one, as a thing to sleep in."""
    p = Pic(16, 32)
    p.poly([(1, 12), (1, 5), (4, 2), (11, 2), (14, 5), (14, 12)], lambda x, y: tone("wood", 4.2 if y < 4 else 3 - (x % 4 == 0) * 1.3))
    p.put(7, 5, "wood1"); p.put(8, 5, "wood1")
    p.rect(1, 9, 13, 18, "plaster4"); p.rect(13, 9, 1, 18, "plaster2"); p.rect(1, 9, 13, 1, "plaster2")
    p.oval(7.5, 12, 5, 2.6, "plaster2"); p.oval(7, 11.5, 4.5, 2, "plaster5")
    for y in range(15, 27):
        for x in range(1, 14): p.put(x, y, "plaster5" if y == 15 else "plaster3" if y == 16 else tone("blue", 3.2 - (x > 11) + (x == 1) - ((x - 1) % 4 == 3) * .8 - ((y - 17) % 4 == 3) * .8))
    for x, y in ((3, 18), (7, 22), (11, 18)): p.put(x, y, "gold4")
    p.rect(1, 25, 13, 2, "wood4"); p.rect(1, 25, 13, 1, "wood5"); p.rect(1, 27, 13, 3, "wood3"); p.rect(1, 29, 13, 1, "wood1")
    p.outline(); return p.poly_shadow([(3, 27), (14, 22), (16, 24), (16, 31), (3, 31)])
add("Small Bed", small_bed(), "thing", "Things")

def bridge(across):
    """Planks with a rail on both sides. Goes on as long as the river is wide."""
    p = Pic(16, 16)
    for u in range(16):                                          # u: along the way, v: from side to side
        for v in range(16):
            n = u // 4; e = u % 4
            c = tone("wood", 3.7 - (e == 3) * 2.4 + (e == 0) * .8 + (noise(n, v // 5, 5) - .5) * 1.1 - (noise(v, u, 3) < .06) * 1)
            if v in (4, 11) and e == 1: c = "iron1"
            if v in (3, 12): c = tone("wood", 1.4 + (e == 0) * .5)                  # the rail's shadow on the planks
            if v < 3 or v > 12: c = ("wood5", "wood3", "wood1")[v if v < 3 else v - 13]
            p.put(*((u, v) if across else (v, u)), c)
    for u in (2, 10):                                            # posts of the rail
        for v in (0, 13):
            for d in range(3):
                for w in range(4):
                    q = "wood5" if (d == 0 or w == 0) and d < 2 and w < 3 else "wood1" if d == 2 or w == 3 else "wood4"
                    p.put(*((u + w, v + d) if across else (v + d, u + w)), q)
    return p
add("Plank Bridge Upright", bridge(False), "ground", "Village", repeat="y"); add("Plank Bridge Across", bridge(True), "ground", "Village", repeat="x")

def crystal_switch(on):
    """A crystal you hit with the sword. It glows when it is on."""
    p = Pic(16, 16); r = "gold" if on else "crystal"
    p.poly([(8, 0), (12, 4), (11, 10), (5, 10), (4, 4)], lambda x, y: tone(r, 4.6 - (x > 8) * 1.7 - (y > 7) * .9 + (y < 3) * .6))
    p.line(8, 1, 8, 9, r + "5"); p.put(6, 4, r + "5"); p.put(6, 5, r + "5")
    p.rect(3, 10, 10, 3, "stone3"); p.rect(3, 10, 10, 1, "stone5"); p.rect(12, 11, 1, 2, "stone1"); p.rect(2, 13, 12, 2, "stone2"); p.rect(2, 13, 12, 1, "stone4")
    p.outline()
    if on:
        for x, y in ((1, 2), (14, 3), (2, 7), (14, 8)): p.put(x, y, "gold5")
    return p.ground_shadow(9, 14.2, 7, 1.8)
add("Crystal Switch", crystal_switch(False), "thing", "Things"); add("Crystal Switch Lit", crystal_switch(True), "thing", "Things", variant=True)
