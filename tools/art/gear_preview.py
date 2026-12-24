"""python gear_preview.py -> out/e_gear.png : every worn piece on the hero, front, back and side; then full outfits."""
import sys, os, re
here = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [here, os.path.join(here, "sets")]
import kit, e_gear
from kit import Pic
from PIL import Image
src = open(os.path.join(here, "..", "..", "src", "art.rs"), encoding="utf-8").read()
def rows(n): return re.findall(r'"([^"]{16})"', src[src.index(f"const {n}: "):][:700])[:16]
LEG = {"o": "#2a1f33", "h": "#8a4a2c", "H": "#64321f", "s": "#f5c9a0", "S": "#d99a73", "c": "#4a78c8", "C": "#34569a", "p": "#5a4a3c", "P": "#43362c", "b": "#3a2a2a", "w": "#ffffff"}
def hero(n, flip=False):
    p = Pic(32, 32); p.grid(8, 16, rows(n), LEG)
    if flip: p.a = p.a[:, ::-1].copy()
    return p
BASE = [hero("CH_DOWN"), hero("CH_DOWN", True), hero("CH_UP"), hero("CH_UP", True), hero("CH_LEFT0"), hero("CH_LEFT1"), hero("CH_LEFT0", True), hero("CH_LEFT1", True)]
G = {q["name"][:-7]: q for q in kit.PIECES if q["kind"] == "worn"}
def dressed(names, f):
    d = f // 2; slot = lambda n: G[n]["group"][5:]
    order = ["weapon", "shield", None, "body", "head"] if d == 1 else ["weapon", None, "body", "head", "shield"] if d == 2 else ["shield", None, "body", "head", "weapon"] if d == 3 else [None, "body", "head", "weapon", "shield"]
    p = Pic(32, 32)
    for s in order:
        if s is None: p.stamp(BASE[f], 0, 0)
        else:
            for n in names:
                if slot(n) == s: p.stamp(G[n]["frames"][f], 0, 0)
    return p
sets = [["Leather Cap", "Leather Tunic", "Wooden Shield", "Hand Axe"], ["Iron Helmet", "Chest Plate", "Knight Shield", "Short Sword"], ["Horned Helmet", "Dragon Scale", "Round Iron Shield", "War Hammer"], ["Crown", "Royal Armor", "Knight Shield", "Notched Broadsword"], ["Wizard Hat", "Wizard Robe", "Crystal Staff"], ["Fox Hood", "Fox Cloak", "Spear"]]
if __name__ == "__main__":
    K = 5; cells = [(s, (0, 2, 4, 6)) for s in sets] + [([n], (0, 2, 4)) for n in G]
    W = 14; n = sum(len(c[1]) for c in cells); img = Image.new("RGB", (W * 26 * K, (n // W + 2) * 28 * K), kit.rgb("grass4")); i = 0
    for names, fs in cells:
        for f in fs:
            im = Image.fromarray(dressed(names, f).a, "RGBA").resize((32 * K, 32 * K), 0); img.paste(im, (i % W * 26 * K - 3 * K, i // W * 28 * K - 2 * K), im); i += 1
    img.crop((0, 0, img.width, (i // W + 1) * 28 * K)).save(os.path.join(here, "out", "e_gear.png"))
