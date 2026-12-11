#!/usr/bin/env python3
"""Apply the closure-specific fixes the findpath translation needs.

`REDALERT/FINDPATH.CPP` is the movement pathfinder. `tools/prepare_findpath.py`
gets it compiling by routing the umbrella at `findpathstub.h` -- which spells
the cell/coordinate/facing/move types at shipped widths, the PathType struct,
the AdjacentCell table declaration and the de-virtualised FootClass surface.

What the translation still needs:

1. **The stub's globals and recorders, defined.** AdjacentCell, Session, Map,
   PathCount and the CNC_Findpath_* recorder state are declared extern in the
   stub header; the C++ side defines them in `findpathstub.cpp`, which is not
   a translation unit, so the Rust definitions (under cpp2rust's suffixed
   names for this TU order) are appended here, field for field identical.

Usage: patch_findpath_output.py IN.rs OUT.rs
"""
import sys
from pathlib import Path

GLOBALS = r'''
// -- Stub state, defined here (the C++ side is cpp/extracted/findpath/
// -- findpathstub.cpp, which is not a translation unit). Field for field
// -- identical to the shipped-body stub. The names carry cpp2rust's
// -- numeric suffixes for this TU order; the asserts in main() pin them.
pub static mut AdjacentCell_7: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| [-128, -127, 1, 129, 128, 127, -1, -129]);
pub static mut CNC_Findpath_BenchBegins_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_BenchEnds_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut PathCount_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_CanEnterTable_11: std::cell::LazyCell<[u8; 16384]> =
    std::cell::LazyCell::new(|| [0; 16384]);
pub static mut CNC_Findpath_UseCanEnterTable_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_DefaultMove_13: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_RiskValue_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut CNC_Findpath_OwnerValue_15: std::cell::LazyCell<i8> =
    std::cell::LazyCell::new(|| -1);
pub static mut CNC_Findpath_ThreatTable_16: std::cell::LazyCell<[i32; 16384]> =
    std::cell::LazyCell::new(|| [0; 16384]);
pub static mut CNC_Findpath_UseThreatTable_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut CNC_Findpath_DefaultThreat_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Session_33: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| SessionClass::default());
pub static mut Map_34: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());
'''


def main(argv):
    if len(argv) != 3:
        raise SystemExit("usage: patch_findpath_output.py IN.rs OUT.rs")
    text = Path(argv[1]).read_text()
    for marker in ("FootClass", "Find_Path", "Passable_Cell", "PathType",
                   "AdjacentCell_7", "CNC_Findpath_BenchBegins_8",
                   "PathCount_10", "Session_33", "Map_34",
                   "CNC_Findpath_CanEnterTable_11"):
        if marker not in text:
            raise SystemExit("patch_findpath_output: `%s` is missing" % marker)
    # --- goto lowering repair (Find_Path) ---------------------------------
    # cpp2rust lowers `goto end_of_list` to `crate::goto!('end_of_list)`,
    # i.e. `continue 'end_of_list`, but the 'end_of_list loop sits after the
    # outer while, not around the goto sites, so the continue cannot name
    # it. The shipped jump exits the `while (path.Length < maxlen)` scan
    # and lands on the END poke; breaking the (renamed, unshadowed) outer
    # while label is that jump. `goto top_of_list` keeps the translator's
    # `continue`, which restarts the labelled body loop exactly where the
    # shipped label sits.
    outer = "'loop_: while (((*path_43_get_mut()).Length)"
    if text.count(outer) != 1:
        raise SystemExit("patch_findpath_output: outer while label not unique")
    text = text.replace(outer, "'findpath_outer: while (((*path_43_get_mut()).Length)")
    if text.count("crate::goto!('end_of_list);") != 2:
        raise SystemExit("patch_findpath_output: goto end_of_list sites changed")
    text = text.replace("crate::goto!('end_of_list);", "break 'findpath_outer;")
    # The shipped body's own `break;` statements (reached destination,
    # impassable destination, no edge path found, empty chosen path) exit
    # the while scan to the END poke. The translator placed them inside
    # the 'top_of_list body loop, where a plain `break;` only leaves that
    # loop and the while head re-enters the body forever (the destination
    # test at the top would spin). Retarget those four breaks at the
    # outer while; the limiter/inner-loop breaks keep their targets.
    body_breaks = (
        "if ((startcell as i32) == (dest as i32)) {\n                                break;",
        "if ((next as i32) == (dest as i32)) {\n                                    break;",
        "if (!(left)) && (!(right)) {\n                                    break;",
        "} else {\n                                    break;\n                                }\n                            }\n                            startcell = next;",
    )
    for site in body_breaks:
        if text.count(site) != 1:
            raise SystemExit("patch_findpath_output: body break site changed: %r" % site[:40])
        text = text.replace(site, site.replace("break;", "break 'findpath_outer;"))
    # Body fall-through in the shipped code rechecks `path.Length < maxlen`
    # at the while head; the translator's body loop repeats without that
    # check (only the shipped `goto top_of_list` bypasses it, and the
    # continue landing at the loop top preserves that bypass). Restore the
    # recheck at the fall-through end of the body.
    fallthrough = "startcell = next;\n                        }\n                    });"
    if text.count(fallthrough) != 1:
        raise SystemExit("patch_findpath_output: body fall-through changed")
    text = text.replace(
        fallthrough,
        "startcell = next;\n"
        "                            if (((*path_43_get_mut()).Length) >= (maxlen)) { break; }\n"
        "                        }\n                    });")
    text += GLOBALS
    Path(argv[2]).write_text(text)


if __name__ == "__main__":
    main(sys.argv)
