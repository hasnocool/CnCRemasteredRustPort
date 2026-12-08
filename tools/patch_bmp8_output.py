#!/usr/bin/env python3
"""Apply the closure-specific fixes the `BMP8` translation needs.

`REDALERT/BMP8.CPP` is an 8-bit BMP loader, and `tools/prepare_bmp8.py` gets it
as far as compiling C++ by routing the Windows headers at `bmp8stub.h` -- a
stdio file layer, a malloc global-memory layer, and a GDI surface that *records*
what it was handed. The measured split, and the reason the pre-pass is shaped the
way it is: the reads, the palette transform and the DIB header are `BMP8::Init`'s
own logic, and those are what the differential harness compares. The GDI calls
that would have painted a window are recorded rather than executed, which is the
only trimming.

Two things the source needed before any of that was measurable, both recorded in
`prepare_bmp8.py`'s docstring rather than hidden:

* `~BMP8` spells `hBitmap`, but the class declares `hBMP` -- so **the shipped file
  does not compile at all**. It is a typo, the fix changes no behaviour, and both
  halves of the harness compile the same corrected file.
* `drawBmp` is GDI end to end, and with the surface recorded there is nothing
  left of it to compare, so it is cut.

What the translation still needs is small:

1. **The crate's own state published.** cpp2rust leaves every field private, and
   the wrapper reads and writes the three handles the object holds.
2. **The `delete[]` shape.** `Init` allocates
   `new char[sizeof(LOGPALETTE) + sizeof(PALETTEENTRY)*256]` -- 5 bytes of header
   and 1,024 of palette -- and cpp2rust's free divides `malloc_usable_size` by
   `size_of::<LOGPALETTE>()`, which is the *rounded-up* allocation over a
   *different* element size, so the `Box` carries the wrong capacity. The count
   the allocation was made with is the one the shipped code spells, so the free
   spells exactly that.
3. **`libc` spellings onto the shim.** cpp2rust emits `::libc::FILE` and the
   stdio calls, which this crate does not link.

Usage: patch_bmp8_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = ("hBMP", "hPal", "hWnd")

# cpp2rust's `delete[]` shape, over the `LOGPALETTE` `Init` allocated.
ALLOCATION_FREE = (
    "let mut __p = lpLogPalette;\n"
    "            if !__p.is_null() {\n"
    "                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
    "                    __p,\n"
    "                    cnc_malloc_usable_size(__p as *mut c_void)\n"
    "                        / ::std::mem::size_of::<LOGPALETTE>(),\n"
    "                )))\n"
    "            }"
)
# The allocation was `new char[sizeof(LOGPALETTE) + sizeof(PALETTEENTRY)*256]`,
# so the free spells exactly that length -- the shipped code's own count.
LENGTH_FREE = (
    "let mut __p = lpLogPalette;\n"
    "                if !__p.is_null() {\n"
    "                    let __len = (\n"
    "                        ::std::mem::size_of::<LOGPALETTE>()\n"
    "                            + 256 * ::std::mem::size_of::<PALETTEENTRY>()\n"
    "                    );\n"
    "                    ::std::mem::drop(Box::from_raw(\n"
    "                        ::std::slice::from_raw_parts_mut(\n"
    "                            __p as *mut u8,\n"
    "                            __len,\n"
    "                        ),\n"
    "                    ))\n"
    "                }"
)


def publish_state(text: str) -> str:
    """Make the object's own state reachable from the wrapper."""
    marker = "pub struct BMP8 {"
    i = text.index(marker)
    j = text.index("\n}\n", i)
    body = text[i:j]
    for name in PUBLISHED:
        body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                      lambda m: "\n%spub %s:" % (m.group(1), name), body)
    text = text[:i] + body + text[j:]
    for name in PUBLISHED:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), text) is None:
            raise SystemExit("patch_bmp8_output: %s is still private" % name)
    return text


def spell_the_free(text: str) -> str:
    """`delete[]` spells the allocation its matching `new[]` made."""
    if ALLOCATION_FREE not in text:
        raise SystemExit(
            "patch_bmp8_output: the palette free's `malloc_usable_size` shape is missing")
    text = text.replace(ALLOCATION_FREE, LENGTH_FREE, 1)
    if re.search(r"malloc_usable_size\(\s*__p[^)]*\)\s*/\s*size_of", text):
        raise SystemExit("patch_bmp8_output: a rounded-up free survived")
    return text


# The four Win32 structures the module lays out. The stub packs them to one
# byte, which is what `sizeof(BITMAPFILEHEADER)` being 14 rather than 16 depends
# on, and `#[repr(C)]` alone pads the `u32` fields back out to it -- so the Rust
# spelling has to be packed to match.
PACKED_STRUCTS = ("BITMAPFILEHEADER", "BITMAPINFOHEADER", "RGBQUAD", "BITMAPINFO")


def pack_win32_structs(text: str) -> str:
    """`#[repr(C, packed)]` on the Win32 structures, matching the stub's
    `#pragma pack(1)`.

    The shipped `BITMAPFILEHEADER` is 14 bytes wide and `BITMAPINFOHEADER` 40,
    and `bfOffBits` sits at offset 10. A `#[repr(C)]` Rust struct gives 16 and 40
    with `bfOffBits` at 12, so `ReadFile` would ask for the wrong count and every
    field would be read from the wrong offset. The stub packs, so the translation
    has to as well.
    """
    for name in PACKED_STRUCTS:
        marker = "pub struct %s {" % name
        i = text.find(marker)
        if i < 0:
            raise SystemExit("patch_bmp8_output: `%s` is missing" % name)
        start = text.rfind("#[repr(C)]", 0, i)
        if start < 0:
            raise SystemExit(
                "patch_bmp8_output: `%s` has no `#[repr(C)]` to pack" % name)
        text = text[:start] + "#[repr(C, packed)]" + text[start + len("#[repr(C)]"):]
    return text


def heap_init_recorder(text: str) -> str:
    """Build the recorder's half megabyte on the heap, and reach it soundly.

    `tools/normalize_cpp2rust.py`'s `fix_static_lazy_cells` turns the stub's
    globals into `OnceLock` + accessors, which is the established shape and is
    kept here unchanged. Two things about that shape do not survive contact with
    a half-megabyte value, and both are fixed here rather than in the normaliser,
    because the normaliser cannot know what the value is:

    * `<Bmp8Recorder>::default()` builds eight reads' worth of 64 KiB buffers on
      the stack, and a debug build's several copies of it overflow the stack a
      test thread runs on. The module itself is fine; the harness is not. So the
      cell is made to hold a `Box`, allocated once and zeroed where it already
      is.
    * The normaliser's `&mut` accessor casts `&T` to `&mut T`. That is the
      `invalid_reference_casting` lint, and it is right to complain. The cell is
      an `UnsafeCell` instead, whose own pointer is what both accessors hand out
      -- the same shape `cnc_mixfile` uses for its `CryptRandom` static.

    So the cell's newtype, its `Deref`, the init function and the two accessors
    are re-spelled around an `UnsafeCell<Box<_>>`. The static declaration and
    every call site keep the names the normaliser gave them.
    """
    marker = "struct bmp8_recorder_0_SyncCell<T>(T);"
    if marker not in text:
        raise SystemExit(
            "patch_bmp8_output: the normaliser's recorder cell is missing")
    start = text.index("/// `Send + Sync` wrapper for a lowered C++ static's value.")
    # The block runs to the end of the `&mut` accessor, which is the last thing
    # the normaliser emits for this static.
    tail = "pub unsafe fn bmp8_recorder_0_get_mut()"
    if tail not in text[start:]:
        raise SystemExit("patch_bmp8_output: the `&mut` accessor is missing")
    end = text.index(tail, start)
    end = text.index("\n}\n", end) + 3

    replacement = """#[allow(non_camel_case_types)]
struct bmp8_recorder_0_SyncCell(std::cell::UnsafeCell<Box<Bmp8Recorder>>);

unsafe impl Sync for bmp8_recorder_0_SyncCell {}
unsafe impl Send for bmp8_recorder_0_SyncCell {}

impl bmp8_recorder_0_SyncCell {
    fn get(&self) -> &Bmp8Recorder {
        unsafe { &*self.0.get() }
    }

    fn get_mut(&self) -> &mut Bmp8Recorder {
        unsafe { &mut *self.0.get() }
    }
}

unsafe fn __static_init_bmp8_recorder_0() -> bmp8_recorder_0_SyncCell {
    // `new_uninit` allocates without initialising, `write_bytes` zeroes it in
    // place, and the cell holds the pointer -- so no half-megabyte value is ever
    // built as a stack temporary.
    let cell = Box::<Bmp8Recorder>::new_uninit();
    unsafe {
        let raw = Box::into_raw(cell) as *mut Bmp8Recorder;
        std::ptr::write_bytes(raw, 0, 1);
        bmp8_recorder_0_SyncCell(std::cell::UnsafeCell::new(Box::from_raw(raw)))
    }
}

/// The static, initialised exactly once.
pub static bmp8_recorder_0: std::sync::OnceLock<bmp8_recorder_0_SyncCell> =
    std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn bmp8_recorder_0_get() -> &'static Bmp8Recorder {
    bmp8_recorder_0.get_or_init(|| unsafe { __static_init_bmp8_recorder_0() }).get()
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`.
#[allow(non_snake_case)]
pub unsafe fn bmp8_recorder_0_get_mut() -> &'static mut Bmp8Recorder {
    bmp8_recorder_0.get_or_init(|| unsafe { __static_init_bmp8_recorder_0() }).get_mut()
}"""
    text = text[:start] + replacement + text[end:]
    if "std::cell::UnsafeCell::new(Box::from_raw(raw))" not in text:
        raise SystemExit("patch_bmp8_output: the recorder's heap cell did not take")
    return text


def route_libc(text: str) -> str:
    """`libc` spellings onto the shim's names."""
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("malloc_unsafe(", "cnc_malloc(")
    for name in ("fopen", "fclose"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    text = text.replace("::libc::FILE", "c_void")
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_bmp8_output: a libc-qualified name survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct BMP8 {" not in text:
        raise SystemExit("patch_bmp8_output: the BMP8 struct is missing")
    if "fn Init(" not in text:
        raise SystemExit("patch_bmp8_output: `BMP8::Init` is missing")
    for method in ("ReadFile_4", "CreateFile_3", "GlobalAlloc_7",
                   "CreatePalette_14", "CreateDIBitmap_15"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_bmp8_output: the stub's `%s` is missing" % method)

    text = publish_state(text)
    text = pack_win32_structs(text)
    text = heap_init_recorder(text)
    text = spell_the_free(text)
    text = route_libc(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_bmp8_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_bmp8_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())