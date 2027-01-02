import colorsys
import math
import os

from PIL import Image

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "content", "assets", "mystcraft", "textures", "gui", "sprites")


def save(im, name):
    os.makedirs(ROOT, exist_ok=True)
    im.save(os.path.join(ROOT, name + ".png"))


def sun():
    size = 32
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = im.load()
    c = (size - 1) / 2
    for y in range(size):
        for x in range(size):
            d = math.hypot(x - c, y - c) / c
            if d <= 0.55:
                px[x, y] = (255, 246, 190, 255)
            elif d <= 1.0:
                a = int(255 * (1 - (d - 0.55) / 0.45) ** 2)
                px[x, y] = (255, 214, 92, a)
    save(im, "sun")


def moon(index):
    size = 32
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = im.load()
    c = (size - 1) / 2
    lit = (index + 0.5) / 8
    for y in range(size):
        for x in range(size):
            d = math.hypot(x - c, y - c)
            if d > c - 0.5:
                continue
            u = (x - c) / c
            phase_x = math.cos(2 * math.pi * lit)
            is_lit = (u >= 0) == (math.cos(2 * math.pi * lit) >= 0)
            k = abs(u)
            if math.cos(2 * math.pi * lit) >= 0:
                shown = u >= 0 or k <= abs(phase_x)
            else:
                shown = u >= 0 and k <= 1
            if index == 0:
                shown = False
            if index == 4:
                shown = True
            if shown or is_lit and k <= abs(phase_x):
                px[x, y] = (232, 232, 240, 255)
            else:
                px[x, y] = (46, 50, 70, 255)
    save(im, "moon_" + str(index))


def star():
    size = 8
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = im.load()
    c = (size - 1) / 2
    for y in range(size):
        for x in range(size):
            d = math.hypot(x - c, y - c) / c
            if d <= 1.0:
                px[x, y] = (255, 255, 255, int(255 * (1 - d) ** 1.5))
    save(im, "star")


def rainbow():
    w, h = 64, 8
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    px = im.load()
    for x in range(w):
        r, g, b = colorsys.hsv_to_rgb(x / w * 0.8, 0.75, 1.0)
        for y in range(h):
            px[x, y] = (int(r * 255), int(g * 255), int(b * 255), 255)
    save(im, "rainbow")


if __name__ == "__main__":
    sun()
    for i in range(8):
        moon(i)
    star()
    rainbow()
