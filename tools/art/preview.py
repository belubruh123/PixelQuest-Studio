"""python preview.py <set file name without .py> [scale]  ->  out/<set>.png : every piece of one set on grass, with names"""
import sys, importlib, os
here = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [here, os.path.join(here, "sets")]
import kit
from PIL import Image, ImageDraw
def to_img(p): return Image.fromarray(p.a, "RGBA")
def sheet(pieces, scale=3, width=1500, bg=kit.rgb("grass4")):
    img = Image.new("RGB", (width, 6000), bg); d = ImageDraw.Draw(img); x = y = 8; row = 0
    for q in pieces:
        for k, f in enumerate(q["frames"]):
            w, h = f.w * scale, f.h * scale; cell = max(w, 6 * len(q["name"]) if k == 0 and scale > 1 else w) + 10
            if x + cell > width: x = 8; y += row + 10; row = 0
            im = to_img(f).resize((w, h), Image.NEAREST); img.paste(im, (x, y), im)
            if k == 0: d.text((x, y + h), q["name"], fill=(20, 30, 40))
            x += cell; row = max(row, h + 12)
    return img.crop((0, 0, width, y + row + 8))
if __name__ == "__main__":
    name = sys.argv[1]; scale = int(sys.argv[2]) if len(sys.argv) > 2 else 3
    importlib.import_module(name)
    out = os.path.join(here, "out", name + ".png"); os.makedirs(os.path.dirname(out), exist_ok=True)
    sheet(kit.PIECES, scale).save(out)
    tiles = sum(f.w * f.h // 256 for q in kit.PIECES for f in q["frames"])
    print(f"{len(kit.PIECES)} pieces, {tiles} squares -> {out}")
