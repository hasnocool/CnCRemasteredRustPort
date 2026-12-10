#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn ``SidebarGlyphxClass`` translation.

1. **The flattened prefix.** cpp2rust follows only the direct fields, so
   ``TechnoTypeClass`` (derived from ``ObjectTypeClass``) lacks ``CameoData``
   and ``Cost`` -- the fields ``Stub_Set_Tech_Cost/Cameo`` write. The shipped
   prefix is restored, in declaration order.

Usage: patch_sidebarglyphx.py IN.rs OUT.rs
"""
import sys
from pathlib import Path

TECHNO_OLD = """pub struct TechnoTypeClass {
    pub Remap: i32,
}"""

TECHNO_NEW = """pub struct TechnoTypeClass {
    pub CameoData: *const std::ffi::c_void,
    pub Cost: i32,
    pub Remap: i32,
}"""


def main() -> int:
    src = Path(sys.argv[1]).read_text()
    if TECHNO_OLD not in src:
        raise SystemExit("patch_sidebarglyphx_td: TechnoTypeClass shape not found")
    src = src.replace(TECHNO_OLD, TECHNO_NEW, 1)
    # `SidebarPlayerPtr` is C++-private; the crate's safe API and C ABI must
    # read/write it (Init_Clear target, Code/Decode_Pointers tag), so the
    # generated field is widened to pub.
    priv = "    SidebarPlayerPtr: *mut HouseClass,"
    if priv not in src:
        raise SystemExit("patch_sidebarglyphx_td: SidebarPlayerPtr field not found")
    src = src.replace(priv, "    pub SidebarPlayerPtr: *mut HouseClass,", 1)
    # Shipped `memcpy` shifts the buildables array over itself in Recalc
    # (`SIDEBARGlyphx.CPP:517`); the translator emits the non-overlapping
    # intrinsic, which aborts on that overlap. `ptr::copy` is memcpy.
    n = src.count("::std::ptr::copy_nonoverlapping")
    if n == 0:
        raise SystemExit("patch_sidebarglyphx_td: no memcpy sites found")
    src = src.replace("::std::ptr::copy_nonoverlapping", "::std::ptr::copy")
    # `StripClass` derives from `StageClass` (`STAGE.H:59-79`: Stage/Timer/
    # Rate first). cpp2rust drops the base fields, shrinking the strip by
    # 16 bytes -- observable in the shipped raw Save/Load size. Restore the
    # flattened prefix in the struct and its Default.
    strip_old = """pub struct SidebarGlyphxClass_StripClass {
    pub ParentSidebar: *mut SidebarGlyphxClass,"""
    strip_new = """pub struct SidebarGlyphxClass_StripClass {
    pub Stage: i32,
    pub Timer: i32,
    pub Rate: i32,
    pub ParentSidebar: *mut SidebarGlyphxClass,"""
    if strip_old not in src:
        raise SystemExit("patch_sidebarglyphx_td: StripClass struct not found")
    src = src.replace(strip_old, strip_new, 1)
    def_old = """            SidebarGlyphxClass_StripClass {
                ParentSidebar: std::ptr::null_mut(),"""
    def_new = """            SidebarGlyphxClass_StripClass {
                Stage: 0_i32,
                Timer: 0_i32,
                Rate: 0_i32,
                ParentSidebar: std::ptr::null_mut(),"""
    # TD translation derives Default (fields default to 0), so the explicit
    # Default body only exists in some translator outputs; patch it if present.
    if def_old in src:
        src = src.replace(def_old, def_new, 1)
    Path(sys.argv[2]).write_text(src)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
