import os
from PIL import Image, ImageDraw

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "content", "assets", "tconstruct", "textures", "item")


def title_icon_king(d):
    d.ellipse([1, 6, 14, 15], fill=(96, 58, 196, 255), outline=(40, 20, 96, 255))
    d.polygon([(3, 7), (3, 2), (6, 5), (8, 1), (10, 5), (13, 2), (13, 7)], fill=(246, 200, 60, 255), outline=(130, 84, 18, 255))
    d.rectangle([3, 7, 13, 8], fill=(246, 200, 60, 255), outline=(130, 84, 18, 255))
    d.point([8, 7], fill=(214, 30, 52, 255))
    d.point([5, 11], fill=(190, 160, 255, 255))
    d.point([10, 12], fill=(190, 160, 255, 255))


def golden_head_plain(d):
    d.rounded_rectangle([3, 2, 12, 11], radius=4, fill=(226, 216, 192, 255), outline=(110, 100, 80, 255))
    d.rectangle([4, 10, 11, 14], fill=(226, 216, 192, 255), outline=(110, 100, 80, 255))
    d.rectangle([5, 6, 7, 8], fill=(44, 34, 28, 255))
    d.rectangle([9, 6, 11, 8], fill=(44, 34, 28, 255))
    d.point([8, 10], fill=(44, 34, 28, 255))
    d.line([5, 13, 11, 13], fill=(110, 100, 80, 255))


ART = {"title_icon_king": title_icon_king, "golden_head_plain": golden_head_plain}

if __name__ == "__main__":
    for name, draw in ART.items():
        img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
        draw(ImageDraw.Draw(img))
        img.save(os.path.join(OUT, name + ".png"))
