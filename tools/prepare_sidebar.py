#!/usr/bin/env python3
"""Normalise the ``sidebar`` extraction for cpp2rust.

``REDALERT/SIDEBAR.CPP`` includes ``function.h`` (the umbrella); the header
includes ``function.h``, ``power.h`` and ``factory.h``. Measured with
``tools/measure_units.py --defines shipped``: 1058 own live lines; classes
BuildingClass, ControlClass, EventClass, FactoryClass, GadgetClass,
InitClass, NoInitClass, ObjectTypeClass, PaletteClass, PowerClass,
SBGadgetClass, SelectClass, ShapeButtonClass, SidebarClass, StripClass,
TechnoClass, TechnoTypeClass.

1. routes the umbrellas at ``sidebarstub.h`` (inserted after the header
   guard) and ``sidebarmapstub.h`` (inserted before the final ``#endif``,
   once ``SidebarClass`` is complete, for ``Map``'s own type);
2. points the module at ``sidebar.h`` directly;
3. flattens the eight one-bit fields to plain ``unsigned`` (the translator
   emits full-width fields anyway; every use is boolean);
4. asserts the extraction compiles to 0 errors under the exact
   compile_commands flags for both TUs;
5. asserts the closure survives preprocessing and the stub carries exactly
   it, with RTTI/SPC/Theater/Window/Shape/Game/Vox values pinned to shipped.

Idempotent: every rewrite is guarded and the post state is asserted.
Usage: prepare_sidebar.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "sidebar"

BITFIELDS = (
    "IsToRedraw", "IsBuilding", "IsScrollingDown", "IsScrolling",
    "IsSidebarActive", "IsRepairActive", "IsUpgradeActive", "IsDemolishActive",
)

CLOSURE = (
    "SidebarClass::SidebarClass",
    "SidebarClass::One_Time",
    "SidebarClass::Init_Clear",
    "SidebarClass::Init_IO",
    "SidebarClass::Init_Theater",
    "SidebarClass::Reload_Sidebar",
    "SidebarClass::Add",
    "SidebarClass::AI",
    "SidebarClass::Draw_It",
    "SidebarClass::Recalc",
    "SidebarClass::Activate",
    "SidebarClass::StripClass::Add",
    "SidebarClass::StripClass::AI",
    "SidebarClass::StripClass::Draw_It",
    "SidebarClass::StripClass::Recalc",
    "SidebarClass::StripClass::SelectClass::Action",
    "SidebarClass::SBGadgetClass::Action",
    "SidebarClass::Zoom_Mode_Control",
    "Fetch_Techno_Type",
    "Factories",
    "OutList",
    "MFCD",
    "CC_Draw_Shape",
    "WINDOW_SIDEBAR",
    "RTTI_BUILDINGTYPE",
    "SPC_COUNT",
    "VOX_NEW_CONSTRUCT",
    "GAME_GLYPHX_MULTIPLAYER",
)

STUB_NAMES = (
    "RTTI_NONE=0", "RTTI_COUNT", "SPC_NONE=-1", "SPC_COUNT",
    "THEATER_NONE=-1", "WINDOW_MAIN=0", "WINDOW_SIDEBAR",
    "SHAPE_WIN_REL=0x0010", "SHAPE_GHOST=0x1000",
    "GAME_NORMAL=0", "GAME_GLYPHX_MULTIPLAYER",
    "PIP_READY", "PIP_HOLDING", "VOX_TRAINING=52", "VOC_SCOLD=72",
    "class StageClass", "class GadgetClass", "class ControlClass",
    "class ToggleClass", "class ShapeButtonClass", "class PowerClass",
    "class HouseClass", "class FactoryClass", "class PaletteClass",
    "extern FactoryListClass Factories;",
    "extern EventListClass OutList;",
    "extern DisplayStubClass Map;",
    "TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id);",
    "void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,",
)

STUB_DEFINES = (
    "FactoryClass * FactoryListClass::Raw_Ptr(int id)",
    "TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id)",
    "HouseClass * HouseClass::As_Pointer(HousesType house)",
    "void EventListClass::Add(EventClass const & ev)",
    "void const * MFCD::Retrieve(char const * name)",
    "void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,",
    "DisplayStubClass Map;",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "sidebar.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "sidebar.h"\n', text)
    if '#include "sidebar.h"' not in new:
        raise SystemExit("prepare_sidebar: module no longer includes sidebar.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "sidebar.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    new = re.sub(r'#include\s+"power\.h"\s*\n', "", new)
    new = re.sub(r'#include\s+"factory\.h"\s*\n', "", new)
    if '#include "sidebarstub.h"' not in new:
        new = new.replace("#define SIDEBAR_H",
                          '#define SIDEBAR_H\n\n#include "sidebarstub.h"', 1)
    if '#include "sidebarmapstub.h"' not in new:
        idx = new.rfind("#endif")
        if idx < 0:
            raise SystemExit("prepare_sidebar: header has no final #endif")
        new = new[:idx] + '#include "sidebarmapstub.h"\n\n' + new[idx:]
    for field in BITFIELDS:
        new = new.replace("unsigned %s:1;" % field, "unsigned %s;" % field)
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
        raise SystemExit("prepare_sidebar: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()[:3000]))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "sidebar.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_sidebar: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "sidebar.cpp").read_text()
    header = (root / "sidebar.h").read_text()
    stub_h = (root / "sidebarstub.h").read_text()
    map_h = (root / "sidebarmapstub.h").read_text()
    stub_cpp = (root / "sidebarstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_sidebar: the umbrella is still included")
    if "power.h" in header or "factory.h" in header:
        raise SystemExit("prepare_sidebar: a shipped umbrella is still included")
    for field in BITFIELDS:
        if "unsigned %s:1;" % field in header:
            raise SystemExit("prepare_sidebar: the one-bit %s survived" % field)

    define = header.index("#define SIDEBAR_H")
    stub_include = header.index('#include "sidebarstub.h"')
    map_include = header.index('#include "sidebarmapstub.h"')
    class_def = header.index("class SidebarClass: public PowerClass")
    if not (define < stub_include < class_def < map_include):
        raise SystemExit("prepare_sidebar: stub/mapstub includes out of order")

    for member, where in (
            ("class SidebarClass: public PowerClass", header),
            ("class DisplayStubClass : public SidebarClass", map_h),
            ("unsigned IsToRedraw;", header),
            ("SidebarClass::SidebarClass(void) :", source),
            ("void SidebarClass::StripClass::Draw_It(bool complete)", source),
            ("bool SidebarClass::StripClass::Recalc(void)", source)):
        if member not in where:
            raise SystemExit("prepare_sidebar: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_sidebar: closure name `%s` no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h and name not in map_h:
            raise SystemExit("prepare_sidebar: stub missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit("prepare_sidebar: stub TU missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "power.h", "factory.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_sidebar: stub carries foreign `%s`" % forbidden)


def write_bitfield_manifest(root):
    """Write bitfields.json from the SHIPPED header for normalize.

    This prepare strips `:1` from the extracted header (route()), so the
    manifest scans the vendored original instead. `SIDEBAR.H` declares:

    * `SidebarClass` two runs: `IsSidebarActive:1`, `IsToRedraw:1`, then
      (after the gadget members) `IsRepairActive:1`, `IsUpgradeActive:1`,
      `IsDemolishActive:1`;
    * nested `StripClass` one run: `IsToRedraw:1`, `IsBuilding:1`,
      `IsScrollingDown:1`, `IsScrolling:1` -- note the `IsToRedraw` name
      collision with SidebarClass's own flag (different word, different
      struct).

    MSVC x86 packs each contiguous same-type run into ONE unsigned
    allocation unit. The translator lowers each flag to a full `u32`,
    inflating both structs; the shared `normalize_cpp2rust.py
    --bitfields` pass lowers each run back to one `Bits_*` word with
    get_/set_ accessors (the cell/target/coord precedent).

    Strip flags are also written through the column array
    (`Map.Column[i].IsToRedraw`, `self.Column[i].F` in SidebarClass
    methods): those chain receivers are declared as `chain_roots` regex
    data for the StripClass entry, with the `Map` global's accessor name
    taken from the translator output's return-type scan.

    The manifest is scanned out of the shipped header (the file the
    harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized sidebar.
    """
    repo = Path(__file__).resolve().parent.parent
    sys.path.insert(0, str(repo / "tools"))
    import scan_bitfields
    original = repo / "CnC_Remastered_Collection/REDALERT/SIDEBAR.H"
    scanned = scan_bitfields.scan(original)
    want_sb = ["IsSidebarActive", "IsToRedraw", "IsRepairActive",
               "IsUpgradeActive", "IsDemolishActive"]
    want_st = ["IsToRedraw", "IsBuilding", "IsScrollingDown", "IsScrolling"]
    sb = [e for e in scanned if e.get("struct_name") == "SidebarClass"
          and [f["name"] for f in e["fields"]] == want_sb]
    st = [e for e in scanned if e.get("struct_name") == "StripClass"
          and [f["name"] for f in e["fields"]] == want_st]
    if len(sb) != 1 or sb[0]["status"] != "ok" or len(st) != 1 or st[0]["status"] != "ok":
        raise SystemExit(
            "prepare_sidebar: expected ok SidebarClass/StripClass entries, "
            "got %s" % [(e.get("struct_name"), e["status"]) for e in sb + st])
    sb_runs = [[(f["name"], f["width"], f["offset"]) for f in r["fields"]]
               for r in sb[0].get("runs", [])]
    if sb_runs != [[("IsSidebarActive", 1, 0), ("IsToRedraw", 1, 1)],
                   [("IsRepairActive", 1, 0), ("IsUpgradeActive", 1, 1),
                    ("IsDemolishActive", 1, 2)]]:
        raise SystemExit(
            "prepare_sidebar: SidebarClass flag widths moved: %s" % (sb_runs,))
    st_runs = [[(f["name"], f["width"], f["offset"]) for f in r["fields"]]
               for r in st[0].get("runs", [])]
    if st_runs != [[(n, 1, i) for i, n in enumerate(want_st)]]:
        raise SystemExit(
            "prepare_sidebar: StripClass flag widths moved: %s" % (st_runs,))
    entries = [dict(sb[0]), dict(st[0])]
    # Chain receivers into StripClass elements: the Map global accessor
    # (normalize creates `Map_NN_get_mut` from the `Map_NN` static in the
    # translator output) plus the self/this Column[i] forms used inside
    # SidebarClass methods.
    raw = repo / "rust/cnc_sidebar/generated/sidebar.raw.rs"
    acc = None
    if raw.is_file():
        raw_text = raw.read_text(errors="replace")
        m = re.search(r"\bfn\s+(\w+_get_mut)\s*\(\)\s*->\s*[^\{;]*\bMapClass\b",
                      raw_text)
        if m:
            acc = m.group(1)
        else:
            m = re.search(r"\bpub\s+static\s+mut\s+(Map_\d+)\s*:", raw_text)
            if m:
                acc = m.group(1) + "_get_mut"
    patterns = []
    if acc:
        patterns.append(r"\(\*%s\(\)\)\.Column\s*\[[^\[\]]*\]" % re.escape(acc))
    patterns += [r"\bself\.Column\s*\[[^\[\]]*\]",
                 r"\(\*this\)\.Column\s*\[[^\[\]]*\]",
                 r"(?<![A-Za-z0-9_.])this\.Column\s*\[[^\[\]]*\]"]
    if "Column[COLUMNS]" not in original.read_text(errors="replace"):
        raise SystemExit("prepare_sidebar: Column[COLUMNS] not in SIDEBAR.H")
    entries[1]["chain_roots"] = [{"pattern": pat, "type": "StripClass"}
                                 for pat in patterns]
    (root / "bitfields.json").write_text(json.dumps(entries, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_sidebar: %s is not a directory" % root, file=sys.stderr)
        return 1
    changed = route(root)
    compile_one(root, "sidebar.cpp")
    compile_one(root, "sidebarstub.cpp")
    assert_closure(root)
    write_bitfield_manifest(root)
    print("prepare_sidebar: umbrellas routed at sidebarstub.h/sidebarmapstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
