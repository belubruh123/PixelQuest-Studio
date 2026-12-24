"""python check.py  ->  loads every set, finds duplicates and recolors, counts, and writes the pack (../../assets/pack)."""
import sys, importlib, os, glob, json
here = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [here, os.path.join(here, "sets")]
import kit, numpy as np
LEVEL = {c: i for r in kit.RAMPS.values() for i, c in enumerate(r)}
def levels(p):
    """The picture without its colors: only how light each pixel is. Recolors give the same map."""
    out = np.full((p.h, p.w), -1, np.int8); a = p.a
    for y in range(p.h):
        for x in range(p.w):
            if a[y, x, 3] == 255:
                c = tuple(int(v) for v in a[y, x, :3]); out[y, x] = LEVEL.get(c, sum(c) // 130)
    return out
def same(a, b):
    """0..1: how much of two pictures (without color) is equal."""
    both = (a >= 0) | (b >= 0)
    return float(((np.abs(a - b) <= 0) & both).sum()) / max(1, int(both.sum()))
def doubled(p):
    """True when every drawn dot is 2x2 pixels or more: the picture was made at another scale than the rest."""
    a = p.a.astype(int); h, w = p.h // 2 * 2, p.w // 2 * 2
    for oy in (0, 1):
        for ox in (0, 1):
            b = a[oy:h - oy if oy else h, ox:w - ox if ox else w]
            b = b[:b.shape[0] // 2 * 2, :b.shape[1] // 2 * 2]
            q = b.reshape(b.shape[0] // 2, 2, b.shape[1] // 2, 2, 4)
            same = (q == q[:, :1, :, :1]).all(axis=(1, 3, 4)); seen = q[:, :, :, :, 3].max(axis=(1, 3)) > 0
            if seen.sum() > 12 and same[seen].mean() > .93: return True
    return False
def fits(q):
    """Same ratio as the rest? Returns what is wrong, or ''."""
    p = q["frames"][0]; a = p.a; on = a[:, :, 3] == 255
    if q["kind"] in ("person", "monster"):
        if len(q["frames"]) != 8: return "has not 8 pictures (use person() or monster())"
        low = min(int(np.where(f.a[:, :, 3] == 255)[0].max()) for f in q["frames"])
        if q["kind"] == "person" and low < p.h - 2: return "does not stand on the bottom edge"
        f = q["frames"]
        if (f[0].a == f[1].a).all(): return "does not move: its two steps are the same"
        if doubled(p): return "is drawn with bigger pixels than the rest"
        edge = [g.a[0, :, 3] == 255 for g in f] + [g.a[:, 0, 3] == 255 for g in f] + [g.a[:, -1, 3] == 255 for g in f]
        if any(e.sum() > 2 for e in edge) and p.w > 16: return "is cut off at the edge of its picture"
        return ""
    if q["kind"] == "worn": return ""              # sits on the hero, see gear_preview.py
    if doubled(p): return "is drawn with bigger pixels than the rest"
    if q["kind"] in ("ground", "wall"):
        # must repeat: the seam between two copies may not differ more than neighbors inside do
        c = a[:, :, :3].astype(int); inside = np.abs(c[:, 1:] - c[:, :-1]).sum(2).mean(); seam = np.abs(c[:, 0] - c[:, -1]).sum(1).mean()
        if "x" in q["repeat"] and seam > inside * 2.2 + 25: return f"has a visible seam left to right ({seam:.0f} against {inside:.0f} inside)"
        if q["kind"] == "ground":
            inside = np.abs(c[1:] - c[:-1]).sum(2).mean(); seam = np.abs(c[0] - c[-1]).sum(1).mean()
            if "y" in q["repeat"] and seam > inside * 2.2 + 25: return f"has a visible seam top to bottom ({seam:.0f} against {inside:.0f} inside)"
            if (a[:, :, 3] < 255).any(): return "is a floor with holes in it"
        return ""
    ys, xs = np.where(on)
    if len(ys) and q["kind"] == "item":
        if p.w != 16 or p.h != 16: return "is an item but not 16x16"
        if max(ys.max() - ys.min(), xs.max() - xs.min()) < 7: return "is much smaller than the other items"
    if len(ys) and p.h - 1 - ys.max() > 7: return f"floats {p.h - 1 - ys.max()} pixels above the bottom of its squares"
    return ""
def main(only=None):
    for f in sorted(glob.glob(os.path.join(here, "sets", "*.py"))):
        n = os.path.basename(f)[:-3]
        if only and n not in only and n != "a_reference": continue
        k = len(kit.PIECES); importlib.import_module(n)
        for q in kit.PIECES[k:]: q["set"] = n
    names, bad, by = {}, 0, {}
    for q in kit.PIECES:
        if q["name"] in names: print("SAME NAME:", q["name"], "in", q["set"], "and", names[q["name"]]); bad += 1
        names[q["name"]] = q["set"]; q["lv"] = levels(q["frames"][0])
        w = fits(q)
        if w: print("DOES NOT FIT:", q["name"], w); bad += 1
        if (q["lv"] >= 0).sum() < 8 and (q["frames"][0].a[:, :, 3] > 0).sum() < 40: print("NEARLY EMPTY:", q["name"]); bad += 1
        by.setdefault(q["lv"].shape, []).append(q)
    for group in by.values():
        for i, q in enumerate(group):
            for r in group[:i]:
                if q["variant"] or r["variant"]: continue
                s = same(q["lv"], r["lv"])
                if s > (.9 if q["kind"] in ("ground", "wall") else .8): print(f"LOOKS LIKE A RECOLOR ({s:.0%}):", q["name"], "=", r["name"]); q["recolor"] = True; bad += 1; break
    extra = sum(q["variant"] for q in kit.PIECES)
    squares = sum(q["frames"][0].w * q["frames"][0].h // 256 for q in kit.PIECES if not q.get("recolor") and not q["variant"])
    real = [q for q in kit.PIECES if not q.get("recolor") and not q["variant"]]
    print(f"{len(real)} different pictures, {sum(len(q['frames']) for q in real)} with animation frames, {squares} squares of 16x16 (and {extra} worn versions, not counted); {bad} problems")
    for g in sorted({q["group"] for q in real}): print(f"   {g}: {sum(q['group'] == g for q in real)}")
    return bad
if __name__ == "__main__": main(set(sys.argv[1:]))
