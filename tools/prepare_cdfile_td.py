#!/usr/bin/env python3
"""Normalise the ``cdfile_td`` extraction for cpp2rust.

``TIBERIANDAWN/CDFILE.CPP`` is ``CDFileClass``: the multiple-directory search
layer over ``RawFileClass``. Its own logic is the search-path list and the two
open paths; every raw read/write/seek goes through a qualified
``RawFileClass::`` call whose body lives in ``RAWFILE.CPP``.

The pre-pass routes ``function.h`` (and ``cdfile.h``'s ``rawfile.h``) at
``cdfilestub.h`` -- the POSIX spelling of the base, non-virtual and inline, so
cpp2rust emits the base members and keeps the qualified calls' spelling. The
same substitution `prepare_bfiofile.py` makes for ``BufferIOFileClass``.

What it does, idempotently:

1. routes ``function.h`` at ``cdfilestub.h`` and restores the ``cdfile.h``
   include the umbrella supplied;
2. drops ``cdfile.h``'s ``<dos.h>`` include, routes ``rawfile.h`` at the stub,
   de-virtualises the class and pins Win32 ``long`` to 32 bits;
3. asserts the extraction compiles with **0 errors** and every member
   survived.

Usage: prepare_cdfile_td.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "cdfile_td"

MEMBERS = (
    "CDFileClass::SearchDriveType",
    "CDFileClass::CDFileClass",
    "CDFileClass::Open",
    "CDFileClass::Refresh_Search_Drives",
    "CDFileClass::Set_Search_Drives",
    "CDFileClass::Set_CD_Drive",
    "CDFileClass::Add_Search_Drive",
    "CDFileClass::Clear_Search_Drives",
    "CDFileClass::Set_Name",
    "CDFileClass::Get_Search_Path",
    "Is_Disk_Inserted",
    "Get_CD_Drive",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root):
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "cdfile.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


HOIST_ONLY_PAIRS = [
    ("CDFileClass", "RawFileClass"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "cdfile.h": (root / "cdfile.h").read_text(),
        "cdfilestub.h": (root / "cdfilestub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_cdfile_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "cdfile.cpp"
    text = cpp.read_text()
    if '#include\t"function.h"' in text:
        text = text.replace('#include\t"function.h"',
                            '#include "cdfilestub.h"\n#include "cdfile.h"')
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"',
                            '#include "cdfilestub.h"\n#include "cdfile.h"')
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    cpp.write_text(text)

    header = root / "cdfile.h"
    htext = header.read_text()
    htext = htext.replace('#include\t<dos.h>', "")
    htext = htext.replace('#include\t"rawfile.h"', '#include "cdfilestub.h"')
    htext = re.sub(r"\bvirtual\s+", "", htext)
    htext = re.sub(r"\bunsigned long\b", "uint32_t", htext)
    htext = re.sub(r"\blong\b", "int32_t", htext)
    header.write_text(htext)

    for name in ("cdfile.cpp", "cdfile.h", "cdfilestub.h", "cdfilestub.cpp"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "rawfile.h", "dos.h"):
            if re.search(r'#include\s*[<"]%s[>"]' % re.escape(bad), body):
                raise SystemExit("prepare_cdfile_td: %s still includes %s"
                                 % (name, bad))
        if name in ("cdfile.cpp", "cdfile.h") and re.search(r"\blong\b", body):
            raise SystemExit("prepare_cdfile_td: %s still has an unpinned `long`"
                             % name)
    if re.search(r"\bvirtual\b", strip_comments(htext)):
        raise SystemExit("prepare_cdfile_td: cdfile.h still has a `virtual`")

    for member in MEMBERS:
        if member not in cpp.read_text():
            raise SystemExit("prepare_cdfile_td: %s did not survive" % member)

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_cdfile_td: the extraction still has %d "
                         "compile errors" % errors)
    write_hierarchy(root)
    print("prepare_cdfile_td: function.h and rawfile.h routed at the POSIX base "
          "stub, cdfile.h de-virtualised, `long` pinned to 32 bits")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
