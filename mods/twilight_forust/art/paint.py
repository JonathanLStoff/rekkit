import sys
from PIL import Image

OUT = sys.argv[1]
PALETTE = {
    "a": (34, 12, 60, 255),
    "b": (92, 38, 150, 255),
    "c": (150, 96, 220, 255),
    "d": (206, 176, 250, 255),
    "e": (20, 6, 36, 255),
}
ROWS = [
    "eeaaaaaaaaaaaaae",
    "eaaabbbbbbbbaaae",
    "eaabbccccccbbaae",
    "eabbccddddccbbae",
    "aabccddaadddcbaa",
    "abbcdbaaaabdcbba",
    "abcdbaeeeeabdcba",
    "abcdbaeeeeabdcba",
    "abcdbaaaaabdcbba",
    "aabccdddddccbaaa",
    "eabbccddddccbbae",
    "eaabbccccccbbaae",
    "eaaabbbbbbbbaaae",
    "eaaaaaaaaaaaaaae",
    "eeaaaaaaaaaaaaee",
    "eeeeeeeeeeeeeeee",
]
img = Image.new("RGBA", (16, 16))
for y, row in enumerate(ROWS):
    for x, ch in enumerate(row):
        img.putpixel((x, y), PALETTE[ch])
img.save(OUT)
