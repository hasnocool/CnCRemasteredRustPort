#!/usr/bin/env python3
"""Normalise the ``abstract`` extraction (Red Alert) for cpp2rust.

``REDALERT/ABSTRACT.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is **30 own live lines** -- two class
bodies, ``AbstractClass::Distance(TARGET)``, the ``AbstractTypeClass``
constructor, ``Coord_Fixup``, ``Full_Name`` and ``Get_Ownable``.

What the pre-pass does:

1. routes ``function.h`` at the module's own ``abstract.h``;
2. inserts ``abstractstub.h`` after the header guard, so the module header
   reaches the closure (``COORDINATE``, ``TARGET``, ``CELL``, ``RTTIType``,
   ``Build_Target``, the building types and the fixture lookups);
3. compiles both translation units to 0 errors under the harness flags;
4. asserts the closure: ``function.h`` gone, every reached name present, the
   stub carrying exactly this closure and none of the object model, and the
   shipped constants pinned (``RTTI_UNITTYPE`` 29, ``MOVE_OK`` 0,
   ``DIR_MAX`` 255, ``BSIZE_COUNT`` 9, ``HOUSE_MULTI8`` 19, the
   ``0xFFFFF`` ownable union, the 4/2/4-byte
   ``COORDINATE``/``CELL``/``TARGET`` widths);
4. moves ``AbstractClass``'s inline virtual bodies out-of-line into
   ``abstract.cpp`` (``tools/inline_virtuals.py``) so cpp2rust emits them;
5. writes ``hierarchy.json`` (``tools/class_hierarchy.py``) for the
   normaliser's ``--hierarchy`` pass.


Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_abstract.py [DIR]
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

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "abstract"

CLOSURE = (
    "AbstractClass", "AbstractTypeClass", "BuildingClass", "BuildingTypeClass",
    "As_Building", "As_Coord", "Distance", "Build_Target",
    "IsActive", "Width", "Height", "RTTIType",
)

SOURCE_CLOSURE = (
    "AbstractClass::Distance", "AbstractTypeClass::AbstractTypeClass",
    "Get_Ownable", "Full_Name", "Coord_Fixup",
)

STUB_NAMES = (
    "typedef uint32_t COORDINATE;", "typedef int16_t CELL;",
    "typedef int32_t TARGET;",
    "RTTI_UNITTYPE,", "MOVE_OK,", "DIR_MAX=255", "BSIZE_COUNT",
    "class BuildingTypeClass", "class BuildingClass",
    "class AbstractTypeClass",
    "BuildingClass * As_Building(TARGET target, bool check_active = true);",
    "COORDINATE As_Coord(TARGET target);",
    "inline TARGET Build_Target(RTTIType kind, int value)",
    "int Width(void) const;", "int Height(bool bib=false) const;",
)

STUB_DEFINES = (
    "int BuildingTypeClass::Width(void) const",
    "int BuildingTypeClass::Height(bool bib) const",
    "BuildingClass * As_Building(TARGET target, bool check_active)",
    "COORDINATE As_Coord(TARGET target)",
    "DirType Direction(COORDINATE, COORDINATE)",
    "void CNC_AbstractCpp_World_Reset(void)",
)

# The shipped constants this closure must not drift from, checked by compiling a
# probe that includes the same headers the module does.
PIN_PROBE = """
#include "abstract.h"
static_assert(RTTI_UNITTYPE == 29, "RTTI_UNITTYPE");
static_assert(MOVE_OK == 0, "MOVE_OK");
static_assert(DIR_MAX == 255, "DIR_MAX");
static_assert(BSIZE_COUNT == 9, "BSIZE_COUNT");
static_assert(HOUSE_MULTI8 == 19, "HOUSE_MULTI8");
static_assert((HOUSEF_ALLIES | HOUSEF_SOVIET | HOUSEF_OTHERS) == 0xFFFFF,
              "Get_Ownable union");
static_assert(sizeof(COORDINATE) == 4, "COORDINATE width");
static_assert(sizeof(CELL) == 2, "CELL width");
static_assert(sizeof(TARGET) == 4, "TARGET width");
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
    if re.search(r'#include\s+"abstract\.h"', text):
        new = text
    else:
        new = re.sub(
            r'#include\s+"function\.h"\s*\n', '#include "abstract.h"\n', text, count=1)
    if not re.search(r'#include\s+"abstract\.h"', new):
        raise SystemExit(
            "prepare_abstract: the module no longer includes abstract.h")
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

    return changed

def apply_inline_virtuals(root: Path) -> bool:
    """Move AbstractClass's inline virtual bodies into abstract.cpp.

    cpp2rust emits no body for an inline virtual of the module's own class;
    out-of-line in the TU it emits the method like any other. Idempotent:
    a second run finds declarations only and moves nothing.
    """
    header = root / "abstract.h"
    source = root / "abstract.cpp"
    header_text, tu_text = header.read_text(), source.read_text()
    new_header, new_tu, report = rewrite_inline_virtuals(header_text, tu_text)
    if report["moved"]:
        print("prepare_abstract: moved inline virtuals to abstract.cpp: %s"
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
        raise SystemExit("prepare_abstract: %s does not compile to 0 errors: %s"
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
        raise SystemExit("prepare_abstract: the shipped constants moved: %s"
                         % result.stderr.strip())


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "abstract.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_abstract: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "abstract.cpp").read_text()
    header = (root / "abstract.h").read_text()
    stub_h = (root / "abstractstub.h").read_text()
    stub_cpp = (root / "abstractstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_abstract: the umbrella is still included")
    if "TYPE.H" in header:
        raise SystemExit("prepare_abstract: the shipped TYPE.H is still included")

    guard = header.index("#ifndef ABSTRACT_H")
    stub_include = header.index('#include "abstractstub.h"')
    define = header.index("#define ABSTRACT_H")
    if not (guard < define < stub_include):
        raise SystemExit(
            "prepare_abstract: abstractstub.h is not inserted after the guard")

    for member, where in (
            ("int AbstractClass::Distance(TARGET target) const", source),
            ("AbstractTypeClass::AbstractTypeClass(RTTIType rtti, int id, int name, char const * ini)",
             source),
            ("int AbstractTypeClass::Get_Ownable(void) const", source),
            ("virtual COORDINATE Center_Coord(void) const;", header),
            ("COORDINATE AbstractClass::Center_Coord(void) const", source),
            ("void Set_Active(void)", header)):
        if member not in where:
            raise SystemExit("prepare_abstract: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_abstract: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_abstract: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_abstract: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_abstract: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "ObjectClass", "TechnoClass", "FootClass",
                      "HouseClass", "TargetClass", "AbstractClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_abstract: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_abstract: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    changed = apply_inline_virtuals(root) or changed
    write_hierarchy(root)
    compile_one(root, "abstract.cpp")
    compile_one(root, "abstractstub.cpp")
    compile_probe(root)
    assert_closure(root)

    print("prepare_abstract: umbrella routed at abstractstub.h; "
          "0 errors, 2 TUs, %d closure names verified, 9 shipped constants pinned%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
