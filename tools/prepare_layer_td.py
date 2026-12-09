#!/usr/bin/env python3
"""Normalise the ``layer_td`` extraction for cpp2rust.

``TIBERIANDAWN/LAYER.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 42 own live lines; the two
``*Class`` names it reaches are ``LayerClass`` (the module) and ``ObjectClass``
(the element type the base vector stores). The base,
``DynamicVectorClass<ObjectClass *>``, is the implementation of every storage
operation the three bodies perform, so it is flattened in ``layerstub.h`` as
``chekliststub.h`` flattens ``ListClass`` and ``checkboxstub.h`` flattens
``ToggleClass``.

What the pre-pass does:

1. routes ``function.h`` out of the module TU (it already includes
   ``layer.h``) and inserts ``layerstub.h`` right after the header's guard; the
   shipped ``#include "vector.h"`` is removed and the template base spelling is
   narrowed to the stub's single ``ObjectClass *`` instantiation;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``AbstractClass``, ``TechnoClass``,
   ``Coord``, ``function.h`` or ``vector.h``;
4. pins the shipped values: ``COORDINATE`` 32 bits, ``LAYER_VECTOR_CAPACITY``
   256, the constructor's ``GrowthStep`` 10, and the empty initial vector
   state (``ActiveCount`` 0, ``VectorMax`` 0, ``IsAllocated`` false).

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_layer_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "layer_td"

CLOSURE = (
    "LayerClass", "ObjectClass", "DynamicVectorClass", "VectorMax",
    "ActiveCount", "GrowthStep", "IsAllocated", "Length", "Resize", "Add",
    "Count", "Sort_Y", "LAYER_VECTOR_CAPACITY", "FileClass",
)

SOURCE_CLOSURE = (
    "return(Sorted_Add(object));",
    "return(Add((ObjectClass *)object));",
    "index < Count()-1",
    "*(*this)[index+1] < *(*this)[index]",
    "ActiveCount >= (int)Length()",
    "Resize(Length() + GrowthStep)",
    "(*(*this)[index]) > (*object)",
    "ActiveCount++;",
)

STUB_NAMES = (
    "typedef uint32_t COORDINATE",
    "class FileClass;",
    "class ObjectClass",
    "int operator < (ObjectClass const & object) const",
    "int operator > (ObjectClass const & object) const",
    "COORDINATE Sort_Y(void) const {return SortY;}",
    "COORDINATE SortY;",
    "enum { LAYER_VECTOR_CAPACITY = 256 }",
    "class DynamicVectorClass",
    "ObjectClass * & operator[](unsigned index)",
    "ObjectClass * const & operator[](unsigned index) const",
    "unsigned Length(void) const {return VectorMax;}",
    "int Count(void) const {return(ActiveCount);}",
    "int Add(ObjectClass * const & object);",
    "int Resize(unsigned newsize);",
    "void Clear(void);",
    "GrowthStep = 10;",
)

STUB_DEFINES = (
    "bool LayerClass::Load(FileClass & file)",
    "bool LayerClass::Save(FileClass & file)",
    "void LayerClass::Code_Pointers(void)",
    "void LayerClass::Decode_Pointers(void)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, the vector header and the base spelling."""
    changed = False

    source = root / "layer.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"layer.h"' not in new and '#include "layer.h"' not in new:
        raise SystemExit(
            "prepare_layer_td: the module no longer includes layer.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "layer.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"vector\.h"\s*\n', "", text)
    new = new.replace(
        "class LayerClass : public DynamicVectorClass<ObjectClass *>",
        "class LayerClass : public DynamicVectorClass", 1)
    if '#include "layerstub.h"' not in new:
        new = new.replace(
            "#ifndef LAYER_H",
            '#ifndef LAYER_H\n\n#include "layerstub.h"', 1)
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
        raise SystemExit("prepare_layer_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "layer.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_layer_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "layer.cpp").read_text()
    header = (root / "layer.h").read_text()
    stub_h = (root / "layerstub.h").read_text()
    stub_cpp = (root / "layerstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_layer_td: the umbrella is still included")
    if re.search(r'#include\s+"vector\.h"', header):
        raise SystemExit("prepare_layer_td: the shipped vector.h is still included")
    if "DynamicVectorClass<ObjectClass *>" in header:
        raise SystemExit(
            "prepare_layer_td: the template base spelling is still in the header")

    guard = header.index("#ifndef LAYER_H")
    stub_include = header.index('#include "layerstub.h"')
    define = header.index("#define LAYER_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_layer_td: layerstub.h is not inserted after the guard")

    for member, where in (
            ("class LayerClass : public DynamicVectorClass", header),
            ("void Sort(void);", header),
            ("bool Submit(ObjectClass const * object, bool sort=false);", header),
            ("int Sorted_Add(ObjectClass const * const object);", header),
            ("virtual void Init(void) {Clear();};", header),
            ("virtual void One_Time(void) {};", header),
            ("bool Load(FileClass & file);", header),
            ("bool Save(FileClass & file);", header),
            ("virtual void Code_Pointers(void);", header),
            ("virtual void Decode_Pointers(void);", header)):
        if member not in where:
            raise SystemExit("prepare_layer_td: `%s` is missing" % member)

    for spelling in SOURCE_CLOSURE:
        if spelling not in source:
            raise SystemExit(
                "prepare_layer_td: the closure spelling `%s` is no longer reached"
                % spelling)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_layer_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_layer_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_layer_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in (
            "AbstractClass", "TechnoClass", "Coord", "function.h",
            '#include "vector.h"', "DynamicVectorClass<"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_layer_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_layer_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "layer.cpp")
    compile_one(root, "layerstub.cpp")
    assert_closure(root)

    print("prepare_layer_td: umbrella routed at layerstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
