#!/usr/bin/env python3
"""Normalise the ``ccfile_td`` extraction for cpp2rust.

``TIBERIANDAWN/CCFILE.CPP`` is the Tiberian Dawn ``CCFileClass``: 207 own live
lines of mixfile routing, plus the ten-slot compatibility shim. It differs from
the Red Alert twin in its state -- `FromDisk`, `Pointer`, `Start`, `Position`,
`Length` instead of a `::Buffer` -- and in the disk-member read, which seeks the
archive file to `Start + Position` and reads forward.

The closure is:

* ``CDFileClass`` -- the base, collapsed to its raw layer in
  ``ccfilestub.h``: the POSIX spellings from ``RAWFILE.CPP``/``CDFILE.CPP``,
  non-virtual and inline so the module's qualified base calls land on a
  definition. The buffered layer is folded in because the module never
  observes it.
* ``MixFileClass`` -- ``Offset`` is the synthetic probe in ``ccfilestub.cpp``,
  driven by a filename convention, so every branch is reachable.
* the ``function.h`` globals the error path reaches, the ``VOID``/``LONG``/
  ``ULONG`` spellings, and ``MIN``/``Mem_Copy``/``Add_Long_To_Pointer``.
* ``Load_Alloc_Data(CCFileClass &)``, the one loader overload the shim calls.

The TD unit includes only ``function.h``; the shipped ``#include "ccfile.h"``
is commented out because the umbrella brought the class in. This pre-pass
routes the umbrella at the stub and restores the header include, then:

1. routes the header's three base includes at the same stub;
2. pins Win32 ``long`` to 32 bits in both files;
3. asserts the extraction compiles with 0 errors and every member survived.

Usage: prepare_ccfile_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ccfile_td"

MEMBERS = (
    "CCFileClass::CCFileClass",
    "CCFileClass::Error",
    "CCFileClass::Write",
    "CCFileClass::Read",
    "CCFileClass::Seek",
    "CCFileClass::Size",
    "CCFileClass::Is_Available",
    "CCFileClass::Is_Open",
    "CCFileClass::Close",
    "CCFileClass::Open",
    "Open_File",
    "Close_File",
    "Read_File",
    "Write_File",
    "Find_File",
    "Load_Alloc_Data",
    "File_Size",
    "Seek_File",
    "WWDOS_Shutdown",
    "Unfragment_File_Cache",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root):
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "ccfile.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_ccfile_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "ccfile.cpp"
    text = cpp.read_text()
    text = text.replace('#include\t"function.h"',
                        '#include "ccfilestub.h"\n#include "ccfile.h"')
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    cpp.write_text(text)

    header = root / "ccfile.h"
    htext = header.read_text()
    for inc in ('#include\t<wwlib32.h>', '#include\t<limits.h>',
                '#include\t"mixfile.h"', '#include\t"cdfile.h"'):
        htext = htext.replace(inc, "")
    guard = "#ifndef CCFILE_H\n#define CCFILE_H"
    if guard in htext and '#include "ccfilestub.h"' not in htext:
        htext = htext.replace(guard, guard + '\n\n#include "ccfilestub.h"', 1)
    htext = re.sub(r"\bunsigned long\b", "uint32_t", htext)
    htext = re.sub(r"\blong\b", "int32_t", htext)
    header.write_text(htext)

    for name in ("ccfile.cpp", "ccfile.h", "ccfilestub.h", "ccfilestub.cpp"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "mixfile.h", "cdfile.h", "wwlib32.h",
                    "rawfile.h"):
            if re.search(r'#include\s+"%s"' % re.escape(bad), body):
                raise SystemExit("prepare_ccfile_td: %s still includes %s"
                                 % (name, bad))
        if name in ("ccfile.cpp", "ccfile.h") and re.search(r"\blong\b", body):
            raise SystemExit("prepare_ccfile_td: %s still has an unpinned `long`"
                             % name)

    for member in MEMBERS:
        if member not in cpp.read_text():
            raise SystemExit("prepare_ccfile_td: %s did not survive" % member)

    headers = header.read_text()
    for marker in ("class CCFileClass : public CDFileClass",
                   "void * Pointer;", "int32_t Start;", "int32_t Position;",
                   "int32_t Length;", "int32_t Read(", "int32_t Seek(",
                   "int32_t Size(", "int32_t Write("):
        if marker not in headers:
            raise SystemExit("prepare_ccfile_td: %r is missing from the header"
                             % marker)

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_ccfile_td: the extraction still has %d compile "
                         "errors" % errors)
    print("prepare_ccfile_td: umbrella routed at the stub, `long` pinned, "
          "0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
