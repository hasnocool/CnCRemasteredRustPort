#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``miscasm_td`` translation needs.

The translation is otherwise clean: all twenty-two functions are present and
the 32-bit `long` pin survived (`i32` parameters throughout). Two names
need the recorder seam lib.rs provides, and a re-translation whose shape
changed must fail loudly rather than silently lose them:

1. **CurrentPalette** is shipped as an unsized extern array
   (`extern "C" unsigned char CurrentPalette[]`), which cpp2rust lowers
   to a LazyCell the normaliser does not rewrite. The two uses become
   `crate::current_palette_ptr()`, over lib.rs's 768-byte static.
2. **Set_DD_Palette** is a stub declaration with no body in the closure;
   its one call becomes `crate::Set_DD_Palette`, the recorder lib.rs
   defines (count + last palette pointer, read by the harness).

Usage: patch_miscasm_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

REQUIRED = (
    "pub struct GraphicViewPortClass",
    "pub unsafe fn Mem_Copy_3(",
    "pub unsafe fn Distance_Coord_4(",
    "pub unsafe fn Desired_Facing16_5(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> i32",
    "pub unsafe fn Desired_Facing256_7(",
    "pub unsafe fn Desired_Facing8_8(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) -> i32",
    "pub unsafe fn Cardinal_To_Fixed_10(mut base: u32, mut cardinal: u32) -> u32",
    "pub unsafe fn Fixed_To_Cardinal_11(mut base: u32, mut fixed: u32) -> u32",
    "pub unsafe fn Set_Bit_12(",
    "pub unsafe fn Get_Bit_13(",
    "pub unsafe fn First_True_Bit_14(",
    "pub unsafe fn First_False_Bit_15(",
    "pub unsafe fn Bound_16(mut original: i32, mut min: i32, mut max: i32) -> i32",
    "pub unsafe fn Coord_Cell_17(mut coord: u32) -> i16",
    "pub unsafe fn Shake_Screen_18(mut shakes: i32)",
    "pub unsafe fn Conquer_Build_Fading_Table_19(",
    "pub unsafe fn Reverse_Long_20(mut number: i32) -> i32",
    "pub unsafe fn Reverse_Short_21(mut number: i16) -> i16",
    "pub unsafe fn Swap_Long_22(mut number: i32) -> i32",
    "pub unsafe fn strtrim_23(",
    "pub unsafe fn Fat_Put_Pixel_24(",
    "pub unsafe fn Calculate_CRC_25(mut buffer: *mut c_void, mut length: i32) -> i32",
    "pub unsafe fn Set_Palette_Range_26(mut palette: *mut c_void)",
)

FORBIDDEN = (
    "CurrentPalette_0",
    "Set_DD_Palette_27",
    "LazyCell",
    "libcc2rs",
)

PALETTE_EXPR = "((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0)).as_mut_ptr()"


def code_without_comments(text: str) -> str:
    return "\n".join(
        line for line in text.split("\n") if not line.lstrip().startswith("///")
    )


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for name in REQUIRED:
        if name not in text:
            raise SystemExit(f"patch_miscasm_td_output: {name!r} missing from the translation")

    pat = re.compile(re.escape(PALETTE_EXPR) + r"\s*as \*mut c_void\)")
    n = len(pat.findall(text))
    if n != 2:
        raise SystemExit(f"patch_miscasm_td_output: expected 2 CurrentPalette uses, found {n}")
    text = pat.sub("(crate::current_palette_ptr() as *mut c_void)", text)

    n = text.count("Set_DD_Palette_27(palette)")
    if n != 1:
        raise SystemExit(f"patch_miscasm_td_output: expected 1 Set_DD_Palette call, found {n}")
    text = text.replace("Set_DD_Palette_27(palette)", "crate::Set_DD_Palette(palette)")

    code = code_without_comments(text)
    for name in FORBIDDEN:
        if name in code:
            raise SystemExit(f"patch_miscasm_td_output: {name!r} survived the patch")

    dest.write_text(text)
    print(f"patch_miscasm_td_output: {len(text)} bytes written to {dest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
