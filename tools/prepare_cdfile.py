#!/usr/bin/env python3
"""Normalise the ``cdfile`` extraction for cpp2rust.

``REDALERT/CDFILE.CPP`` is ``CDFileClass``: a ``BufferIOFileClass`` that, for a
read request, searches a list of directories for the name before falling back to
the base's plain open. Measured with ``tools/measure_units.py --defines
shipped``: the unit is **158 own live lines** and its class set is
``['BufferIOFileClass', 'CDFileClass']`` -- the base and the module's own class.
The live lines reach:

* the base's five members (``Set_Name``, ``Is_Available``, ``File_Name``,
  ``Open(int)``, ``Close``) and its ``Error`` hook, spelled in
  ``cdfilestub.h`` over stdio -- see that header for why they are non-virtual;
* ``Get_CD_Index``, the one external call, from the ``?:`` search-path
  substitution. The shipped ``extern`` declaration is dropped here and the stub
  carries an inline wrapper over the Rust stub ABI, because the CD probe is the
  differential harness's input;
* the C library's ``str*`` primitives, which need no closure entry.

What the pre-pass does, idempotently:

1. routes ``<dos.h>``/``"bfiofile.h"`` at ``cdfilestub.h`` in the header and
   de-virtualises the class;
2. drops the module's ``#ifndef WIN32`` include block (``wwstd.h``,
   ``playcd.h``), which the extraction cannot carry and whose symbols no live
   line reaches -- the extraction is compiled with the shipped ``WIN32``, which
   is what makes the measured 158 lines the live set;
3. drops the ``extern int Get_CD_Index`` declaration (the stub supplies it);
4. asserts the extraction compiles to **0 errors** under the harness's flags,
   that every live member survives, that the search-path machinery is intact,
   and that no umbrella/``dos.h`` include or ``virtual`` survived.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_cdfile.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "cdfile"

# The shipped definitions the unit owns (measured live set).
MEMBERS = (
    "CDFileClass::CDFileClass(char const *filename)",
    "CDFileClass::CDFileClass(void)",
    "int CDFileClass::Open(int rights)",
    "void CDFileClass::Refresh_Search_Drives (void)",
    "int CDFileClass::Set_Search_Drives(char * pathlist)",
    "void CDFileClass::Add_Search_Drive(char *path)",
    "void CDFileClass::Set_CD_Drive (int drive)",
    "void CDFileClass::Clear_Search_Drives(void)",
    "char const * CDFileClass::Set_Name(char const *filename)",
    "int CDFileClass::Open(char const *filename, int rights)",
    "const char *CDFileClass::Get_Search_Path(int index)",
)

# The three statics the search list is built on.
STATICS = (
    "CDFileClass::SearchDriveType * CDFileClass::First",
    "int  CDFileClass::CurrentCDDrive",
    "int  CDFileClass::LastCDDrive",
    "char CDFileClass::RawPath[512]",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the base header, drop the dead includes, de-virtualise."""
    changed = False

    source = root / "cdfile.cpp"
    text = source.read_text()
    new = text.replace('#include\t"cdfile.h"', '#include "cdfile.h"', 1)
    # The non-WIN32 branch reaches wwstd.h/playcd.h, which are not in the
    # closure and whose symbols no live line uses. The shipped build defines
    # WIN32, so the branch is not compiled at all -- remove it rather than
    # leave it behind an `#ifndef` the harness could satisfy by accident.
    new = re.sub(
        r"#ifndef WIN32\n#include\t<wwstd\.h>\n#include\t<playcd\.h>\n#endif\n",
        "", new)
    # The CD probe is the harness's input; `cdfilestub.h` supplies the wrapper.
    new = re.sub(
        r"extern int Get_CD_Index \(int cd_drive, int timeout\);\n", "", new)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "cdfile.h"
    text = header.read_text()
    new = text.replace('#include\t<dos.h>\n#include\t"bfiofile.h"',
                       '#include "cdfilestub.h"')
    if new == text:
        new = text.replace('#include <dos.h>\n#include "bfiofile.h"',
                           '#include "cdfilestub.h"')
    new = re.sub(r"\bvirtual\s+", "", new)
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_cdfile: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "cdfile.cpp").read_text()
    header = (root / "cdfile.h").read_text()
    stub = (root / "cdfilestub.h").read_text()

    for name in ("cdfile.cpp", "cdfile.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "bfiofile.h", "dos.h", "wwstd.h",
                    "playcd.h"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit("prepare_cdfile: %s still includes %s"
                                 % (name, bad))
        if "virtual" in body:
            raise SystemExit("prepare_cdfile: %s still has a `virtual`" % name)

    if "extern int Get_CD_Index" in strip_comments(source):
        raise SystemExit(
            "prepare_cdfile: the shipped Get_CD_Index declaration survived")

    for member in MEMBERS + STATICS:
        if member not in source:
            raise SystemExit("prepare_cdfile: `%s` is missing" % member)
    for member in ("class CDFileClass : public BufferIOFileClass",
                   "char const * Set_Name(char const *filename);",
                   "int Open(char const *filename, int rights=READ);",
                   "int Open(int rights=READ);",
                   "static int Set_Search_Drives(char * pathlist);",
                   "static const char *Get_Search_Path(int index);",
                   "unsigned IsDisabled:1;",
                   "static SearchDriveType * First;",
                   "static char RawPath[512];"):
        if member not in header:
            raise SystemExit("prepare_cdfile: `%s` is missing from the header"
                             % member)

    for member in ("class BufferIOFileClass",
                   "char const * Set_Name(char const *filename)",
                   "int Is_Available(int forced=false)",
                   "char const * File_Name(void) const",
                   "int Open(int rights=READ)",
                   "void Close(void)",
                   "int cnc_cdfile_get_cd_index(int cd_drive, int timeout);"):
        if member not in stub:
            raise SystemExit("prepare_cdfile: the stub is missing `%s`" % member)

    stub_body = strip_comments(stub)
    for forbidden in ("CDFileClass", "BufferIOFileClass::Set_Name",
                      "class RawFileClass"):
        if forbidden in stub_body:
            raise SystemExit("prepare_cdfile: the stub carries `%s`" % forbidden)
    if "virtual" in stub_body:
        raise SystemExit("prepare_cdfile: the stub has a `virtual`")


HOIST_ONLY_PAIRS = [
    ("CDFileClass", "BufferIOFileClass"),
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


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_cdfile: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("cdfile.cpp", "cdfile.h", "cdfilestub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_cdfile: %s is missing" % (root / name))

    changed = route(root)
    compile_one(root, "cdfile.cpp")
    assert_closure(root)
    write_hierarchy(root)

    print("prepare_cdfile: base routed at cdfilestub.h, class de-virtualised, "
          "0 errors, %d members%s"
          % (len(MEMBERS), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
