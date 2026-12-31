import gzip
import struct
import sys
from pathlib import Path

DATA_VERSION = 3953
SIZE = (7, 6, 7)
OUT = Path(__file__).resolve().parents[1] / "content" / "data" / "mystcraft" / "structure" / "archivist" / "house.nbt"

TAG_END, TAG_BYTE, TAG_SHORT, TAG_INT, TAG_STRING, TAG_LIST, TAG_COMPOUND = 0, 1, 2, 3, 8, 9, 10


def _str(s):
    raw = s.encode("utf-8")
    return struct.pack(">H", len(raw)) + raw


def _payload(tag, value):
    if tag == TAG_BYTE:
        return struct.pack(">b", value)
    if tag == TAG_INT:
        return struct.pack(">i", value)
    if tag == TAG_STRING:
        return _str(value)
    if tag == TAG_LIST:
        elem, items = value
        out = struct.pack(">bi", elem, len(items))
        for item in items:
            out += _payload(elem, item)
        return out
    if tag == TAG_COMPOUND:
        out = b""
        for key, (sub, val) in value.items():
            out += struct.pack(">b", sub) + _str(key) + _payload(sub, val)
        return out + bytes([TAG_END])
    raise ValueError(tag)


def _named(name, tag, value):
    return struct.pack(">b", tag) + _str(name) + _payload(tag, value)


def ints(*xs):
    return (TAG_LIST, (TAG_INT, list(xs)))


def comp(**fields):
    return (TAG_COMPOUND, {k: v for k, v in fields.items()})


def build():
    palette_defs = [
        ("minecraft:air", {}),
        ("minecraft:cobblestone", {}),
        ("minecraft:oak_planks", {}),
        ("minecraft:glass_pane", {"north": "false", "south": "false", "east": "false", "west": "false"}),
        ("minecraft:bookshelf", {}),
        ("minecraft:lectern", {"facing": "west", "has_book": "true", "powered": "false"}),
        ("minecraft:oak_door", {"facing": "south", "half": "lower", "hinge": "left", "open": "false", "powered": "false"}),
        ("minecraft:oak_door", {"facing": "south", "half": "upper", "hinge": "left", "open": "false", "powered": "false"}),
        ("minecraft:jigsaw", {"orientation": "south_up"}),
    ]
    palette = []
    index = {}
    for name, props in palette_defs:
        key = (name, tuple(sorted(props.items())))
        index[key] = len(palette)
        entry = {"Name": (TAG_STRING, name)}
        if props:
            entry["Properties"] = (TAG_COMPOUND, {k: (TAG_STRING, v) for k, v in props.items()})
        palette.append((TAG_COMPOUND, entry))

    def state(name, props=None):
        props = props or {}
        return index[(name, tuple(sorted(props.items())))]

    cells = {}
    X, Y, Z = SIZE
    for x in range(X):
        for z in range(Z):
            cells[(x, 0, z)] = (state("minecraft:cobblestone"), None)
    for y in range(1, 4):
        for x in range(X):
            for z in range(Z):
                if x in (0, X - 1) or z in (0, Z - 1):
                    cells[(x, y, z)] = (state("minecraft:oak_planks"), None)
    for pos in [(1, 2, 0), (5, 2, 0), (0, 2, 3), (6, 2, 3), (1, 2, 6), (5, 2, 6)]:
        cells[pos] = (state("minecraft:glass_pane", {"north": "false", "south": "false", "east": "false", "west": "false"}), None)
    for pos in [(1, 1, 1), (1, 2, 1), (2, 1, 1)]:
        cells[pos] = (state("minecraft:bookshelf"), None)
    cells[(5, 1, 4)] = (state("minecraft:lectern", {"facing": "west", "has_book": "true", "powered": "false"}), None)
    cells[(3, 1, 6)] = (state("minecraft:oak_door", {"facing": "south", "half": "lower", "hinge": "left", "open": "false", "powered": "false"}), None)
    cells[(3, 2, 6)] = (state("minecraft:oak_door", {"facing": "south", "half": "upper", "hinge": "left", "open": "false", "powered": "false"}), None)
    for x in range(X):
        for z in range(Z):
            cells[(x, 4, z)] = (state("minecraft:oak_planks"), None) if (x in (0, X - 1) or z in (0, Z - 1)) else cells.get((x, 4, z), (state("minecraft:air"), None))
    for x in range(2, 5):
        for z in range(1, 6):
            cells[(x, 5, z)] = (state("minecraft:oak_planks"), None)
    cells[(3, 0, 6)] = (state("minecraft:jigsaw", {"orientation": "south_up"}), comp(
        name=(TAG_STRING, "mystcraft:archivist_door"),
        target=(TAG_STRING, "minecraft:street"),
        pool=(TAG_STRING, "minecraft:village/plains/streets"),
        joint=(TAG_STRING, "rollable"),
        final_state=(TAG_STRING, "minecraft:air"),
    ))

    blocks = []
    for (x, y, z), (st, nbt) in sorted(cells.items(), key=lambda kv: (kv[0][1], kv[0][2], kv[0][0])):
        if st == state("minecraft:air"):
            continue
        entry = {"pos": ints(x, y, z), "state": (TAG_INT, st)}
        if nbt is not None:
            entry["nbt"] = nbt
        blocks.append((TAG_COMPOUND, entry))

    root = {
        "size": ints(X, Y, Z),
        "palette": (TAG_LIST, (TAG_COMPOUND, [p[1] for p in palette])),
        "blocks": (TAG_LIST, (TAG_COMPOUND, [b[1] for b in blocks])),
        "entities": (TAG_LIST, (TAG_COMPOUND, [])),
        "DataVersion": (TAG_INT, DATA_VERSION),
    }
    return gzip.compress(_named("", TAG_COMPOUND, root), mtime=0)


def _read(buf, pos, tag):
    if tag == TAG_BYTE:
        return struct.unpack_from(">b", buf, pos)[0], pos + 1
    if tag == TAG_INT:
        return struct.unpack_from(">i", buf, pos)[0], pos + 4
    if tag == TAG_STRING:
        n = struct.unpack_from(">H", buf, pos)[0]
        return buf[pos + 2:pos + 2 + n].decode("utf-8"), pos + 2 + n
    if tag == TAG_LIST:
        elem, n = struct.unpack_from(">bi", buf, pos)
        pos += 5
        items = []
        for _ in range(n):
            item, pos = _read(buf, pos, elem)
            items.append(item)
        return items, pos
    if tag == TAG_COMPOUND:
        out = {}
        while True:
            sub = buf[pos]
            pos += 1
            if sub == TAG_END:
                return out, pos
            key, pos = _read(buf, pos, TAG_STRING)
            out[key], pos = _read(buf, pos, sub)
    raise ValueError(tag)


def read_back(data):
    buf = gzip.decompress(data)
    tag = buf[0]
    name, pos = _read(buf, 1, TAG_STRING)
    root, _ = _read(buf, pos, tag)
    return root


def check(path):
    root = read_back(Path(path).read_bytes())
    assert root == read_back(build()), "file differs from generator output"
    size = root["size"]
    blocks = {tuple(b["pos"]): root["palette"][b["state"]]["Name"] for b in root["blocks"]}
    return size, root["DataVersion"], len(blocks), blocks


def main():
    if "--check" in sys.argv:
        size, dv, count, blocks = check(OUT)
        print(size, dv, count, blocks[(3, 0, 6)], blocks[(3, 1, 6)], blocks.get((3, 1, 3), "air"))
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(build())
    print(OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
