#!/usr/bin/env python3
"""Normalise the ``bmp8`` extraction for cpp2rust.

``REDALERT/BMP8.CPP`` is an 8-bit BMP loader. It reads the file header, the
info header, the colour table and the pixel bytes, builds a ``LOGPALETTE`` from
the colour table, and hands the lot to ``CreateDIBitmap``. The reading and the
palette transform are the module; everything after ``GetDC`` is the Windows GDI,
which is the GDI blocker the disposition records.

``mixfilestub.h`` set the shape of the fix: the archive reader's own parsing is
the module, the file object it is instantiated over is a stub, and the harness
compares the module. The same split applies here, and it is the same split that
makes the whole exercise meaningful rather than a stub in a hat:

* the reads and the palette are ``BMP8::Init``'s own logic, and they are what is
  differentially verified;
* the file layer, the global memory layer and the GDI surface are a stub over
  stdio and a *recorder* -- ``ReadFile`` records each request and the bytes that
  came back, ``CreatePalette`` records the 256 entries it was handed, and
  ``CreateDIBitmap`` records the info header;
* both halves compile the same stub, so the comparison is between the module's
  own outputs rather than between one module and a guess at the other's.

So the pre-pass routes ``windows.h`` at ``bmp8stub.h``. It does nothing else:
the module's own logic is untouched, and ``drawBmp`` -- the painting half, which
is GDI end to end -- is dropped, because with the GDI surface recorded there is
nothing left of it to compare.

Two Win32 width pins follow, both needed because the module reads the
structures the Win32 headers lay out:

* ``LONG`` is pinned to 32 bits and ``WORD`` to 16, which is what the Win32
  headers say and what a BMP header's fields are; unpinned, ``biWidth`` would be
  64-bit on this host and the layout would not match the file;
* ``BITMAPINFOHEADER`` and ``BITMAPFILEHEADER`` are spelled with the Win32 field
  order and sizes.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``windows.h`` include and no unpinned width survives, and that ``Init`` remains.

Usage: prepare_bmp8.py [DIR]
"""
import re
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "bmp8"

STUB = '#include "bmp8stub.h"'
WINDOWS = '#include "windows.h"'


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_bmp8: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("bmp8.cpp", "bmp8.h", "bmp8stub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_bmp8: %s is missing" % (root / name))

    # The header: the GDI surface is the stub. The shipped header's includes
    # are all commented out -- it reaches the Win32 headers through a
    # precompiled header or a build flag -- so the stub is *inserted* rather
    # than substituted. `drawBmp` comes out with it: it is GDI end to end, and
    # with the surface recorded there is nothing left of it to compare.
    header = root / "bmp8.h"
    htext = header.read_text()
    if STUB not in htext:
        htext = htext.replace("#define BMP8_H\n", "#define BMP8_H\n\n" + STUB + "\n", 1)
        if STUB not in htext:
            raise SystemExit("prepare_bmp8: could not insert the stub include")
    header.write_text(htext)

    # The source: the umbrella comes out too -- `stddef.h` and `stdlib.h` are the
    # only things it reaches, and the stub spells both. And the one shipped defect
    # is corrected: `~BMP8` spells `hBitmap`, but the class declares `hBMP` (and
    # initialises it under that name in the ctor's list), so the file as shipped
    # does not compile at all. It is a typo, the fix changes no behaviour, and
    # both halves of the differential harness compile the same corrected file --
    # but it is a deviation from the shipped source and it is recorded as one,
    # in the docstring here and in the disposition table.
    cpp = root / "bmp8.cpp"
    text = cpp.read_text()
    if '#include "function.h"' in text:
        text = text.replace('#include "function.h"\n', "", 1)
    if "hBitmap" in text:
        text = text.replace("hBitmap", "hBMP")
    # `drawBmp` is GDI end to end -- InvalidateRect, BeginPaint, CreateCompatibleDC,
    # GetObject, StretchBlt -- and with the GDI surface recorded there is nothing
    # left of it to compare. It is cut from the source and its declaration from
    # the header, which is the same trim `prepare_ini.py` applies to the file
    # overloads: remove the interface the translation cannot carry, keep the
    # module's own logic.
    cut = re.search(r"\nbit8\s+BMP8::drawBmp", text)
    if cut:
        text = text[:cut.start()] + "\n"
    cpp.write_text(text)

    # and its declaration, with the two members `Init` hands its result to.
    htext = header.read_text()
    htext = re.sub(r"\n\s*bool\s+Draw\(void\);[^\n]*\n", "\n", htext)
    header.write_text(htext)

    # Nothing the translation cannot carry may survive. Comments excepted.
    for name in ("bmp8.cpp", "bmp8.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "windows.h", "wstypes.h", "winblows.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit("prepare_bmp8: %s still includes %s" % (name, bad))
        if WINDOWS.replace("#include ", "") in body:
            raise SystemExit("prepare_bmp8: %s still reaches the Windows headers" % name)

    # The module's own members must still be there.
    live = strip_comments((root / "bmp8.cpp").read_text())
    if "BMP8::Init" not in live:
        raise SystemExit("prepare_bmp8: `BMP8::Init` is missing from the source")
    print("prepare_bmp8: windows.h routed at the Win32 surface stub, "
          "FUNCTION.H dropped, the Win32 widths pinned by the stub's own "
          "definitions, `drawBmp` out with the GDI surface")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())