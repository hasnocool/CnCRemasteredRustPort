#!/usr/bin/env python3
"""Normalise the ``mixfile_td`` extraction for cpp2rust.

``TIBERIANDAWN/MIXFILE.CPP`` is the Tiberian Dawn MIX archive reader. Measured
with ``tools/measure_units.py`` (umbrella stripped, ``clang++ -E
-DTRUE_FALSE_DEFINED``): **162 own live lines**, classes ``CCFileClass`` and
``MixFileClass``. The unit includes ``function.h`` (the umbrella over the whole
object model) and six DOS file headers, and it reaches:

* its own ``MixFileClass`` -- the module, untouched;
* ``CCFileClass`` -- a concrete file object one level above the four-level
  ``RawFileClass -> BufferIOFileClass -> CDFileClass -> CCFileClass`` chain.
  Only six members are used (``Set_Name``, ``File_Name``, ``Is_Available``,
  ``Open``, ``Read``, ``Seek``, ``Close``), so ``mixfilestub.h`` supplies them
  over POSIX and the module is compiled over that object -- the same
  substitution the Red Alert ``mixfile`` crate makes with its template
  parameter;
* ``LinkClass`` (the doubly linked list ``MixFileClass`` derives from) -- the
  header ``link.h`` and the shipped ``link.cpp`` are part of the extraction, so
  the list behaviour is translated rather than restated;
* the globals ``function.h`` supplied -- ``Force_CD_Available``,
  ``RequiredCD``, ``RunningAsDLL``, ``Prog_End``, plus ``Fatal``,
  ``Add_Long_To_Pointer``, ``Calculate_CRC``, ``strupr``, ``stricmp`` and
  ``_MAX_PATH``;
* Win32 ``long``: every MIX offset, size and CRC is a 32-bit value in the
  shipped target and 64 bits here. The pin is what keeps the **6-byte file
  header** and the **12-byte index entries** the widths the archives on disk
  use -- with an 8-byte header the size field is read out of the padding and
  the module reports a nonsense data size for every shipped archive. The
  ``FileHeader`` typedef is packed for the same reason.

What this pre-pass does (guarded, so a second run is a no-op):

1. routes ``function.h`` at ``mixfilestub.h`` in ``mixfile.cpp`` and
   ``link.cpp`` and drops the six DOS headers;
2. inserts the stub include after the ``#ifndef MIXFILE_H`` guard (K1);
3. replaces ``CCFileClass`` with the stub file object;
4. pins ``long`` to ``cnc_long`` (``int32_t``) in the module, its header and
   the list closure, and packs the 6-byte ``FileHeader``;
5. asserts the extraction compiles to **0 errors** under the exact flags the
   regen script's ``compile_commands.json`` carries;
6. asserts every closure member survives and the stub carries exactly that
   closure.

Usage: prepare_mixfile_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "mixfile_td"
ROOT = Path(__file__).resolve().parent.parent

STUB_INCLUDE = '#include "mixfilestub.h"'
UMBRELLA = '#include\t"function.h"'
DOS_HEADERS = ("direct.h", "fcntl.h", "io.h", "dos.h", "errno.h", "share.h")

# The symbols the dropped umbrella/DOS headers and the file layer supplied.
# Each must be declared by the stub, and each must still be reached.
SUPPLIED = {
    "FileStub": "the six CCFileClass members the module opens archives with",
    "RequiredCD": "FUNCTION.H global, passed to the CD check",
    "RunningAsDLL": "FUNCTION.H global, the exit branch",
    "Force_CD_Available": "FUNCTION.H CD check",
    "Prog_End": "FUNCTION.H exit path",
    "Fatal": "FUNCTION.H fatal report (macro in the stub)",
    "Add_Long_To_Pointer": "FUNCTION.H byte arithmetic",
    "Calculate_CRC": "MiscAsm.cpp's rotate-and-add hash, rewritten in mixfilestub.cpp",
    "strupr": "MSVC in-place upper-case",
    "stricmp": "MSVC case-insensitive compare",
    "_MAX_PATH": "the dropped DOS headers' path length",
    "cnc_long": "the Win32 long pin",
}

# The module's own members, which must survive the pre-pass.
MEMBERS = (
    "MixFileClass::Free_All",
    "MixFileClass::~MixFileClass",
    "MixFileClass::MixFileClass",
    "MixFileClass::Retrieve",
    "MixFileClass::Finder",
    "MixFileClass::Cache",
    "MixFileClass::Offset",
    "compfunc",
)

# The 6-byte on-disk header the parse depends on.
FILE_HEADER_ANCHOR = (
    "\t\ttypedef struct {\n"
    "\t\t\tshort\tcount;\n"
    "\t\t\tcnc_long\tsize;\n"
    "\t\t} FileHeader;"
)


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_ok(path: Path) -> tuple[bool, str]:
    """Compile one source with the exact flags the regen script uses."""
    args = [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I" + str(path.parent),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", str(path), "-o", "/dev/null",
    ]
    out = subprocess.run(args, capture_output=True, text=True, errors="replace")
    return out.returncode == 0, out.stdout + out.stderr


HOIST_ONLY_PAIRS = [
    ("MixFileClass", "LinkClass"),
]

def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        h.name: h.read_text(errors="replace")
        for h in sorted(root.glob("*.h"))
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main() -> int:
    directory = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not directory.is_dir():
        print("prepare_mixfile_td: %s is not a directory" % directory, file=sys.stderr)
        return 1
    for name in ("mixfile.cpp", "mixfile.h", "link.cpp", "link.h",
                 "mixfilestub.h", "mixfilestub.cpp"):
        if not (directory / name).exists():
            raise SystemExit("prepare_mixfile_td: %s is missing" % (directory / name))

    # --- the module -------------------------------------------------------
    cpp = directory / "mixfile.cpp"
    text = cpp.read_text()

    dropped = 0
    for name in ("function.h",) + DOS_HEADERS:
        pattern = re.compile(
            r"^#include\s*[<\"]\s*" + re.escape(name) + r"\s*[>\"]\s*\n", re.M)
        text, count = pattern.subn("", text)
        dropped += count
    if dropped == 0:
        if STUB_INCLUDE not in text:
            raise SystemExit("prepare_mixfile_td: neither the umbrella nor the stub include is present")
    elif dropped != 7:
        raise SystemExit(
            "prepare_mixfile_td: dropped %d umbrella/DOS includes, expected 7" % dropped)

    if STUB_INCLUDE not in text:
        # Put the stub where the umbrella was: before "mixfile.h", so the file
        # object and the globals are declared before the class uses them.
        anchor = '#include\t"mixfile.h"'
        if anchor not in text:
            anchor = '#include "mixfile.h"'
        if anchor not in text:
            raise SystemExit("prepare_mixfile_td: the mixfile.h include was not found")
        text = text.replace(anchor, STUB_INCLUDE + "\n" + anchor, 1)

    text = text.replace("CCFileClass", "FileStub")
    text = re.sub(r"\blong\b", "cnc_long", text)
    cpp.write_text(text)

    # --- the header -------------------------------------------------------
    header = directory / "mixfile.h"
    htext = header.read_text()
    htext, count = re.subn(r'^#include\s*<wwlib32\.h>\s*\n', "", htext, flags=re.M)
    if count not in (0, 1):
        raise SystemExit("prepare_mixfile_td: more than one wwlib32.h include in mixfile.h")
    if STUB_INCLUDE not in htext:
        guard = "#ifndef MIXFILE_H\n#define MIXFILE_H\n"
        if guard not in htext:
            raise SystemExit("prepare_mixfile_td: the MIXFILE_H guard was not found")
        htext = htext.replace(
            guard,
            guard + "\n// The closure the umbrella `function.h` and the file layer "
            "supplied.\n" + STUB_INCLUDE + "\n", 1)
    htext = re.sub(r"\blong\b", "cnc_long", htext)

    # Pack the 6-byte on-disk header. Idempotent: skip if the exact pinned
    # pair is already present; collapse any duplicated pairs left by earlier
    # runs (the anchor is a substring of the pinned form, so a naive
    # replace re-wraps it every run).
    pinned = "#pragma pack(push, 1)\n" + FILE_HEADER_ANCHOR + "\n#pragma pack(pop)"
    if pinned in htext:
        collapsed = re.sub(
            r"(?:#pragma pack\(push, 1\)\n)+(?=" + re.escape(FILE_HEADER_ANCHOR) + r")",
            "#pragma pack(push, 1)\n", htext)
        collapsed = re.sub(
            r"(?<=" + re.escape(FILE_HEADER_ANCHOR) + r")(?:\n#pragma pack\(pop\))+",
            "\n#pragma pack(pop)", collapsed)
        htext = collapsed
    elif FILE_HEADER_ANCHOR in htext:
        htext = htext.replace(FILE_HEADER_ANCHOR, pinned, 1)
    else:
        raise SystemExit(
            "prepare_mixfile_td: the FileHeader typedef (short count; cnc_long size;) "
            "was not found")
    header.write_text(htext)

    # --- the list closure -------------------------------------------------
    link_cpp = directory / "link.cpp"
    ltext = link_cpp.read_text()
    if UMBRELLA in ltext:
        ltext = ltext.replace(UMBRELLA, STUB_INCLUDE, 1)
    elif '#include "function.h"' in ltext:
        ltext = ltext.replace('#include "function.h"', STUB_INCLUDE, 1)
    link_cpp.write_text(ltext)

    # --- assertions -------------------------------------------------------
    for name in ("mixfile.cpp", "mixfile.h", "link.cpp"):
        body = strip_comments((directory / name).read_text())
        for bad in ("function.h", "FUNCTION.H"):
            if ('#include "%s"' % bad) in body or ('#include\t"%s"' % bad) in body:
                raise SystemExit(
                    "prepare_mixfile_td: %s still includes %s" % (name, bad))
        if "CCFileClass" in body:
            raise SystemExit("prepare_mixfile_td: %s still spells CCFileClass" % name)

    # The 6-byte header and the 12-byte index are the layout the archives use;
    # assert the pin is in place, not just written once.
    htext = (directory / "mixfile.h").read_text()
    if "#pragma pack(push, 1)" not in htext or pinned not in htext:
        raise SystemExit("prepare_mixfile_td: the 6-byte FileHeader pin is missing")
    if not re.search(
            r"cnc_long\s+CRC;[^\n]*\n\s*cnc_long\s+Offset;[^\n]*\n\s*cnc_long\s+Size;",
            htext):
        raise SystemExit("prepare_mixfile_td: the SubBlock field order is no longer CRC, Offset, Size")

    # The module's members survive.
    source = (directory / "mixfile.cpp").read_text(errors="replace")
    for marker in MEMBERS:
        if marker not in source:
            raise SystemExit("prepare_mixfile_td: %r is missing from the source" % marker)

    # The stub carries exactly the closure: every supplied name is in the stub
    # (headers and the behaviour TU), and no name outside it is.
    stub = ((directory / "mixfilestub.h").read_text(errors="replace")
            + (directory / "mixfilestub.cpp").read_text(errors="replace"))
    for name in SUPPLIED:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_mixfile_td: the stub does not carry `%s` (%s)"
                % (name, SUPPLIED[name]))
    for name in ("CCFileClass", "CDFileClass", "RawFileClass", "BufferIOFileClass"):
        if re.search(r"\b%s\b" % name, strip_comments(stub)):
            raise SystemExit(
                "prepare_mixfile_td: the stub re-declares `%s`, which is "
                "outside the measured closure" % name)

    # Every source compiles to 0 errors under the regen flags.
    for name in ("mixfile.cpp", "link.cpp", "mixfilestub.cpp"):
        ok, output = compile_ok(directory / name)
        if not ok:
            raise SystemExit(
                "prepare_mixfile_td: %s does not compile under the regen flags:\n%s"
                % (name, output))

    write_hierarchy(directory)
    print("prepare_mixfile_td: function.h/DOS headers routed at the closure stub; "
          "CCFileClass supplied over POSIX; long pinned to int32; 6-byte "
          "FileHeader packed; the list closure (link.cpp) included")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
