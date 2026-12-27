# Bitmap page fonts

The proportional glyphs come from X.Org's Adobe/DEC Helvetica and Times
bitmaps, `font-adobe-75dpi` and `font-adobe-100dpi`. [NOTICE](NOTICE)
contains the permission and copyright notices from both packages and the
PCF files. These are lossless subsets. No outlines, synthetic slants,
Liberation fonts, consumer code or consumer data are used as inputs.

## Reproduce

Use Python 3 and pcf2bdf on the build host. The target needs neither.
Debian trixie packages and SHA-256 of each .deb used for this import:

| Package | Version | SHA-256 |
| --- | --- | --- |
| xfonts-75dpi | 1:1.0.5 | `5f2ba56e3c57e494fab35c4907c4be6026aa6d0e94eecbd37f957c8a6b8746ed` |
| xfonts-100dpi | 1:1.0.5 | `fcb97826afdd312bba1a4d13870be239767065880d523cddd91b882d2a1332ba` |
| pcf2bdf (amd64) | 1.07-1 | `ed4007c38ce6092580bf7c156f0fdcf91bec985f1fb9e46064aff0caf3fcae39` |

From the crate root with the packages installed, run:

```sh
python3 tools/gen-page.py /usr/share/fonts/X11 --check
```

Omit `--check` to regenerate. [manifest.txt](manifest.txt) lists every
selected source relative to the X11 directory with the compressed file's
SHA-256, native size, metrics, bitmap length and missing characters.
The nearest size wins, preferring 75 dpi and then the smaller strike on
a tie. The 16 and 32 px requests select 17 and 34 px. This follows the
selection in Weststar's `bitmap-import.py` at
`9b5688b8de4281dfb9f24bbefc74c183d7f90bc3`.

For an independent comparison, add `--reference ../lodestone/core/atlas.h`
with Lodestone checked out at `4a727b0d4b5a11e71cad6b9448a7d864aafb018a`
(`atlas.h` SHA-256 `778ea13184838bd725c3ce76798497c4450cef1d292ac2ca9b9e9b2fb19522f0`).
This verifies the code point ordering, all 72 headers, all 15,768 glyph
records and every bitmap byte against the reference.

## Format

Each family file holds the nine strikes in ascending order for each of
regular, oblique or italic, bold, and bold oblique or italic. All multibyte
integers are little endian. A strike starts with three bytes (pixel size,
ascent and descent) and a 16-bit bitmap byte count. Then come 219 records:
two 16-bit values (offset into the strike's bitmap, advance in 1/64 px),
two signed bytes (left and top relative to the baseline, positive down)
and two bytes (width and height). Bitmap rows follow all records, MSB
first with each row rounded up to a byte.

The first 191 slots are U+0020–007E and U+00A0–00FF. The final 28 are
listed in `tools/gen-page.py`. None of the 72 strikes supplies U+FFFD,
so the replacement image uses `?`. Where prime or double prime is absent
the stored record uses that same fallback.

## Fixed cells

The mono provider uses the existing 16 px regular and bold tables.
Both arrays in the pinned consumer were compared as 191 × 16 bytes
against the corresponding `src/font/terminus/` files. There is no second
copy. See [the subset notice](../../third_party/terminus-font/NOTICE.md).
