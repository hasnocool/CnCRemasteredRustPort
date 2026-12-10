#!/usr/bin/env python3
"""Normalise the ``sidebarglyphx`` extraction for cpp2rust.

``REDALERT/SIDEBARGlyphx.CPP`` includes ``function.h`` (the umbrella) and
``SidebarGlyphx.h``; the header includes ``function.h``, ``power.h`` and
``factory.h``. Measured with ``tools/measure_units.py --defines shipped``:
308 own live lines; classes EventClass, FactoryClass, HouseClass,
SidebarGlyphxClass, StripClass, TechnoClass, TechnoTypeClass.

1. routes the umbrellas at ``sidebarglyphxstub.h`` (inserted after the
   header guard) and lowercases the module include;
2. flattens the one-bit ``IsBuilding`` field to plain ``unsigned`` (the
   translator emits full-width fields anyway; every use is boolean);
3. asserts the extraction compiles to 0 errors under the exact
   compile_commands flags for both TUs;
4. asserts the closure survives preprocessing and the stub carries exactly
   it, with RTTI/SPC/HOUSE/VOX values pinned to shipped.

Idempotent: every rewrite is guarded and the post state is asserted.
Usage: prepare_sidebarglyphx.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "sidebarglyphx"

CLOSURE = (
    "SidebarGlyphxClass::SidebarGlyphxClass",
    "SidebarGlyphxClass::Init_Clear",
    "SidebarGlyphxClass::Add",
    "SidebarGlyphxClass::AI",
    "SidebarGlyphxClass::Recalc",
    "SidebarGlyphxClass::StripClass::Add",
    "SidebarGlyphxClass::StripClass::AI",
    "SidebarGlyphxClass::StripClass::Recalc",
    "Sidebar_Glyphx_Init_Clear",
    "Sidebar_Glyphx_Add",
    "Sidebar_Glyphx_Load",
    "Fetch_Techno_Type",
    "Factories",
    "OutList",
    "Speak",
    "RTTI_BUILDINGTYPE",
    "RTTI_SPECIAL",
    "SPC_COUNT",
    "VOX_NEW_CONSTRUCT",
    "HOUSE_NONE",
)

STUB_NAMES = (
    "RTTI_NONE=0", "RTTI_COUNT", "SPC_NONE=-1", "SPC_COUNT",
    "HOUSE_NONE=-1", "VOX_NEW_CONSTRUCT", "VOX_TRAINING=52",
    "class StageClass", "class ControlClass", "class HouseClass",
    "class FactoryClass", "class TechnoTypeClass",
    "extern FactoryListClass Factories;",
    "extern EventListClass OutList;",
    "TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id);",
    "SidebarGlyphxClass * Get_Current_Context_Sidebar(HouseClass * player_ptr);",
)

STUB_DEFINES = (
    "FactoryClass * FactoryListClass::Raw_Ptr(int id)",
    "TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id)",
    "HouseClass * HouseClass::As_Pointer(HousesType house)",
    "void EventListClass::Add(EventClass const & ev)",
    "SidebarGlyphxClass * Get_Current_Context_Sidebar(HouseClass * player_ptr)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "sidebarglyphx.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    new = new.replace('#include "SidebarGlyphx.h"', '#include "sidebarglyphx.h"')
    if '#include "sidebarglyphx.h"' not in new:
        raise SystemExit("prepare_sidebarglyphx: module no longer includes sidebarglyphx.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "sidebarglyphx.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    new = re.sub(r'#include\s+"power\.h"\s*\n', "", new)
    new = re.sub(r'#include\s+"factory\.h"\s*\n', "", new)
    if '#include "sidebarglyphxstub.h"' not in new:
        new = new.replace("#define SIDEBAR_GLYPHX_H",
                          '#define SIDEBAR_GLYPHX_H\n\n#include "sidebarglyphxstub.h"', 1)
    new = new.replace("unsigned IsBuilding:1;", "unsigned IsBuilding;")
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
        raise SystemExit("prepare_sidebarglyphx: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()[:2000]))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "sidebarglyphx.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_sidebarglyphx: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "sidebarglyphx.cpp").read_text()
    header = (root / "sidebarglyphx.h").read_text()
    stub_h = (root / "sidebarglyphxstub.h").read_text()
    stub_cpp = (root / "sidebarglyphxstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_sidebarglyphx: the umbrella is still included")
    if "power.h" in header or "factory.h" in header:
        raise SystemExit("prepare_sidebarglyphx: a shipped umbrella is still included")
    if "IsBuilding:1" in header:
        raise SystemExit("prepare_sidebarglyphx: the one-bit IsBuilding survived")

    define = header.index("#define SIDEBAR_GLYPHX_H")
    stub_include = header.index('#include "sidebarglyphxstub.h"')
    if not (define < stub_include):
        raise SystemExit("prepare_sidebarglyphx: stub not inserted after the guard")

    for member, where in (
            ("class SidebarGlyphxClass", header),
            ("unsigned IsBuilding;", header),
            ("SidebarGlyphxClass::SidebarGlyphxClass(void)", source),
            ("void SidebarGlyphxClass::Init_Clear(HouseClass *player_ptr)", source),
            ("bool SidebarGlyphxClass::StripClass::Recalc(void)", source)):
        if member not in where:
            raise SystemExit("prepare_sidebarglyphx: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_sidebarglyphx: closure name `%s` no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_sidebarglyphx: stub missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit("prepare_sidebarglyphx: stub TU missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "power.h", "factory.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_sidebarglyphx: stub carries foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_sidebarglyphx: %s is not a directory" % root, file=sys.stderr)
        return 1
    changed = route(root)
    compile_one(root, "sidebarglyphx.cpp")
    compile_one(root, "sidebarglyphxstub.cpp")
    assert_closure(root)
    print("prepare_sidebarglyphx: umbrella routed at sidebarglyphxstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
