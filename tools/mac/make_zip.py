"""Packs PixelQuest for a Mac: python tools/mac/make_zip.py [out.zip]

PixelQuest/START HERE.txt, start-mac.command, projects/, engine/ (the source)
"""
import re, sys, zipfile, time
from pathlib import Path

root = Path(__file__).resolve().parents[2]
out = Path(sys.argv[1] if len(sys.argv) > 1 else root / "PixelQuest for Mac.zip")
here = root / "tools" / "mac"

files = [(here / "START HERE.txt", "START HERE.txt"), (here / "start-mac.command", "start-mac.command")]
files += [(root / f, "engine/" + f) for f in ("Cargo.toml", "Cargo.lock", "README.md")]
for folder in ("src", "web", "tools", "assets", "tests"):
    files += [(f, "engine/" + f.relative_to(root).as_posix()) for f in sorted((root / folder).rglob("*")) if f.is_file() and "__pycache__" not in f.parts and "out" not in f.parts]
# Your games (without the automatic backups of old samples).
files += [(f, "projects/" + f.name) for f in sorted((root / "projects").glob("*.rpgproj")) if not f.stem.endswith("- old") and " - before " not in f.stem]

# Everything the source builds in must be in the zip, or it can't be built on the Mac.
packed = {f.resolve() for f, _ in files}
for f in sorted((root / "src").rglob("*.rs")):
    for name in re.findall(r'include_(?:bytes|str)!\("([^"]+)"\)', f.read_text(encoding="utf-8")):
        if (f.parent / name).resolve() not in packed:
            sys.exit(f"{name} (used by {f.name}) is missing in the zip")

with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for f, name in files:
        data = f.read_bytes()
        if f.suffix in (".command", ".txt", ".rs", ".toml", ".lock", ".md", ".py", ".js", ".lua"):
            data = data.replace(b"\r\n", b"\n")
        info = zipfile.ZipInfo("PixelQuest/" + name, time.localtime(f.stat().st_mtime)[:6])
        info.compress_type = zipfile.ZIP_DEFLATED
        info.create_system = 3  # Unix: so the Mac keeps "this file can run"
        info.external_attr = (0o100755 if f.suffix == ".command" else 0o100644) << 16
        z.writestr(info, data)
print(f"{out}: {len(files)} files, {out.stat().st_size / 1e6:.1f} MB")
