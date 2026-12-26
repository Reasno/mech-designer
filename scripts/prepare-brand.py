"""Export the storefront icon, bilingual vector logo and illustrated cover."""
from io import BytesIO
from pathlib import Path
import xml.etree.ElementTree as ET

from cairosvg import svg2png
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.ttLib import TTFont
from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parents[1]
STORE = ROOT / "store"
SVG = "http://www.w3.org/2000/svg"
ET.register_namespace("", SVG)
ET.register_namespace("xlink", "http://www.w3.org/1999/xlink")


def outline(font, label, x, y, width, height, tracking, color):
    glyphs = font.getGlyphSet()
    cmap = font.getBestCmap()
    cursor = 0
    paths, bounds = [], []
    for char in label:
        glyph = glyphs[cmap[ord(char)]]
        pen = SVGPathPen(glyphs)
        box = BoundsPen(glyphs)
        glyph.draw(pen)
        glyph.draw(box)
        if box.bounds is not None:
            lx, ly, hx, hy = box.bounds
            bounds.append((lx + cursor, ly, hx + cursor, hy))
            paths.append(f'<path d="{pen.getCommands()}" transform="translate({cursor:.2f})"/>')
        cursor += glyph.width + font["head"].unitsPerEm * tracking
    left = min(box[0] for box in bounds)
    right = max(box[2] for box in bounds)
    bottom = min(box[1] for box in bounds)
    top = max(box[3] for box in bounds)
    scale = min(width / (right - left), height / (top - bottom))
    start = f'<g fill="{color}" transform="translate({x-left*scale:.4f} {y+top*scale:.4f}) scale({scale:.6f} {-scale:.6f})">'
    return start + "\n".join(paths) + "</g>"


def main():
    emblem = ROOT / "art/brand/emblem.svg"
    icon = svg2png(url=str(emblem), output_width=512, output_height=512)
    Image.open(BytesIO(icon)).convert("RGB").save(STORE / "icon.png", optimize=True)

    badge = ET.parse(emblem).getroot()
    badge.attrib.update(x="0", y="16", width="192", height="192")
    badge = ET.tostring(badge, encoding="unicode")
    with TTFont(ROOT / "assets/fonts/GizletSans-Bold.ttf") as font:
        chinese = outline(font, "机甲设计师", 232, 31, 512, 100, 0.025, "#183739")
        english = outline(font, "MECH DESIGNER", 234, 153, 505, 30, 0.21, "#385b5d")
    logo = (
        f'<svg xmlns="{SVG}" viewBox="0 0 760 224" role="img" aria-labelledby="title">\n'
        '<title id="title">机甲设计师 · Mech Designer</title>\n'
        f'{badge}\n{chinese}\n{english}\n'
        '<path fill="#b96e45" d="M234 129h50l-7 5h-43z"/>\n'
        '<path fill="#8da09a" d="M291 131h440v2H288z"/>\n'
        '</svg>\n'
    )
    (STORE / "logo.svg").write_text(logo, encoding="utf-8")

    cover = Image.new("RGB", (1920, 1080), "#e9e5d9")
    for i, name in enumerate(("paper-swallow", "copper-rule", "little-bastion")):
        with Image.open(ROOT / f"art/references/{name}.jpg") as ref:
            crop = ref.crop((0, 0, int(ref.width * 0.615), ref.height))
            panel = ImageOps.fit(crop, (640, 1080), Image.Resampling.LANCZOS, centering=(0.48, 0.5))
            cover.paste(panel, (640 * i, 0))
    stamp = Image.open(BytesIO(svg2png(bytestring=logo.encode(), output_width=632))).convert("RGBA")
    cover.paste(stamp, (1226, 46), stamp)
    cover.save(STORE / "cover.jpg", quality=93, subsampling=0)


if __name__ == "__main__":
    main()
