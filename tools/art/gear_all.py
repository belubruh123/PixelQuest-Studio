"""python gear_all.py -> out/gear_all.png : the armor and shield items, and everything on the hero."""
import gear_preview, kit, d_items, preview, os, runpy
from PIL import Image
P = [q for q in kit.PIECES if q["group"] == "Armor"]
a = preview.sheet(P, 4, 1820); g = Image.open(os.path.join(gear_preview.here, "out", "e_gear.png"))
im = Image.new("RGB", (max(a.width, g.width), a.height + g.height)); im.paste(a, (0, 0)); im.paste(g, (0, a.height)); im.save(os.path.join(gear_preview.here, "out", "gear_all.png"))
