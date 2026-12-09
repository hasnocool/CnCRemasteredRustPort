#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `CCFileClass` translation needs.

`REDALERT/CCFILE.CPP` is 217 own live lines: the mixfile routing, the nested
archive date/time recursion, and the ten-slot compatibility file shim. It
derives from `CDFileClass`, which the extraction spells non-virtual and inline
over stdio in `ccfilestub.h`.

The translation arrives with these shape changes, all asserted before they are
rewritten:

1. **The base's fields are already flattened** into `CCFileClass` (the
   normaliser does it from the inheritance), in `ccfilestub.h`'s order, so the
   `CDFileClass::X(this, ...)` calls are sound once the receiver is cast.
2. **The base calls are missing their cast.** cpp2rust keeps the qualified
   spelling but passes a `*mut CCFileClass` (or `self as *mut CCFileClass`)
   where `*mut CDFileClass` is expected. C++'s single inheritance puts the
   base at offset zero and so does the flattened `#[repr(C)]` struct, so the
   cast is what the C++ makes.
3. **The default constructor was lowered to a trait.** cpp2rust emitted
   `DefaultConstructibleUnsafe::default_constructor`, which the normaliser
   drops, and the compat shim's `static CCFileClass Handles[10]` is initialised
   with `std::mem::zeroed()` -- which is not the shipped constructor: the base
   defaults `Rights` to `READ` and `BiasLength` to `-1`, and zero leaves both
   wrong. The constructor is restored and the array initialised with it.
4. **The filename constructor is numbered `construct_1`** while its call sites
   spell `construct_2`; it is renamed to the spelling the call sites use.
5. **`new(&Data) ::Buffer` lowers to a leaked temporary.** The shipped
   placement construction into the member is restored, as `statbtn` does.
6. **`Buffer::Reset`'s `delete[]`** divides by `size_of::<()>()`, which is
   zero; the allocation was `new char[size]`, so the free spells that length.
7. **`libc` spellings** move onto `cnc_support::libcshim`'s names and the POSIX
   `SEEK_*`/errno values, and the struct fields and methods are published for
   the wrapper.

Usage: patch_ccfile_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

CONSTANTS = (
    ("EACCES", "13"),
    ("EBADF", "9"),
    ("EINVAL", "22"),
    ("EIO", "5"),
    ("ENOENT", "2"),
    ("ENOMEM", "12"),
    ("ENOSPC", "28"),
    ("SEEK_CUR", "1"),
    ("SEEK_SET", "0"),
    ("SEEK_END", "2"),
)

# cpp2rust's `delete[]` shape over `Buffer::BufferPtr`. `size_of::<()>()` is
# zero, so the division panics rather than frees; the allocation was
# `new char[Size]`.
ALLOCATION_FREE = (
    "let mut __p = (*this).BufferPtr;\n"
    "                if !__p.is_null() {\n"
    "                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
    "                        __p,\n"
    "                        cnc_malloc_usable_size(__p as *mut c_void)\n"
    "                            / ::std::mem::size_of::<()>(),\n"
    "                    )))\n"
    "                }"
)
LENGTH_FREE = (
    "let mut __p = (*this).BufferPtr;\n"
    "                if !__p.is_null() {\n"
    "                    let __len = (*this).Size.max(0) as usize;\n"
    "                    if __len != 0 {\n"
    "                        ::std::mem::drop(Box::from_raw(\n"
    "                            ::std::slice::from_raw_parts_mut(__p, __len),\n"
    "                        ))\n"
    "                    }\n"
    "                }"
)

DEFAULT_CONSTRUCT = """    pub unsafe fn construct(this: *mut Self) {
        // `CDFileClass(void)` (`CDFILE.CPP:69-72`) plus `Position(0)`.
        (*this).Rights = 1_i32;
        (*this).BiasStart = 0_i32;
        (*this).BiasLength = -1_i32;
        (*this).Handle = std::ptr::null_mut();
        (*this).Filename = std::ptr::null();
        (*this).Allocated = false;
        (*this).IsDisabled = 0_u32;
        (*this).Data.BufferPtr = std::ptr::null_mut();
        (*this).Data.Size = 0;
        (*this).Data.IsAllocated = false;
        (*this).Position = 0_i32;
    }
"""


def impl_blocks(text, name):
    for match in re.finditer(r"impl %s \{" % re.escape(name), text):
        i = match.end() - 1
        depth = 0
        for k in range(i, len(text)):
            if text[k] == "{":
                depth += 1
            elif text[k] == "}":
                depth -= 1
                if depth == 0:
                    yield (match.start(), k + 1)
                    break


def struct_body(text, name):
    marker = "pub struct %s {" % name
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return i, j


def publish_fields(text, name):
    i, j = struct_body(text, name)
    body = text[i:j]
    body = re.sub(r"\n(\s*)(?!pub )(\w+):", r"\n\1pub \2:", body)
    return text[:i] + body + text[j:]


def publish_methods(text, name):
    out = text
    for start, end in sorted(impl_blocks(out, name), reverse=True):
        block = out[start:end]
        block = re.sub(r"\n\s*unsafe fn ", "\n    pub unsafe fn ", block)
        out = out[:start] + block + out[end:]
    return out


def cast_base_calls(text):
    out = text
    for start, end in sorted(impl_blocks(out, "CCFileClass"), reverse=True):
        block = out[start:end]
        block = re.sub(r"CDFileClass::(\w+)\(this,",
                       r"CDFileClass::\1(this as *mut CDFileClass,", block)
        block = re.sub(r"CDFileClass::(\w+)\(this\)",
                       r"CDFileClass::\1(this as *mut CDFileClass)", block)
        block = re.sub(r"CDFileClass::(\w+)\(\(self as \*mut CCFileClass\),",
                       r"CDFileClass::\1((self as *mut CCFileClass as *mut CDFileClass),", block)
        block = re.sub(r"CDFileClass::(\w+)\(\(self as \*mut CCFileClass\)\)",
                       r"CDFileClass::\1((self as *mut CCFileClass as *mut CDFileClass))", block)
        block = re.sub(r"CDFileClass::(\w+)\(\(self as \*const CCFileClass\)\.cast_const\(\)\)",
                       r"CDFileClass::\1((self as *const CCFileClass as *const CDFileClass))", block)
        out = out[:start] + block + out[end:]
    if "this as *mut CDFileClass" not in out:
        raise SystemExit("patch_ccfile_output: no base receiver was cast")
    return out


def rename_constructor(text):
    # The filename constructor, inside its own `impl CCFileClass` block.
    for start, end in list(impl_blocks(text, "CCFileClass")):
        block = text[start:end]
        if "pub unsafe fn construct_1(this: *mut Self, mut filename:" in block:
            block = block.replace(
                "pub unsafe fn construct_1(this: *mut Self, mut filename:",
                "pub unsafe fn construct_2(this: *mut Self, mut filename:", 1)
            text = text[:start] + block + text[end:]
            return text
    raise SystemExit("patch_ccfile_output: the filename constructor is missing")


def add_default_constructor(text):
    marker = "impl CCFileClass {"
    if DEFAULT_CONSTRUCT in text:
        return text
    i = text.index(marker)
    brace = text.index("{", i) + 1
    text = text[:brace] + "\n" + DEFAULT_CONSTRUCT + text[brace:]
    # The filename constructor runs the base's default constructor first in
    # C++; cpp2rust emits only the member initialisers it can see.
    old = ("pub unsafe fn construct_2(this: *mut Self, mut filename: *const c_char) {\n"
           "        Buffer::construct_1(&raw mut (*this).Data, std::ptr::null_mut(), 0);")
    new = ("pub unsafe fn construct_2(this: *mut Self, mut filename: *const c_char) {\n"
           "        CCFileClass::construct(this);\n"
           "        Buffer::construct_1(&raw mut (*this).Data, std::ptr::null_mut(), 0);")
    if old not in text:
        raise SystemExit("patch_ccfile_output: the filename constructor body moved")
    return text.replace(old, new, 1)


def fix_handles_init(text):
    old = ("        std::array::from_fn::<_, 10, _>(|_| {\n"
           "            let mut __v: CCFileClass = std::mem::zeroed();\n"
           "            \n"
           "            __v\n"
           "        })")
    new = ("        std::array::from_fn::<_, 10, _>(|_| {\n"
           "            let mut __v: CCFileClass = std::mem::zeroed();\n"
           "            CCFileClass::construct(&raw mut __v);\n"
           "            __v\n"
           "        })")
    if old not in text:
        raise SystemExit("patch_ccfile_output: the Handles array initialiser moved")
    return text.replace(old, new, 1)


def fix_placement_new(text):
    text, n1 = re.subn(
        r"\{\n\s*let mut __p: \*mut Buffer = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\n"
        r"\s*Buffer::construct_1\(__p, std::ptr::null_mut\(\), 0\);\n\s*__p\n\s*\};",
        "Buffer::construct_1(&raw mut self.Data, std::ptr::null_mut(), 0);",
        text)
    text, n2 = re.subn(
        r"\{\n\s*let mut __p: \*mut Buffer = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\n"
        r"\s*Buffer::construct_1\(__p, pointer, length\);\n\s*__p\n\s*\};",
        "Buffer::construct_1(&raw mut self.Data, pointer, length);",
        text)
    if (n1, n2) != (1, 1):
        raise SystemExit("patch_ccfile_output: the placement constructions moved "
                         "(%d, %d)" % (n1, n2))
    if "Box::leak(Box::new(std::mem::zeroed()))" in text:
        raise SystemExit("patch_ccfile_output: a leaked placement temporary survived")
    return text


def spell_the_free(text):
    if ALLOCATION_FREE not in text:
        raise SystemExit("patch_ccfile_output: the buffer free's shape is missing")
    text = text.replace(ALLOCATION_FREE, LENGTH_FREE, 1)
    if "size_of::<()>" in text:
        raise SystemExit("patch_ccfile_output: a zero-sized division survived")
    return text


def route_libc(text):
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    text = text.replace("free_unsafe(", "cnc_free(")
    text = text.replace("(*cpp2rust_errno_unsafe())", "cnc_errno()")
    if "cpp2rust_errno_unsafe" in text:
        raise SystemExit("patch_ccfile_output: an un-dereferenced errno access survived")
    for name in ("fopen", "fclose", "fflush", "fseek", "ftell"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    text = text.replace("::libc::FILE", "c_void")
    text = text.replace("*mut c_void::FILE", "*mut c_void")
    text = text.replace("::libc::c_long", "i64")
    for name, value in CONSTANTS:
        text = text.replace("::libc::%s" % name, value)
        text = text.replace("libc::%s" % name, value)
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_ccfile_output: a libc-qualified name survived")
    return text


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for name in ("Buffer", "MixFileClass", "CDFileClass", "CCFileClass"):
        if "pub struct %s {" % name not in text:
            raise SystemExit("patch_ccfile_output: %s is missing" % name)
    for member in ("construct_1", "Is_Resident", "Error", "Write", "Read",
                   "Seek", "Size", "Is_Available", "Is_Open", "Close",
                   "Open_8", "Open_7", "Get_Date_Time", "Set_Date_Time"):
        if "fn %s(" % member not in text:
            raise SystemExit("patch_ccfile_output: the method `%s` is missing" % member)
    if "fn Offset(" not in text:
        raise SystemExit("patch_ccfile_output: the mixfile probe is missing")

    text = rename_constructor(text)
    text = add_default_constructor(text)
    text = fix_handles_init(text)
    text = cast_base_calls(text)
    text = publish_fields(text, "Buffer")
    text = publish_fields(text, "CDFileClass")
    text = publish_fields(text, "CCFileClass")
    text = publish_methods(text, "CDFileClass")
    text = publish_methods(text, "CCFileClass")
    text = fix_placement_new(text)
    text = spell_the_free(text)
    text = route_libc(text)

    # The static array's accessor is forced from the init hook; moving the
    # array out of `&` does not compile, and the accessor initialises lazily.
    text = text.replace("    *Handles_5_get();\n", "    let _ = Handles_5_get();\n")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ccfile_output: braces unbalanced by %d" % depth)
    dest.write_text(text)
    print("patch_ccfile_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
