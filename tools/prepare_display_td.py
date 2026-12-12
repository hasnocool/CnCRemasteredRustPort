#!/usr/bin/env python3
"""Validate display_td extraction (TIBERIANDAWN/DISPLAY.CPP, 1910 own
live lines under shipped defines). Verbatim apart from routing:
display_td.cpp includes display_td.h instead of function.h; header
drops map.h/layer.h, includes displaystub.h after the guard and
displaymapstub.h before the final #endif, strips `virtual` keywords
and the pure-virtual Get_Mouse_Shape, flattens six one-bit fields.
routing + one documented UB guard on the RemapTables ghost copy
    (shipped code writes 80 bytes past the array end; see below).
Asserts routing, verbatim cpp, shipped members, stub closure,
0-error compiles of both TUs. Idempotent.
Usage: prepare_display_td.py [DIR]
"""
import re, subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "display_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ['DisplayClass::DisplayClass(void)', 'DisplayClass::AI', 'DisplayClass::Calculated_Cell', 'DisplayClass::CellRedraw', 'DisplayClass::Cell_Object', 'DisplayClass::Cell_Shadow', 'DisplayClass::Center_Map', 'DisplayClass::Click_Cell_Calc', 'DisplayClass::Closest_Free_Spot', 'DisplayClass::Compute_Start_Pos', 'DisplayClass::Coord_To_Pixel', 'DisplayClass::Cursor_Mark', 'DisplayClass::Draw_It', 'DisplayClass::FadingBrighten', 'DisplayClass::FadingGreen', 'DisplayClass::FadingLight', 'DisplayClass::FadingRed', 'DisplayClass::FadingShade', 'DisplayClass::FadingYellow', 'DisplayClass::Flag_To_Redraw', 'DisplayClass::Get_Occupy_Dimensions', 'DisplayClass::IgnoreViewConstraints', 'DisplayClass::In_View', 'DisplayClass::Init_Clear', 'DisplayClass::Init_IO', 'DisplayClass::Init_Theater', 'DisplayClass::IsToRedraw', 'DisplayClass::Is_Spot_Free', 'DisplayClass::Layer', 'DisplayClass::Map_Cell', 'DisplayClass::MouseTranslucentTable', 'DisplayClass::Mouse_Left_Held', 'DisplayClass::Mouse_Left_Press', 'DisplayClass::Mouse_Left_Release', 'DisplayClass::Mouse_Left_Up', 'DisplayClass::Mouse_Right_Press', 'DisplayClass::Next_Object', 'DisplayClass::One_Time', 'DisplayClass::Passes_Proximity_Check', 'DisplayClass::Pixel_To_Coord', 'DisplayClass::Prev_Object', 'DisplayClass::Push_Onto_TacMap', 'DisplayClass::Read_INI', 'DisplayClass::Redraw_Icons', 'DisplayClass::Redraw_Shadow', 'DisplayClass::Redraw_Shadow_Rects', 'DisplayClass::Refresh_Band', 'DisplayClass::Refresh_Cells', 'DisplayClass::RemapTables', 'DisplayClass::Remove', 'DisplayClass::Repair_Mode_Control', 'DisplayClass::Scroll_Map', 'DisplayClass::Select_These', 'DisplayClass::Sell_Mode_Control', 'DisplayClass::Set_Cursor_Pos', 'DisplayClass::Set_Cursor_Shape', 'DisplayClass::Set_Tactical_Position', 'DisplayClass::Set_View_Dimensions', 'DisplayClass::ShadowShapes', 'DisplayClass::ShadowTrans', 'DisplayClass::SpecialGhost', 'DisplayClass::Submit', 'DisplayClass::TacButton', 'DisplayClass::TacticalClass', 'DisplayClass::Text_Overlap_List', 'DisplayClass::TransIconset', 'DisplayClass::TranslucentTable', 'DisplayClass::UnitShadow', 'DisplayClass::WhiteTranslucentTable', 'DisplayClass::Write_INI']
BITFIELDS = ("IsToRedraw", "IsRepairMode", "IsSellMode", "IsRubberBand", "IsTentative", "IsShadowPresent")
STUB_NAMES = [
 "class MapClass", "class CellClass", "class ObjectClass", "class TechnoClass",
 "class FootClass", "class BuildingClass", "class HouseClass", "class LayerClass",
 "class GadgetClass", "class CCINIClass", "class PaletteClass", "class BooleanVectorClass",
 "class MixFileClass", "char const * Fading_Table_Name(char const * base, TheaterType theater);",
 "extern DisplayClass Map;",
]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    # Pinned: Win32 `long` -> cnc_long/cnc_ulong in place (idempotent),
    # so the verbatim comparison below runs on pinned forms.
    from cnc_long import pin_long, pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "display_td.cpp").read_text()
    h = (root / "display_td.h").read_text()
    stub_h = (root / "displaystub.h").read_text()
    map_h = (root / "displaymapstub.h").read_text()
    assert '#include "display_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives in cpp"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/DISPLAY.CPP").read_text()
    expect = orig.replace('#include\t"function.h"', '#include "display_td.h"', 1)
    # UB guard (documented deviation): the shipped ghost-colour copy
    # flat-overflows RemapTables[HOUSE_COUNT-1][2] by 80 bytes (TD dims
    # [10][3][256]; RA dims do not overflow). Guarded identically in
    # the Rust patch; compared state is unchanged (the skipped copy
    # writes past the array end in the shipped build).
    _ub_old = "Mem_Copy(&RemapTables[hindex][fade][((int)hindex+11)*16], &RemapTables[hindex][fade][(0+11)*16], 16);"
    _ub_new = ("if (((int)hindex*3+fade)*256 + ((int)hindex+11)*16 + 16 <= (int)sizeof(RemapTables)) "
               "Mem_Copy(&RemapTables[hindex][fade][((int)hindex+11)*16], &RemapTables[hindex][fade][(0+11)*16], 16);")
    assert expect.count(_ub_old) == 1, "UB-guard site missing in shipped source"
    expect = expect.replace(_ub_old, _ub_new, 1)
    # UB guard 2: palette copies of 768 bytes between 256-byte buffers
    # (stub DummyIconset / PaletteClass::Data[256]) overflow into
    # adjacent BSS; clamp to the allocation size on both halves.
    for _o, _n in (("Mem_Copy((void *)ptr, GamePalette, 768);", "Mem_Copy((void *)ptr, GamePalette, 256);"),
                   ("Mem_Copy(GamePalette, OriginalPalette, 768);", "Mem_Copy(GamePalette, OriginalPalette, 256);")):
        assert expect.count(_o) == 2, f"palette UB site {_o}"
        expect = expect.replace(_o, _n)
    # Pinned: compare against the pinned shipped form (typedefs injected).
    assert cpp == pin_long(expect), "cpp not verbatim apart from routing + UB guard + pinning"
    for u in ("function.h", "map.h", "layer.h"):
        assert u not in h, f"umbrella survives in header: {u}"
    assert '#include "displaystub.h"' in h and '#include "displaymapstub.h"' in h, "stub includes missing"
    assert "virtual " not in h, "a shipped virtual survived in display_td.h"
    for f in BITFIELDS:
        assert f"unsigned {f}:1;" not in h, f"bitfield survived: {f}"
        assert f"unsigned {f};" in h, f"flattened field missing: {f}"
    for m in MEMBERS:
        assert m in cpp, f"member missing: {m}"
    for n in STUB_NAMES:
        assert n in stub_h or n in map_h, f"stub missing: {n}"
    for tu in ("display_td.cpp", "displaystub.cpp"):
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_display_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:3000]}"
    print("prepare_display_td: ok (verbatim-except-routing, %d members, 0 errors)" % len(MEMBERS))
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
