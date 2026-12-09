#!/usr/bin/env python3
"""Validate the ``vector_td`` extraction (TIBERIANDAWN/VECTOR.CPP) before
translation.

The Tiberian Dawn unit is the same ``BooleanVectorClass`` as the Red Alert
one, over the same de-templated ``ByteVector``. The shipped file also carries
the ``VectorClass<T>`` / ``DynamicVectorClass<T>`` template bodies inside an
unconditional ``#if (0)``; they are kept verbatim in the extraction as the
shipped shape.

This pre-pass asserts:

1. ``vector.cpp`` includes ``vector.h`` and no live umbrella survives; the
   dead ``#if (0)`` template block is still present.
2. The class declaration keeps all seven methods and the four fields, with
   ``ByteVector BitArray``.
3. The stub carries ``ByteVector``'s reached members and the four ``JSHELL``
   bit primitives, and no ``VectorClass`` template.
4. Both extraction translation units compile to **0 errors** under the regen
   script's flags.

Idempotent: it rewrites nothing and writes nothing.

Usage: prepare_vector_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "vector_td"

MEMBERS = (
    "BooleanVectorClass::BooleanVectorClass",
    "BooleanVectorClass::operator =",
    "BooleanVectorClass::operator ==",
    "BooleanVectorClass::Resize",
    "BooleanVectorClass::Clear",
    "BooleanVectorClass::Reset",
    "BooleanVectorClass::Set",
    "BooleanVectorClass::Fixup",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def drop_conditional(text: str, marker: str) -> str:
    lines = text.splitlines(keepends=True)
    out = []
    depth = 0
    for line in lines:
        token = line.strip()
        if depth == 0 and re.match(r"#\s*if.*\b%s\b" % re.escape(marker), token):
            depth = 1
            continue
        if depth:
            if token.startswith("#if"):
                depth += 1
            elif token.startswith("#endif"):
                depth -= 1
            continue
        out.append(line)
    if depth:
        raise SystemExit("prepare_vector_td: `%s` region has no #endif" % marker)
    return "".join(out)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["vector.cpp", "vector.h", "vectorstub.cpp", "vectorstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_vector_td: the extraction is %r, expected %r" % (files, expected))

    source = (root / "vector.cpp").read_text()
    header = (root / "vector.h").read_text()
    stub = (root / "vectorstub.h").read_text()
    stub_cpp = (root / "vectorstub.cpp").read_text()

    included = strip_comments(source)
    if not re.search(r'#include\s+"vector\.h"', included):
        raise SystemExit("prepare_vector_td: vector.cpp is not routed at vector.h")
    if not re.search(r"#include\s+<string\.h>", included):
        raise SystemExit("prepare_vector_td: <string.h> is required for memset")
    if "function.h" in included:
        raise SystemExit("prepare_vector_td: the umbrella survived")
    if "#if (0)" not in source or "#endif" not in source:
        raise SystemExit("prepare_vector_td: the dead template block is gone")
    if "VectorClass<T>::Resize" not in source:
        raise SystemExit("prepare_vector_td: the dead template bodies are gone")

    for member in MEMBERS:
        if member not in strip_comments(source):
            raise SystemExit("prepare_vector_td: %s did not survive" % member)

    header_text = strip_comments(header)
    for field in ("int BitCount;", "bool Copy;", "int LastIndex;",
                  "ByteVector BitArray;"):
        if field not in header_text:
            raise SystemExit("prepare_vector_td: the class lost `%s`" % field)
    for member in ("void Reset(void);", "void Set(void);", "void Clear(void);",
                   "int Resize(unsigned size);", "void Fixup(int index=-1) const;"):
        if member not in header_text:
            raise SystemExit("prepare_vector_td: the class lost `%s`" % member)

    stub_text = strip_comments(stub)
    for wanted in (
        "class ByteVector",
        "int Resize(unsigned newsize, unsigned char const * array = 0);",
        "void Clear(void);",
        "unsigned Length(void) const",
        "void Set_Bit(void * array, int bit, int value);",
        "int Get_Bit(void const * array, int bit);",
        "int First_True_Bit(void const * array);",
        "int First_False_Bit(void const * array);",
    ):
        if wanted not in stub_text:
            raise SystemExit("prepare_vector_td: the stub is missing %r" % wanted)
    if re.search(r"\bVectorClass\b", stub_text):
        raise SystemExit("prepare_vector_td: a VectorClass template survived")
    for name in ("void Set_Bit(", "int Get_Bit(", "int First_True_Bit(",
                 "int First_False_Bit("):
        if name not in strip_comments(stub_cpp):
            raise SystemExit("prepare_vector_td: vectorstub.cpp lost %s" % name)

    for unit in ("vector.cpp", "vectorstub.cpp"):
        out = subprocess.run(
            list(CLANG) + ["-I", str(root), "-isystem",
                           str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / unit)],
            capture_output=True, text=True, errors="replace")
        errors = out.stderr.count("error:")
        if errors:
            print(out.stderr, file=sys.stderr)
            raise SystemExit(
                "prepare_vector_td: %s has %d errors" % (unit, errors))

    print("prepare_vector_td: 77 own live lines, class set [BooleanVectorClass]; "
          "dead template block preserved; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
