#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `MixFileClass` translation needs.

`TIBERIANDAWN/MIXFILE.CPP` is the Tiberian Dawn MIX archive reader -- the
legacy (undigested, unencrypted) format. The translation that comes out of
`prepare_mixfile_td.py` + `normalize_cpp2rust.py` is complete except for five
things, all of them the same shapes the Red Alert `mixfile` crate patches:

1. **The 6-byte on-disk header.** cpp2rust reads `#pragma pack` here as a
   plain `#[repr(C)]`, which makes `FileHeader` 8 bytes on x86_64 -- the size
   field then comes out of the padding and every archive reports a nonsense
   data size. It is pinned to `#[repr(C, packed)]`. The patch asserts the
   field order and the byte offsets **before** rewriting, so a wrong layout
   fails naming the field.

2. **The `MixFileClass::SubBlock` index entry.** Three 32-bit values in the
   shipped order `CRC`, `Offset`, `Size`; the index is binary-searched as an
   array of these, so the order and width are the ABI. Asserted the same way.

3. **The `LinkClass` base.** cpp2rust drops a base whose methods are
   out-of-line and virtual: `MixFileClass` came out without the `Next`/`Prev`
   links and its base-method calls have no fields to run on. The fields are
   hoisted back in (the base subobject is the first thing in the object) and
   the calls are re-bound to the translated `LinkClass` methods.

4. **The const/non-const overload numbering.** `LinkClass::Head_Of_List` and
   `Tail_Of_List` each have a `const` and a non-`const` overload; cpp2rust
   defines `_8`/`_10` and calls `_9`/`_11`, which do not exist. The calls are
   bound to the defined bodies and cast to the mutable result the shipped
   `&`-returning overload produces.

5. **The array frees.** `delete [] Data` is a `Box<[c_char]>` in the
   translation, but the normaliser's `malloc_usable_size` spelling frees it by
   the allocator's usable size, not the array length. It is restored to the
   `DataSize` slice the allocation actually made. (The destructor itself is
   re-emitted in `src/lib.rs`, like the Red Alert crate's.)

It also routes the file calls onto `cnc_support::libcshim` (`cnc_fopen`,
`cnc_fread`, `cnc_fclose`, `cnc_fseek`, `cnc_ftell`, `cnc_strcasecmp`,
`cnc_free`), and asserts the TD constants -- the header layout, the index
layout, the field order and the list root -- refusing any translation whose
values disagree.

Usage: patch_mixfile_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped layouts. A first reading gets `FileHeader` wrong (8 bytes) and
# the `SubBlock` order wrong (cpp2rust can reorder a flattened base); these are
# the values the archives on disk and the binary search require.
FILE_HEADER_FIELDS = (("count", "i16", 2), ("size", "i32", 4))
FILE_HEADER_OFFSETS = {"count": 0, "size": 2}
FILE_HEADER_SIZE = 6

SUBBLOCK_FIELDS = (("CRC", "i32", 4), ("Offset", "i32", 4), ("Size", "i32", 4))
SUBBLOCK_OFFSETS = {"CRC": 0, "Offset": 4, "Size": 8}
SUBBLOCK_SIZE = 12


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def find_struct(text: str, name: str) -> str:
    match = re.search(r"(?:pub\s+)?struct\s+%s\s*\{(.*?)\n\}" % re.escape(name),
                      text, flags=re.S)
    if not match:
        raise SystemExit("patch_mixfile_td_output: the `%s` struct is missing" % name)
    return match.group(1)


def parse_fields(body: str):
    fields = []
    for match in re.finditer(r"(?:pub\s+)?(\w+)\s*:\s*([^,\n]+?)\s*,", body):
        fields.append((match.group(1), match.group(2)))
    return fields


def layout(name, body, expected_fields, expected_offsets, expected_size):
    fields = parse_fields(body)
    names = [field[0] for field in fields]
    expected_names = [field[0] for field in expected_fields]
    if names != expected_names:
        raise SystemExit(
            "patch_mixfile_td_output: constant %s field order is %s, the shipped "
            "TD value is %s" % (name, names, expected_names))
    offset = 0
    actual_offsets = {}
    for (field_name, field_type, width) in expected_fields:
        actual = fields[names.index(field_name)][1]
        if actual != field_type:
            raise SystemExit(
                "patch_mixfile_td_output: constant %s.%s has type %s, the shipped "
                "TD value is %s" % (name, field_name, actual, field_type))
        actual_offsets[field_name] = offset
        offset += width
    for field_name, expected in expected_offsets.items():
        if actual_offsets[field_name] != expected:
            raise SystemExit(
                "patch_mixfile_td_output: constant %s.%s is at offset %d, the "
                "shipped TD value is %d" % (name, field_name,
                                            actual_offsets[field_name], expected))
    if offset != expected_size:
        raise SystemExit(
            "patch_mixfile_td_output: constant %s size is %d bytes, the shipped "
            "TD value is %d" % (name, offset, expected_size))


def assert_shape(text: str) -> None:
    """Every shape and every shipped constant, before any rewrite."""
    layout("MixFileClass_FileHeader", find_struct(text, "MixFileClass_FileHeader"),
           FILE_HEADER_FIELDS, FILE_HEADER_OFFSETS, FILE_HEADER_SIZE)
    layout("MixFileClass_SubBlock", find_struct(text, "MixFileClass_SubBlock"),
           SUBBLOCK_FIELDS, SUBBLOCK_OFFSETS, SUBBLOCK_SIZE)

    mixfile = find_struct(text, "MixFileClass")
    fields = [name for name, _type in parse_fields(mixfile)]
    for required in ("Filename", "Count", "DataSize", "Buffer", "Data"):
        if required not in fields:
            raise SystemExit(
                "patch_mixfile_td_output: MixFileClass.%s is missing from the "
                "translation" % required)

    for symbol in (
        "pub unsafe fn construct(",
        "pub unsafe fn Free_3(",
        "pub unsafe fn Free_All(",
        "pub unsafe fn Free_5(",
        "pub unsafe fn Cache_6(",
        "pub unsafe fn Cache_7(",
        "pub unsafe fn Offset_8(",
        "pub unsafe fn Retrieve(",
        "unsafe fn Finder(",
        "pub unsafe fn compfunc_7(",
        "pub unsafe fn Calculate_CRC_9(",
        "First_6_get_mut",
        "pub unsafe fn __cpp2rust_init_globals(",
    ):
        if symbol not in text:
            raise SystemExit(
                "patch_mixfile_td_output: %r is missing from the translation"
                % symbol)

    # The list root starts null, which is what makes the first constructor
    # the head of the list.
    if "First_6_SyncCell(unsafe {  std::ptr::null_mut()" not in text:
        raise SystemExit(
            "patch_mixfile_td_output: constant MixFileClass::First default is not "
            "null, the shipped TD value is null")
    # The stub globals keep the shipped `CD` and DLL-branch values.
    if "RequiredCD_1_SyncCell(unsafe {  -1_i32" not in text:
        raise SystemExit(
            "patch_mixfile_td_output: constant RequiredCD is not -1, the shipped "
            "TD value is -1")
    if "RunningAsDLL_2_SyncCell(unsafe {  false" not in text:
        raise SystemExit(
            "patch_mixfile_td_output: constant RunningAsDLL is not false, the "
            "shipped TD value is false")


def pack_file_header(text: str) -> str:
    """Pin the 6-byte header the parse depends on."""
    index = text.find("struct MixFileClass_FileHeader")
    if index < 0:
        raise SystemExit(
            "patch_mixfile_td_output: the MixFileClass_FileHeader struct is missing")
    previous = text.rfind("#[repr(C)]", 0, index)
    packed = text.rfind("#[repr(C, packed)]", 0, index)
    if packed > previous:
        return text
    if previous < 0:
        raise SystemExit(
            "patch_mixfile_td_output: the FileHeader repr attribute was not found")
    text = (text[:previous] + "#[repr(C, packed)]"
            + text[previous + len("#[repr(C)]"):])
    text = re.sub(
        r"(#\[repr\(C, packed\)\]\n(?:#\[derive\([^\n]*\)\]\n)?)"
        r"(?:pub\s+)?struct MixFileClass_FileHeader",
        r"\1pub struct MixFileClass_FileHeader", text, count=1)
    return text

def publish_fields(text: str) -> str:
    """Make the state the wrapper and the harness read reachable."""
    for field in ("Count: i32", "DataSize: i32",
                  "Buffer: *mut MixFileClass_SubBlock", "Data: *mut c_void"):
        text = re.sub(r"^(\s{4})%s," % re.escape(field),
                      r"\1pub %s," % field, text, count=1, flags=re.M)
    # The header fields are read by the Rust-side layout test.
    text = re.sub(r"(#\[repr\(C, packed\)\]\n)pub struct MixFileClass_FileHeader \{\n",
                  r"\1pub struct MixFileClass_FileHeader {\n", text, count=1)
    for field in ("count: i16", "size: i32"):
        text = re.sub(r"^(\s{4})%s," % re.escape(field),
                      r"\1pub %s," % field, text, count=1, flags=re.M)
    return text


def hoist_link_fields(text: str) -> str:
    """Put the `LinkClass` subobject back at offset zero of `MixFileClass`."""
    anchor = "pub struct MixFileClass {\n"
    if "pub Next: *mut LinkClass" in text:
        return text
    if anchor not in text:
        raise SystemExit(
            "patch_mixfile_td_output: the MixFileClass struct declaration was not found")
    fields = ("    /// The `LinkClass` base, whose two links are the first two\n"
              "    /// fields of the shipped object.\n"
              "    pub Next: *mut LinkClass,\n"
              "    pub Prev: *mut LinkClass,\n")
    return text.replace(anchor, anchor + fields, 1)


def publish_link_methods(text: str) -> str:
    for method in ("Zap", "Get_Next", "Head_Of_List_8", "Tail_Of_List_10",
                   "Add_Tail", "Remove"):
        text = re.sub(r"^(\s*)unsafe fn %s\(" % method,
                      r"\1pub unsafe fn %s(" % method, text, count=1, flags=re.M)
    text = text.replace("pub struct LinkClass {\n    Next:",
                        "pub struct LinkClass {\n    pub Next:", 1)
    text = text.replace("    Prev: *mut LinkClass,",
                        "    pub Prev: *mut LinkClass,", 1)
    return text


def fix_overload_numbering(text: str) -> str:
    """`*_9`/`*_11` are called but never defined; bind to `*_8`/`*_10`."""
    text = text.replace("Head_Of_List_9()", "Head_Of_List_8().cast_mut()")
    text = text.replace("Tail_Of_List_11()", "Tail_Of_List_10().cast_mut()")
    if "Head_Of_List_9" in text or "Tail_Of_List_11" in text:
        raise SystemExit(
            "patch_mixfile_td_output: an undefined overload number survived")
    return text


def init_base_links(text: str) -> str:
    """The base default constructor cpp2rust dropped: zero the two links."""
    anchor = ("        (&raw mut (*this).Data).write(std::ptr::null_mut());\n"
              "        let mut file: FileStub = std::mem::zeroed();")
    if anchor not in text:
        # The normaliser may have collapsed the two statements differently.
        anchor = "        (&raw mut (*this).Data).write(std::ptr::null_mut());\n"
        if anchor not in text:
            raise SystemExit(
                "patch_mixfile_td_output: the constructor's initial writes were not found")
        addition = (anchor
                    + "        (&raw mut (*this).Next).write(std::ptr::null_mut());\n"
                    + "        (&raw mut (*this).Prev).write(std::ptr::null_mut());\n")
        return text.replace(anchor, addition, 1)
    addition = (anchor.replace(
        "        (&raw mut (*this).Data).write(std::ptr::null_mut());\n",
        "        (&raw mut (*this).Data).write(std::ptr::null_mut());\n"
        "        (&raw mut (*this).Next).write(std::ptr::null_mut());\n"
        "        (&raw mut (*this).Prev).write(std::ptr::null_mut());\n"))
    return text.replace(anchor, addition, 1)


def rebind_base_calls(text: str) -> str:
    """Re-bind the dropped-base method calls onto the translated `LinkClass`."""
    text = re.sub(r"\(\*(\w+)\)\.Zap\(\)",
                  r"LinkClass::Zap(&mut *(\1 as *mut LinkClass))", text)
    text = re.sub(r"\(\*(\w+)\)\.Get_Next\(\)",
                  r"LinkClass::Get_Next(&*(\1 as *const LinkClass))", text)
    text = re.sub(r"\(\*(\w+)\)\.Remove\(\)",
                  r"LinkClass::Remove(&mut *(\1 as *mut LinkClass))", text)
    text = text.replace(
        "(*this).Add_Tail(&mut (*(*First_6_get_mut())))",
        "LinkClass::Add_Tail(&mut *(this as *mut LinkClass), "
        "(*First_6_get_mut()) as *mut LinkClass)")
    if re.search(r"\(\*\w+\)\.(?:Zap|Get_Next|Remove|Add_Tail)\(", text):
        raise SystemExit(
            "patch_mixfile_td_output: a dropped-base call survived the re-binding")
    return text


def fix_array_frees(text: str) -> str:
    """`delete [] Data` frees the `DataSize` slice the allocation made."""
    pattern = re.compile(
        r"Box::from_raw\(::std::slice::from_raw_parts_mut\(\s*__p,\s*"
        r"cnc_malloc_usable_size\(__p as \*mut c_void\)\s*"
        r"/ ::std::mem::size_of::<\(\)>\(\),\s*\)\)", re.S)
    text, count = pattern.subn(
        "Box::from_raw(::std::slice::from_raw_parts_mut("
        "__p as *mut c_char, (*this).DataSize.max(0) as usize))", text)
    if count != 1:
        raise SystemExit(
            "patch_mixfile_td_output: found %d `delete [] Data` spellings, expected 1"
            % count)
    return text


def route_libc(text: str) -> str:
    for old, new in (
        ("libc::fopen(", "cnc_fopen("),
        ("libc::fclose(", "cnc_fclose("),
        ("libc::fseek(", "cnc_fseek("),
        ("libc::ftell(", "cnc_ftell("),
        ("libc::strcasecmp(", "cnc_strcasecmp("),
        ("::libc::c_long", "i64"),
        ("libc::c_long", "i64"),
        ("::libc::SEEK_CUR", "1"),
        ("libc::SEEK_CUR", "1"),
        ("::libc::FILE", "c_void"),
        ("libc::FILE", "c_void"),
        ("fread_unsafe(", "cnc_fread("),
        ("free_unsafe(", "cnc_free("),
        ("cpp2rust_exit(", "std::process::exit("),
    ):
        text = text.replace(old, new)
    if "libc::" in text or "fread_unsafe" in text or "free_unsafe" in text:
        raise SystemExit(
            "patch_mixfile_td_output: an unrouted C library call survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Every shape and every constant is asserted before a single rewrite.
    assert_shape(text)

    text = pack_file_header(text)
    text = publish_fields(text)
    text = hoist_link_fields(text)
    text = publish_link_methods(text)
    text = fix_overload_numbering(text)
    text = init_base_links(text)
    text = rebind_base_calls(text)
    text = fix_array_frees(text)
    text = route_libc(text)

    if text.count("{") != text.count("}"):
        raise SystemExit(
            "patch_mixfile_td_output: braces are unbalanced (%d vs %d)"
            % (text.count("{"), text.count("}")))

    dst.write_text(text)
    print("patch_mixfile_td_output: 6-byte FileHeader pinned; SubBlock order "
          "CRC/Offset/Size asserted; LinkClass base and links hoisted; list "
          "overloads re-bound; DataSize array free restored; libc routed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
