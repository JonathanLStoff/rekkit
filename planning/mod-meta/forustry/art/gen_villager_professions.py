from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "content" / "assets" / "forustry" / "textures" / "entity" / "villager" / "profession"
OUT.mkdir(parents=True, exist_ok=True)


def draw_apiarist():
    img = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    cream = (242, 234, 208, 255)
    cream_shade = (214, 201, 168, 255)
    honey = (224, 164, 44, 255)
    honey_dark = (158, 108, 24, 255)
    veil = (228, 222, 204, 180)
    # Beekeeper hat & veil overlay (headwear region 32..63, 0..17)
    d.rectangle([32, 0, 63, 7], fill=cream, outline=cream_shade)
    d.rectangle([32, 8, 63, 15], fill=veil, outline=cream_shade)
    # Tunic / body robe (16..40, 20..38)
    d.rectangle([16, 20, 39, 37], fill=cream, outline=cream_shade)
    d.rectangle([16, 29, 39, 32], fill=honey, outline=honey_dark)
    d.rectangle([25, 28, 29, 33], fill=honey_dark, outline=cream)
    # Robe skirt (0..28, 38..63)
    d.rectangle([0, 38, 27, 63], fill=cream, outline=cream_shade)
    d.rectangle([0, 56, 27, 60], fill=honey, outline=honey_dark)
    # Sleeves (40..55, 22..37)
    d.rectangle([40, 22, 55, 37], fill=cream_shade, outline=honey_dark)
    img.save(OUT / "apiarist.png")


def draw_arborist():
    img = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    forest = (48, 102, 56, 255)
    forest_dark = (30, 66, 36, 255)
    leaf = (96, 176, 84, 255)
    leather = (128, 84, 44, 255)
    leather_dark = (82, 52, 26, 255)
    brass = (196, 156, 68, 255)
    # Forester hat (32..63, 0..15)
    d.rectangle([32, 0, 63, 9], fill=forest, outline=forest_dark)
    d.rectangle([36, 3, 40, 6], fill=leaf)
    # Green tunic + leather apron (16..39, 20..37)
    d.rectangle([16, 20, 39, 37], fill=forest, outline=forest_dark)
    d.rectangle([16, 28, 39, 31], fill=leather, outline=leather_dark)
    d.rectangle([26, 28, 29, 31], fill=brass, outline=leather_dark)
    # Forester coat lower (0..27, 38..63)
    d.rectangle([0, 38, 27, 63], fill=forest, outline=forest_dark)
    d.rectangle([6, 40, 21, 59], fill=leather, outline=leather_dark)
    # Sleeves (40..55, 22..37)
    d.rectangle([40, 22, 55, 37], fill=forest_dark, outline=leather_dark)
    img.save(OUT / "arborist.png")


if __name__ == "__main__":
    draw_apiarist()
    draw_arborist()
    print("Generated apiarist.png and arborist.png")
