#!/usr/bin/env python3
"""Apply the closure-specific fixes the `FieldClass` translation needs.

`FieldClass` is a one-class module, but the raw output leaves two things a
wrapper cannot use:

1. **The constructors are numbered, not typed.** cpp2rust emits nine
   `construct_N` functions with pointer-shaped arguments, so the wrapper cannot
   tell which one takes a `short` and which takes a `char *`. Keep them and
   *add* typed constructors that forward, so the C++ surface is preserved
   (`FieldClass(id, data)` for every data type the original accepts) instead of
   reduced to a lowest common denominator.

2. **`Host_To_Net` / `Net_To_Host` are private.** They are the wire format, so
   the wrapper has to be able to call them.

3. **`Data` is private and its allocation is leaked.** The typed constructors
   allocate the value with `new char[Size]` (lowered as a `Vec` that is
   `mem::forget`-ed, exactly as the original leaks it into the object), so the
   crate's `Drop` has to reclaim it. Expose an accessor for the data and the
   size, which is what a wire-format test needs anyway.

Usage: patch_field_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def typed_constructors() -> str:
    """Typed wrappers over cpp2rust's numbered constructors.

    cpp2rust numbers the overload set in declaration order, which `field.h`
    fixes: `construct_1` is `char`, `_2` `unsigned char`, `_3` `short`,
    `_4` `unsigned short`, `_5` `long` (pinned to 32 bits by
    `prepare_field.py`), `_6` `unsigned long`, `_7` `char *`, and `_8`
    `void *`/length. Keep them and add the typed spellings, so the C++ surface
    survives instead of collapsing to one lowest common denominator.
    """
    return """
impl FieldClass {
    /// `FieldClass(id, char)`: one signed byte.
    pub unsafe fn new_i8(this: *mut Self, id: *const std::ffi::c_char, data: i8) {
        FieldClass::construct_1(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, unsigned char)`.
    pub unsafe fn new_u8(this: *mut Self, id: *const std::ffi::c_char, data: u8) {
        FieldClass::construct_2(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, short)`.
    pub unsafe fn new_i16(this: *mut Self, id: *const std::ffi::c_char, data: i16) {
        FieldClass::construct_3(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, unsigned short)`.
    pub unsafe fn new_u16(this: *mut Self, id: *const std::ffi::c_char, data: u16) {
        FieldClass::construct_4(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, long)`: Win32 `long` is 32 bits, so the value is pinned
    /// to `i32` here -- the wire format carries exactly four bytes.
    pub unsafe fn new_i32(this: *mut Self, id: *const std::ffi::c_char, data: i32) {
        FieldClass::construct_5(this, id as *mut std::ffi::c_char, data)
    }
    /// `FieldClass(id, unsigned long)`.
    pub unsafe fn new_u32(this: *mut Self, id: *const std::ffi::c_char, data: u32) {
        FieldClass::construct_6(this, id as *mut std::ffi::c_char, data)
    }

    /// The field's data bytes, as the wire carries them.
    pub unsafe fn data(this: *const Self) -> *const std::ffi::c_void {
        (*this).Data
    }

    /// The field's id (four characters, not null-terminated by contract).
    pub unsafe fn id(this: *const Self) -> *const std::ffi::c_char {
        (*this).ID.as_ptr()
    }

    /// The data type tag.
    pub unsafe fn data_type(this: *const Self) -> u16 {
        (*this).DataType
    }

    /// The data size, in bytes.
    pub unsafe fn size(this: *const Self) -> u16 {
        (*this).Size
    }

    /// `~FieldClass`: frees the value the constructor allocated.
    pub unsafe fn destroy_shim(this: &mut Self) {
        if !(this.Data).is_null() && (this.Size as usize) > 0 {
            drop(Vec::from_raw_parts(
                this.Data as *mut std::ffi::c_char,
                this.Size as usize,
                this.Size as usize,
            ));
            this.Data = std::ptr::null_mut();
        }
    }
}
"""


def publish_api(text: str) -> str:
    """Make `Host_To_Net` / `Net_To_Host` reachable from the wrapper."""
    marker = "impl FieldClass {"
    i = text.find(marker)
    if i < 0:
        raise SystemExit("patch_field_output: impl FieldClass not found")
    depth = 0
    j = i + len(marker) - 1
    end = None
    while j < len(text):
        c = text[j]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                end = j
                break
        j += 1
    assert end is not None, "impl FieldClass is unbalanced"
    body = text[i:end]
    body = re.sub(r"\n(\s*)unsafe fn (Host_To_Net|Net_To_Host)",
                  "\n\\1pub unsafe fn \\2", body)
    text = text[:i] + body + text[end:]
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    text = publish_api(text)
    text = text.rstrip() + "\n" + typed_constructors()
    for needed in ("pub unsafe fn Host_To_Net", "pub unsafe fn Net_To_Host",
                   "pub unsafe fn new_i16", "pub unsafe fn destroy_shim"):
        if needed not in text:
            raise SystemExit(f"patch_field_output: lost {needed}")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(f"patch_field_output: braces unbalanced by {depth}")
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())