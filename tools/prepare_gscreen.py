#!/usr/bin/env python3
"""Pin the Red Alert `GScreenClass` constants and assert the extraction is
still prepared.

Reads the shipped headers directly:

* `THEATER_NONE` is -1 (`DEFINES.H`);
* `ICON_PIXEL_W` is 24 (`DISPLAY.H`);
* `LEFTPRESS` 1, `LEFTRELEASE` 4, `RIGHTPRESS` 0x10 (`GADGET.H`);
* `KN_NONE` 0 and `KN_BUTTON` 0x8000 (`WIN32LIB/KEYBOARD.H`).

The extraction adaptations are asserted too: the module header routes at the
stub, the unused pure mouse hooks are gone, and the two empty virtual bodies
(`AI`, `Draw_It`) carry the recorder seam. Prepare moves those inline
virtual bodies out-of-line into `gscreen.cpp` (`tools/inline_virtuals.py`)
so cpp2rust emits them, and writes `hierarchy.json` for the normaliser.
"""
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy
from inline_virtuals import rewrite_inline_virtuals

REPO = Path(__file__).resolve().parent.parent
RA = REPO / "CnC_Remastered_Collection" / "REDALERT"


def apply_inline_virtuals(root: Path) -> bool:
    """Move GScreenClass's inline virtual bodies into gscreen.cpp.

    cpp2rust emits no body for an inline virtual of the module's own class;
    out-of-line in the TU it emits the method like any other. Idempotent:
    a second run finds declarations only and moves nothing.

    `Shadow_Address` stays inline: it is unused by this closure and was
    never part of the hand-written appendix, so moving it would add a new
    emitted method beyond the `AI`/`Draw_It` adoption.
    """
    header = root / "gscreen.h"
    source = root / "gscreen.cpp"
    header_text, tu_text = header.read_text(), source.read_text()
    new_header, new_tu, report = rewrite_inline_virtuals(header_text, tu_text)
    kept_inline = (
        ("virtual void * Shadow_Address(void);",
         "virtual void * Shadow_Address(void) {return(ShadowPage);};"),
        ("\nvoid * GScreenClass::Shadow_Address(void) {return(ShadowPage);}\n", ""),
    )
    if "GScreenClass::Shadow_Address" in report["moved"]:
        decl, inline = kept_inline[0]
        if new_header.count(decl) != 1 or new_tu.count(kept_inline[1][0]) != 1:
            print("prepare_gscreen: Shadow_Address move shape unexpected",
                  file=sys.stderr)
            raise SystemExit(1)
        new_header = new_header.replace(decl, inline, 1)
        new_tu = new_tu.replace(kept_inline[1][0], kept_inline[1][1], 1)
        report["moved"].remove("GScreenClass::Shadow_Address")
    if report["moved"]:
        print("prepare_gscreen: moved inline virtuals to gscreen.cpp: %s"
              % ", ".join(report["moved"]))
    if new_header != header_text:
        header.write_text(new_header)
    if new_tu != tu_text:
        source.write_text(new_tu)
    return bool(report["moved"])


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "gscreen.h": (root / "gscreen.h").read_text(),
        "gscreenstub.h": (root / "gscreenstub.h").read_text(),
    }
    manifest = scan_hierarchy(texts)
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "cpp/extracted/gscreen"
    if not root.is_dir():
        print("prepare_gscreen: %s is not a directory" % root, file=sys.stderr)
        return 1
    apply_inline_virtuals(root)
    write_hierarchy(root)

    defines = (RA / "DEFINES.H").read_text(errors="replace")
    display = (RA / "DISPLAY.H").read_text(errors="replace")
    gadget = (RA / "GADGET.H").read_text(errors="replace")
    keyboard = (RA / "WIN32LIB" / "KEYBOARD.H").read_text(errors="replace")
    header = (root / "gscreen.h").read_text()
    source = (root / "gscreen.cpp").read_text()

    require(defines, r"THEATER_NONE\s*=\s*-1", "THEATER_NONE = -1 (DEFINES.H)")
    require(display, r"#define\s+ICON_PIXEL_W\s+24", "ICON_PIXEL_W = 24 (DISPLAY.H)")
    require(gadget, r"LEFTPRESS\s*=\s*0x0001", "LEFTPRESS = 0x0001")
    require(gadget, r"LEFTRELEASE\s*=\s*0x0004", "LEFTRELEASE = 0x0004")
    require(gadget, r"RIGHTPRESS\s*=\s*0x0010", "RIGHTPRESS = 0x0010")
    require(keyboard, r"KN_NONE\s*=\s*0", "KN_NONE = 0")
    require(keyboard, r"WWKEY_BTN_BIT\s*=\s*0x8000", "WWKEY_BTN_BIT = 0x8000")
    require(keyboard, r"KN_BUTTON\s*=\s*WWKEY_BTN_BIT", "KN_BUTTON = WWKEY_BTN_BIT")

    require(header, r'#include "gscreenstub\.h"',
            "the module header routes at the stub")
    if "Set_Default_Mouse" in header:
        print("MISSING: the unused pure hooks are still declared", file=sys.stderr)
        raise SystemExit(1)
    require(header, r"AI\(KeyNumType & key, int, int\);",
            "AI is declared out-of-line")
    require(source, r"GScreenClass::AI\(KeyNumType & key, int, int\) \{ CNC_Record_AI",
            "AI records the dispatch")
    require(header, r"Draw_It\(bool forced =false\);",
            "Draw_It is declared out-of-line")
    require(source, r"GScreenClass::Draw_It\(bool forced\) \{ CNC_Record_DrawIt",
            "Draw_It records the redraw request")

    stub = (root / "gscreenstub.h").read_text()
    require(stub, r"class GraphicBufferClass : public GraphicViewPortClass",
            "the buffer/viewport closure")
    require(stub, r"GadgetClass & Add_Tail\(GadgetClass & object\)",
            "the flattened LinkClass Add_Tail")
    require(stub, r"void Shadow_Blit\(", "the Shadow_Blit seam")
    print("prepare_gscreen: the RA constants are pinned and the extraction is prepared")


if __name__ == "__main__":
    raise SystemExit(main())
