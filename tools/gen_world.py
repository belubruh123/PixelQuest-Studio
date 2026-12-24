# Builds the Saltmere overworld as text rows (tiles + heights) for sample_adv.rs.
W, H = 60, 45
T = [['.'] * W for _ in range(H)]
L = [['.'] * W for _ in range(H)]


def put(grid, x, y, rows):
    for j, r in enumerate(rows):
        for i, c in enumerate(r):
            if c != ' ' and 0 <= x + i < W and 0 <= y + j < H:
                grid[y + j][x + i] = c


def fill(grid, x0, y0, x1, y1, c):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            grid[y][x] = c


def sprinkle(x0, y0, x1, y1, chars, seed, every=7, only='.'):
    v = seed
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            v = (v * 1103515245 + 12345) & 0x7fffffff
            if (v >> 8) % every == 0 and T[y][x] in only:
                T[y][x] = chars[(v >> 4) % len(chars)]


# ---- heights -----------------------------------------------------------------
fill(L, 12, 0, 47, 7, '2')          # Beacon Cape
fill(L, 20, 8, 47, 17, '1')         # Misty Pass + highlands
fill(L, 48, 9, 59, 17, '1')
fill(L, 40, 18, 59, 24, '1')        # Misty Hills
fill(L, 50, 11, 55, 14, '2')        # a knoll in the highlands
L[15][52] = 't'                     # its stairs (face row below the knoll)
L[8][29] = 't'; L[8][30] = 't'      # stairs up to the cape
fill(L, 20, 12, 39, 12, 'O')        # the chasm (needs the Feather)
L[18][24] = 's'; L[18][25] = 's'    # stairs from the fields up to the pass
L[25][47] = 's'                     # stairs from the east meadow up to the hills (a bush sits on them)
for y in (20, 21, 22):
    L[y][40] = 'l'                  # ledges: hop down from the hills to the fields

# ---- sea ---------------------------------------------------------------------
fill(T, 0, 0, 11, 8, '~')
fill(T, 48, 0, 59, 8, '~')
fill(T, 0, 42, 59, 44, '~')
fill(T, 0, 27, 1, 41, '~')

# ---- Beacon Cape (level 2) -----------------------------------------------------
fill(T, 12, 0, 47, 7, '.')
sprinkle(12, 0, 47, 7, ',*,', 3, 6)
put(T, 26, 0, [
    "#######",
    "#######",
    "|W|||W|",
    "|||||||",
    "|W|||W|",
    "|||^|||",
])
fill(T, 28, 6, 31, 8, '=')
for x in (12, 13, 46, 47):
    for y in (1, 3, 5, 7):
        T[y][x] = 'P'
put(T, 15, 1, ["kk", "  ", " K"])
put(T, 40, 2, ["RR", "RR"])
put(T, 36, 5, ["x"])
put(T, 18, 5, ["RR", "RR"])

# ---- Misty Pass (level 1) ---------------------------------------------------------
fill(T, 20, 8, 47, 17, '.')
fill(T, 48, 9, 59, 17, '.')
sprinkle(20, 9, 39, 17, ',*,', 5, 6)
fill(T, 28, 9, 31, 11, '=')
fill(T, 24, 13, 25, 17, '=')
fill(T, 26, 13, 31, 14, '=')
fill(T, 30, 13, 31, 11, '=')
put(T, 40, 9, ["RR", "RR", "KK"])     # walls the north side off from the highlands
put(T, 21, 9, ["P", " ", "x"])
put(T, 36, 9, ["  P", "P  "])
put(T, 34, 15, ["RR", "RR"])
put(T, 21, 15, ["kK"])

# ---- Highlands + knoll (level 1/2) ---------------------------------------------------
sprinkle(42, 9, 59, 24, ',,*', 9, 5)
for x in range(48, 60, 3):
    T[10][x] = 'P'
put(T, 44, 10, ["RR", "RR"])
put(T, 57, 12, ["RR", "RR"])
fill(T, 50, 11, 55, 14, '.')
put(T, 51, 11, ["+*+", "*+*"])
put(T, 42, 15, ["K", " ", " kk"])
fill(T, 52, 15, 52, 17, '=')
fill(T, 46, 18, 47, 25, '=')
fill(T, 48, 17, 53, 18, '=')
put(T, 55, 19, ["RR", "RR"])
put(T, 42, 22, ["k", "", "  P"])
put(T, 57, 22, ["P", " ", "P"])

# ---- Fogwood (dark forest, level 0) ----------------------------------------------------
fill(T, 0, 9, 19, 17, 'm')
fill(T, 0, 9, 11, 10, 'D')
fill(T, 0, 9, 1, 17, 'D')
fill(T, 18, 11, 19, 17, 'D')
put(T, 2, 11, ["DD  DD", "DD  DD"])
put(T, 12, 14, ["DD", "DD"])
put(T, 3, 15, ["X  y", "", " X"])
put(T, 9, 11, ["X"])
sprinkle(2, 11, 17, 17, '+%+', 13, 7, 'm')
fill(T, 8, 15, 9, 17, '=')
put(T, 14, 11, ["DD", "DD"])
put(T, 16, 15, ["DD", "DD"])

# ---- Whispering Ruins (level 0) -----------------------------------------------------
fill(T, 0, 18, 19, 26, '.')
fill(T, 0, 18, 1, 26, 'T')
fill(T, 0, 25, 19, 26, 'T')
put(T, 2, 18, ["TTTTTT  TTTTTTTTTT"])
put(T, 2, 19, ["TT    ==          "])
fill(T, 8, 18, 9, 20, '=')
put(T, 4, 20, [
    "uuuuuuuuuuuu",
    "uIuUUUUUuIuu",
    "uuuUIvIUuuuu",
    "uiuuu=uuuiuu",
    "uuuuu==uuuuu",
])
fill(T, 10, 24, 19, 24, '=')
put(T, 2, 21, ["g", "", "g"])
put(T, 16, 20, ["g", " i", "g"])

# ---- North fields (level 0) ----------------------------------------------------------
fill(T, 20, 18, 39, 26, 'm')
sprinkle(20, 19, 39, 26, '+', 17, 6, 'm')
fill(T, 24, 18, 25, 23, '=')
fill(T, 20, 24, 31, 24, '=')
fill(T, 24, 23, 31, 23, '=')
fill(T, 29, 25, 30, 26, '=')
fill(T, 30, 23, 31, 25, '=')
put(T, 38, 25, ["TT", "TT"])
put(T, 34, 20, ["r", "", "  r"])
put(T, 21, 20, ["y"])

# ---- Misty Hills strip (level 0 under the cliff) ----------------------------------
fill(T, 40, 26, 59, 26, '.')

# ---- Driftwood village ---------------------------------------------------------------
fill(T, 20, 27, 39, 35, '.')
fill(T, 20, 27, 39, 27, 'h')
T[27][29] = 'B'; T[27][30] = 'B'
put(T, 22, 28, [
    "qQQE",
    "aAAz",
    "HNnH",
])
put(T, 33, 28, [
    "qQQQE",
    "aAAAz",
    "HNnNH",
])
put(T, 32, 33, [
    "qQQE",
    "aAAz",
    "HNnH",
])
fill(T, 29, 28, 30, 35, '=')
fill(T, 20, 31, 39, 32, '=')
put(T, 26, 33, ["e"])
put(T, 21, 33, ["fffff", ". **.", "f   f"])
put(T, 20, 28, ["*", "", "*"])
put(T, 27, 28, ["+*", "*+"])
put(T, 38, 34, ["o", "o"])
put(T, 31, 34, ["o"])
put(T, 22, 35, [" "])

# ---- Bogmire (marsh, level 0) --------------------------------------------------------
fill(T, 2, 27, 19, 35, 'm')
fill(T, 2, 27, 19, 28, 'D')
put(T, 2, 29, [
    "ww%%mmm%%ww%mmmmm",
    "wjwL%%mmmwwwjmm%m",
    "wwwwmmXm%%wLwwmmm",
    "%wjm%mmmmm%ww%mXm",
    "mm%mmwwwmmmmmm%mm",
    "mXmmwLwjw%mm%mmmm",
    "mmm%mwwwmmmXmm%%m",
])
fill(T, 12, 31, 19, 32, '=')
put(T, 16, 33, ["oo"])

# ---- East meadow (level 0) -------------------------------------------------------------
fill(T, 40, 27, 59, 35, '.')
sprinkle(40, 27, 59, 35, ',*c', 21, 6)
fill(T, 40, 31, 51, 32, '=')
fill(T, 50, 31, 51, 35, '=')
put(T, 54, 28, ["www", "wwww", " ww"])
put(T, 43, 27, ["RR", "RR"])
put(T, 56, 33, ["TT", "TT"])
put(T, 44, 34, ["K"])
fill(T, 46, 26, 47, 30, '=')

# ---- Beach ------------------------------------------------------------------------------
fill(T, 2, 36, 59, 41, '_')
fill(T, 2, 41, 59, 41, 'S')
fill(T, 0, 36, 1, 41, '~')
put(T, 2, 36, ["jj_", "j__", "__l"])
put(T, 8, 38, ["l"])
put(T, 14, 37, ["Y"])
put(T, 26, 40, [" dd ", " dd ", "pddp", " dd ", "pddp"])
put(T, 22, 37, ["l"])
put(T, 35, 39, ["l"])
put(T, 20, 36, ["Y"])
put(T, 38, 37, ["Y"])
put(T, 43, 37, ["Y", "", "", " l"])
put(T, 47, 36, ["Y", "", " Y"])
put(T, 53, 38, ["l", "", "  Y"])
put(T, 57, 36, ["Y", " ", "YK"])

# ---- report ---------------------------------------------------------------------------
tiles = ["".join(r) for r in T]
heights = ["".join(r) for r in L]
assert all(len(r) == W for r in tiles) and all(len(r) == W for r in heights)


def rust(rows, indent="        "):
    def esc(r):
        return r.replace('\\', '\\\\').replace('"', '\\"')
    return "\n".join(indent + '"' + esc(r) + '",' for r in rows)


from pathlib import Path
SAMPLE = Path(__file__).resolve().parents[1] / "src" / "sample_adv.rs"
src = open(SAMPLE, encoding="utf-8").read()
import re
s = re.sub(r"(const WORLD: \[&str; 45\] = \[\n).*?(\n    \];)", lambda m: m.group(1) + rust(tiles) + m.group(2), src, flags=re.S)
s = re.sub(r"(const WORLD_HEIGHTS: \[&str; 45\] = \[\n).*?(\n    \];)", lambda m: m.group(1) + rust(heights) + m.group(2), s, flags=re.S)
open(SAMPLE, "w", encoding="utf-8", newline="\n").write(s)
for a, b in zip(tiles, heights):
    print(a, b)
