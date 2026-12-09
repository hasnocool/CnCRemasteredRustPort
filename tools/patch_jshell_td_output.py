#!/usr/bin/env python3
"""Assert the shape and every shipped value of the ``jshell_td`` translation.

``TIBERIANDAWN/JSHELL.CPP`` is the tiny shell around three things: the 3x3
radar icon, the window rectangle table, and the two translucent (fading) table
builders, plus the load-and-decompress helpers and the fatal handler. The
translated file is small, so there is nothing to flatten, hoist or re-bind.

What this post-pass does:

* asserts every one of the unit's eight functions and the three shapes it
  defines (``IControl_Type`` 24 bytes, ``CompHeaderType`` 8 bytes,
  ``TLucentType`` 4 bytes) before touching anything;
* asserts the Win32 ``long`` was pinned to 32 bits: ``Load_Uncompress`` and
  ``Translucent_Table_Size`` answer ``i32``, and the translated
  ``IControl_Type``/``CompHeaderType``/``BufferClass``/``FileClass`` fields are
  ``i32``. A 64-bit leak still compiles and shifts the icon-set offsets;
* pins the shipped literal arithmetic -- ``Small_Icon``'s nine offsets are
  ``4+4*24`` through ``20+20*24``, and the table size is ``256 + 256*count``;
* publishes the closure state and the four behavioural seams the translation
  references but cpp2rust cannot define: ``WindowList``, ``RunningAsDLL``, the
  three recorders, ``Uncompress_Data`` (``WIN32LIB/LOAD.CPP:330-384``) and the
  two fading-table builders (``TIBERIANDAWN/SUPPORT.ASM:192-379`` plus the
  documented plain fade). The Rust spelling is byte-for-byte the
  ``jshellstub.cpp`` spelling, and the harness pins that both sides agree;
* rewrites the two C library spellings the normalizer cannot resolve
  (``SEEK_*``) and the variadic ``Fatal`` body, which Rust cannot define as a
  C-variadic function.

Every rewrite asserts its pre-state and its post-state. Usage:
patch_jshell_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The unit's functions, with the suffix cpp2rust adds. The closure stub's items
# push the suffix; this is the assertion that catches a changed closure.
MEMBERS = (
    ("Small_Icon", r"pub unsafe fn Small_Icon_\d+\("),
    ("Set_Window", r"pub unsafe fn Set_Window_\d+\("),
    ("Fatal", r"pub unsafe fn Fatal_\d+\("),
    ("Load_Uncompress", r"pub unsafe fn Load_Uncompress_\d+\("),
    ("Load_Alloc_Data", r"pub unsafe fn Load_Alloc_Data_\d+\("),
    ("Translucent_Table_Size", r"pub unsafe fn Translucent_Table_Size_\d+\("),
    ("Build_Translucent_Table", r"pub unsafe fn Build_Translucent_Table_\d+\("),
    ("Conquer_Build_Translucent_Table",
     r"pub unsafe fn Conquer_Build_Translucent_Table_\d+\("),
)

# The shipped values read off the C++ source and headers. Every one of these is
# a literal the translation must carry; a wrong one still compiles.
REQUIRED = (
    # IControl_Type is the C&C layout from WIN32LIB/TILE.H, 24 bytes with the
    # long fields pinned.
    "pub struct IControl_Type {",
    "pub Width: i16,",
    "pub Height: i16,",
    "pub Count: i16,",
    "pub Allocated: i16,",
    "pub Size: i32,",
    "pub Icons: *mut u8,",
    "pub Palettes: i32,",
    "pub Remaps: i32,",
    "pub TransFlag: i32,",
    "pub Map: *mut u8,",
    # WIN32LIB/WW_WIN.H window indices.
    "pub const WindowIndexType_WINDOWX: WindowIndexType = 0;",
    "pub const WindowIndexType_WINDOWY: WindowIndexType = 1;",
    "pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;",
    "pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;",
    "pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;",
    "pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;",
    "pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;",
    "pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;",
    "pub const WindowIndexType_WINDOWPADDING: WindowIndexType = 4096;",
    # WIN32LIB/IFF.H.
    "pub struct CompHeaderType {",
    "pub Method: c_char,",
    "pub pad: c_char,",
    "pub Size: i32,",
    "pub Skip: i16,",
    # FUNCTION.H.
    "pub struct TLucentType {",
    "pub SourceColor: u8,",
    "pub DestColor: u8,",
    "pub Fading: u8,",
    "pub reserved: u8,",
    # WIN32LIB/BUFFER.H, narrowed; the Win32 long is four bytes.
    "pub struct BufferClass {",
    "pub Buffer: *mut c_void,",
    "pub Size: i32,",
    # WWFILE.H, de-virtualised; DataSize/Position are the shipped long.
    "pub struct FileClass {",
    "pub Data: *const u8,",
    "pub DataSize: i32,",
    "pub Position: i32,",
    "pub OpenFlag: i32,",
    "pub Rights: i32,",
    # Small_Icon's nine offsets: 4+4*24 through 20+20*24.
    "let mut _offsets: [i32; 9] = [",
    "((4) + ((4) * (24)))",
    "((12) + ((4) * (24)))",
    "((20) + ((4) * (24)))",
    "((4) + ((12) * (24)))",
    "((12) + ((12) * (24)))",
    "((20) + ((12) * (24)))",
    "((4) + ((20) * (24)))",
    "((12) + ((20) * (24)))",
    "((20) + ((20) * (24)))",
    # Icons[index * (24*24)].
    "((24) * (24))",
    # size -= sizeof(header); and the long answer.
    "wrapping_sub((::std::mem::size_of::<CompHeaderType>() as usize))",
    "return (size as i32);",
    # Translucent_Table_Size: 256 + 256*count.
    "(((256_i64) + ((256_i64) * (count as i64))) as i32)",
    # memcpy(&header, sptr, sizeof(header)) and the same-buffer test.
    "Mem_Copy_2(_source, sptr, _bytes_to_copy)",
    "== (unsafe { BufferClass::Get_Buffer(&raw mut (*dest_buff)) })",
)

# The closure definitions published at the end of the translation. They are the
# same shape as jshellstub.cpp.
CLOSURE = r'''
// ---------------------------------------------------------------------------
// The closure's state and its behavioural seams.
//
// `WindowList` (`GLOBALS.CPP:913`) and `RunningAsDLL` (`FUNCTION.H:781`) are
// extern globals the translator references but cannot declare. The recorders
// and the three helpers carry the same spelling as `jshellstub.cpp`; the
// differential harness compares the two sides on every path it drives.
pub static mut WindowList_0: [[i32; 8]; 16] = [[0; 8]; 16];
pub static mut RunningAsDLL_3: bool = false;

unsafe fn Prog_End_8() {}
unsafe fn Mono_Printf_10(_string: *const c_char) -> i32 { 0 }
unsafe fn GlyphX_Debug_Print_11(_text: *const c_char) {}

/// `Uncompress_Data` from `WIN32LIB/LOAD.CPP:330-384`: NOCOMPRESS copies,
/// LCW decodes through the already-migrated `cnc_lcwuncmp`, HORIZONTAL is
/// compiled out in the shipped build.
unsafe fn Uncompress_Data_13(src: *const c_void, dst: *mut c_void) -> u32 {
    if src.is_null() || dst.is_null() {
        return 0;
    }
    let header = src as *const CompHeaderType;
    let uncomp_size = (*header).Size as u32;
    let skip = (*header).Skip as u32;
    let method = (*header).Method as u8;
    let body = (src as *const u8)
        .add(std::mem::size_of::<CompHeaderType>() + skip as usize);
    match method {
        // NOCOMPRESS
        0 => std::ptr::copy_nonoverlapping(body, dst as *mut u8, uncomp_size as usize),
        // LCW
        4 => {
            cnc_lcwuncmp::cnc_lcw_uncompress(body as *const c_void, dst, uncomp_size);
        }
        _ => {}
    }
    uncomp_size
}

/// `Build_Fading_Table` (`WIN32LIB/MISC.H:233`; body in the Win32 library, not
/// in the tree): each gun moves `(orig-target)*frac/256` toward the target and
/// the nearest of the 256 palette entries is selected. The documented C&C fade.
unsafe fn Build_Fading_Table_17(
    palette: *const c_void,
    dest: *const c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    if palette.is_null() || dest.is_null() {
        return dest as *mut c_void;
    }
    let pal = palette as *const u8;
    let out = dest as *mut u8;
    let mut frac = frac;
    if frac > 255 { frac = 255; }
    if frac < 0 { frac = 0; }
    let tr = *pal.add((color * 3) as usize) as i32;
    let tg = *pal.add((color * 3 + 1) as usize) as i32;
    let tb = *pal.add((color * 3 + 2) as usize) as i32;
    for index in 0..256 {
        let origr = *pal.add((index * 3) as usize) as i32;
        let origg = *pal.add((index * 3 + 1) as usize) as i32;
        let origb = *pal.add((index * 3 + 2) as usize) as i32;
        let idealr = origr - (((origr - tr) * frac) >> 8);
        let idealg = origg - (((origg - tg) * frac) >> 8);
        let idealb = origb - (((origb - tb) * frac) >> 8);
        let mut best = 0i32;
        let mut bestvalue = -1i64;
        for id in 0..256 {
            let dr = *pal.add((id * 3) as usize) as i32 - idealr;
            let dg = *pal.add((id * 3 + 1) as usize) as i32 - idealg;
            let db = *pal.add((id * 3 + 2) as usize) as i32 - idealb;
            let diff = (dr as i64) * (dr as i64)
                + (dg as i64) * (dg as i64)
                + (db as i64) * (db as i64);
            if bestvalue < 0 || diff < bestvalue {
                bestvalue = diff;
                best = id;
            }
        }
        *out.add(index as usize) = best as u8;
    }
    dest as *mut c_void
}

/// `Conquer_Build_Fading_Table` (`TIBERIANDAWN/SUPPORT.ASM:192-379`), the
/// portable transcription: black stays black, the main sweep covers 1..239, the
/// nearest match is searched in the 16-entry exception range 240..255, and
/// 240..255 are then filled with themselves.
unsafe fn Conquer_Build_Fading_Table_19(
    palette: *const c_void,
    dest: *mut c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    if palette.is_null() || dest.is_null() {
        return dest;
    }
    let pal = palette as *const u8;
    let out = dest as *mut u8;
    let mut frac = frac;
    if frac > 255 { frac = 255; }
    let tr = *pal.add((color * 3) as usize) as i32;
    let tg = *pal.add((color * 3 + 1) as usize) as i32;
    let tb = *pal.add((color * 3 + 2) as usize) as i32;
    *out = 0;
    for index in 1..240i32 {
        let origr = *pal.add((index * 3) as usize) as i32;
        let origg = *pal.add((index * 3 + 1) as usize) as i32;
        let origb = *pal.add((index * 3 + 2) as usize) as i32;
        let half = frac >> 1;
        let idealr = (origr
            - ((((origr - tr) as i8 as i32 * half as i8 as i32) << 1) >> 8) as u8 as i32) as u8;
        let idealg = (origg
            - ((((origg - tg) as i8 as i32 * half as i8 as i32) << 1) >> 8) as u8 as i32) as u8;
        let idealb = (origb
            - ((((origb - tb) as i8 as i32 * half as i8 as i32) << 1) >> 8) as u8 as i32) as u8;
        let mut matchvalue = 0xFFFF_FFFFu32;
        let mut matchcolor = color;
        for id in 240..256i32 {
            let dr = (*pal.add((id * 3) as usize) as i32 - idealr as i32) as i8 as i32;
            let dg = (*pal.add((id * 3 + 1) as usize) as i32 - idealg as i32) as i8 as i32;
            let db = (*pal.add((id * 3 + 2) as usize) as i32 - idealb as i32) as i8 as i32;
            let diff = (dr * dr + dg * dg + db * db) as u32;
            if diff == 0 {
                matchcolor = id;
                break;
            }
            if diff < matchvalue {
                matchvalue = diff;
                matchcolor = id;
            }
        }
        *out.add(index as usize) = matchcolor as u8;
    }
    for index in 240..256i32 {
        *out.add(index as usize) = index as u8;
    }
    dest
}
'''


def fail(message: str) -> None:
    raise SystemExit("patch_jshell_td_output: " + message)


def require(text: str, needle: str) -> None:
    if needle not in text:
        fail("the translation is missing the shipped value %r" % needle)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # --- shape and shipped values, before any rewrite ----------------------
    for name, pattern in MEMBERS:
        if not re.search(pattern, text):
            fail("the function `%s` is missing from the translation" % name)
    for needle in REQUIRED:
        require(text, needle)
    if "u64" in text:
        fail("a 64-bit width leaked into the translation; the Win32 long is "
             "four bytes and the pre-pass pins it")
    if text.count("pub unsafe fn Build_Fading_Table_") != 0:
        fail("the fading-table helper was translated; it is a closure seam")

    # --- C library spellings the normalizer leaves ------------------------
    for spelling, value in (("::libc::SEEK_SET", "0i32"),
                            ("::libc::SEEK_CUR", "1i32"),
                            ("::libc::SEEK_END", "2i32")):
        if spelling not in text:
            fail("the `%s` spelling moved; the rewrite is no longer anchored"
                 % spelling)
        text = text.replace(spelling, value)
    if "::libc::" in text:
        fail("a libc spelling survived the rewrite")

    # --- WindowList / RunningAsDLL: the translator emits no declaration ----
    window = "(*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))"
    if text.count(window) != 4:
        fail("expected exactly four WindowList writes")
    text = text.replace(window, "(*&raw mut WindowList_0)")
    running = "(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_3))"
    if running not in text:
        fail("the RunningAsDLL read moved")
    text = text.replace(running, "(*&raw mut RunningAsDLL_3)")
    if "std::cell::LazyCell::" in text:
        fail("a LazyCell access survived the rewrite")

    # --- Fatal: Rust cannot define a C-variadic function -------------------
    fat = re.search(r"pub unsafe fn Fatal_7\([^\n]*\n(?:.*?\n)*?\}\n", text)
    if fat is None:
        fail("the translated Fatal body was not found")
    text = text[:fat.start()] + (
        "#[allow(deref_nullptr)]\npub unsafe fn Fatal_7(mut message: *const c_char, _args: *const c_void) {\n"
        "    // The shipped routine formats the message into `stderr` and never\n"
        "    // returns. Rust cannot define a C-variadic function, so the format\n"
        "    // expansion is the recorded seam; the shipped non-returning control\n"
        "    // flow below is kept, and the harness never takes this path.\n"
        "    Prog_End_8();\n"
        "    Mono_Printf_10(message);\n"
        "    GlyphX_Debug_Print_11(c\"Fatal\".as_ptr());\n"
        "    GlyphX_Debug_Print_11(message);\n"
        "    if !(*&raw mut RunningAsDLL_3) {\n"
        "        std::process::exit(1);\n"
        "    } else {\n"
        "        (*(std::ptr::null_mut::<i32>())) = 0;\n"
        "    }\n"
        "}\n"
    ) + text[fat.end():]
    for gone in ("VaArg", "vfprintf_9", "libcc2rs::", "stderr_unsafe",
                 "cpp2rust_exit"):
        if gone in text:
            fail("the variadic spelling `%s` survived the Fatal rewrite" % gone)

    # --- publish the closure ----------------------------------------------
    text = text.rstrip("\n") + "\n" + CLOSURE
    if "unsafe fn Uncompress_Data_13(" not in text:
        fail("the closure was not published")
    if text.count("{") != text.count("}"):
        fail("unbalanced braces after the closure rewrite")

    dest.write_text(text)
    print("patch_jshell_td_output: %d functions, %d shipped values, closure "
          "published" % (len(MEMBERS), len(REQUIRED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
