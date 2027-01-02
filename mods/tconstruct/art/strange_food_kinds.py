from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / "content" / "assets" / "tconstruct" / "textures" / "item"


def blood():
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.ellipse((2, 3, 13, 13), fill=(120, 12, 22, 255), outline=(70, 4, 12, 255))
    d.ellipse((5, 5, 8, 7), fill=(170, 40, 50, 255))
    d.rectangle((6, 12, 7, 14), fill=(120, 12, 22, 255))
    d.point((10, 10), fill=(90, 8, 16, 255))
    return img


def bacon():
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((2, 4, 13, 11), radius=2, fill=(214, 120, 110, 255), outline=(150, 60, 55, 255))
    for y in (5, 8):
        d.line((4, y, 11, y), fill=(240, 200, 190, 255))
    for y in (6, 9):
        d.line((4, y, 11, y), fill=(170, 60, 60, 255))
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    blood().save(OUT / "strange_food_blood.png")
    bacon().save(OUT / "strange_food_bacon.png")
    print("wrote strange_food_blood.png strange_food_bacon.png")


if __name__ == "__main__":
    main()
