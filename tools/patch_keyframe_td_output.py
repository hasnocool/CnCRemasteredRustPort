#!/usr/bin/env python3
"""Assert the shape and every shipped constant of the ``keyframe_td`` translation.

``TIBERIANDAWN/KEYFRAME.CPP`` builds a keyframe shape out of a compressed data
block and caches the uncompressed frames in two buffers. The hazard is the
Red Alert twin (``REDALERT/2KEYFRAM.CPP``): same functions, **different
constants**. A constant carried over from Red Alert still compiles and still
returns plausible-looking frames, and it is the wrong buffer size. What this
post-pass asserts:

* ``BigShapeBufferLength`` = ``12000*1024`` (= 12288000), not Red Alert's
  ``8000000``;
* ``TheaterShapeBufferLength`` = ``1000*1024`` (= 1024000), not Red Alert's
  ``4000000``;
* ``TheaterSlotsUsed`` starts at ``1000`` and ``KeyFrameSlots`` is 1500 wide;
* ``SUBFRAMEOFFS`` is 7, so ``Build_Frame``'s offset array is ``[u32; 7]``
  (pinned ``cnc_ulong``; pre-pin LP64 ``unsigned long`` gave ``[u64; 7]``);
* ``UNCOMPRESS_MAGIC_NUMBER`` is ``56789``;
* the ``KeyFrameType`` flag bits;
* ``Check_Use_Compressed_Shapes`` still asks ``GlobalMemoryStatus`` (the Red
  Alert twin hardcodes true under ``#if (1)`` and never calls it).

Any disagreement exits non-zero and *names the constant*, so the failure probe
(inject a wrong value into the stub, re-run the regen) proves the assertion
rather than merely proving the build.

Usage: patch_keyframe_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The functions the shipped source defines, with the exact signatures and
# cpp2rust numeric suffixes the extraction produces. A suffix shifts only if
# the closure stub grows, and this is the assertion that catches that.
SIGNATURES = (
    "pub unsafe fn Get_Shape_Header_Data_19(mut ptr: *mut c_void) -> *mut c_void",
    "pub unsafe fn Get_Last_Frame_Length_20() -> i32",
    "pub unsafe fn Reset_Theater_Shapes_21()",
    "pub unsafe fn Reallocate_Big_Shape_Buffer_22()",
    "pub unsafe fn Check_Use_Compressed_Shapes_25()",
    "pub unsafe fn Disable_Uncompressed_Shapes_27()",
    "pub unsafe fn Enable_Uncompressed_Shapes_28()",
    "pub unsafe fn Build_Frame_29(",
    "pub unsafe fn Get_Build_Frame_Count_37(mut dataptr: *const c_void) -> u16",
    "pub unsafe fn Get_Build_Frame_X_38(mut dataptr: *const c_void) -> u16",
    "pub unsafe fn Get_Build_Frame_Y_39(mut dataptr: *const c_void) -> u16",
    "pub unsafe fn Get_Build_Frame_Width_40(mut dataptr: *const c_void) -> u16",
    "pub unsafe fn Get_Build_Frame_Height_41(mut dataptr: *const c_void) -> u16",
    "pub unsafe fn Get_Build_Frame_Palette_42(",
)

# Red Alert twin 2KEYFRAM's constants and shape. None may appear here: a
# translation that picked up the Red Alert buffer sizes compiles and runs, and
# is the wrong unit.
NOT_THIS_UNIT = (
    "8000000",   # RA INITIAL_BIG_SHAPE_BUFFER_SIZE
    "4000000",   # RA THEATER_BIG_SHAPE_BUFFER_SIZE
    "2000000",   # RA Reallocate increment
)

# Every `KeyFrameType` enumerator, with the shipped value.
KF_VALUES = (
    ("KF_NUMBER", 8),
    ("KF_UNCOMP", 16),
    ("KF_DELTA", 32),
    ("KF_KEYDELTA", 64),
    ("KF_KEYFRAME", 128),
    ("KF_MASK", 240),
)


# cpp2rust lowers the external closure as free functions/globals. They are real
# external units (`MEM_COPY.ASM`, `LCWUNCMP.CPP`, `WSA.H`, the allocator), so
# the translation cannot define them; the harness supplies the same stand-ins on
# both sides. These definitions make the crate link, and the differential tests
# never reach them (they read headers and the invalid-input guards only).
SHIMS = '''
// --- external closure stand-ins -------------------------------------------
// `MEMFLAG.H`'s `Memory_Error` hook and `EXTERNS.H`'s handler.
pub static mut Memory_Error_1: Option<unsafe extern "C" fn()> = None;
// `EXTERNS.H`'s global frame counter.
pub static mut Frame_2: i64 = 0;

#[no_mangle]
pub unsafe extern "C" fn Memory_Error_Handler_24() {}

#[no_mangle]
pub unsafe extern "C" fn Resize_Alloc_23(_ptr: *mut c_void, _size: u32) -> *mut c_void {
    std::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn GlobalMemoryStatus_26(_lpBuffer: *mut _MEMORYSTATUS) {}

#[no_mangle]
pub unsafe extern "C" fn Alloc_30(_size: u32, _flags: i32) -> *mut c_void {
    std::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn CCDebugString_33(_string: *mut c_char) {}

// Pinned: size/length args are cnc_ulong (u32); pre-pin LP64 gave u64.
#[no_mangle]
pub unsafe extern "C" fn Mem_Copy_34(_source: *const c_void, _dest: *mut c_void,
                                     _bytes: u32) {}

#[no_mangle]
pub unsafe extern "C" fn LCW_Uncompress_35(_source: *mut c_void, _dest: *mut c_void,
                                           _length: u32) -> u32 { 0 }

#[no_mangle]
pub unsafe extern "C" fn Apply_XOR_Delta_36(_source: *mut c_char,
                                            _delta: *mut c_char) -> u32 { 0 }
'''


def require(text: str, needle: str, message: str) -> None:
    if needle not in text:
        raise SystemExit("patch_keyframe_td_output: " + message)


def require_constant(text: str, name: str, value: int) -> None:
    pattern = r"KeyFrameType_%s\s*:\s*KeyFrameType\s*=\s*%d\s*;" % (name, value)
    if not re.search(pattern, text):
        raise SystemExit(
            "patch_keyframe_td_output: KeyFrameType_%s is not %d "
            "(the Red Alert twin's value is wrong here)" % (name, value))


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_keyframe_td_output.py IN.rs OUT.rs")
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    text = src.read_text()

    for sig in SIGNATURES:
        require(text, sig, f"missing signature: {sig}")

    # Buffer sizes: the Tiberian Dawn constants, not Red Alert's.
    require(text, "(((12000) * (1024)) as u32)",
            "BigShapeBufferLength is not 12000*1024 (Red Alert uses 8000000)")
    require(text, "(((1000) * (1024)) as u32)",
            "TheaterShapeBufferLength is not 1000*1024 (Red Alert uses 4000000)")

    # Slot table width and theatre start.
    require(text, "[*mut *mut c_char; 1500]",
            "KeyFrameSlots is not MAX_SLOTS=1500 wide")
    require(text, "KeyFrameSlots_15_SyncCell(unsafe {  [std::ptr::null_mut(); 1500]",
            "KeyFrameSlots initialiser is not 1500 null slot pointers")
    if not re.search(r"TheaterSlotsUsed_17_SyncCell\(unsafe \{\s*1000\s*\}\)", text):
        raise SystemExit(
            "patch_keyframe_td_output: TheaterSlotsUsed does not start at "
            "THEATER_SLOT_START=1000")

    # SUBFRAMEOFFS = 7, the offset array in Build_Frame.
    # Pinned: `unsigned long offset[7]` -> cnc_ulong, so `[u32; 7]`
    # (pre-pin LP64: `[u64; 7]`).
    require(text, "let mut offset: [u32; 7] = [0_u32; 7];",
            "Build_Frame's offset array is not [u32; 7] (SUBFRAMEOFFS=7)")

    # UNCOMPRESS_MAGIC_NUMBER = 56789, and the write-back is the same value.
    require(text, "!= (56789)",
            "UNCOMPRESS_MAGIC_NUMBER comparison is not 56789")
    require(text, "(*keyfr).x = 56789_u16;",
            "UNCOMPRESS_MAGIC_NUMBER write is not 56789")

    # The flag bits.
    for name, value in KF_VALUES:
        require_constant(text, name, value)

    # Check_Use_Compressed_Shapes calls GlobalMemoryStatus; Red Alert's twin
    # hardcodes true under `#if (1)` and never does.
    require(text, "UseBigShapeBuffer_5_get", "UseBigShapeBuffer accessor suffix shifted")
    require(text, "GlobalMemoryStatus_26(",
            "Check_Use_Compressed_Shapes does not call GlobalMemoryStatus "
            "(this is the Red Alert twin's hardcoded-true shape)")

    # None of the Red Alert twin's constants may appear.
    for bad in NOT_THIS_UNIT:
        if bad in text:
            raise SystemExit(
                "patch_keyframe_td_output: Red Alert twin constant %s leaked in" % bad)

    # The two external globals are lowered as plain `static mut` (they are
    # defined by the shims below, not by this unit), so their `LazyCell`
    # accessor wrapper is stripped to the direct read the shim provides.
    for name in ("Memory_Error_1", "Frame_2"):
        wrapped = "(*std::cell::LazyCell::force_mut(&mut *&raw mut %s))" % name
        if wrapped in text:
            text = text.replace(wrapped, "(%s)" % name)

    # `new char *[frames]` lowers to a `Box::leak`, which is a `&mut [..]`; the
    # slot table element is a `*mut *mut c_char`, so the leaked slice is cast to
    # its first element pointer, which is what the C++ array decay does.
    box_block = """(*KeyFrameSlots_15_get_mut())
                [((*keyfr).y) as usize] = Box::leak(
                (0..((*keyfr).frames as usize))
                    .map(|_| std::ptr::null_mut())
                    .collect::<Box<[*mut c_char]>>(),
            );"""
    if box_block in text:
        text = text.replace(
            box_block,
            box_block[:-1] + " as *mut [*mut c_char] as *mut *mut c_char;",
        )
    else:
        raise SystemExit("patch_keyframe_td_output: slot allocation block not found")

    # Append the closure stand-ins once.
    if "fn Mem_Copy_34" not in text:
        text = text.rstrip() + "\n" + SHIMS
        for name in ("Memory_Error_1", "Frame_2", "Memory_Error_Handler_24",
                     "Resize_Alloc_23", "GlobalMemoryStatus_26", "Alloc_30",
                     "CCDebugString_33", "Mem_Copy_34", "LCW_Uncompress_35",
                     "Apply_XOR_Delta_36"):
            require(text, name, f"closure shim {name} lost after append")

    dst.write_text(text)
    print(f"patch_keyframe_td_output: {len(text)} bytes, all assertions passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())