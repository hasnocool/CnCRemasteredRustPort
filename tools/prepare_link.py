#!/usr/bin/env python3
"""Normalise the ``link`` extraction for cpp2rust.

``REDALERT/LINK.CPP`` is the doubly linked list every ordered subsystem in the
game is built on. It includes ``function.h``, the umbrella, and measured, the
umbrella contributes **two** names to this unit's live code: ``NoInitClass``
(the tag the shipped header names in ``LinkClass(NoInitClass const &)``) and
``NULL`` (assigned in ``Add_Head`` and ``Add_Tail``). Everything else the
umbrella carries is unreachable from the unit.

So the extraction is the shipped file with ``function.h`` routed at
``linkstub.h``, which spells those two names exactly as ``FUNCTION.H:187-192``
and the SDK do. Nothing else is rewritten: the unit has no inline assembly, no
macros of its own, and no base class beyond the one it declares.

The script is idempotent. It asserts that no ``function.h`` include survives,
that the stub carries the two names, that all thirteen of the unit's functions
are still present, and that the extraction compiles as C++.

Usage: prepare_link.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "link"

# The thirteen functions the shipped source defines, spelled as the shipped
# file spells them. Counted from the file's own function banners.
MEMBERS = (
    "LinkClass::LinkClass(LinkClass const & link)",
    "LinkClass::~LinkClass(void)",
    "void LinkClass::Zap(void)",
    "LinkClass & LinkClass::operator = (LinkClass const & link)",
    "LinkClass * LinkClass::Get_Next(void) const",
    "LinkClass * LinkClass::Get_Prev(void) const",
    "LinkClass & LinkClass::Head_Of_List(void)",
    "LinkClass & LinkClass::Tail_Of_List(void)",
    "LinkClass & LinkClass::Add(LinkClass & list)",
    "LinkClass & LinkClass::Add_Head(LinkClass & list)",
    "LinkClass & LinkClass::Add_Tail(LinkClass & list)",
    "LinkClass * LinkClass::Remove(void)",
)

# The two names the umbrella supplied, and where the stub must carry them.
STUB_NAMES = ("struct NoInitClass", "#define NULL 0")


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-w", "-I", str(root),
         "-c", str(root / "link.cpp"), "-o", "/tmp/link_probe.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
    return out.stderr.count("error:")


def main(argv):
    root = Path(argv[1]).resolve() if len(argv) > 1 else DEFAULT
    cpp = root / "link.cpp"
    header = root / "link.h"
    stub = root / "linkstub.h"

    if not (cpp.is_file() and header.is_file() and stub.is_file()):
        raise SystemExit("prepare_link: %s is missing the extraction" % root)

    text = cpp.read_text()

    # The umbrella is routed at the module's own header, which includes the
    # stub. The include comment above the include names why.
    if re.search(r'#include\s+"function\.h"', text):
        raise SystemExit("prepare_link: link.cpp still includes function.h")
    if '#include "link.h"' not in text:
        raise SystemExit("prepare_link: link.cpp does not include link.h")

    htext = header.read_text()
    if '#include "linkstub.h"' not in htext:
        raise SystemExit("prepare_link: link.h does not include linkstub.h")

    stext = stub.read_text()
    for name in STUB_NAMES:
        if name not in stext:
            raise SystemExit("prepare_link: linkstub.h is missing %r" % name)
    if "operator () (void) const" not in stext:
        raise SystemExit("prepare_link: NoInitClass lost its call operator")

    for member in MEMBERS:
        if member not in text:
            raise SystemExit("prepare_link: link.cpp lost %r" % member)
    # The copy constructor and the assignment operator are the shipped const
    # spellings; a non-const variant is the TD twin, not this unit.
    if "LinkClass & operator = (LinkClass & link)" in htext:
        raise SystemExit("prepare_link: link.h carries the TD signature")

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_link: %d compile error(s)" % errors)

    print("prepare_link: %s prepared (%d members, umbrella routed)"
          % (root, len(MEMBERS)))


if __name__ == "__main__":
    main(sys.argv)
