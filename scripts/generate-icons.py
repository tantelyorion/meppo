"""Génère toutes les icônes MEPPO à partir de resources/icons/meppo.svg.
Usage : python scripts/generate-icons.py   (nécessite cairosvg + Pillow)"""
import io, pathlib
import cairosvg
from PIL import Image, ImageDraw

root = pathlib.Path(__file__).resolve().parent.parent
svg = root / "resources/icons/meppo.svg"
out = root / "src-tauri/icons"
out.mkdir(parents=True, exist_ok=True)

def render(size):
    png = cairosvg.svg2png(url=str(svg), output_width=size, output_height=size)
    return Image.open(io.BytesIO(png)).convert("RGBA")

for name, size in {"32x32.png": 32, "128x128.png": 128, "128x128@2x.png": 256, "icon.png": 512}.items():
    render(size).save(out / name)

render(256).save(out / "icon.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])

# Bannière latérale de l'installateur NSIS (164x314)
side = Image.new("RGB", (164, 314), "#0a0612")
d = ImageDraw.Draw(side)
for y in range(314):
    t = y / 313
    d.line([(0, y), (164, y)], fill=(int(10 + 50 * t), int(6 + 10 * t), int(18 + 90 * t)))
logo = render(112)
side.paste(logo, (26, 40), logo)
side.save(root / "resources/icons/installer-sidebar.bmp")

# Bannière d'en-tête (150x57)
head = Image.new("RGB", (150, 57), "#0a0612")
logo = render(41)
head.paste(logo, (100, 8), logo)
head.save(root / "resources/icons/installer-header.bmp")
print("Icônes générées dans", out)
