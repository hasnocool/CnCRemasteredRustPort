#!/usr/bin/env python3
"""Prepare the VERSION extraction for translation.

`REDALERT/VERSION.CPP` measures 0 own live lines and an empty class set
(`tools/measure_units.py REDALERT/VERSION.CPP`): the whole unit is inside
`#if (0)` (`VERSION.CPP:44-850`), so no `VersionClass` method is defined in
the shipped build. `REDALERT/VERSION.H` is not inside `#if (0)`; it declares
`VersionClass` and the version macros, but the dead definitions back none of
them. The live translation is an empty translation unit and the external
closure is empty. This script checks exactly that:

* the header is routed at `versionstub.h` (the K1 include point);
* the single `#if (0)` guard survives in `version.cpp`, keeping the dead
  `VersionClass` bodies visible instead of deleting them;
* the stub carries no closure member, because the measured closure is empty;
* the extraction compiles with 0 errors under the flags
  `compile_commands.json` uses.

Usage: prepare_version.py [extraction-dir]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "version"


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("version.cpp", "version.h", "versionstub.h"):
        if not (root / name).is_file():
            raise SystemExit("prepare_version: %s is missing" % (root / name))

    source = strip_comments((root / "version.cpp").read_text())
    header = strip_comments((root / "version.h").read_text())
    stub = strip_comments((root / "versionstub.h").read_text())

    if not re.search(r'#\s*include\s*"versionstub\.h"', header):
        raise SystemExit("prepare_version: version.h does not include versionstub.h")

    # The measured fact: one `#if (0)` guard wraps the whole unit in the
    # .cpp. Keep it visible; do not delete the dead bodies during extraction.
    if source.count("#if (0)") != 1:
        raise SystemExit("prepare_version: expected the single #if (0) guard in version.cpp")
    if "VersionClass" not in source or "VersionClass" not in header:
        raise SystemExit("prepare_version: dead member lost: VersionClass")
    if "Version_Protocol" not in source:
        raise SystemExit("prepare_version: dead member lost: Version_Protocol")

    # The stub's only job is the K1 include point: an empty closure must not
    # grow, or the extraction would be carrying a symbol the unit never calls.
    stripped = re.sub(r"^#.*$", "", stub, flags=re.M)
    if stripped.strip():
        raise SystemExit("prepare_version: the stub grew beyond the empty closure")

    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / "version.cpp"),
         "-o", "/tmp/cnc_version_prepare.o"],
        capture_output=True, text=True, errors="replace", timeout=180)
    errors = out.stderr.count("error:")
    if errors:
        print(out.stderr, file=sys.stderr)
        raise SystemExit("prepare_version: %d errors remain" % errors)
    print("prepare_version: whole unit inside #if (0); empty closure; "
          "version.cpp compiles with 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
