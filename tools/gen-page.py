#!/usr/bin/env python3
"""Repack Adobe/DEC bitmap strikes. Usage and provenance: tools/page-fonts/README.md."""

import argparse
import gzip
import hashlib
from pathlib import Path
import re
import struct
import subprocess

ROOT = Path(__file__).resolve().parents[1]
NOTICES = ROOT / "tools/page-fonts"
DATA = ROOT / "src/font/page/data"
FACES = {"sans": ("helvR", "helvO", "helvB", "helvBO"),
         "serif": ("timR", "timI", "timB", "timBI")}
REQUESTS = (8, 10, 12, 14, 16, 18, 20, 24, 32)
CODES = (*range(32, 127), *range(160, 256), *map(ord, "ĆćČčĐđŠšŽžŒœŸ–—‘’‚“”„•…′″€−�"))


def digest(data):
    return hashlib.sha256(data).hexdigest()


def property_of(lines, key):
    return next(line.split(maxsplit=1)[1] for line in lines if line.startswith(key + " "))


def read_pcf(path):
    pcf = path.read_bytes()
    bdf = subprocess.check_output(["pcf2bdf"], input=gzip.decompress(pcf)).decode("ascii")
    header, *chars = bdf.split("\nSTARTCHAR ")
    props = header.splitlines()
    if property_of(props, "FOUNDRY") != '"Adobe"' or property_of(props, "CHARSET_REGISTRY") != '"ISO10646"':
        raise ValueError(f"unexpected source: {path}")
    metrics = tuple(int(property_of(props, prop)) for prop in ("PIXEL_SIZE", "FONT_ASCENT", "FONT_DESCENT"))
    wanted = set(CODES)
    glyphs = {}
    for char in chars:
        fields, rows = char.split("\nBITMAP\n")
        lines = fields.splitlines()
        index = int(property_of(lines, "ENCODING").split()[0])
        if index not in wanted:
            continue
        w, h, x, bottom = map(int, property_of(lines, "BBX").split())
        advance = int(property_of(lines, "DWIDTH").split()[0])
        mask = bytes.fromhex(rows.split("ENDCHAR")[0])
        if len(mask) != ((w + 7) // 8) * h or index in glyphs:
            raise ValueError(f"invalid or duplicate U+{index:04X} in {path}")
        glyphs[index] = (advance * 64, x, -h - bottom, w, h, mask)
    return metrics, glyphs, digest(pcf)


def pack(metrics, glyphs):
    records = bytearray()
    pixels = bytearray()
    missing = []
    for code in CODES:
        if code not in glyphs:
            missing.append(f"U+{code:04X}")
            code = 0xFFFD if 0xFFFD in glyphs else ord("?")
        advance, left, top, width, height, data = glyphs[code]
        records.extend(struct.pack("<HHbbBB", len(pixels), advance, left, top, width, height))
        pixels.extend(data)
    header = struct.pack("<BBBH", *metrics, len(pixels))
    return header + records + pixels, len(pixels), ",".join(missing) or "-"


def generate(fonts):
    manifest = ["family face request px asc desc bits sha256(pcf.gz) source missing"]
    files = {}
    for family, styles in FACES.items():
        data = bytearray()
        for style in styles:
            sources = {}
            for dpi in ("75dpi", "100dpi"):
                for path in sorted((fonts / dpi).glob(style + "[0-9][0-9].pcf.gz")):
                    sources[path] = read_pcf(path)
            for request in REQUESTS:
                # In a tie prefer 75 dpi, then the smaller native strike.
                def rank(path):
                    size = sources[path][0][0]
                    return abs(size - request), path.parent.name != "75dpi", size

                path = min(sources, key=rank)
                metrics, glyphs, sha = sources[path]
                strike, count, missing = pack(metrics, glyphs)
                data.extend(strike)
                size, asc, desc = metrics
                source = path.relative_to(fonts)
                manifest.append(f"{family} {style} {request} {size} {asc} {desc} {count} {sha} {source} {missing}")
        files[DATA / (family + ".bin")] = bytes(data)
    files[NOTICES / "manifest.txt"] = ("\n".join(manifest) + "\n").encode("ascii")
    return files


def check_reference(header, files):
    """Compare with the pinned consumer's C tables without writing anything from them."""
    text = header.read_text(encoding="utf-8")
    extra = re.search(r"t01_extra\[\]=\{([^}]+)\}", text)
    if tuple(map(int, extra[1].split(","))) != CODES[191:]:
        raise ValueError("extended code point order differs")
    sizes = re.findall(r"x11_\d+_bits,(\d+),(\d+),(\d+)", text)
    if len(sizes) != 72:
        raise ValueError("expected 72 strikes")
    for family in FACES:
        binary = files[DATA / (family + ".bin")]
        offset = 0
        first = 0 if family == "sans" else 36
        for i in range(first, first + 36):
            glyphs = re.search(rf"x11_{i}_glyph\[\]=\{{(.+)\}};", text)[1]
            pixels = re.search(rf"x11_{i}_bits\[\]=\{{(.+)\}};", text)[1]
            native = tuple(map(int, sizes[i]))
            bits = bytes(map(int, pixels.split(",")))
            records = re.findall(r"\{([^}]+)\}", glyphs)
            if len(records) != len(CODES) or struct.unpack_from("<BBBH", binary, offset) != (*native, len(bits)):
                raise ValueError(f"strike {i}: header mismatch")
            offset += 5
            for code, record in zip(CODES, records):
                if struct.unpack_from("<HHbbBB", binary, offset) != tuple(map(int, record.split(","))):
                    raise ValueError(f"strike {i}: U+{code:04X} metrics mismatch")
                offset += 8
            if binary[offset:offset + len(bits)] != bits:
                raise ValueError(f"strike {i}: bitmap mismatch")
            offset += len(bits)
        if offset != len(binary):
            raise ValueError(f"{family}: unexpected trailing data")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fonts", type=Path, help="X11 directory containing 75dpi and 100dpi")
    parser.add_argument("--check", action="store_true", help="compare instead of replacing files")
    parser.add_argument("--reference", type=Path, help="also verify against a pinned atlas.h")
    args = parser.parse_args()
    files = generate(args.fonts)
    if args.reference:
        check_reference(args.reference, files)
    for path, data in files.items():
        if args.check:
            if path.read_bytes() != data:
                raise SystemExit(f"{path} differs")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        print(digest(data), path.relative_to(ROOT))


if __name__ == "__main__":
    main()
