"""Render the original launcher illustration. Requires Pillow."""
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
DRAWABLE = ROOT / "app/src/main/res/drawable"
SOURCE = ROOT / "docs/icon"
RUST_ICON = ROOT / "assets/icon"
SIZE = 36
BACKGROUND = "#35211a"

art = Image.new("RGBA", (SIZE, SIZE))
draw = ImageDraw.Draw(art)

ink = "#21100f"
edge = "#47201d"
amber = "#e0a626"
light = "#ffd46c"
shadow = "#bd6c32"
cream = "#ffedb0"
brick = "#ac352c"

# A ginger cat peeks over a slice, with blocky shading on its ears and cheeks.
draw.polygon([(8, 16), (8, 8), (11, 8), (15, 13), (20, 13), (23, 8), (26, 8),
              (26, 16), (28, 19), (28, 24), (25, 27), (11, 27), (7, 23), (7, 18)], fill=ink)
draw.polygon([(10, 16), (10, 10), (14, 15), (21, 15), (24, 10), (24, 17),
              (26, 19), (26, 23), (23, 25), (12, 25), (9, 22), (9, 18)], fill=shadow)
draw.polygon([(11, 11), (13, 15), (11, 16)], fill=brick)
draw.polygon([(23, 11), (23, 16), (21, 15)], fill=brick)
draw.polygon([(12, 17), (15, 15), (20, 15), (23, 17), (25, 20),
              (23, 23), (12, 23), (10, 21), (10, 19)], fill=amber)
draw.rectangle((14, 16, 20, 17), fill=light)
draw.line([(15, 15), (16, 17)], fill=shadow)
draw.line([(20, 15), (19, 17)], fill=shadow)
draw.rectangle((12, 19, 14, 20), fill=ink)
draw.rectangle((20, 19, 22, 20), fill=ink)
draw.point((13, 19), fill=cream)
draw.point((21, 19), fill=cream)
draw.rectangle((15, 21, 19, 23), fill=cream)
draw.rectangle((16, 21, 18, 21), fill=edge)
draw.point((10, 22), fill=cream)
draw.point((24, 22), fill=cream)

# The slice crosses the lower cheek diagonally.
draw.polygon([(22, 21), (25, 21), (29, 24), (29, 27), (26, 29), (24, 28),
              (16, 28), (16, 26)], fill=ink)
draw.polygon([(23, 22), (25, 23), (27, 25), (24, 27), (18, 27)], fill=light)
draw.polygon([(25, 22), (28, 24), (28, 26), (26, 28), (25, 27),
              (26, 25), (24, 23)], fill=shadow)
draw.rectangle((23, 23, 24, 24), fill=brick)
draw.point((21, 26), fill=brick)
draw.point((25, 26), fill=brick)

draw.rectangle((29, 12, 30, 16), fill=amber)
draw.rectangle((27, 14, 32, 14), fill=amber)
draw.rectangle((29, 14, 30, 15), fill=cream)
draw.point((7, 13), fill=amber)
draw.point((5, 16), fill=light)


def write_vector(name, monochrome=False):
    paths = {}
    for y in range(SIZE):
        x = 0
        while x < SIZE:
            r, g, b, alpha = art.getpixel((x, y))
            if not alpha:
                x += 1
                continue
            color = "#ffffff" if monochrome else f"#{r:02x}{g:02x}{b:02x}"
            end = x + 1
            while end < SIZE and art.getpixel((end, y)) == (r, g, b, alpha):
                end += 1
            paths.setdefault(color, []).append(f"M{x},{y}h{end - x}v1H{x}z")
            x = end

    lines = [
        '<?xml version="1.0" encoding="utf-8"?>',
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"',
        '    android:width="108dp" android:height="108dp"',
        f'    android:viewportWidth="{SIZE}" android:viewportHeight="{SIZE}">',
    ]
    for color, rectangles in paths.items():
        lines.append(f'    <path android:fillColor="{color}" android:pathData="{"".join(rectangles)}" />')
    lines.append("</vector>")
    (DRAWABLE / f"{name}.xml").write_text("\n".join(lines) + "\n", encoding="utf-8")


DRAWABLE.mkdir(parents=True, exist_ok=True)
SOURCE.mkdir(parents=True, exist_ok=True)
RUST_ICON.mkdir(parents=True, exist_ok=True)
write_vector("icon_foreground")
write_vector("icon_monochrome", monochrome=True)

icon = Image.new("RGB", (SIZE, SIZE), BACKGROUND)
icon.paste(art, mask=art.getchannel("A"))
big = icon.resize((512, 512), Image.Resampling.NEAREST)
big.save(SOURCE / "magic-pizza-cats-512.png")
big.save(RUST_ICON / "magic-pizza-cats-512.png")
big.save(
    RUST_ICON / "magic-pizza-cats.ico",
    format="ICO",
    sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
