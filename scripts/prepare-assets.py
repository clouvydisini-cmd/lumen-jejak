#!/usr/bin/env python3
"""Menyiapkan aset biner yang tidak disimpan di repo: font Rajdhani dan ikon launcher.

- Font diunduh dari repo google/fonts pada commit yang dipatok (lisensi OFL 1.1).
- Ikon dibuat prosedural dengan Pillow untuk semua kepadatan layar.
Berkas yang sudah ada tidak ditimpa. Jalankan dari akar repo:

    python3 scripts/prepare-assets.py
"""

import math
import os
import sys
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FONT_COMMIT = "d50d12f162efc7bde4ce60f64b03949c56c9f317"
FONT_BASE = f"https://raw.githubusercontent.com/google/fonts/{FONT_COMMIT}/ofl/rajdhani/"
FONT_FILES = ["Rajdhani-Bold.ttf", "Rajdhani-SemiBold.ttf", "OFL.txt"]

DENSITIES = {
    "mdpi": 48,
    "hdpi": 72,
    "xhdpi": 96,
    "xxhdpi": 144,
    "xxxhdpi": 192,
}


def fetch_fonts():
    target = os.path.join(ROOT, "assets", "fonts")
    os.makedirs(target, exist_ok=True)
    for name in FONT_FILES:
        local_name = "OFL-Rajdhani.txt" if name == "OFL.txt" else name
        path = os.path.join(target, local_name)
        if os.path.exists(path) and os.path.getsize(path) > 0:
            continue
        url = FONT_BASE + name
        print(f"mengunduh {url}")
        with urllib.request.urlopen(url, timeout=60) as res:
            data = res.read()
        with open(path, "wb") as out:
            out.write(data)


def render_icon(size):
    from PIL import Image, ImageChops, ImageDraw, ImageFilter

    s = size * 4
    img = Image.new("RGB", (s, s), (5, 7, 20))
    px = img.load()
    # Latar gradasi malam dengan pendar di tengah.
    for y in range(s):
        for x in range(s):
            dx = (x - s * 0.5) / (s * 0.5)
            dy = (y - s * 0.54) / (s * 0.5)
            d = math.sqrt(dx * dx + dy * dy)
            glow = max(0.0, 1.0 - d) ** 2
            r = int(5 + 12 * glow + 10 * (y / s))
            g = int(7 + 22 * glow + 12 * (y / s))
            b = int(20 + 62 * glow + 22 * (y / s))
            px[x, y] = (min(r, 255), min(g, 255), min(b, 255))

    glow = Image.new("RGB", (s, s), (0, 0, 0))
    gd = ImageDraw.Draw(glow)
    shapes = Image.new("RGB", (s, s), (0, 0, 0))
    sd = ImageDraw.Draw(shapes)

    cyan = (70, 232, 255)
    ice = (210, 250, 255)
    magenta = (255, 84, 196)
    amber = (255, 190, 96)
    violet = (150, 110, 255)

    # Bingkai neon membulat.
    margin = s * 0.055
    radius = s * 0.20
    gd.rounded_rectangle([margin, margin, s - margin, s - margin], radius=radius, outline=cyan, width=max(4, int(s * 0.014)))
    sd.rounded_rectangle([margin, margin, s - margin, s - margin], radius=radius, outline=cyan, width=max(2, int(s * 0.006)))

    # Bulan bercincin di langit.
    moon = (s * 0.72, s * 0.24)
    gd.ellipse([moon[0] - s * 0.085, moon[1] - s * 0.085, moon[0] + s * 0.085, moon[1] + s * 0.085], fill=(190, 190, 255))
    sd.ellipse([moon[0] - s * 0.065, moon[1] - s * 0.065, moon[0] + s * 0.065, moon[1] + s * 0.065], fill=(225, 225, 255))
    for k in range(24):
        a0 = k / 24 * math.tau
        a1 = (k + 1) / 24 * math.tau
        r1, r2 = s * 0.155, s * 0.052
        tilt = -0.35
        pts = []
        for a in (a0, a1):
            ex, ey = math.cos(a) * r1, math.sin(a) * r2
            pts.append((moon[0] + ex * math.cos(tilt) - ey * math.sin(tilt), moon[1] + ex * math.sin(tilt) + ey * math.cos(tilt)))
        gd.line(pts, fill=(140, 110, 255), width=max(2, int(s * 0.010)))
        sd.line(pts, fill=violet, width=max(1, int(s * 0.005)))

    # Lantai perspektif: garis menuju titik hilang.
    vp = (s * 0.5, s * 0.60)
    for i in range(-5, 6):
        x0 = s * 0.5 + i * s * 0.16
        sd.line([(x0, s * 0.94), vp], fill=(28, 80, 120), width=max(2, int(s * 0.008)))
    for i in range(5):
        t = (i + 1) / 6.0
        yy = vp[1] + (s * 0.94 - vp[1]) * t * t
        ww = s * 0.5 * t
        sd.line([(s * 0.5 - ww, yy), (s * 0.5 + ww, yy)], fill=(24, 66, 104), width=max(2, int(s * 0.007)))

    # Gerbang lorong: dua tiang dan ambang.
    arch_w = s * 0.34
    arch_top = s * 0.34
    for sx in (-1, 1):
        x = s * 0.5 + sx * arch_w
        sd.rounded_rectangle([x - s * 0.030, arch_top, x + s * 0.030, s * 0.80], radius=s * 0.02, fill=magenta)
        gd.rounded_rectangle([x - s * 0.030, arch_top, x + s * 0.030, s * 0.80], radius=s * 0.02, fill=magenta, width=max(3, int(s * 0.012)))
    sd.rounded_rectangle([s * 0.5 - arch_w - s * 0.03, arch_top - s * 0.055, s * 0.5 + arch_w + s * 0.03, arch_top + s * 0.005], radius=s * 0.02, fill=magenta)
    gd.rounded_rectangle([s * 0.5 - arch_w - s * 0.03, arch_top - s * 0.055, s * 0.5 + arch_w + s * 0.03, arch_top + s * 0.005], radius=s * 0.02, fill=magenta, width=max(3, int(s * 0.012)))

    # Kristal menara di tengah gerbang.
    cx, cy = s * 0.5, s * 0.56
    cw, ch = s * 0.075, s * 0.19
    crystal = [(cx, cy - ch), (cx + cw, cy), (cx, cy + ch * 0.9), (cx - cw, cy)]
    gd.polygon(crystal, fill=cyan)
    sd.polygon(crystal, fill=ice)
    inner = [(cx, cy - ch * 0.72), (cx + cw * 0.45, cy), (cx, cy + ch * 0.5), (cx - cw * 0.45, cy)]
    sd.polygon(inner, fill=(255, 255, 255))
    # Cincin bercahaya di sekeliling kristal.
    for rx, ry, col in ((s * 0.19, s * 0.055, cyan), (s * 0.13, s * 0.04, magenta)):
        box = [cx - rx, cy - ry, cx + rx, cy + ry]
        gd.ellipse(box, outline=col, width=max(3, int(s * 0.012)))
        sd.ellipse(box, outline=col, width=max(2, int(s * 0.006)))

    # Bintang kecil.
    for (bx, by, br, col) in (
        (0.20, 0.20, 0.012, ice), (0.31, 0.13, 0.008, cyan), (0.86, 0.40, 0.010, ice),
        (0.14, 0.42, 0.009, amber), (0.60, 0.10, 0.007, ice), (0.78, 0.52, 0.008, cyan),
    ):
        sd.ellipse([s * (bx - br), s * (by - br), s * (bx + br), s * (by + br)], fill=col)

    blurred = glow.filter(ImageFilter.GaussianBlur(radius=s * 0.030))
    out = ImageChops.add(img, blurred)
    out = ImageChops.add(out, shapes)
    out = out.resize((size, size), Image.LANCZOS)
    return out.quantize(colors=64, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)


def make_icons():
    base = os.path.join(ROOT, "android_res")
    for density, size in DENSITIES.items():
        folder = os.path.join(base, f"mipmap-{density}")
        path = os.path.join(folder, "ic_launcher.png")
        if os.path.exists(path) and os.path.getsize(path) > 0:
            continue
        try:
            icon = render_icon(size)
        except ImportError:
            sys.exit("Pillow belum terpasang. Jalankan: python3 -m pip install pillow")
        os.makedirs(folder, exist_ok=True)
        icon.save(path, optimize=True)
        print(f"membuat {os.path.relpath(path, ROOT)} ({os.path.getsize(path)} byte)")


if __name__ == "__main__":
    fetch_fonts()
    make_icons()
    print("aset siap")
