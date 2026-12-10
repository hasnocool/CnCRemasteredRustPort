#!/usr/bin/env python3
"""Validate sidebar_td extraction (TIBERIANDAWN/SIDEBAR.CPP, 1092 own live
lines under shipped defines). Verbatim apart from routing: cpp includes
sidebar_td.h instead of function.h; header drops function/power/factory,
includes sidebarstub.h after the guard and sidebarmapstub.h before the
final #endif, and flattens the eight one-bit fields. Idempotent asserts:
routing, verbatim cpp, shipped members, stub closure, 0-error compiles.
Usage: prepare_sidebar_td.py [DIR]
"""
import subprocess, sys
from pathlib import Path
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
    assert cpp == expect, "cpp not verbatim apart from routing"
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
    print("prepare_sidebar_td: ok (verbatim-except-routing, %d members, 0 errors)" % len(MEMBERS))
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
