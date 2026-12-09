#!/usr/bin/env python3
"""Normalise the ``layer`` extraction for cpp2rust.

``REDALERT/LAYER.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is 42 own live lines, and its three
live bodies are ``Submit``, ``Sort`` and ``Sorted_Add``. The two ``*Class``
names it reaches are ``LayerClass`` (the module) and ``ObjectClass`` (the
elements); the container between them is the shipped
``DynamicVectorClass<ObjectClass *>`` (``LAYER.H:43``), which
``layerstub.h`` supplies as one concrete class with the shipped field order
and the shipped bodies.

What the pre-pass does:

1. routes ``function.h`` away (``layer.cpp`` keeps only ``layer.h``) and
   removes the shipped ``#include "vector.h"``, which the stub replaces;
2. inserts ``#include "layerstub.h"`` right after ``LAYER_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the vtable TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no template left, no ``VectorClass``
   level, no ``function.h``/``vector.h``, no shipped asserts;
5. pins the shipped values: ``COORDINATE`` four bytes, the growth step 10,
   the default size 0, ``Sort_Y``'s ``return Coord``, both comparison
   operators, and the derived base as the concrete instantiation.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_layer.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "layer"

# The reachable surface, read off LAYER.CPP's three live bodies and VECTOR.H's
# admitted members.
CLOSURE = (
    "LayerClass", "ObjectClass", "DynamicVectorClass",
    "Submit", "Sorted_Add", "Sort",
    "ActiveCount", "Length", "IsAllocated", "VectorMax", "GrowthStep",
    "Resize", "Add",
)

STUB_NAMES = (
    "typedef uint32_t COORDINATE;",
    "class ObjectClass",
    "COORDINATE Coord;",
    "int operator < (ObjectClass const & object) const",
    "int operator > (ObjectClass const & object) const",
    "virtual COORDINATE Sort_Y(void) const",
    "class DynamicVectorClass",
    "DynamicVectorClass(unsigned size=0, ObjectClass * const * array=0);",
    "ObjectClass * & operator[](unsigned index)",
    "ObjectClass * const & operator[](unsigned index) const",
    "unsigned Length(void) const",
    "int Count(void) const",
    "int Set_Growth_Step(int step)",
    "int Growth_Step(void)",
    "virtual int Resize(unsigned newsize, ObjectClass * const * array=0);",
    "virtual void Clear(void);",
    "int Add(ObjectClass * const & object);",
    "ObjectClass * * Vector;",
    "unsigned VectorMax;",
    "unsigned IsAllocated:1;",
    "int ActiveCount;",
    "int GrowthStep;",
    "GrowthStep = 10;",
    "ActiveCount = 0;",
)

STUB_DEFINES = (
    "bool LayerClass::Load(Straw & file)",
    "bool LayerClass::Save(Pipe & file) const",
    "void LayerClass::Code_Pointers(void)",
    "void LayerClass::Decode_Pointers(void)",
)

# The two source-level spellings the live bodies use; the measurement's class
# set is ['LayerClass', 'ObjectClass'] and these are the members the closure
# names, not the stub's copies.
SOURCE_CLOSURE = (
    "LayerClass::Submit",
    "LayerClass::Sort",
    "LayerClass::Sorted_Add",
    "ActiveCount",
    "Length()",
    "IsAllocated",
    "VectorMax",
    "GrowthStep",
    "Resize(",
    "Add(",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "layer.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"layer.h"' not in new and '#include "layer.h"' not in new:
        raise SystemExit("prepare_layer: the module no longer includes layer.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "layer.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"vector\.h"\s*\n', "", text)
    if '#include "layerstub.h"' not in new:
        new = new.replace(
            "#ifndef LAYER_H",
            '#ifndef LAYER_H\n\n#include "layerstub.h"', 1)
    new = new.replace(
        "class LayerClass : public DynamicVectorClass<ObjectClass *>",
        "class LayerClass : public DynamicVectorClass")
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_layer: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "layer.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_layer: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "layer.cpp").read_text()
    header = (root / "layer.h").read_text()
    stub_h = (root / "layerstub.h").read_text()
    stub_cpp = (root / "layerstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_layer: the umbrella is still included")
    if re.search(r'#include\s+"vector\.h"', header):
        raise SystemExit("prepare_layer: the shipped vector.h is still included")
    if "DynamicVectorClass<ObjectClass *>" in header:
        raise SystemExit("prepare_layer: the base is still the unflattened template")

    guard = header.index("#ifndef LAYER_H")
    stub_include = header.index('#include "layerstub.h"')
    define = header.index("#define LAYER_H")
    if not (guard < stub_include < define):
        raise SystemExit("prepare_layer: layerstub.h is not inserted after the guard")

    for member, where in (
            ("class LayerClass : public DynamicVectorClass", header),
            ("void Sort(void);", header),
            ("bool Submit(ObjectClass const * object, bool sort=false);", header),
            ("int Sorted_Add(ObjectClass const * const object);", header),
            ("virtual void Init(void) {Clear();};", header),
            ("virtual void One_Time(void) {};", header),
            ("bool Load(Straw & file);", header),
            ("bool Save(Pipe & file) const;", header),
            ("virtual void Code_Pointers(void);", header),
            ("virtual void Decode_Pointers(void);", header)):
        if member not in where:
            raise SystemExit("prepare_layer: `%s` is missing" % member)

    for spelling in SOURCE_CLOSURE:
        if spelling not in source:
            raise SystemExit(
                "prepare_layer: the closure spelling `%s` is no longer reached"
                % spelling)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_layer: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_layer: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit("prepare_layer: the vtable TU is missing `%s`" % name)

    # The pinned shipped values.
    if "typedef uint32_t COORDINATE;" not in stub_h:
        raise SystemExit("prepare_layer: COORDINATE is not the four-byte width")
    if "GrowthStep = 10;" not in stub_h:
        raise SystemExit("prepare_layer: the growth step is not 10")
    if "DynamicVectorClass(unsigned size=0, ObjectClass * const * array=0);" not in stub_h:
        raise SystemExit("prepare_layer: the default vector size is not 0")
    if "virtual COORDINATE Sort_Y(void) const {return Coord;};" not in stub_h:
        raise SystemExit("prepare_layer: Sort_Y is not the shipped `return Coord`")

    stub_code = strip_comments(stub_h)
    for forbidden in (
            "template<", "class VectorClass", "function.h", "vector.h",
            "assert(", "IsActive", "class TechnoClass", "class HouseClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_layer: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_layer: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "layer.cpp")
    compile_one(root, "layerstub.cpp")
    assert_closure(root)

    print("prepare_layer: umbrella routed at layerstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
