#!/usr/bin/env python3
"""Normalise the ``ccfile`` extraction (Red Alert) for cpp2rust.

``REDALERT/CCFILE.CPP`` is ``CCFileClass``: a file object that knows about
mixfiles. Its 217 own live lines are the mixfile routing (a resident member is
copied from RAM, a member of an archive on disk is read through a bias into the
archive file, anything else falls through to the ordinary file), the
date/time recursion into a nested archive, and the backward-compatibility
``Open_File``/``Close_File``/... shims over a static array of ten objects.

The closure is:

* ``CDFileClass`` -- the base, collapsed to its raw layer in
  ``ccfilestub.h``: the POSIX spellings from ``RAWFILE.CPP``/``CDFILE.CPP``,
  non-virtual and inline so the module's qualified base calls land on a
  definition. The buffered layer is folded in because the module never
  observes it.
* ``Buffer`` -- ``BUFF.H:58``'s pointer/size/ownership holder; ``Close`` and
  ``Open`` placement-construct it, ``Read``/``Size``/``Is_Resident`` read
  ``Get_Size``/``Get_Buffer``, and the resident copy casts it to ``char *``.
  Its bodies are the shipped ones in ``ccfilestub.cpp``.
* ``MixFileClass`` (``MFCD``) -- ``Offset`` is a synthetic probe in
  ``ccfilestub.cpp``, driven by a filename convention, so every branch of the
  module is reachable; the real body parses the loaded archives, which are not
  in the closure.
* the ``function.h`` globals the error path reaches (``Force_CD_Available``,
  ``Prog_End``, ``Emergency_Exit``, ``RequiredCD``, ``RunningAsDLL``) and the
  ``Load_Alloc_Data(CCFileClass &)`` overload the compat shim calls.

What this pre-pass does, idempotently:

1. Routes ``function.h`` at ``ccfilestub.h`` and the header's four includes
   at the same stub.
2. Drops the ``template <> class MixFileClass<CDFileClass>;`` forward
   declaration: the stub's ``MixFileClass`` is not a template (the RA source
   parameterises it by the file object only to break the include cycle).
3. Pins Win32 ``long`` to 32 bits, in both files.
4. Asserts the extraction compiles with 0 errors under the exact flags
   ``compile_commands.json`` uses, and that every member survived.

Usage: prepare_ccfile.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "ccfile"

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
    "CCFileClass::Get_Date_Time",
    "CCFileClass::Set_Date_Time",
    "Open_File",
    "Close_File",
    "Read_File",
    "Write_File",
    "Find_File",
    "Load_Alloc_Data",
    "File_Size",
    "Seek_File",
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
        print("prepare_ccfile: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "ccfile.cpp"
    text = cpp.read_text()
    text = text.replace('#include\t"function.h"', '#include "ccfilestub.h"')
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    cpp.write_text(text)

    header = root / "ccfile.h"
    htext = header.read_text()
    htext = htext.replace('#include\t<limits.h>\n', "")
    for inc in ('#include\t"mixfile.h"', '#include\t"cdfile.h"',
                '#include\t"buff.h"'):
        htext = htext.replace(inc, "")
    guard = "#ifndef CCFILE_H\n#define CCFILE_H"
    if guard in htext and '#include "ccfilestub.h"' not in htext:
        htext = htext.replace(guard, guard + '\n\n#include "ccfilestub.h"', 1)
    htext = re.sub(r"template\s*<>\s*class\s+MixFileClass<CDFileClass>;\n", "", htext)
    htext = re.sub(r"\bunsigned long\b", "uint32_t", htext)
    htext = re.sub(r"\blong\b", "int32_t", htext)
    header.write_text(htext)

    # Nothing the translation cannot carry may survive.
    for name in ("ccfile.cpp", "ccfile.h", "ccfilestub.h", "ccfilestub.cpp"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "mixfile.h", "cdfile.h", "buff.h", "rawfile.h"):
            if re.search(r'#include\s+"%s"' % re.escape(bad), body):
                raise SystemExit("prepare_ccfile: %s still includes %s" % (name, bad))
        if name in ("ccfile.cpp", "ccfile.h") and re.search(r"\blong\b", body):
            raise SystemExit("prepare_ccfile: %s still has an unpinned `long`" % name)

    for member in MEMBERS:
        if member not in (root / "ccfile.cpp").read_text():
            raise SystemExit("prepare_ccfile: %s did not survive" % member)

    headers = (root / "ccfile.h").read_text()
    for marker in ("class CCFileClass : public CDFileClass",
                   "::Buffer Data;", "int32_t Position;",
                   "int32_t Read(", "int32_t Seek(", "int32_t Size(",
                   "int32_t Write("):
        if marker not in headers:
            raise SystemExit("prepare_ccfile: %r is missing from the header" % marker)

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_ccfile: the extraction still has %d compile errors"
                         % errors)
    print("prepare_ccfile: umbrella routed at the stub, `long` pinned, "
          "0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
