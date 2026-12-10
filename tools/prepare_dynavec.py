#!/usr/bin/env python3
"""Prepare the `dynavec` (Red Alert) extraction for cpp2rust.

`REDALERT/DYNAVEC.CPP` is compiled out in the shipped build: `#if (0)` wraps
the whole file, and `tools/measure_units.py` reports 0 own live lines. The
extraction resurrects the body so the translation has something to
translate:

1. the `#if (0)` line and the trailing `#endif` are dropped;
2. the shipped includes (`function.h`, `vector.h`, the WINSOCK block,
   `<stdio.h>`) collapse to the single `#include "dynavec.h"` the
   extraction carries (`dynavec.h` includes `dynavecstub.h`);
3. **de-templating**: cpp2rust has no template support, so
   `DynamicVectorClass<T>` becomes the concrete `DynamicVectorClass` over
   `unsigned char` elements (the `vectorstub.h` precedent; `unsigned char`
   keeps `Delete(T const &)` / `Delete(int)` unambiguous, as `ID`'s `int`
   result then selects the index overload exactly). Every
   `template<class T>` line goes, `DynamicVectorClass<T>::` /
   `VectorClass<T>::` lose their `<T>`, `T const &` / `T const *` become
   `unsigned char const &` / `unsigned char const *`, and `sizeof(T)`
   becomes `sizeof(unsigned char)`;
4. asserts all seven shipped members are still present and no template
   spelling survives in the comment-stripped source;
5. compiles the extraction under the exact flags `regen_dynavec.sh` uses
   and requires 0 errors.

Deterministic and byte-stable from the pristine source.

Usage: prepare_dynavec.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "dynavec"
PRISTINE = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "DYNAVEC.CPP"

GUARD = "#if (0)\n"
INCLUDES = (
    '#include\t"function.h"\n'
    '#include "vector.h"\n'
    "#ifdef WINSOCK_IPX\n"
    '#include\t"WSProto.h"\n'
    '#include\t"WSPUDP.h"\n'
    "#endif\t//WINSOCK_IPX\n"
    '//#include\t<mem.h>\n'
    "#include\t<stdio.h>\n"
)
MEMBERS = (
    "DynamicVectorClass::DynamicVectorClass(unsigned size, unsigned char const * array)",
    "int DynamicVectorClass::Resize(unsigned newsize, unsigned char const * array)",
    "int DynamicVectorClass::ID(unsigned char const & object)",
    "int DynamicVectorClass::Add(unsigned char const & object)",
    "int DynamicVectorClass::Add_Head(unsigned char const & object)",
    "int DynamicVectorClass::Delete(unsigned char const & object)",
    "int DynamicVectorClass::Delete(int index)",
)


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def derive(text: str) -> str:
    if text.count(GUARD) != 1:
        raise SystemExit("prepare_dynavec: expected one #if (0) guard")
    text = text.replace(GUARD, "", 1)
    stripped = text.rstrip()
    if not stripped.endswith("#endif"):
        raise SystemExit("prepare_dynavec: file does not end with #endif")
    text = stripped[: -len("#endif")].rstrip() + "\n"
    if text.count(INCLUDES) != 1:
        raise SystemExit("prepare_dynavec: include block not found verbatim")
    text = text.replace(INCLUDES, '#include "dynavec.h"\n', 1)
    # De-template to the concrete int element.
    text = text.replace("template<class T>\n", "")
    text = text.replace("DynamicVectorClass<T>::", "DynamicVectorClass::")
    text = text.replace("VectorClass<T>::Resize(", "VectorClass::Resize(")
    text = text.replace("VectorClass<T>(size, array)", "VectorClass(size, array)")
    text = text.replace("(unsigned size, T const * array)",
                        "(unsigned size, unsigned char const * array)")
    text = text.replace("(unsigned newsize, T const * array)",
                        "(unsigned newsize, unsigned char const * array)")
    text = text.replace("(T const & object)", "(unsigned char const & object)")
    text = text.replace("sizeof(T)", "sizeof(unsigned char)")
    return text


def compile_check(root: Path):
    out = Path("/tmp/cnc_dynavec_prepare.o")
    cmd = [
        "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", str(root / "dynavec.cpp"), "-o", str(out),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_dynavec: compile check failed\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    text = derive(PRISTINE.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_dynavec: missing body {member!r}")
    code = strip_comments(text)
    for bad in ("template<", "<T>", "VectorClass<T>", "function.h", "vector.h"):
        if bad in code:
            raise SystemExit(f"prepare_dynavec: {bad!r} survived")
    dest = root / "dynavec.cpp"
    dest.write_text(text)
    compile_check(root)
    print(f"prepare_dynavec: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
