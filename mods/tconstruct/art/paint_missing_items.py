import os
from PIL import Image, ImageDraw

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "content", "assets", "tconstruct", "textures", "item")


def knapsack(d):
    d.rectangle([4, 7, 11, 14], fill=(139, 94, 52, 255), outline=(78, 48, 24, 255))
    d.rectangle([4, 5, 11, 7], fill=(112, 72, 38, 255), outline=(78, 48, 24, 255))
    d.line([6, 8, 9, 8], fill=(170, 124, 78, 255))
    d.rectangle([7, 9, 8, 10], fill=(214, 186, 92, 255))
    d.line([6, 4, 9, 4], fill=(78, 48, 24, 255))


def gear_cast(d):
    d.ellipse([2, 2, 13, 13], fill=(150, 150, 160, 255), outline=(70, 70, 80, 255))
    for x, y in [(7, 0), (7, 13), (0, 7), (13, 7)]:
        d.rectangle([x, y, x + 2, y + 2], fill=(150, 150, 160, 255), outline=(70, 70, 80, 255))
    d.ellipse([6, 6, 9, 9], fill=(60, 60, 70, 255))


def potion_launcher(d):
    d.line([3, 13, 10, 6], fill=(86, 108, 86, 255), width=3)
    d.rectangle([9, 2, 13, 6], fill=(86, 108, 86, 255), outline=(40, 56, 40, 255))
    d.ellipse([10, 1, 15, 6], fill=(150, 90, 200, 255), outline=(60, 30, 90, 255))
    d.point([12, 3], fill=(230, 210, 250, 255))


def creative_modifier(d):
    d.polygon([(8, 1), (14, 8), (8, 15), (2, 8)], fill=(120, 230, 230, 255), outline=(30, 90, 90, 255))
    d.ellipse([6, 6, 9, 9], fill=(255, 255, 255, 255))


def title_icon(d):
    d.ellipse([2, 3, 13, 14], fill=(64, 124, 230, 255), outline=(20, 50, 120, 255))
    d.polygon([(3, 5), (5, 1), (8, 4), (11, 1), (13, 5)], fill=(240, 215, 90, 255), outline=(120, 90, 20, 255))
    d.point([6, 9], fill=(255, 255, 255, 255))
    d.point([10, 9], fill=(255, 255, 255, 255))


PAINTERS = {
    "knapsack": knapsack,
    "gear_cast": gear_cast,
    "potion_launcher": potion_launcher,
    "title_icon": title_icon,
    "creative_modifier": creative_modifier,
}

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for name, fn in PAINTERS.items():
        img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
        fn(ImageDraw.Draw(img))
        img.save(os.path.join(OUT, name + ".png"))
        print(name)
