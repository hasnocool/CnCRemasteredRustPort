#!/usr/bin/env python3
"""Normalise the ``abstract_td`` extraction for cpp2rust.

``TIBERIANDAWN/ABSTRACT.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is **27 own live lines** -- two class
bodies, ``AbstractClass::Distance(TARGET)``, the ``AbstractTypeClass``
constructor, four one-line virtuals and ``AbstractClass::Delete_This``.

What the pre-pass does:

1. routes ``function.h`` at the module's own ``abstract.h``;
2. inserts ``abstractstub.h`` after the header guard, so the module header
   reaches the closure (``COORDINATE``, ``TARGET``, ``RTTIType``, the building
   types, the fixture lookups and the de-virtualised shutdown hook);
3. re-spells ``Delete_This``'s raw vtable read/restore over the pinned 32-bit
   ``uint32_t`` (the shipped ``unsigned long`` is four bytes on Win32 and eight
   here) and replaces the shipped ``delete this`` with the closure hook, because
   the object is not allocated with ``new`` and the game's arrays must survive
   the call;
4. compiles both translation units to 0 errors under the harness flags;
5. asserts the closure: ``function.h`` gone, every reached name present, the
   stub carrying exactly this closure and none of the Red Alert object model,
   and the shipped constants pinned (``RTTI_ABSTRACTTYPE`` 10, ``MOVE_OK`` 0,
   ``DIR_MAX`` 254, ``BSIZE_COUNT`` 9, the 32-bit ``COORDINATE`` and 16-bit
   ``CELL``/``TARGET``).

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_abstract_td.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy
from inline_virtuals import rewrite_inline_virtuals

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "abstract_td"

CLOSURE = (
    "AbstractClass", "AbstractTypeClass", "BuildingClass", "BuildingTypeClass",
    "RTTI_ABSTRACTTYPE", "As_Building", "As_Coord", "Distance",
    "CNC_Abstract_Destruct", "IsActive", "Width", "Height",
)

SOURCE_CLOSURE = (
    "AbstractClass::Distance", "AbstractTypeClass::AbstractTypeClass",
    "RTTI_ABSTRACTTYPE", "Get_Ownable", "Delete_This",
)

STUB_NAMES = (
    "typedef uint32_t COORDINATE;", "typedef int16_t CELL;",
    "typedef uint16_t TARGET;",
    "RTTI_ABSTRACTTYPE,", "MOVE_OK,", "DIR_MAX=254",
    "class BuildingTypeClass", "class BuildingClass",
    "class AbstractTypeClass",
    "BuildingClass * As_Building(TARGET target, bool check_active = true);",
    "COORDINATE As_Coord(TARGET target);",
    "void CNC_Abstract_Destruct(void * object);",
    "int Width(void) const;", "int Height(void) const;",
)

STUB_DEFINES = (
    "int BuildingTypeClass::Width(void) const",
    "int BuildingTypeClass::Height(void) const",
    "BuildingClass * As_Building(TARGET target, bool check_active)",
    "COORDINATE As_Coord(TARGET target)",
    "void CNC_Abstract_Destruct(void * object)",
    "void CNC_AbstractCpp_World_Reset(void)",
)

# The shipped constants this closure must not drift from, checked by compiling a
# probe that includes the same headers the module does.
PIN_PROBE = """
#include "abstract.h"
static_assert(RTTI_ABSTRACTTYPE == 10, "RTTI_ABSTRACTTYPE");
static_assert(MOVE_OK == 0, "MOVE_OK");
static_assert(DIR_MAX == 254, "DIR_MAX");
static_assert(BSIZE_COUNT == 9, "BSIZE_COUNT");
static_assert(sizeof(COORDINATE) == 4, "COORDINATE width");
static_assert(sizeof(CELL) == 2, "CELL width");
static_assert(sizeof(TARGET) == 2, "TARGET width");
int main(void) { return 0; }
"""


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "abstract.cpp"
    text = source.read_text()
    if '#include "abstract.h"' not in text:
        new = re.sub(
            r'#include\s+"function\.h"\s*\n', '#include "abstract.h"\n', text, count=1)
    else:
        new = text
    if '#include "abstract.h"' not in new:
        raise SystemExit(
            "prepare_abstract_td: the module no longer includes abstract.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "abstract.h"
    text = header.read_text()
    if '#include "abstractstub.h"' not in text:
        new = text.replace(
            "#define ABSTRACT_H",
            '#define ABSTRACT_H\n\n#include "abstractstub.h"', 1)
        header.write_text(new)
        changed = True

    # `Delete_This`'s shipped spelling; guarded so a second run is a no-op.
    text = source.read_text()
    new = text
    new = new.replace(
        "unsigned long *this_ptr = (unsigned long*) this;",
        "uint32_t *this_ptr = (uint32_t*) this;")
    new = new.replace(
        "unsigned long vtable_ptr = *this_ptr;",
        "uint32_t vtable_ptr = *this_ptr;")
    new = new.replace(
        "\tdelete this;\n", "\tCNC_Abstract_Destruct(this);\n")
    if new != text:
        source.write_text(new)
        changed = True

    return changed

def apply_inline_virtuals(root: Path) -> bool:
    """Move AbstractClass's inline virtual bodies into abstract.cpp."""
    header = root / "abstract.h"
    source = root / "abstract.cpp"
    header_text, tu_text = header.read_text(), source.read_text()
    new_header, new_tu, report = rewrite_inline_virtuals(header_text, tu_text)
    if report["moved"]:
        print("prepare_abstract_td: moved inline virtuals to abstract.cpp: %s"
              % ", ".join(report["moved"]))
    if new_header != header_text:
        header.write_text(new_header)
    if new_tu != tu_text:
        source.write_text(new_tu)
    return bool(report["moved"])


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "abstract.h": (root / "abstract.h").read_text(),
        "abstractstub.h": (root / "abstractstub.h").read_text(),
    }
    manifest = scan_hierarchy(texts)
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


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
        raise SystemExit("prepare_abstract_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def compile_probe(root: Path) -> None:
    repo = Path(__file__).resolve().parent.parent
    root = root.resolve()
    with tempfile.TemporaryDirectory() as tmp:
        probe = Path(tmp) / "pin.cpp"
        probe.write_text(PIN_PROBE)
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", str(probe), "-o", str(Path(tmp) / "pin.o")],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_abstract_td: the shipped constants moved: %s"
                         % result.stderr.strip())


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "abstract.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_abstract_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "abstract.cpp").read_text()
    header = (root / "abstract.h").read_text()
    stub_h = (root / "abstractstub.h").read_text()
    stub_cpp = (root / "abstractstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_abstract_td: the umbrella is still included")
    if "TYPE.H" in header:
        raise SystemExit("prepare_abstract_td: the shipped TYPE.H is still included")

    guard = header.index("#ifndef ABSTRACT_H")
    stub_include = header.index('#include "abstractstub.h"')
    define = header.index("#define ABSTRACT_H")
    if not (guard < define < stub_include):
        raise SystemExit(
            "prepare_abstract_td: abstractstub.h is not inserted after the guard")

    for member, where in (
            ("int AbstractClass::Distance(TARGET target) const", source),
            ("AbstractTypeClass::AbstractTypeClass(int name, char const * ini)", source),
            ("void AbstractClass::Delete_This(void)", source),
            ("CNC_Abstract_Destruct(this);", source),
            ("uint32_t *this_ptr = (uint32_t*) this;", source),
            ("uint32_t vtable_ptr = *this_ptr;", source),
            ("virtual COORDINATE Center_Coord(void) const;", header),
            ("COORDINATE AbstractClass::Center_Coord(void) const", source),
            ("void Set_Active(void)", header)):
        if member not in where:
            raise SystemExit("prepare_abstract_td: `%s` is missing" % member)
    if "delete this;" in source:
        raise SystemExit(
            "prepare_abstract_td: the shipped `delete this` survived the pre-pass")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_abstract_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_abstract_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_abstract_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_abstract_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "ObjectClass", "TechnoClass", "FootClass",
                      "HouseClass", "TargetClass", "AbstractClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_abstract_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_abstract_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    changed = apply_inline_virtuals(root) or changed
    write_hierarchy(root)
    compile_one(root, "abstract.cpp")
    compile_one(root, "abstractstub.cpp")
    compile_probe(root)
    assert_closure(root)

    print("prepare_abstract_td: umbrella routed at abstractstub.h; "
          "0 errors, 2 TUs, %d closure names verified, 7 shipped constants pinned%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
