#!/usr/bin/env python3
"""Prepare the Red Alert `power` extraction for translation.

`REDALERT/POWER.CPP` includes `function.h`, the umbrella that pulls in the
whole object model. Measured (`tools/measure_units.py`): 189 own live lines
(192 with the umbrella on), and the `*Class` set is `PowerClass` (the module,
`POWER.H`), `RadarClass` (its base), `GadgetClass` (the nested button's base)
and `PowerButtonClass`.

What the pre-pass does, idempotently:

1. routes `#include "function.h"` at `power.h`, which includes
   `powerstub.h`;
2. asserts the extraction compiles with 0 errors under the exact flags
   `compile_commands.json` uses (two TUs: `power.cpp` plus the recorder
   `powerstub.cpp`);
3. asserts the shipped bodies are still there -- the constructor's
   initialiser list, the fixed `One_Time` geometry, the `Draw_It` gates, the
   flash remap and colour rules, the `AI` bounce seeds and directions, the
   `Refresh_Cells` magic, `Power_Height`'s curve, the button's help text and
   `Flash_Power`;
4. pins the shipped values the Red Alert headers spell: `POWER_STEP_LEVEL`
   100 / `POWER_STEP_FACTOR` 5, `POWER_X` 240 (`10*ICON_PIXEL_W`), `POWER_Y`
   97, `POWER_HEIGHT` 80, `POWER_WIDTH` 8, `RESFACTOR` 1, `TICKS_PER_SECOND`
   15, `REFRESH_SIDEBAR` 32766, `TXT_POWER_OUTPUT` 682 /
   `TXT_POWER_OUTPUT_LOW` 683, `SHAPE_FADING` 0x0100 and the `_GreyScheme`
   color 0.

Usage: prepare_power.py [DIR]
"""
import json
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "power"

SOURCE_BODIES = (
    "PowerClass::PowerClass(void) :",
    "IsToRedraw(false),",
    "IsActive(false),",
    "FlashTimer(0),",
    "RecordedDrain(-1),",
    "RecordedPower(-1),",
    "PowerDir(0),",
    "DrainDir(0)",
    "FlashTimer = 0;",
    "PowerButton.X = POWER_X * RESFACTOR;",
    "PowerButton.Y = POWER_Y * RESFACTOR;",
    "PowerButton.Width = (POWER_WIDTH * RESFACTOR)-1;",
    "PowerButton.Height = POWER_HEIGHT * RESFACTOR;",
    'PowerShape = MFCD::Retrieve("POWER.SHP");',
    'PowerBarShape = MFCD::Retrieve("POWERBAR.SHP");',
    "if (complete || IsToRedraw) {",
    "BStart(BENCH_POWER);",
    "if (FlashTimer > 1 && ((FlashTimer % 3) & 0x01) != 0) {",
    "flags = flags | SHAPE_FADING;",
    "remap = Map.FadingRed;",
    "CC_Draw_Shape(PowerBarShape, 0, 240 * RESFACTOR, 88 * RESFACTOR, WINDOW_MAIN, flags | SHAPE_NORMAL | SHAPE_WIN_REL, remap);",
    "int bottom       = (POWER_Y + POWER_HEIGHT - 1) * RESFACTOR;",
    "power_height = Bound(power_height, 0, POWER_HEIGHT - 2);",
    "drain_height = Bound(drain_height, 0, POWER_HEIGHT - 2);",
    "int color1 = 3;",
    "int color2 = 4;",
    "color1 = 214;",
    "color2 = 211;",
    "color1 = 235;",
    "color2 = 230;",
    "bottom = (175*RESFACTOR)+1;",
    "LogicPage->Fill_Rect(245*RESFACTOR, bottom-power_height, 245*RESFACTOR+1, bottom, color2);",
    "LogicPage->Fill_Rect(246*RESFACTOR, bottom-power_height, 246*RESFACTOR+1, bottom, color1);",
    "CC_Draw_Shape(PowerShape, 0, (POWER_X * RESFACTOR)+RESFACTOR, bottom - (drain_height + (2 * RESFACTOR)), WINDOW_MAIN, flags | SHAPE_NORMAL, remap);",
    "int olddrain = DrainHeight;",
    "if (PlayerPtr->Power != RecordedPower) {",
    "PowerBounce			 = 12;",
    "PowerDir = -1;",
    "PowerDir = 1;",
    "if (FlashTimer > 0) {",
    "if (*list == REFRESH_SIDEBAR) {",
    "int num		= value/ POWER_STEP_LEVEL;",
    "retval  = retval + (((POWER_HEIGHT - 2) - retval) / POWER_STEP_FACTOR);",
    "retval = Bound(retval, 0, POWER_HEIGHT-2);",
    "if (!Map.IsSidebarActive) {",
    "Map.Override_Mouse_Shape(MOUSE_NORMAL);",
    "if (PlayerPtr->Power_Fraction() < 1 && PlayerPtr->Power > 0) {",
    "GadgetClass::Get_Color_Scheme()->Color",
    "FlashTimer = TICKS_PER_SECOND;",
)

STUB_NAMES = (
    "#define TRUE 1",
    "#define FALSE 0",
    "#define RESFACTOR 1",
    "#define ICON_PIXEL_W 24",
    "#define TICKS_PER_SECOND 15",
    "#define BStart(a)",
    "#define BEnd(a)",
    "#define REFRESH_SIDEBAR 32766",
    "#define TXT_POWER_OUTPUT      682",
    "#define TXT_POWER_OUTPUT_LOW  683",
    "#define SHAPE_NORMAL   0x0000",
    "#define SHAPE_WIN_REL  0x0010",
    "#define SHAPE_FADING   0x0100",
    "class GraphicViewPortClass {",
    "void Fill_Rect(int sx, int sy, int dx, int dy, unsigned char color);",
    "extern GraphicViewPortClass *LogicPage;",
    "class HouseClass {",
    "int Power_Fraction(void) const;",
    "class MFCD {",
    "static void const * Retrieve(char const *filename);",
    "void CC_Draw_Shape(",
    "int Bound(int original, int min, int max);",
    "class GadgetClass {",
    "static RemapControlType * Get_Color_Scheme(void);",
    "class RadarClass {",
    "void Flag_To_Redraw(bool complete=false);",
    "class MouseClass {",
    "static unsigned char FadingRed[256];",
    "extern MouseClass Map;",
    "extern HouseClass *PlayerPtr;",
    "void CNC_Record_Base(",
    "void CNC_Record_Draw(",
    "void CNC_Record_Fill(",
)

HEADER_NAMES = (
    "class PowerClass : public RadarClass",
    "PowerClass(void);",
    "void Flash_Power(void);",
    "PowerButtonClass(void) : GadgetClass(0,0,0,0,LEFTPRESS|LEFTRELEASE|LEFTHELD|LEFTUP|RIGHTPRESS,true) {};",
    "static PowerButtonClass PowerButton;",
    "POWER_X=10*ICON_PIXEL_W,",
    "POWER_Y= (88+9),",
    "POWER_HEIGHT=80,",
    "POWER_WIDTH=8,",
    "POWER_STEP_LEVEL=100,",
    "POWER_STEP_FACTOR=5",
    "uint32_t FlashTimer;",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route_umbrella(root: Path) -> bool:
    source = root / "power.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"', '#include "power.h"', text)
    if '#include "power.h"' not in new:
        raise SystemExit("prepare_power: the module no longer includes power.h")
    if new != text:
        source.write_text(new)
        return True
    return False


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    result = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-isystem", str(repo / "cpp" / "win32shim"),
         "-fsyntax-only", str(root / name)],
        capture_output=True, text=True, errors="replace", timeout=120)
    if result.returncode != 0:
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        raise SystemExit("prepare_power: %s does not compile to 0 errors: %s"
                         % (name, "\n".join(errors[:5])))


def assert_bodies(root: Path) -> None:
    source = (root / "power.cpp").read_text()
    header = (root / "power.h").read_text()
    stub_h = (root / "powerstub.h").read_text()

    if "function.h" in strip_comments(source):
        raise SystemExit("prepare_power: the umbrella is still included")
    if '#include "powerstub.h"' not in header:
        raise SystemExit("prepare_power: power.h no longer includes the stub")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_power: the shipped body `%s` is missing" % body)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_power: the stub is missing `%s`" % name)
    for name in HEADER_NAMES:
        if name not in header:
            raise SystemExit(
                "prepare_power: the module header is missing `%s`" % name)

    stripped = strip_comments(source)
    counts = (
        ("RadarClass::One_Time", 1),
        ("RadarClass::Init_Clear", 1),
        ("RadarClass::Draw_It", 1),
        ("RadarClass::AI", 1),
        ("RadarClass::Refresh_Cells", 1),
        ("Flag_To_Redraw(false)", 6),
        ("CC_Draw_Shape(", 3),
        ("Map.Help_Text(", 2),
    )
    for name, expected in counts:
        if stripped.count(name) != expected:
            raise SystemExit(
                "prepare_power: expected %d %s calls, found %d"
                % (expected, name, stripped.count(name)))

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "ccfile.h", "mixfile.h", "defines.h",
                      "radar.h", "display.h", "windows.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_power: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_power: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route_umbrella(root)
    compile_one(root, "power.cpp")
    compile_one(root, "powerstub.cpp")
    assert_bodies(root)
    # Bitfield manifest for normalize_cpp2rust --bitfields: scan the headers
    # this extraction compiles against. PowerClass's two 1-bit fields (in
    # separate runs) are lowered from this manifest by the normalize pass.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    manifest = []
    for name in ("power.h", "powerstub.h"):
        header = root / name
        if header.exists():
            manifest += scan_bitfields.scan(header)
    ok = [e for e in manifest
          if e["struct_name"] == "PowerClass" and e["status"] == "ok"]
    if len(ok) != 1:
        raise SystemExit(
            "prepare_power: expected one ok PowerClass bitfield entry, "
            "got %d" % len(ok))
    (root / "bitfields.json").write_text(json.dumps(manifest, indent=2) + "\n")

    print("prepare_power: umbrella routed at powerstub.h; 0 errors, 2 TUs, "
          "%d bodies verified%s"
          % (len(SOURCE_BODIES), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
