#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `CCFileClass` translation needs.

`TIBERIANDAWN/CCFILE.CPP` is 207 own live lines: the mixfile routing over the
five explicit fields (`FromDisk`, `Pointer`, `Start`, `Position`, `Length`) and
the ten-slot compatibility shim. It derives from `CDFileClass`, which the
extraction spells non-virtual and inline over stdio in `ccfilestub.h`.

The translation needs the same finishing as the Red Alert twin, minus the
`Buffer`:

1. **The base calls are missing their cast.** cpp2rust keeps the qualified
   spelling but passes a `*mut CCFileClass` where `*mut CDFileClass` is
   expected; C++'s offset zero is what the flattened `#[repr(C)]` struct gives.
2. **The default constructor was lowered to a trait** and the compatibility
   shim's `static CCFileClass Handles[10]` is initialised with
   `std::mem::zeroed()`, which leaves the base's `Rights = 0` and
   `BiasLength = 0` instead of `READ` and `-1`. The constructor is restored and
   the array initialised with it.
3. **The filename constructor is numbered `construct_1`** while its call sites
   spell `construct_2`; it is renamed, and the default constructor is run first
   as C++ does.
4. **`libc`/`cpp2rust_exit` spellings** move onto `cnc_support::libcshim`'s
   names and the POSIX `SEEK_*`/errno values; `exit` becomes
   `std::process::exit` (unreachable -- the CD check never fails).
5. The struct fields and methods are published for the wrapper.

Usage: patch_ccfile_td_output.py IN.rs OUT.rs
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

DEFAULT_CONSTRUCT = """    pub unsafe fn construct(this: *mut Self) {
        // `CDFileClass(void)` (`CDFILE.CPP:69-72`) plus the five members
        // `CCFILE.CPP:146-152` sets.
        (*this).Rights = 1_i32;
        (*this).BiasStart = 0_i32;
        (*this).BiasLength = -1_i32;
        (*this).Handle = std::ptr::null_mut();
        (*this).Filename = std::ptr::null();
        (*this).Allocated = false;
        (*this).IsDisabled = 0_u32;
        (*this).FromDisk = false;
        (*this).Pointer = std::ptr::null_mut();
        (*this).Start = 0_i32;
        (*this).Position = 0_i32;
        (*this).Length = 0_i32;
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
    # The compatibility shim passes an array element directly; the base wants a
    # `CDFileClass` pointer at the same offset.
    out = re.sub(
        r"&raw mut \(\*(Handles_\d+_get_mut\(\))\)\n(\s*)\[\(index\) as usize\],",
        lambda m: ("((&raw mut (*%s)\n%s[(index) as usize]) as *mut CCFileClass "
                   "as *mut CDFileClass)," % (m.group(1), m.group(2))),
        out)
    if "this as *mut CDFileClass" not in out:
        raise SystemExit("patch_ccfile_td_output: no base receiver was cast")
    return out


def rename_constructor(text):
    for start, end in list(impl_blocks(text, "CCFileClass")):
        block = text[start:end]
        if "pub unsafe fn construct_1(this: *mut Self, mut filename:" in block:
            block = block.replace(
                "pub unsafe fn construct_1(this: *mut Self, mut filename:",
                "pub unsafe fn construct_2(this: *mut Self, mut filename:", 1)
            text = text[:start] + block + text[end:]
            return text
    raise SystemExit("patch_ccfile_td_output: the filename constructor is missing")


def add_default_constructor(text):
    marker = "impl CCFileClass {"
    if DEFAULT_CONSTRUCT in text:
        return text
    i = text.index(marker)
    brace = text.index("{", i) + 1
    text = text[:brace] + "\n" + DEFAULT_CONSTRUCT + text[brace:]
    old = ("pub unsafe fn construct_2(this: *mut Self, mut filename: *const c_char) {\n"
           "        (&raw mut (*this).FromDisk).write(false);")
    new = ("pub unsafe fn construct_2(this: *mut Self, mut filename: *const c_char) {\n"
           "        CCFileClass::construct(this);\n"
           "        (&raw mut (*this).FromDisk).write(false);")
    if old not in text:
        raise SystemExit("patch_ccfile_td_output: the filename constructor body moved")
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
        raise SystemExit("patch_ccfile_td_output: the Handles array initialiser moved")
    return text.replace(old, new, 1)


def route_libc(text):
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    text = text.replace("free_unsafe(", "cnc_free(")
    text = text.replace("(*cpp2rust_errno_unsafe())", "cnc_errno()")
    text = text.replace("cpp2rust_exit(", "std::process::exit(")
    if "cpp2rust_errno_unsafe" in text:
        raise SystemExit("patch_ccfile_td_output: an un-dereferenced errno access "
                         "survived")
    for name in ("fopen", "fclose", "fflush", "fseek", "ftell"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    text = text.replace("::libc::FILE", "c_void")
    text = text.replace("::libc::c_long", "i64")
    for name, value in CONSTANTS:
        text = text.replace("::libc::%s" % name, value)
        text = text.replace("libc::%s" % name, value)
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_ccfile_td_output: a libc-qualified name survived")
    return text


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for name in ("MixFileClass", "CDFileClass", "CCFileClass"):
        if "pub struct %s {" % name not in text:
            raise SystemExit("patch_ccfile_td_output: %s is missing" % name)
    for member in ("Is_Open", "Error", "Write", "Read", "Seek", "Size",
                   "Is_Available", "Close", "Open_5", "Open_4"):
        if "fn %s(" % member not in text:
            raise SystemExit("patch_ccfile_td_output: the method `%s` is missing"
                             % member)
    for function in ("Open_File_7", "Close_File_8", "Read_File_9",
                     "Write_File_10", "Find_File_11", "File_Size_14",
                     "Seek_File_15", "WWDOS_Shutdown_16",
                     "Unfragment_File_Cache_17"):
        if "fn %s(" % function not in text:
            raise SystemExit("patch_ccfile_td_output: `%s` is missing" % function)
    if "fn Offset(" not in text:
        raise SystemExit("patch_ccfile_td_output: the mixfile probe is missing")

    text = rename_constructor(text)
    text = add_default_constructor(text)
    text = fix_handles_init(text)
    text = cast_base_calls(text)
    text = publish_fields(text, "CDFileClass")
    text = publish_fields(text, "CCFileClass")
    text = publish_methods(text, "CDFileClass")
    text = publish_methods(text, "CCFileClass")
    text = route_libc(text)

    # The static array's accessor is forced from the init hook; moving the
    # array out of `&` does not compile, and the accessor initialises lazily.
    text = re.sub(r"\n    \*Handles_(\d+)_get\(\);\n",
                  r"\n    let _ = Handles_\1_get();\n", text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ccfile_td_output: braces unbalanced by %d" % depth)
    dest.write_text(text)
    print("patch_ccfile_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
