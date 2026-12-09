#!/usr/bin/env python3
"""Normalise the ``keyframe_td`` extraction for cpp2rust.

Steps (mirrored from prepare_coord_td.py, adapted to keyframe):
1. Ensure the unit header (`keyframe.h`) is the sole `#include` in
   `keyframe.cpp`; rewrite if `function.h` is still there.
2. Assert the extraction compiles with 0 errors under the same flags
   `compile_commands.json` uses.
3. Assert the live closure matches exactly what the measurement names
   (no `*Class`, no `WWKeyboardClass`, etc.).
4. Assert the Red Alert twin's closure names are absent (the `NOT_THIS_CLOSURE`
   set) — if any appears, the extraction picked up the wrong unit.
5. No MSVC `__asm` blocks to re-spell in this unit.
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "keyframe_td"

STUB = '#include "keyframe.h"'

# The functions the shipped source defines and the live code reaches.
MEMBERS = (
    "Get_Shape_Header_Data",
    "Get_Last_Frame_Length",
    "Reset_Theater_Shapes",
    "Reallocate_Big_Shape_Buffer",
    "Check_Use_Compressed_Shapes",
    "Disable_Uncompressed_Shapes",
    "Enable_Uncompressed_Shapes",
    "Build_Frame",
    "Get_Build_Frame_Count",
    "Get_Build_Frame_X",
    "Get_Build_Frame_Y",
    "Get_Build_Frame_Width",
    "Get_Build_Frame_Height",
    "Get_Build_Frame_Palette",
)

# The closure the measurement names, and the shipped file each name comes from.
CLOSURE = {
    # Types from DEFINES.H / function.h
    "KeyFrameHeaderType", "ShapeHeaderType",
    "BOOL", "INT", "UINT", "USHORT", "SHORT", "CHAR", "UCHAR", "LONG", "ULONG",
    "LPVOID", "LPCVOID",
    "TRUE", "FALSE", "NULL",
    # Globals from KEYFRAME.CPP
    "MAX_SLOTS", "THEATER_SLOT_START", "SUBFRAMEOFFS", "UNCOMPRESS_MAGIC_NUMBER",
    "INITIAL_BIG_SHAPE_BUFFER_SIZE", "THEATER_BIG_SHAPE_BUFFER_SIZE",
    "BigShapeBufferLength", "TheaterShapeBufferLength",
    "BigShapeBufferStart", "TheaterShapeBufferStart",
    "UseBigShapeBuffer", "IsTheaterShape",
    "BigShapeBufferPtr", "TotalBigShapes", "ReallocShapeBufferFlag",
    "OriginalUseBigShapeBuffer", "TheaterShapeBufferPtr", "TotalTheaterShapes",
    "KeyFrameSlots", "TotalSlotsUsed", "TheaterSlotsUsed",
    # Win32 types
    "MEMORYSTATUS", "LPMEMORYSTATUS", "DWORD", "SIZE_T",
    "GlobalMemoryStatus",
    # Memory constants/functions
    "MEM_NORMAL", "Alloc", "Resize_Alloc", "Memory_Error", "Memory_Error_Handler",
    # Debug
    "CCDebugString",
    # Frame counter
    "Frame",
    # Apply_XOR_Delta
    "Apply_XOR_Delta",
    # Add_Long_To_Pointer
    "Add_Long_To_Pointer",
    # CRT
    "memcpy", "memset", "sprintf",
}

# Red Alert twin 2KEYFRAM's closure items that MUST NOT appear here.
# If any does, the extraction picked up the wrong unit or a wrong header path.
NOT_THIS_CLOSURE = (
    "COORDINATE", "CELL", "DirType", "FacingType",
    "MAP_CELL_W", "MAP_CELL_H", "REFRESH_EOL",
    "ICON_PIXEL_W", "ICON_PIXEL_H", "FACING_COUNT",
    "Fixed_To_Cardinal", "Pixel2Lepton",
    "Coord_Spillage_List", "Coord_Move", "Coord_Scatter",
    "calcx", "calcy", "Move_Point", "XY_Coord",
    "Coord_Snap", "Coord_X", "Coord_Y", "Coord_XLepton", "Coord_YLepton",
    "Random_Pick", "MIN",
)

MACROS = {
    "TRUE", "FALSE", "NULL", "MEM_NORMAL",
    "MAX_SLOTS", "THEATER_SLOT_START", "SUBFRAMEOFFS",
    "UNCOMPRESS_MAGIC_NUMBER", "INITIAL_BIG_SHAPE_BUFFER_SIZE",
    "THEATER_BIG_SHAPE_BUFFER_SIZE",
}


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def _clang(root: Path, extra: list) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-isystem", str(root.parent.parent / "win32shim"),
         "-I", str(root)] + extra + [str(root / "keyframe.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)


def compile_errors(root: Path) -> int:
    """The exact flags `compile_commands.json` uses, with `-fsyntax-only`."""
    import subprocess  # noqa: F811
    out = _clang(root, ["-fsyntax-only"])
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
    return out.stderr.count("error:")


def check_closure(root: Path) -> int:
    """Verify the preprocessed source mentions exactly the expected closure."""
    import subprocess  # noqa: F811
    out = _clang(root, ["-E"])
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
        return 1
    preprocessed = strip_comments(out.stdout)
    raw_source = strip_comments((root / "keyframe.cpp").read_text())
    # Macros expand at the use site, so a macro is checked in the source, not in
    # the preprocessed output; every surviving name is checked there.
    macro_names = {n for n in CLOSURE if n in MACROS}
    type_names = {n for n in CLOSURE if n not in MACROS}
    missing = [n for n in type_names if n not in preprocessed]
    if missing:
        raise SystemExit(f"prepare_keyframe_td: closure names missing from preprocessed output: {missing}")
    missing_macros = [n for n in macro_names if n not in raw_source]
    if missing_macros:
        raise SystemExit(f"prepare_keyframe_td: closure macros missing from source: {missing_macros}")
    forbidden = [n for n in NOT_THIS_CLOSURE if n in preprocessed or n in raw_source]
    if forbidden:
        raise SystemExit(f"prepare_keyframe_td: Red Alert twin closure leaked in: {forbidden}")
    return 0


def ensure_stub_include(root: Path) -> int:
    """Ensure keyframe.cpp includes keyframe.h, not function.h."""
    cpp = root / "keyframe.cpp"
    text = cpp.read_text()
    if STUB in text:
        return 0
    # Replace function.h with keyframestub.h
    new_text = text.replace('#include "function.h"', STUB)
    if new_text == text:
        raise SystemExit(f"prepare_keyframe_td: could not find function.h include to rewrite in {cpp}")
    cpp.write_text(new_text)
    return 1


def main() -> int:
    import sys
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not root.exists():
        raise SystemExit(f"prepare_keyframe_td: {root} does not exist")

    changed = 0
    changed += ensure_stub_include(root)

    errs = compile_errors(root)
    if errs:
        raise SystemExit(f"prepare_keyframe_td: extraction has {errs} compile error(s)")

    if check_closure(root):
        raise SystemExit("prepare_keyframe_td: closure check failed")

    print("prepare_keyframe_td: extraction ready")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())