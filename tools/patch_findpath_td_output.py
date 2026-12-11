#!/usr/bin/env python3
"""Apply the closure-specific fixes the findpath_td translation needs.

`TIBERIANDAWN/FINDPATH.CPP` is the movement pathfinder (64x64 map).
`tools/prepare_findpath_td.py` gets it compiling by routing the umbrella
at `findpath_td.h` -- which spells the cell/coordinate/facing/move types
at shipped TD widths, the PathType struct, the AdjacentCell table
declaration and the de-virtualised FootClass surface (plus the TD
debug-draw closure: GraphicViewPortClass pages, Fancy_Text_Print,
Fat_Put_Pixel, Get_Key_Num, Debug_Find_Path).

What the translation still needs:

1. **The stub's globals and recorders, defined.** AdjacentCell, Map and
   the CNC_Findpath_* recorder state are declared extern in the stub
   header; the C++ side defines them in `findpathstub.cpp`, which is not
   a translation unit, so the Rust definitions (under cpp2rust's
   suffixed names for this TU order) are appended here, field for field
   identical. TD map is 64x64 (4096 cells), AdjacentCell steps are
   64-based, HOUSE_NONE is 7.
2. **Goto lowering repair in Find_Path** (same shape as the RA unit):
   `goto end_of_list` exits the outer scan while; the four shipped body
   `break;` statements retarget at the outer while; the body fall-through
   rechecks `path.Length < maxlen`.

Usage: patch_findpath_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GLOBALS = r'''
// -- Stub state, defined here (the C++ side is cpp/extracted/findpath_td/
// -- findpathstub.cpp, which is not a translation unit). Field for field
// -- identical to the shipped-body stub. The names carry cpp2rust's
// -- numeric suffixes for this TU order; the asserts in main() pin them.
pub static mut AdjacentCell_7: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| [-64, -63, 1, 65, 64, 63, -1, -65]);
pub static mut CNC_Findpath_BenchBegins_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_BenchEnds_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_CanEnterTable_11: std::cell::LazyCell<[u8; 4096]> =
    std::cell::LazyCell::new(|| [0; 4096]);
pub static mut CNC_Findpath_UseCanEnterTable_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_DefaultMove_13: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_RiskValue_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_OwnerValue_15: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| HousesType_HOUSE_NONE);
pub static mut CNC_Findpath_ThreatTable_16: std::cell::LazyCell<[i32; 4096]> =
    std::cell::LazyCell::new(|| [0; 4096]);
pub static mut CNC_Findpath_UseThreatTable_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_DefaultThreat_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_SelectedValue_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut PathCount_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Session_33: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| SessionClass::default());
pub static mut CNC_Findpath_FlagRedrawCalls_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Map_36: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());
pub static mut Debug_Find_Path_38: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_KeyNumValue_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_PutPixelCalls_40: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastPutPixelX_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastPutPixelY_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastPutPixelColor_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_ClearCalls_44: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_FatPutPixelCalls_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastFatColor_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_FancyCalls_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_LastFancyFlags_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_GetKeyNumCalls_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_SetLogicPageCalls_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut GameToPlay_51: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| GameType_GAME_NORMAL);
pub static mut SeenBuff_52: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| GraphicViewPortClass { Width: 320, Height: 200 });
pub static mut VisiblePage_53: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| GraphicViewPortClass { Width: 320, Height: 200 });
// cpp2rust lowers the stub's variadic Fancy_Text_Print to a VaArg slice;
// the only variadic call site passes one i32, so i64 covers it.
pub type VaArg = i64;
pub static mut LogicPagePtr_55: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_53)
    });
'''


def main(argv):
    if len(argv) != 3:
        raise SystemExit("usage: patch_findpath_td_output.py IN.rs OUT.rs")
    text = Path(argv[1]).read_text()
    for marker in ("FootClass", "Find_Path", "Passable_Cell", "PathType",
                   "AdjacentCell_7", "CNC_Findpath_BenchBegins_8",
                   "Map_36", "Debug_Find_Path_38", "GameToPlay_51",
                   "CNC_Findpath_CanEnterTable_11", "SeenBuff_52"):
        if marker not in text:
            raise SystemExit("patch_findpath_td_output: `%s` is missing" % marker)
    # --- goto lowering repair (Find_Path) ---------------------------------
    outer = "'loop_: while (((*path_71_get_mut()).Length)"
    if text.count(outer) != 1:
        raise SystemExit("patch_findpath_td_output: outer while label not unique")
    text = text.replace(outer, "'findpath_outer: while (((*path_71_get_mut()).Length)")
    if text.count("crate::goto!('end_of_list);") != 2:
        raise SystemExit("patch_findpath_td_output: goto end_of_list sites changed")
    text = text.replace("crate::goto!('end_of_list);", "break 'findpath_outer;")
    body_breaks = (
        "if ((startcell as i32) == (dest as i32)) {\n                                break;",
        "if ((next as i32) == (dest as i32)) {\n                                    break;",
        "if (!(left)) && (!(right)) {\n                                    break;",
        "} else {\n                                    break;\n                                }\n                                (unsafe {\n                                    FootClass::Debug_Draw_Map(",
    )
    for site in body_breaks:
        if text.count(site) != 1:
            raise SystemExit("patch_findpath_td_output: body break site changed: %r" % site[:40])
        text = text.replace(site, site.replace("break;", "break 'findpath_outer;"))
    fallthrough = "startcell = next;\n                        }\n                    });"
    if text.count(fallthrough) != 1:
        raise SystemExit("patch_findpath_td_output: body fall-through changed")
    text = text.replace(
        fallthrough,
        "startcell = next;\n"
        "                            if (((*path_71_get_mut()).Length) >= (maxlen)) { break; }\n"
        "                        }\n                    });")
    # --- Adjacent_Cell out-of-range guard ----------------------------------
    # TD Find_Path ends with Debug_Draw_Path over the finished path, whose
    # last entry is the END facing (-1): the shipped inline reads
    # AdjacentCell[-1]. The C++ stub defines out-of-range facings as a
    # zero step; mirror that here so the Rust side is deterministic.
    adj = re.compile(
        r"pub unsafe fn Adjacent_Cell_33\(mut cell: i16, mut dir: FacingType\) -> i16 \{.*?\n\}",
        re.S)
    adj_new = ("pub unsafe fn Adjacent_Cell_33(mut cell: i16, mut dir: FacingType) -> i16 {\n"
               "    if ((dir as i32) < 0) || ((dir as i32) > 7) {\n"
               "        return cell;\n"
               "    }\n"
               "    return (((cell as i32)\n"
               "        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_7))[(dir as i32) as usize]\n"
               "            as i32)) as i16);\n"
               "}")
    text, n_adj = adj.subn(adj_new, text, count=1)
    if n_adj != 1:
        raise SystemExit("patch_findpath_td_output: Adjacent_Cell_33 body changed")
    text += GLOBALS
    Path(argv[2]).write_text(text)


if __name__ == "__main__":
    main(sys.argv)
