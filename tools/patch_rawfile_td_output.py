#!/usr/bin/env python3
"""Apply the closure-specific fixes the `RawFileClass` translation needs.

`TIBERIANDAWN/RAWFILE.CPP` is `RawFileClass`: the first class in the file chain that
actually performs I/O. `tools/prepare_rawfile_td.py` gets it as far as compiling
C++ -- the data-less ABC dropped, the class de-virtualised, the DOS header block
routed at `rawfilestub.h`, the const filename member and the bitfield spelled
plainly, Win32 `long` pinned. What the translation still needs is small, and all
of it is the shape the other file slices already document:

1. **The crate's own state published.** cpp2rust leaves every field private and
   the wrapper reads and writes all eight. Access is not layout.
2. **The stripped default constructor.** The header's `RawFileClass(void)` is
   inline, so cpp2rust lowers it as `DefaultConstructibleUnsafe` and the
   normaliser drops that impl. Its initialiser list is re-emitted as
   `default_construct`, in declaration order, because the default and the
   filename constructor differ (`Rights(READ)` against `Rights(0)`) and the
   wrapper must build the one the original builds.
3. **The DOS API's spellings onto the shim.** The stdio calls arrive as
   `libc::fopen`/`fclose`/`fseek`/`ftell` and cpp2rust's own
   `fread_unsafe`/`fwrite_unsafe`, mapped onto `cnc_support::libcshim`'s
   `cnc_*` names; `remove`, `free`, `strdup` and `errno` likewise; the two
   date/time helpers onto the crate's `cnc_dos_getftime`/`cnc_dos_setftime`;
   `::libc::FILE` becomes `*mut c_void`; and the DOS constants become the POSIX
   values the stub gave them.

Usage: patch_rawfile_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = ("Rights", "BiasStart", "BiasLength", "Handle", "Filename", "Date",
          "Time", "Allocated")

# `rawfilestub.h` spells the constants; the Rust side spells their values.
CONSTANTS = (
    ("ENOMEM", "12"),
    ("ENOSPC", "28"),
    ("EACCES", "13"),
    ("ENOENT", "2"),
    ("EINVAL", "22"),
    ("EBADF", "9"),
    ("O_RDONLY", "0"),
    ("O_RDWR", "2"),
    ("O_CREAT", "64"),
    ("SEEK_CUR", "1 /* SEEK_CUR */"),
    ("SEEK_SET", "0 /* SEEK_SET */"),
    ("SEEK_END", "2 /* SEEK_END */"),
)

DEFAULT_CONSTRUCT = """
impl RawFileClass {
    /// `RawFileClass(void)`: the header's inline default constructor, which the
    /// normaliser strips with the `DefaultConstructibleUnsafe` impl. The writes
    /// are its initialiser list, in declaration order -- note `Rights(READ)`,
    /// which is what separates it from the filename form.
    pub unsafe fn default_construct(this: *mut Self) {
        (&raw mut (*this).Rights).write(1);
        (&raw mut (*this).BiasStart).write(0);
        (&raw mut (*this).BiasLength).write(-1_i32);
        (&raw mut (*this).Handle).write(std::ptr::null_mut());
        (&raw mut (*this).Filename).write(std::ptr::null());
        (&raw mut (*this).Date).write(0_u16);
        (&raw mut (*this).Time).write(0_u16);
        (&raw mut (*this).Allocated).write(false);
    }
}
"""


def publish_state(text: str) -> str:
    marker = "pub struct RawFileClass {"
    i = text.index(marker)
    j = text.index("\n}", i)
    body = text[i:j]
    published = body
    for name in FIELDS:
        published = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                           lambda m: "\n%spub %s:" % (m.group(1), name), published)
    if published == body:
        raise SystemExit("patch_rawfile_td_output: no RawFileClass field was published")
    for name in FIELDS:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), published) is None:
            raise SystemExit("patch_rawfile_td_output: %s is still private" % name)
    return text[:i] + published + text[j:]


def spell_default_construct(text: str) -> str:
    """Re-emit the stripped `RawFileClass(void)`."""
    if "default_construct" in text:
        return text
    marker = "\nimpl RawFileClass {"
    if marker not in text:
        raise SystemExit("patch_rawfile_td_output: no impl block to extend")
    return text + DEFAULT_CONSTRUCT


def route_libc(text: str) -> str:
    # The helpers the stub spells over stdio, and cpp2rust's own intrinsics.
    text = text.replace("libcc2rs::fread_unsafe(", "cnc_fread(")
    text = text.replace("libcc2rs::fwrite_unsafe(", "cnc_fwrite(")
    text = text.replace("libcc2rs::free_unsafe(", "cnc_free(")
    text = text.replace("libcc2rs::strdup_unsafe(", "cnc_strdup(")
    # The normaliser strips the `libcc2rs::` qualifier, leaving the bare
    # intrinsic names; route those too.
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    text = text.replace("free_unsafe(", "cnc_free(")
    text = text.replace("strdup_unsafe(", "cnc_strdup(")
    text = re.sub(r"\bremove_\d+\(", "cnc_remove(", text)
    text = re.sub(r"\bcnc_dos_getftime_\d+\(", "cnc_dos_getftime(", text)
    text = re.sub(r"\bcnc_dos_setftime_\d+\(", "cnc_dos_setftime(", text)
    # cpp2rust spells `errno` as a call returning a *location*, so the generated
    # code dereferences it; the shim's accessor returns the value.
    text = text.replace("(*cpp2rust_errno_unsafe())", "cnc_errno()")
    if "cpp2rust_errno_unsafe" in text:
        raise SystemExit("patch_rawfile_td_output: an un-dereferenced errno survived")
    for name in ("fopen", "fclose", "fseek", "ftell"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    text = text.replace("::libc::c_long", "i64")
    for name, value in CONSTANTS:
        text = text.replace("::libc::%s" % name, value)
        text = text.replace("libc::%s" % name, value)
    text = text.replace("::libc::FILE", "c_void")
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_rawfile_td_output: a libc-qualified name survived")
    if "libcc2rs" in text:
        raise SystemExit("patch_rawfile_td_output: a libcc2rs call survived")
    if "_unsafe(" in text:
        raise SystemExit("patch_rawfile_td_output: a bare cpp2rust intrinsic survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct RawFileClass {" not in text:
        raise SystemExit("patch_rawfile_td_output: the RawFileClass struct is missing")
    for method in ("File_Name", "Set_Name", "Open_12", "Open_13", "Is_Available",
                   "Is_Open", "Read", "Write", "Seek", "Size", "Create", "Delete",
                   "Close", "Get_Date_Time", "Set_Date_Time", "Bias", "Raw_Seek",
                   "Error"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_rawfile_td_output: the method `%s` is missing" % method)

    text = publish_state(text)
    text = spell_default_construct(text)
    text = route_libc(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_rawfile_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_rawfile_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
