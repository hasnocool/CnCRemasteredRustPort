#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``drawmisc_w32_td`` translation needs.

The translation is otherwise clean: all twenty-two members are present.
One name needs the recorder seam lib.rs provides, and a re-translation
whose shape changed must fail loudly rather than silently lose it:

1. **Set_DD_Palette** is a stub declaration with no body in the closure;
   its one call (from Set_Palette_Range) becomes ``crate::Set_DD_Palette``,
   the recorder lib.rs defines (count + last palette pointer, read by
   the harness), mirroring drawmiscstub.cpp on the C++ side.

2. **CachedIcons init deref**: `__cpp2rust_init_globals` dereferences the
   500-entry `IconCacheClass` array, which is not `Copy`; the deref
   becomes a plain getter call (the getter forces the same lazy init).

3. **Win32 ``long`` pin**: ``Build_Fading_Table`` params,
   ``Buffer_To_Page`` return and ``LCW_Uncompress`` param/return are
   ``cnc_long``/``cnc_ulong`` (i32/u32) in the extraction (prepare
   transform 5); a re-translation widening them to i64/u64 fails loudly
   here.

Usage: patch_drawmisc_w32_td_output.py IN.rs OUT.rs
"""
import sys
from pathlib import Path

REQUIRED = (
    "pub struct GraphicViewPortClass",
    "pub struct IControl_Type",
    "pub unsafe fn Buffer_Draw_Line_26(",
    "pub unsafe fn Buffer_Fill_Rect_29(",
    "pub unsafe fn Buffer_Clear_30(",
    "pub unsafe fn Linear_Blit_To_Linear_31(",
    "pub unsafe fn Linear_Scale_To_Linear_32(",
    "pub unsafe fn Init_Stamps_36(",
    "pub unsafe fn Buffer_Draw_Stamp_37(",
    "pub unsafe fn Buffer_Draw_Stamp_Clip_38(",
    "pub unsafe fn Buffer_Remap_39(",
    "pub unsafe fn Apply_XOR_Delta_40(",
    "pub unsafe fn Apply_XOR_Delta_To_Page_Or_Viewport_44(",
    "pub unsafe fn XOR_Delta_Buffer_45(",
    "pub unsafe fn Copy_Delta_Buffer_46(",
    "pub unsafe fn Build_Fading_Table_47(",
    "mut color: i32,",
    "mut frac: i32,",
    "pub unsafe fn Set_Palette_Range_48(",
    "pub unsafe fn Bump_Color_50(",
    "pub unsafe fn Buffer_Put_Pixel_51(",
    "pub unsafe fn Clip_Rect_52(",
    "pub unsafe fn Confine_Rect_53(",
    "pub unsafe fn LCW_Uncompress_54(",
    "mut length_: u32,",
    "pub unsafe fn Buffer_To_Page_55(",
    "pub unsafe fn Buffer_Get_Pixel_56(",
)

FORBIDDEN = (
    "Set_DD_Palette_49",
    "LazyCell",
    "libcc2rs",
    "mut color: i64,",
    "mut frac: i64,",
    "mut length_: u64,",
)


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
            raise SystemExit(f"patch_drawmisc_w32_td_output: {name!r} missing from the translation")

    n = text.count("Set_DD_Palette_49(palette)")
    if n != 1:
        raise SystemExit(f"patch_drawmisc_w32_td_output: expected 1 Set_DD_Palette call, found {n}")
    text = text.replace("Set_DD_Palette_49(palette)", "crate::Set_DD_Palette(palette)")
    n = text.count("*CachedIcons_2_get();")
    if n != 1:
        raise SystemExit(f"patch_drawmisc_w32_td_output: expected 1 CachedIcons init deref, found {n}")
    text = text.replace("*CachedIcons_2_get();", "let _ = CachedIcons_2_get();")
    seg = text.split("pub unsafe fn Buffer_To_Page_55(", 1)[1].split("pub unsafe fn", 1)[0]
    if ") -> i32 {" not in seg:
        raise SystemExit("patch_drawmisc_w32_td_output: Buffer_To_Page_55 return widened past i32")
    seg = text.split("pub unsafe fn LCW_Uncompress_54(", 1)[1].split("pub unsafe fn", 1)[0]
    if ") -> u32 {" not in seg:
        raise SystemExit("patch_drawmisc_w32_td_output: LCW_Uncompress_54 return widened past u32")

    code = code_without_comments(text)
    for name in FORBIDDEN:
        if name in code:
            raise SystemExit(f"patch_drawmisc_w32_td_output: {name!r} survived the patch")

    dest.write_text(text)
    print(f"patch_drawmisc_w32_td_output: {len(text)} bytes written to {dest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
