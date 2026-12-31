from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "content" / "assets" / "blood_rust" / "textures" / "block"
OUT.mkdir(parents=True, exist_ok=True)


def draw_base_plate(d):
    d.rectangle([0, 0, 31, 31], fill=(42, 39, 48, 255))
    d.rectangle([1, 1, 30, 30], fill=(58, 54, 66, 255), outline=(28, 25, 33, 255))
    d.rectangle([3, 3, 28, 28], fill=(48, 44, 56, 255), outline=(79, 73, 92, 255))
    for cx, cy in ((2, 2), (27, 2), (2, 27), (27, 27)):
        d.rectangle([cx, cy, cx + 2, cy + 2], fill=(138, 102, 58, 255), outline=(74, 52, 28, 255))


def draw_bottom():
    img = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    draw_base_plate(d)
    d.rectangle([8, 8, 23, 23], fill=(35, 32, 42, 255), outline=(128, 30, 40, 255))
    d.rectangle([11, 11, 20, 20], fill=(64, 20, 28, 255), outline=(168, 42, 54, 255))
    d.line([(15, 3), (15, 11)], fill=(128, 30, 40, 255), width=2)
    d.line([(15, 20), (15, 28)], fill=(128, 30, 40, 255), width=2)
    d.line([(3, 15), (11, 15)], fill=(128, 30, 40, 255), width=2)
    d.line([(20, 15), (28, 15)], fill=(128, 30, 40, 255), width=2)
    d.ellipse([13, 13, 18, 18], fill=(156, 36, 48, 255))
    img.save(OUT / "spell_conduit_bottom.png")


def draw_top():
    img = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    draw_base_plate(d)
    d.rectangle([7, 7, 24, 24], fill=(28, 22, 32, 255), outline=(186, 38, 52, 255))
    d.ellipse([9, 9, 22, 22], fill=(92, 18, 28, 255), outline=(224, 62, 76, 255))
    d.ellipse([12, 12, 19, 19], fill=(214, 48, 62, 255), outline=(255, 148, 148, 255))
    d.ellipse([14, 14, 17, 17], fill=(255, 212, 204, 255))
    d.line([(15, 3), (15, 9)], fill=(204, 44, 58, 255), width=2)
    d.line([(15, 22), (15, 28)], fill=(204, 44, 58, 255), width=2)
    d.line([(3, 15), (9, 15)], fill=(204, 44, 58, 255), width=2)
    d.line([(22, 15), (28, 15)], fill=(204, 44, 58, 255), width=2)
    img.save(OUT / "spell_conduit_top.png")


if __name__ == "__main__":
    draw_bottom()
    draw_top()
    print("Generated spell_conduit_bottom.png and spell_conduit_top.png")
