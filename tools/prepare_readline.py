#!/usr/bin/env python3
"""Validate and portability-trim the READLINE extraction.

The shipped unit has three members and a small closure: `FileClass` and
`FileStraw` from `wwfile.h` / `XSTRAW.H`, plus `Straw` from `STRAW.H`. Two
mechanical changes are needed before it builds off MSVC:

* the umbrella `function.h` include is dropped -- nothing in the unit names it,
  and it drags the whole game object model in;
* `Read_Line(FileClass &)` binds a `FileStraw(file)` temporary to the stream
  overload's non-constant reference. MSVC accepts that; clang does not. A named
  local is the same object for the same lifetime.

`XSTRAW.H` is trimmed to its `FileStraw` half: `BufferStraw` and its `buff.h`
closure are not reachable from READLINE.CPP.

Idempotent: a checked-in extraction that is already fixed is left as-is.

Usage: prepare_readline.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "readline"
ROOT = Path(__file__).resolve().parent.parent

FUNCTION_H = '#include "function.h"\n'
TEMPORARY = "\treturn(Read_Line(FileStraw(file), buffer, len, eof));\n"
NAMED_LOCAL = "\tFileStraw straw(file);\n\treturn(Read_Line(straw, buffer, len, eof));\n"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


HOIST_ONLY_PAIRS = [
    ('FileStraw', 'Straw'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "xstraw.h": (root / "xstraw.h").read_text(),
        "straw.h": (root / "straw.h").read_text(),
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
    for name in ("readline.cpp", "readline.h", "straw.h", "xstraw.h",
                 "xstraw.cpp", "straw.cpp", "wwfile.h"):
        if not (root / name).is_file():
            print("prepare_readline: %s is missing" % (root / name),
                  file=sys.stderr)
            return 1

    source_path = root / "readline.cpp"
    source = source_path.read_text()
    source = source.replace(FUNCTION_H, "")
    if TEMPORARY in source:
        source = source.replace(TEMPORARY, NAMED_LOCAL)
    source_path.write_text(source)

    header = (root / "readline.h").read_text()
    xstraw = (root / "xstraw.h").read_text()
    xstraw_cpp = (root / "xstraw.cpp").read_text()

    body = strip_comments(source)
    hbody = strip_comments(header)
    xbody = strip_comments(xstraw)
    ximpl = strip_comments(xstraw_cpp)

    for member in ("strtrimcpp", "Read_Line"):
        if member not in body:
            print("prepare_readline: source member missing: " + member,
                  file=sys.stderr)
            return 1
    if body.count("int Read_Line(") != 2:
        print("prepare_readline: expected both Read_Line overloads",
              file=sys.stderr)
        return 1
    if "FileStraw straw(file);" not in body:
        print("prepare_readline: the file adaptor is not a named local",
              file=sys.stderr)
        return 1
    if "FileStraw(file)" in body:
        print("prepare_readline: the temporary-to-reference spelling survived",
              file=sys.stderr)
        return 1
    for bad in ("function.h", "FUNCTION.H", "windows.h", "__asm"):
        if bad in body or bad in hbody or bad in xbody:
            print("prepare_readline: non-portable spelling survived: " + bad,
                  file=sys.stderr)
            return 1

    if "int Read_Line(Straw & file" not in hbody:
        print("prepare_readline: the stream declaration is missing",
              file=sys.stderr)
        return 1
    if "int Read_Line(FileClass & file" not in hbody:
        print("prepare_readline: the file declaration is missing",
              file=sys.stderr)
        return 1
    if "class FileStraw" not in xbody or "int Get(void * source, int slen)" not in xbody:
        print("prepare_readline: FileStraw declaration is incomplete",
              file=sys.stderr)
        return 1
    for bad in ("BufferStraw", "buff.h"):
        if bad in xbody:
            print("prepare_readline: XSTRAW.H grew beyond FileStraw: " + bad,
                  file=sys.stderr)
            return 1
    if "int FileStraw::Get(" not in ximpl or "FileStraw::~FileStraw" not in ximpl:
        print("prepare_readline: FileStraw implementation is incomplete",
              file=sys.stderr)
        return 1

    # The closure must compile as a translation unit pair before translation.
    for name in ("readline.cpp", "xstraw.cpp"):
        out = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(ROOT / "cpp" / "win32shim"),
             "-c", str(root / name), "-o", "/tmp/cnc_readline_prepare.o"],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = out.stderr.count("error:")
        if errors:
            print(out.stderr, file=sys.stderr)
            print("prepare_readline: %s has %d errors" % (name, errors),
                  file=sys.stderr)
            return 1

    write_hierarchy(root)
    print("prepare_readline: closure is exactly "
          "{strtrimcpp, Read_Line(Straw&), Read_Line(FileClass&)} via FileStraw; "
          "both translation units compile with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
