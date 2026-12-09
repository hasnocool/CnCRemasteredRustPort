#!/usr/bin/env python3
"""Assert the shape and every shipped value of the ``jshell`` translation.

``REDALERT/JSHELL.CPP`` is the small graphics/file shell: the 3x3 radar icon,
the window rectangle table, the load/decompress helpers, the two translucent
(fading) table builders and the fatal handler. The translation is small, so
there is nothing to hoist; the repairs are the flattened ``CCFileClass`` base,
the base-pointer cast in ``Load_Picture`` and the C spellings the normalizer
cannot resolve.

What this post-pass does:

* asserts all eleven functions and the closure shapes (``IControl_Type`` 40
  bytes, ``CompHeaderType`` 12, ``TLucentType`` 4, ``RGBClass`` 3,
  ``PaletteClass`` 768);
* asserts the Win32 ``long`` was pinned: ``Load_Uncompress`` and
  ``Translucent_Table_Size`` answer ``i32`` and the class fields are 32-bit;
* pins the shipped literal arithmetic -- the nine icon offsets, the
  ``256 + 256*count`` table size and the ``/ 8000`` in ``Load_Picture``;
* flattens ``FileClass`` into ``CCFileClass`` (cpp2rust drops the base fields)
  and rebinds the ``Load_Picture`` base-pointer cast;
* rewrites the ``SEEK_*`` spellings, the ``LazyCell`` accesses and the
  variadic ``Fatal`` body;
* publishes the closure state and the four behavioural seams (``WindowList``,
  ``RunningAsDLL``, the mounted-file globals, the recorders,
  ``Uncompress_Data`` and ``Build_Fading_Table``).

Every rewrite asserts its pre-state and its post-state. Usage:
patch_jshell_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The unit's functions, with the suffix cpp2rust adds.
MEMBERS = (
    ("Small_Icon", r"pub unsafe fn Small_Icon_\d+\("),
    ("Set_Window", r"pub unsafe fn Set_Window_\d+\("),
    ("Fatal", r"pub unsafe fn Fatal_\d+\("),
    ("Load_Uncompress", r"pub unsafe fn Load_Uncompress_\d+\("),
    ("Load_Picture", r"pub unsafe fn Load_Picture_\d+\("),
    ("Load_Alloc_Data", r"pub unsafe fn Load_Alloc_Data_\d+\("),
    ("Translucent_Table_Size", r"pub unsafe fn Translucent_Table_Size_\d+\("),
    ("Build_Translucent_Table", r"pub unsafe fn Build_Translucent_Table_\d+\("),
    ("Conquer_Build_Translucent_Table",
     r"pub unsafe fn Conquer_Build_Translucent_Table_\d+\("),
    ("Make_Fading_Table", r"pub unsafe fn Make_Fading_Table_\d+\("),
    ("Conquer_Build_Fading_Table",
     r"pub unsafe fn Conquer_Build_Fading_Table_\d+\("),
)

# The shipped values read off the C++ source and headers.
REQUIRED = (
    # WIN32LIB/TILE.H:71-87, the active 40-byte C&C layout.
    "pub struct IControl_Type {",
    "pub Width: i16,",
    "pub Height: i16,",
    "pub Count: i16,",
    "pub Allocated: i16,",
    "pub MapWidth: i16,",
    "pub MapHeight: i16,",
    "pub Size: i32,",
    "pub Icons: i32,",
    "pub Palettes: i32,",
    "pub Remaps: i32,",
    "pub TransFlag: i32,",
    "pub ColorMap: i32,",
    "pub Map: i32,",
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
    "pub const CompressionType_NOCOMPRESS: CompressionType = 0;",
    "pub const CompressionType_LCW: CompressionType = 4;",
    "pub const PicturePlaneType_BM_MCGA: PicturePlaneType = 1;",
    # FUNCTION.H:238-243.
    "pub struct TLucentType {",
    "pub SourceColor: u8,",
    "pub DestColor: u8,",
    "pub Fading: u8,",
    "pub reserved: u8,",
    # RGB.H:71-146.
    "pub struct RGBClass {",
    "Red: u8,",
    "Green: u8,",
    "Blue: u8,",
    # PALETC.H:45-74.
    "pub struct PaletteClass {",
    "Palette: [RGBClass; 256],",
    "pub const anon_1_COLOR_COUNT: anon_1 = 256;",
    # WIN32LIB/BUFFER.H narrowed; COMPAT.H:39 makes BuffType this class.
    "pub struct BufferClass {",
    "pub Buffer: *mut c_void,",
    "pub Size: i32,",
    # WWFILE.H de-virtualised.
    "pub struct FileClass {",
    "pub Data: *const u8,",
    "pub DataSize: i32,",
    "pub Position: i32,",
    "pub OpenFlag: i32,",
    "pub Rights: i32,",
    # CCFILE.H de-virtualised.
    "pub struct CCFileClass {",
    "pub Name: [c_char; 64],",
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
    # Load_Picture's / 8000.
    "/ (8000)",
    # memcpy(&header, sptr, sizeof(header)) and the same-buffer test.
    "Mem_Copy_6(_source, sptr, _bytes_to_copy)",
    "== (unsafe { BufferClass::Get_Buffer(&raw mut (*dest_buff)) })",
    # Load_Uncompress's file read and the mount.
    "FileClass::Read(&raw mut (*file), _buffer, _size)",
    "(*this).Data = (*std::cell::LazyCell::force_mut(&mut *&raw mut CCFile_Test_Data_2));",
    "(*this).DataSize = (*std::cell::LazyCell::force_mut(&mut *&raw mut CCFile_Test_Size_3));",
)

CLOSURE = r'''
// ---------------------------------------------------------------------------
// The closure's state and its behavioural seams.
//
// `WindowList` (`GLOBALS.CPP:913`), `RunningAsDLL` (`FUNCTION.H:1021`) and the
// mounted `CCFileClass` bytes are extern state the translator references but
// cannot declare. The recorders and the two helpers carry the same spelling as
// `jshellstub.cpp`; the differential harness compares the two sides on every
// path it drives.
pub static mut WindowList_0: [[i32; 8]; 16] = [[0; 8]; 16];
pub static mut CCFile_Test_Data_2: *const u8 = std::ptr::null();
pub static mut CCFile_Test_Size_3: i32 = 0;
pub static mut RunningAsDLL_7: bool = false;

unsafe fn Prog_End_12(_why: *const c_char, _fatal: bool) {}

unsafe fn Mono_Printf_14(_string: *const c_char) -> i32 { 0 }

unsafe fn Emergency_Exit_15(_code: i32) {}

/// `Uncompress_Data` from `WIN32LIB/LOAD.CPP:330-384`: NOCOMPRESS copies,
/// LCW decodes through the already-migrated `cnc_lcwuncmp`, HORIZONTAL is
/// compiled out in the shipped build.
unsafe fn Uncompress_Data_17(src: *const c_void, dst: *mut c_void) -> u32 {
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

/// `Build_Fading_Table` (`WIN32LIB/MISC.H:233`; the body is in the Win32
/// library, not in the tree): each gun moves `(orig-target)*frac/256` toward
/// the target and the nearest of the 256 palette entries is selected. The
/// documented C&C fade; the harness pins both sides on the same palette.
unsafe fn Build_Fading_Table_22(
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
'''


def fail(message: str) -> None:
    raise SystemExit("patch_jshell_output: " + message)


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
    if "pub unsafe fn Build_Fading_Table_" in text:
        fail("the fading-table helper was translated; it is a closure seam")

    # --- flatten the FileClass base into CCFileClass ----------------------
    old = ("pub struct CCFileClass {\n"
           "    pub Name: [c_char; 64],\n"
           "}")
    new = ("pub struct CCFileClass {\n"
           "    pub Data: *const u8,\n"
           "    pub DataSize: i32,\n"
           "    pub Position: i32,\n"
           "    pub OpenFlag: i32,\n"
           "    pub Rights: i32,\n"
           "    pub Name: [c_char; 64],\n"
           "}")
    if text.count(old) != 1:
        fail("the CCFileClass struct moved; the flatten is no longer anchored")
    text = text.replace(old, new)

    # --- Load_Picture passes a CCFileClass where a FileClass is expected --
    old = "Load_Uncompress_16(\n            &mut file,"
    if old not in text:
        fail("the Load_Picture base call moved; the rebind is no longer anchored")
    text = text.replace(old, "Load_Uncompress_16(\n            (&raw mut file).cast(),")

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

    # --- closure globals: the translator emits no declaration -------------
    for name in ("WindowList_0", "CCFile_Test_Data_2", "CCFile_Test_Size_3"):
        pattern = "(*std::cell::LazyCell::force_mut(&mut *&raw mut %s))" % name
        if pattern not in text:
            fail("the `%s` access moved" % name)
        text = text.replace(pattern, "(*&raw mut %s)" % name)
    pattern = "(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_7))"
    if pattern not in text:
        fail("the RunningAsDLL read moved")
    text = text.replace(pattern, "(*&raw mut RunningAsDLL_7)")
    if "std::cell::LazyCell::" in text:
        fail("a LazyCell access survived the rewrite")

    # --- Fatal: Rust cannot define a C-variadic function ------------------
    fat = re.search(r"pub unsafe fn Fatal_11\([^\n]*\n(?:.*?\n)*?\}\n", text)
    if fat is None:
        fail("the translated Fatal body was not found")
    text = text[:fat.start()] + (
        "#[allow(deref_nullptr)]\n"
        "pub unsafe fn Fatal_11(mut message: *const c_char, _args: *const c_void) {\n"
        "    // The shipped routine formats the message and never returns.\n"
        "    // Rust cannot define a C-variadic function, so the format\n"
        "    // expansion is the recorded seam; the non-returning control flow\n"
        "    // below is the shipped one and the harness never takes this path.\n"
        "    Prog_End_12(message, true);\n"
        "    Mono_Printf_14(message);\n"
        "    if !(*&raw mut RunningAsDLL_7) {\n"
        "        std::process::exit(1);\n"
        "    } else {\n"
        "        (*(std::ptr::null_mut::<i32>())) = 0;\n"
        "    }\n"
        "}\n"
    ) + text[fat.end():]
    for gone in ("VaArg", "vfprintf_13", "libcc2rs::", "stderr_unsafe",
                 "cpp2rust_exit"):
        if gone in text:
            fail("the variadic spelling `%s` survived the Fatal rewrite" % gone)

    # --- publish the closure ----------------------------------------------
    text = text.rstrip("\n") + "\n" + CLOSURE
    if "unsafe fn Uncompress_Data_17(" not in text:
        fail("the closure was not published")
    if text.count("{") != text.count("}"):
        fail("unbalanced braces after the closure rewrite")

    dest.write_text(text)
    print("patch_jshell_output: %d functions, %d shipped values, base flattened, "
          "closure published" % (len(MEMBERS), len(REQUIRED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
