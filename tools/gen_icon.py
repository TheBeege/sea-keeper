"""Draw the Sea Keeper app icon (a golden trident over deep water) for the installers.

Writes packaging/icons/sea-keeper.png (512 px), packaging/icons/hicolor/<n>x<n>/sea-keeper.png
(Linux icon theme sizes; the 256 px one is also the game's window icon), sea-keeper.ico (Windows,
embedded in the .exe by crates/game/build.rs and used by the MSI),
sea-keeper.icns (macOS), sea-keeper-ios.png (1024 px, iOS) and the Android launcher icons in
mobile/android/app/src/main/res. Needs Pillow: `python3 tools/gen_icon.py`.
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

S = 1024  # drawn at 1024 px, then scaled down
OUT = Path(__file__).resolve().parent.parent / "packaging" / "icons"


def lerp(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def draw():
    # Water: a vertical gradient from sunlit teal to the deep, in a rounded square.
    bg = Image.new("RGBA", (S, S))
    px = bg.load()
    top, mid, deep = (64, 170, 190), (18, 78, 128), (6, 18, 46)
    for y in range(S):
        t = y / (S - 1)
        c = lerp(top, mid, t / 0.45) if t < 0.45 else lerp(mid, deep, (t - 0.45) / 0.55)
        for x in range(S):
            px[x, y] = (*c, 255)
    # Light rays from the surface.
    rays = Image.new("L", (S, S), 0)
    rd = ImageDraw.Draw(rays)
    for x0, w in ((180, 70), (420, 110), (700, 80)):
        rd.polygon([(x0, 0), (x0 + w, 0), (x0 + w * 2.6 - 40, S), (x0 + w * 1.2 - 120, S)], fill=38)
    rays = rays.filter(ImageFilter.GaussianBlur(30))
    bg = Image.composite(Image.new("RGBA", (S, S), (200, 240, 255, 255)), bg, rays)

    # The trident, in gold with a darker outline.
    tri = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(tri)
    gold, edge = (244, 196, 84, 255), (120, 72, 20, 255)

    def shape(fill, grow):
        g = grow
        cx = S // 2
        # shaft
        d.rounded_rectangle([cx - 26 - g, 330 - g, cx + 26 + g, 900 + g], radius=24, fill=fill)
        # crossbar, curved up at the ends
        d.rounded_rectangle([cx - 230 - g, 380 - g, cx + 230 + g, 436 + g], radius=28, fill=fill)
        for side in (-1, 1):
            x = cx + side * 202
            d.rounded_rectangle([x - 28 - g, 210 - g, x + 28 + g, 430 + g], radius=24, fill=fill)
            # outer prong barb
            d.polygon(
                [(x - 40 * side - side * g, 180 - g), (x + 34 * side + side * g, 236), (x - 28 * side, 250)],
                fill=fill,
            )
            d.polygon([(x - 34 - g, 218), (x, 120 - g * 1.5), (x + 34 + g, 218)], fill=fill)
        # middle prong
        d.rounded_rectangle([cx - 30 - g, 170 - g, cx + 30 + g, 400], radius=24, fill=fill)
        d.polygon([(cx - 40 - g, 186), (cx, 70 - g * 1.5), (cx + 40 + g, 186)], fill=fill)
        # grip bands
        for y in (560, 620):
            d.rounded_rectangle([cx - 40 - g, y - g, cx + 40 + g, y + 26 + g], radius=12, fill=fill)

    shape(edge, 12)
    shape(gold, 0)
    shadow = tri.split()[3].filter(ImageFilter.GaussianBlur(18))
    bg.paste((0, 0, 0, 140), (14, 22), shadow)
    bg.alpha_composite(tri)

    # Bubbles.
    d = ImageDraw.Draw(bg)
    for x, y, r in ((250, 760, 26), (290, 680, 16), (770, 820, 22), (740, 720, 13), (230, 600, 10)):
        d.ellipse([x - r, y - r, x + r, y + r], outline=(210, 245, 255, 200), width=5)

    # Rounded-square mask, with a little margin as macOS icons have.
    m = 64
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([m, m, S - m, S - m], radius=200, fill=255)
    icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    icon.paste(bg.resize((S - 2 * m, S - 2 * m), Image.LANCZOS), (m, m), mask.crop((m, m, S - m, S - m)))
    return icon, bg


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    icon, square = draw()
    # iOS rounds the corners itself and refuses icons with transparency: full square, no alpha.
    square.convert("RGB").save(OUT / "sea-keeper-ios.png", optimize=True)
    # Android launcher icons, one per screen density.
    res = OUT.parent.parent / "mobile" / "android" / "app" / "src" / "main" / "res"
    for name, px in (("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)):
        d = res / f"mipmap-{name}"
        d.mkdir(parents=True, exist_ok=True)
        icon.resize((px, px), Image.LANCZOS).save(d / "ic_launcher.png", optimize=True)
    icon.resize((512, 512), Image.LANCZOS).save(OUT / "sea-keeper.png", optimize=True)
    # Linux icon theme sizes, installed by the .deb and .rpm into /usr/share/icons/hicolor.
    for px in (32, 48, 64, 128, 256):
        d = OUT / "hicolor" / f"{px}x{px}"
        d.mkdir(parents=True, exist_ok=True)
        icon.resize((px, px), Image.LANCZOS).save(d / "sea-keeper.png", optimize=True)
    icon.save(OUT / "sea-keeper.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    icon.save(OUT / "sea-keeper.icns")
    print("wrote", *(p.name for p in sorted(OUT.iterdir())))


if __name__ == "__main__":
    main()
