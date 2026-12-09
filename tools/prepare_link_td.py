#!/usr/bin/env python3
"""Normalise the Tiberian Dawn ``link`` extraction for cpp2rust.

``TIBERIANDAWN/LINK.CPP`` is the same doubly linked list the Red Alert twin
(``cnc_link``) carries, but the TD copy is a different cut of the file: every
member is ``virtual`` and the header spells a ``virtual`` destructor, the copy
constructor and the assignment operator take ``LinkClass &`` (non-const) and
the assignment has **no** self-assignment check -- ``Remove(); Add(link);
return(link);`` (``LINK.CPP:160-166``) -- and ``Head_Of_List`` /
``Tail_Of_List`` are ``const`` overloads with inline non-const delegating
twins in the header (``LINK.H:56-66``). There is no ``NoInitClass``
constructor on the TD side.

The unit includes ``function.h``, the umbrella, and measured, the umbrella
contributes **one** name to the live code: ``NULL`` (assigned in
``Add_Head``/``Add_Tail``, ``LINK.CPP:334,367``). ``linkstub_td.h`` spells it,
and the umbrella include is routed away -- no assembly, no macros of its own,
no base class beyond the one it declares.

The script is idempotent. It asserts TD provenance (the virtual header, the
non-const signatures, the absent self-assignment check, the safety-check
scan loops), that no ``function.h`` include survives, that the stub carries
``NULL``, that all thirteen of the unit's functions are still present, and
that the extraction compiles as C++.

Usage: prepare_link_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "link_td"

# The thirteen functions the shipped source defines, spelled as the shipped
# file spells them (prefix match; some shipped lines carry a trailing space).
MEMBERS = (
    "LinkClass::LinkClass(void)",
    "LinkClass::LinkClass(LinkClass & link)",
    "LinkClass::~LinkClass(void)",
    "void LinkClass::Zap(void)",
    "LinkClass & LinkClass::operator=(LinkClass & link)",
    "LinkClass * LinkClass::Get_Next(void) const",
    "LinkClass * LinkClass::Get_Prev(void) const",
    "LinkClass const & LinkClass::Head_Of_List(void) const",
    "LinkClass const & LinkClass::Tail_Of_List(void) const",
    "LinkClass & LinkClass::Add(LinkClass & list)",
    "LinkClass & LinkClass::Add_Head(LinkClass & list)",
    "LinkClass & LinkClass::Add_Tail(LinkClass & list)",
    "LinkClass * LinkClass::Remove(void)",
)

# The TD shapes that say this extraction is the Tiberian Dawn copy and not the
# Red Alert twin's: every member virtual, the virtual destructor, the
# non-const copy/assign signatures, the inline delegating scan overloads, and
# the assignment body without a self-assignment check.
HEADER_SHAPES = (
    "virtual ~LinkClass(void);",
    "virtual LinkClass const & Head_Of_List(void) const;",
    "virtual LinkClass & Head_Of_List(void)",
    "virtual LinkClass const & Tail_Of_List(void) const;",
    "virtual LinkClass & Tail_Of_List(void)",
    "LinkClass & operator=(LinkClass & link);",
    "LinkClass(LinkClass & link);",
    "LinkClass * Next;",
    "LinkClass * Prev;",
)

CPP_SHAPES = (
    # The default constructor's shipped body (`LINK.CPP:57-59`): `Zap()`.
    "LinkClass::LinkClass(void) \n{\n\tLinkClass::Zap();",
    # The copy constructor (`LINK.CPP:78-82`): `Zap()` then `Add(link)`.
    "LinkClass::LinkClass(LinkClass & link)\n{\n\tLinkClass::Zap();\n\tAdd(link);",
    # The assignment (`LINK.CPP:160-166`): no self-assignment check,
    # remove-then-add, and it returns *the source*, not `*this`.
    "LinkClass & LinkClass::operator=(LinkClass & link)\n{\n\tRemove();\n\tAdd(link);\n\treturn(link);",
    # The scan loops carry the shipped safety check (`LINK.CPP:212,232`).
    "if (link == this) break;",
)

# The one name the umbrella supplied.
STUB_NAMES = ("#define NULL 0",)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-w", "-I", str(root),
         "-c", str(root / "link.cpp"), "-o", "/tmp/link_td_probe.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
    return out.stderr.count("error:")


def route_umbrella(root: Path) -> None:
    """`function.h` routed away; the stub rides in through `link.h`."""
    cpp = root / "link.cpp"
    text = cpp.read_text()
    replacement = ("// cpp2rust pre-pass: `function.h`, the umbrella, contributed only\n"
                   "// `NULL` to this unit; `linkstub_td.h` spells it, via `link.h`.\n")
    if "#include \"function.h\"" in text:
        text = text.replace("#include \"function.h\"", replacement, 1)
        cpp.write_text(text)
    header = root / "link.h"
    text = header.read_text()
    if "#include \"linkstub_td.h\"" not in text:
        anchor = "#define LINK_H"
        if anchor not in text:
            raise SystemExit("prepare_link_td: link.h lost its include guard")
        text = text.replace(anchor, anchor + "\n\n#include \"linkstub_td.h\"", 1)
        header.write_text(text)


def main(argv):
    root = Path(argv[1]).resolve() if len(argv) > 1 else DEFAULT
    cpp = root / "link.cpp"
    header = root / "link.h"
    stub = root / "linkstub_td.h"

    if not (cpp.is_file() and header.is_file() and stub.is_file()):
        raise SystemExit("prepare_link_td: %s is missing the extraction" % root)

    htext = header.read_text()
    # TD provenance: the virtual header and the non-const signatures.
    for shape in HEADER_SHAPES:
        if shape not in htext:
            raise SystemExit(
                "prepare_link_td: link.h lost the TD shape %r" % shape)
    # ...and not the Red Alert twin's: no NoInitClass constructor, no const
    # copy/assign spellings.
    if "NoInitClass" in htext:
        raise SystemExit("prepare_link_td: link.h carries the RA NoInitClass ctor")
    if "operator=(LinkClass const & link)" in htext:
        raise SystemExit("prepare_link_td: link.h carries the RA const assign")

    route_umbrella(root)

    text = cpp.read_text()
    if re.search(r'#include\s+"function\.h"', text):
        raise SystemExit("prepare_link_td: link.cpp still includes function.h")
    if '#include "link.h"' not in text:
        raise SystemExit("prepare_link_td: link.cpp does not include link.h")

    stext = stub.read_text()
    for name in STUB_NAMES:
        if name not in stext:
            raise SystemExit("prepare_link_td: linkstub_td.h is missing %r" % name)

    for member in MEMBERS:
        if member not in text:
            raise SystemExit("prepare_link_td: link.cpp lost %r" % member)
    for shape in CPP_SHAPES:
        if shape not in text:
            raise SystemExit("prepare_link_td: link.cpp lost the TD shape %r" % shape)

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_link_td: %d compile error(s)" % errors)

    print("prepare_link_td: %s prepared (%d members, umbrella routed, TD "
          "virtual/non-const shapes asserted)" % (root, len(MEMBERS)))


if __name__ == "__main__":
    main(sys.argv)
