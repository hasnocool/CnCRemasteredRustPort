#!/usr/bin/env python3
"""Normalise the `xstraw`/`xpipe` extraction for cpp2rust.

``REDALERT/XSTRAW.CPP`` and ``REDALERT/XPIPE.CPP`` are four classes: a
``BufferStraw``/``BufferPipe`` over an in-memory ``Buffer``, and a
``FileStraw``/``FilePipe`` over a ``FileClass``. The ``Buffer`` halves are
already inside every straw/pipe closure in this repository; the ``File`` halves
were dropped, because ``wwfile.h``'s ``FileClass`` is a pure abstract base whose
members have no bodies anywhere in the closure -- the original E0038 blocker.

``cnc_ramfile`` reopens them, and the measurement behind it is the reason this
pre-pass exists. ``RAMFileClass`` is a complete ``FileClass`` implementation with
no operating system in it, and the way it had to be spelled -- de-virtualised --
is the same way ``bfiostub.h`` spells ``RawFileClass``. Both turned on one
property: **a base member whose body is in the translation unit is emitted, and
one that is not leaves its call sites dangling.** So the class the module calls
through its ``FileClass *`` has to be in the closure, non-virtual, with POSIX
bodies. ``xstub.h`` is that.

What the pre-pass does:

1. routes ``wwfile.h`` at ``xstub.h`` in both headers, and drops
   ``FUNCTION.H`` from both sources (the DOS headers supplied the constants the
   stub spells);
2. pins Win32 ``long`` to 32 bits in the six signatures that use it.

The ``File`` variants are *restored*, not dropped: the shipped headers already
carry them, and the extraction this repository kept had them removed. Both
halves of the differential harness compile the same extraction, so what is
compared is the four classes' own logic, with the file layer shared.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
``wwfile.h`` include, no ``function.h`` include and no unpinned ``long``
survives, and that the ``File`` variants are present.

Usage: prepare_xstraw.py [DIR]
"""
import re
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "xstraw"

MODULES = ("xstraw", "xpipe")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_xstraw: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("xstraw.cpp", "xstraw.h", "xpipe.cpp", "xpipe.h", "xstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_xstraw: %s is missing" % (root / name))

    for stem in MODULES:
        cpp = root / ("%s.cpp" % stem)
        header = root / ("%s.h" % stem)

        text = cpp.read_text()
        # The shipped file spells the umbrella upper-case on a case-sensitive
        # filesystem, so both spellings go.
        # The shipped files spell their own headers upper-case on a
        # case-sensitive filesystem, so both spellings are normalised.
        up = "%s.H" % stem.upper()
        low = "%s.h" % stem
        text = text.replace('#include\t"%s"' % up, '#include "%s"' % low)
        text = text.replace('#include\t"%s"' % low, '#include "%s"' % low)
        text = re.sub(r'#include\s*"function\.h"\s*\n', "", text, flags=re.I)
        text = re.sub(r"\bunsigned long\b", "uint32_t", text)
        text = re.sub(r"\blong\b", "int32_t", text)
        cpp.write_text(text)

        htext = header.read_text()
        htext = htext.replace('#include\t"wwfile.h"', '#include "xstub.h"', 1)
        htext = htext.replace('#include "wwfile.h"', '#include "xstub.h"', 1)
        if "#include <stdint.h>" not in htext:
            htext = htext.replace('#include "xstub.h"',
                                  '#include "xstub.h"\n#include <stdint.h>', 1)
        header.write_text(htext)

    # Nothing the translation cannot carry may survive. Comments excepted: the
    # shipped prose's `virtual` is not a keyword, and `long` in prose is not a
    # signature.
    for stem in MODULES:
        for name in ("%s.cpp" % stem, "%s.h" % stem):
            body = strip_comments((root / name).read_text())
            for bad in ("function.h", "wwfile.h"):
                if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                    raise SystemExit("prepare_xstraw: %s still includes %s" % (name, bad))
            if re.search(r"\blong\b", body):
                raise SystemExit(
                    "prepare_xstraw: %s still has an unpinned `long`" % name)

    # The `File` variants are the point of the unit, so they must be present.
    straw_h = strip_comments((root / "xstraw.h").read_text())
    xpipe_h = strip_comments((root / "xpipe.h").read_text())
    for marker in ("class BufferStraw : public Straw", "class FileStraw : public Straw"):
        if marker not in straw_h:
            raise SystemExit("prepare_xstraw: %r is missing from XSTRAW.H" % marker)
    for marker in ("class BufferPipe : public Pipe", "class FilePipe : public Pipe"):
        if marker not in xpipe_h:
            raise SystemExit("prepare_xstraw: %r is missing from XPIPE.H" % marker)
    print("prepare_xstraw: wwfile.h routed at the POSIX FileClass stub, "
          "FUNCTION.H dropped, `long` pinned to 32 bits, the File variants in place")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
