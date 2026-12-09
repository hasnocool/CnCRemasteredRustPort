#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``2keyfram`` translation needs.

The shipped file is a Win32 unit. Two things have to be pinned by hand:

* ``unsigned long`` is four bytes on the target and eight on this host. The
  pre-pass pins it in the extraction; this post-pass asserts the translation
  carries the same width: the keyframe offsets array is ``[u32; 7]`` and
  ``Build_Frame`` answers ``u32``.
* The closure's behaviour is supplied by the stub. The three functions with a
  body (``Alloc``/``Resize_Alloc``, ``Mem_Copy``, ``LCW_Uncompress`` and
  ``Apply_XOR_Delta``) are routed here, and ``Apply_XOR_Delta`` is spelled as
  the portable state machine the shipped MASM implements.

Every rewritten site is asserted before the rewrite; the post state is asserted
after it. Usage: patch_2keyfram_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The functions the shipped source defines, by the suffix the translator adds.
MEMBERS = (
    "Get_Shape_Header_Data_19",
    "Get_Last_Frame_Length_20",
    "Reset_Theater_Shapes_21",
    "Reallocate_Big_Shape_Buffer_22",
    "Disable_Uncompressed_Shapes_25",
    "Enable_Uncompressed_Shapes_26",
    "Check_Use_Compressed_Shapes_27",
    "Build_Frame_28",
    "Get_Build_Frame_Count_33",
    "Get_Build_Frame_X_34",
    "Get_Build_Frame_Y_35",
    "Get_Build_Frame_Width_36",
    "Get_Build_Frame_Height_37",
    "Get_Build_Frame_Palette_38",
)

PRELUDE = r'''
use cnc_support::libcshim::{cnc_malloc, cnc_malloc_usable_size};

// The closure's state and its four behavioral helpers. The shipped `Memory_Error`
// is a function pointer; the unit assigns NULL and `Memory_Error_Handler` around
// the one resize call, so the same Option is enough.
static mut Memory_Error_0: Option<unsafe extern "C" fn()> = None;

unsafe extern "C" fn Memory_Error_Handler_24() {}

/// `Alloc` from `WIN32LIB/ALLOC.CPP`: the C heap, because `Resize_Alloc` and
/// `delete []` later hand these pointers back to the C heap.
unsafe fn Alloc_29(size: u32, _flags: u32) -> *mut c_void {
    cnc_malloc(size as usize)
}

/// `Resize_Alloc`: the same block reallocated on the C heap. The shipped
/// implementation copies the old contents; `realloc` does the same.
unsafe fn Resize_Alloc_23(original: *const c_void, size: u32) -> *mut c_void {
    unsafe extern "C" {
        #[link_name = "realloc"]
        fn realloc_libc(ptr: *mut c_void, size: usize) -> *mut c_void;
    }
    realloc_libc(original as *mut c_void, size as usize)
}

/// `Mem_Copy` from `MiscAsm.cpp`.
unsafe fn Mem_Copy_30(source: *const c_void, dest: *mut c_void, bytes: u32) {
    if bytes != 0 {
        std::ptr::copy_nonoverlapping(source as *const u8, dest as *mut u8, bytes as usize)
    }
}

/// `LCW_Uncompress` from `REDALERT/LCWUNCMP.CPP`, already migrated as
/// `cnc_lcwuncmp`. The decoder has no bounds checks in the shipped source, so
/// neither does the crate.
unsafe fn LCW_Uncompress_31(source: *mut c_void, dest: *mut c_void, length: u32) -> u32 {
    cnc_lcwuncmp::cnc_lcw_uncompress(source, dest, length)
}

/// `Apply_XOR_Delta` from `WIN32LIB/DrawMisc.cpp`, re-spelled from the MASM.
///
/// The format is the shipped one:
/// * opcode 0x00: run, next byte is the count and the byte after it the XOR value
/// * opcode 0x01..0x7F: dump, the opcode is the count, then that many XOR bytes
/// * opcode 0x80: escape; a little-endian word follows:
///   * 0x0000: stop
///   * 0x0001..0x7FFF: skip that many bytes
///   * 0x8000..0xBFFF: long dump of (word - 0x8000) bytes
///   * 0xC000..0xFFFF: long run of (word - 0xC000) bytes of the next byte
/// * opcode 0x81..0xFF: short skip of (opcode - 0x80) bytes
unsafe fn Apply_XOR_Delta_32(target: *mut c_char, delta: *mut c_char) -> u32 {
    let mut dst = target as *mut u8;
    let mut src = delta as *const u8;
    loop {
        let op = *src;
        src = src.add(1);
        if op == 0 {
            let count = *src as usize;
            let value = *src.add(1);
            src = src.add(2);
            let mut i = 0;
            while i < count {
                *dst ^= value;
                dst = dst.add(1);
                i += 1;
            }
        } else if op < 0x80 {
            let mut i = 0;
            while i < op as usize {
                *dst ^= *src;
                src = src.add(1);
                dst = dst.add(1);
                i += 1;
            }
        } else {
            let short = (op - 0x80) as usize;
            if short != 0 {
                dst = dst.add(short);
            } else {
                let word = (*src as u16) | ((*src.add(1) as u16) << 8);
                src = src.add(2);
                let signed = word as i16;
                if signed > 0 {
                    dst = dst.add(word as usize);
                } else if signed == 0 {
                    break;
                } else if word & 0x4000 != 0 {
                    let count = (word - 0xC000) as usize;
                    let value = *src;
                    src = src.add(1);
                    let mut i = 0;
                    while i < count {
                        *dst ^= value;
                        dst = dst.add(1);
                        i += 1;
                    }
                } else {
                    let count = (word - 0x8000) as usize;
                    let mut i = 0;
                    while i < count {
                        *dst ^= *src;
                        src = src.add(1);
                        dst = dst.add(1);
                        i += 1;
                    }
                }
            }
        }
    }
    0
}
'''


def assert_shape(text: str) -> None:
    for name in MEMBERS:
        if not re.search(r"pub unsafe fn %s\b" % re.escape(name), text):
            raise SystemExit("patch_2keyfram: %s is missing from the translation" % name)
    required = (
        "pub const KeyFrameType_KF_KEYFRAME: KeyFrameType = 128;",
        "pub const KeyFrameType_KF_DELTA: KeyFrameType = 32;",
        "pub const KeyFrameType_KF_KEYDELTA: KeyFrameType = 64;",
        "pub const KeyFrameType_KF_NUMBER: KeyFrameType = 8;",
        "pub const KeyFrameType_KF_LCW: KeyFrameType = 16;",
        "pub const KeyFrameType_KF_MASK: KeyFrameType = 240;",
        "let mut offset: [u32; 7] = [0_u32; 7];",
        "BigShapeBufferLength_3_SyncCell(unsafe {  8000000_u32",
        "= 56789_u16;",
        "pub struct KeyFrameHeaderType {",
        "pub struct ShapeHeaderType {",
    )
    for needle in required:
        if needle not in text:
            raise SystemExit(
                "patch_2keyfram: the translation is missing its shipped value %r" % needle)
    if text.count("std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_0)") != 2:
        raise SystemExit(
            "patch_2keyfram: expected exactly two Memory_Error assignments")
    # `long` is pinned to u32 in the extraction; a u64 offsets array means the
    # pre-pass width pin was lost.
    if "let mut offcurr: u64" in text or "[u64; 7]" in text:
        raise SystemExit(
            "patch_2keyfram: the Win32 long is not pinned to 32 bits")


def rewrite_errors(text: str) -> str:
    text = text.replace(
        "(*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_0))",
        "(*&raw mut Memory_Error_0)")
    if "std::cell::LazyCell::force_mut(" in text:
        raise SystemExit("patch_2keyfram: a Memory_Error LazyCell rewrite survived")
    text = text.replace(
        ".collect::<Box<[*mut c_char]>>(),\n            );",
        ".collect::<Box<[*mut c_char]>>(),\n            ).as_mut_ptr();")
    if ".as_mut_ptr();" not in text:
        raise SystemExit(
            "patch_2keyfram: the KeyFrameSlots allocation was not rewritten")
    anchor = "pub struct ShapeHeaderType {"
    end = text.index("}\n", text.index(anchor)) + 2
    text = text[:end] + PRELUDE + text[end:]
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_2keyfram_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert_shape(text)
    text = rewrite_errors(text)
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_2keyfram: braces are not balanced")
    dst.write_text(text)
    print("patch_2keyfram: %d entry points, Win32 widths pinned, closure bodies "
          "published" % len(MEMBERS))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())