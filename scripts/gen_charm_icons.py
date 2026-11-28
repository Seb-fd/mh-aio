#!/usr/bin/env python3
"""Generate per-color hunter-charm icons from the user-provided line-art base.

Technique (base is black line-art on transparency, NOT shaded art, so HSV
tinting like tint_mhw_12_rarities.py would do nothing):
  1. barrier = every pixel with alpha > 8 (strokes + antialiased fringe)
  2. flood-fill the background from the image borders over non-barrier pixels
  3. interior = non-barrier AND NOT background (fully enclosed regions)
  4. paint interiors flat with the skill color, keep every original dark
     pixel untouched (crisp strokes + smooth AA edges preserved)
  5. crop to content bbox + padding, export 32px + 64px (@2x)

Regenerate with:  py scripts/gen_charm_icons.py   (run from repo root)
Inputs:  static/icons/src/charm-base.png + src-tauri/data/charm_skill_colors.json
Outputs: static/icons/mhw/charms/charm-{color}[@2x].png
"""
from PIL import Image, ImageDraw
import json
import pathlib
import hashlib
import colorsys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASE = ROOT / "static" / "icons" / "src" / "charm-base.png"
MAP = ROOT / "src-tauri" / "data" / "charm_skill_colors.json"
OUT = ROOT / "static" / "icons" / "mhw" / "charms"

# MUST match colorCss() in src/lib/components/item-icon.svelte exactly.
COLOR_HEX = {
    "Red": "#ef4444",
    "Orange": "#f97316",
    "Yellow": "#eab308",
    "Green": "#22c55e",
    "Cyan": "#06b6d4",
    "Blue": "#3b82f6",
    "Violet": "#a855f7",
    "Pink": "#ec4899",
    "Gray": "#9ca3af",
    "White": "#f8fafc",
    "Gold": "#fbbf24",
}


def hex_to_rgb(h):
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16))


def build_interior_mask(base):
    """Return (barrier, interior) as mode-L images (0/255)."""
    w, h = base.size
    px = base.load()
    barrier = Image.new("L", (w, h), 0)
    bp = barrier.load()
    for y in range(h):
        for x in range(w):
            if px[x, y][3] > 8:
                bp[x, y] = 255
    # sanity: no stroke may touch the border (else the fill leaks)
    for x in range(w):
        assert bp[x, 0] == 0 and bp[x, h - 1] == 0, "stroke touches top/bottom border"
    for y in range(h):
        assert bp[0, y] == 0 and bp[w - 1, y] == 0, "stroke touches left/right border"
    bg = barrier.copy()
    d = ImageDraw.Draw(bg)
    # flood the background from every border pixel (value 128 marks it)
    for x in range(w):
        for yy in (0, h - 1):
            if bg.getpixel((x, yy)) == 0:
                ImageDraw.floodfill(bg, (x, yy), 128)
    for y in range(h):
        for xx in (0, w - 1):
            if bg.getpixel((xx, y)) == 0:
                ImageDraw.floodfill(bg, (xx, y), 128)
    interior = Image.new("L", (w, h), 0)
    ip = interior.load()
    bgp = bg.load()
    count = 0
    for y in range(h):
        for x in range(w):
            if bp[x, y] == 0 and bgp[x, y] != 128:
                ip[x, y] = 255
                count += 1
    frac = count / (w * h)
    assert 0.02 < frac < 0.60, f"interior fraction {frac:.3f} out of range (leak?)"
    print(f"interior: {count} px ({frac:.1%})")
    return barrier, interior


def paint(base, interior, hex_color):
    w, h = base.size
    rgb = hex_to_rgb(hex_color)
    src = base.load()
    inp = interior.load()
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    op = out.load()
    for y in range(h):
        for x in range(w):
            r, g, b, a = src[x, y]
            lum = 0.299 * r + 0.587 * g + 0.114 * b
            if a > 8 and lum < 128:
                op[x, y] = (r, g, b, a)  # original stroke / AA fringe
            elif inp[x, y]:
                op[x, y] = (rgb[0], rgb[1], rgb[2], 255)  # flat skill color
            # else: transparent background stays transparent
    return out


def main():
    assert BASE.exists(), f"missing base {BASE}"
    spec = json.loads(MAP.read_text(encoding="utf-8"))
    needed = set(spec["colors"].values()) | set(spec["overrides"].values())
    needed = {c for c in needed if c}
    needed.add(spec["_fallback"])
    unknown = needed - set(COLOR_HEX)
    assert not unknown, f"colors outside colorCss(): {unknown}"
    print(f"colors to generate: {sorted(needed)}")

    base = Image.open(BASE).convert("RGBA")
    print(f"base: {base.size} {base.mode}")
    # every opaque base pixel must be dark (else it would survive unpainted)
    px = list(base.getdata())
    bright = [p for p in px if p[3] > 128 and (0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]) >= 128]
    assert not bright, f"{len(bright)} bright opaque pixels would survive paint"
    _, interior = build_interior_mask(base)

    OUT.mkdir(parents=True, exist_ok=True)
    # crop to content once (same bbox for every color)
    bbox = None
    for im in (base, interior):
        b = im.getbbox()
        bbox = b if bbox is None else (
            min(bbox[0], b[0]), min(bbox[1], b[1]), max(bbox[2], b[2]), max(bbox[3], b[3]))
    pad = int(max(bbox[2] - bbox[0], bbox[3] - bbox[1]) * 0.06)
    bbox = (max(0, bbox[0] - pad), max(0, bbox[1] - pad),
            min(base.width, bbox[2] + pad), min(base.height, bbox[3] + pad))

    for color in sorted(needed):
        painted = paint(base, interior, COLOR_HEX[color]).crop(bbox)
        slug = color.lower().replace(" ", "")
        for size, suffix in ((32, ""), (64, "@2x")):
            out = OUT / f"charm-{slug}{suffix}.png"
            painted.resize((size, size), Image.LANCZOS).save(out, "PNG")
            print(f"wrote {out.relative_to(ROOT)}")

    # verify: every needed color produced a distinct, non-empty, alpha PNG
    hashes = set()
    for color in sorted(needed):
        slug = color.lower().replace(" ", "")
        for suffix in ("", "@2x"):
            p = OUT / f"charm-{slug}{suffix}.png"
            assert p.exists() and p.stat().st_size > 0, f"missing {p}"
            im = Image.open(p)
            assert im.mode == "RGBA" and im.size in ((32, 32), (64, 64)), f"bad {p}"
            hashes.add(hashlib.md5(p.read_bytes()).hexdigest())
    assert len(hashes) == 2 * len(needed), "duplicate outputs (color collision?)"
    print(f"OK: {len(needed)} colors x2 sizes, all distinct")


if __name__ == "__main__":
    main()
