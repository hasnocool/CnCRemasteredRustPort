#!/usr/bin/env python3
"""Validate sidebar_td extraction (TIBERIANDAWN/SIDEBAR.CPP, 1092 own live
lines under shipped defines). Verbatim apart from routing: cpp includes
sidebar_td.h instead of function.h; header drops function/power/factory,
includes sidebarstub.h after the guard and sidebarmapstub.h before the
final #endif, and flattens the eight one-bit fields. Idempotent asserts:
routing, verbatim cpp, shipped members, stub closure, 0-error compiles.
Usage: prepare_sidebar_td.py [DIR]
"""
import json
import re
import subprocess, sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "sidebar_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = [
 "SidebarClass::SidebarClass(void)",
 "void SidebarClass::One_Time(void)",
 "void SidebarClass::Init_Clear(void)",
 "void SidebarClass::Init_IO(void)",
 "void SidebarClass::Init_Theater(TheaterType theater)",
 "int SidebarClass::Which_Column(RTTIType type)",
 "bool SidebarClass::Factory_Link(int factory, RTTIType type, int id)",
 "void SidebarClass::Refresh_Cells(CELL cell, short const *list)",
 "bool SidebarClass::Add(RTTIType type, int id, bool via_capture)",
 "bool SidebarClass::Scroll(bool up, int column)",
 "void SidebarClass::Draw_It(bool complete)",
 "void SidebarClass::AI(KeyNumType & input, int x, int y)",
 "void SidebarClass::Recalc(void)",
 "bool SidebarClass::Activate(int control)",
 "bool SidebarClass::Abandon_Production(RTTIType type, int factory)",
 "SidebarClass::StripClass::StripClass(void)",
 "void SidebarClass::StripClass::One_Time(int )",
 "void SidebarClass::StripClass::Init_Clear(void)",
 "void SidebarClass::StripClass::Init_IO(int id)",
 "void SidebarClass::StripClass::Init_Theater(TheaterType theater)",
 "bool SidebarClass::StripClass::Add(RTTIType type, int id, bool via_capture)",
 "bool SidebarClass::StripClass::Scroll(bool up)",
 "bool SidebarClass::StripClass::AI(KeyNumType & input, int , int )",
 "void SidebarClass::StripClass::Draw_It(bool complete)",
 "bool SidebarClass::StripClass::Recalc(void)",
 "bool SidebarClass::StripClass::Factory_Link(int factory, RTTIType type, int id)",
 "bool SidebarClass::StripClass::Abandon_Production(int factory)",
 "SidebarClass::StripClass::SelectClass::SelectClass(void)",
 "int SidebarClass::StripClass::SelectClass::Action(unsigned flags, KeyNumType & key)",
 "int SidebarClass::SBGadgetClass::Action(unsigned , KeyNumType & )",
]
STUB_NAMES = [
 "SPC_NONE=0", "SPC_ION_CANNON", "SPC_COUNT", "HOUSE_NONE=-1", "HOUSE_GOOD=0",
 "THEATER_DESERT=0", "THEATER_TEMPERATE", "WINDOW_SIDEBAR", "GAME_GLYPHX_MULTIPLAYER",
 "VOX_SELECT_TARGET", "VOX_NEW_CONSTRUCT", "class PowerClass", "class GadgetClass",
 "class ControlClass", "class ToggleClass", "class ShapeButtonClass",
 "class HouseClass", "class FactoryClass", "class PaletteClass",
 "extern FactoryListClass Factories;", "extern EventListClass OutList;",
 "extern DisplayStubClass Map;", "SuperWeaponStubClass IonCannon;",
 "SuperWeaponStubClass NukeStrike;", "SuperWeaponStubClass AirStrike;",
 "void const * Hires_Retrieve(char const * name);",
 "TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id);",
]
def write_bitfield_manifest(root):
    """Write bitfields.json from the SHIPPED header for normalize.

    This prepare flattens the eight one-bit fields in the extracted
    header, so the manifest scans the vendored original instead.
    `SIDEBAR.H` declares:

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
    get_/set_ accessors (the cell/target/coord precedent). The Tiberian
    Dawn widths match Red Alert's here; the variants remain separate
    modules.

    Strip flags are also written through the column array
    (`Map.Column[i].IsToRedraw`, `self.Column[i].F` in SidebarClass
    methods): those chain receivers are declared as `chain_roots` regex
    data for the StripClass entry, with the `Map` global's accessor name
    taken from the translator output's static scan.

    The manifest is scanned out of the shipped header (the file the
    harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized sidebar.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    original = REPO / "CnC_Remastered_Collection/TIBERIANDAWN/SIDEBAR.H"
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
            "prepare_sidebar_td: expected ok SidebarClass/StripClass "
            "entries, got %s" % [(e.get("struct_name"), e["status"])
                                 for e in sb + st])
    sb_runs = [[(f["name"], f["width"], f["offset"]) for f in r["fields"]]
               for r in sb[0].get("runs", [])]
    if sb_runs != [[("IsSidebarActive", 1, 0), ("IsToRedraw", 1, 1)],
                   [("IsRepairActive", 1, 0), ("IsUpgradeActive", 1, 1),
                    ("IsDemolishActive", 1, 2)]]:
        raise SystemExit(
            "prepare_sidebar_td: SidebarClass flag widths moved: %s" % (sb_runs,))
    st_runs = [[(f["name"], f["width"], f["offset"]) for f in r["fields"]]
               for r in st[0].get("runs", [])]
    if st_runs != [[(n, 1, i) for i, n in enumerate(want_st)]]:
        raise SystemExit(
            "prepare_sidebar_td: StripClass flag widths moved: %s" % (st_runs,))
    entries = [dict(sb[0]), dict(st[0])]
    raw = REPO / "rust/cnc_sidebar_td/generated/sidebar_td.raw.rs"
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
        raise SystemExit("prepare_sidebar_td: Column[COLUMNS] not in SIDEBAR.H")
    entries[1]["chain_roots"] = [{"pattern": pat, "type": "StripClass"}
                                 for pat in patterns]
    (root / "bitfields.json").write_text(json.dumps(entries, indent=2) + "\n")

def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "sidebar_td.cpp").read_text()
    h = (root / "sidebar_td.h").read_text()
    stub_h = (root / "sidebarstub.h").read_text()
    map_h = (root / "sidebarmapstub.h").read_text()
    assert '#include "sidebar_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives in cpp"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/SIDEBAR.CPP").read_text()
    expect = orig.replace('#include\t"function.h"', '#include "sidebar_td.h"', 1)
    # Pin-aware: regen's cnc_long pass rewrites sidebar_td.cpp in place, so
    # accept either the verbatim routing or its pinned form, ignoring the
    # prepended typedef preamble.
    pinned = pin_long(expect)
    assert any(ws_eq(clean_text(cpp), without_preamble(e)) for e in (expect, pinned)), "cpp not verbatim apart from routing"
    for u in ("function.h", "power.h", "factory.h"):
        assert u not in h, f"umbrella survives in header: {u}"
    assert '#include "sidebarstub.h"' in h and '#include "sidebarmapstub.h"' in h, "stub includes missing"
    for f in ("IsToRedraw","IsBuilding","IsScrollingDown","IsScrolling","IsSidebarActive","IsRepairActive","IsUpgradeActive","IsDemolishActive"):
        assert f"unsigned {f}:1;" not in h, f"bitfield survived: {f}"
        assert f"unsigned {f};" in h, f"flattened field missing: {f}"
    for m in MEMBERS:
        assert m in cpp, f"member missing: {m}"
    for n in STUB_NAMES:
        assert n in stub_h or n in map_h, f"stub missing: {n}"
    assert "extern DisplayStubClass Map;" in map_h, "Map extern missing"
    for tu in ("sidebar_td.cpp", "sidebarstub.cpp"):
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_sidebar_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:3000]}"
    write_bitfield_manifest(root)
    print("prepare_sidebar_td: ok (verbatim-except-routing, %d members, 0 errors)" % len(MEMBERS))
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
