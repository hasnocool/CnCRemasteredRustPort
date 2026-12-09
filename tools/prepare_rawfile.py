#!/usr/bin/env python3
"""Normalise the `rawfile` extraction for cpp2rust.

`REDALERT/RAWFILE.CPP` is `RawFileClass`: the first class in the file chain that
actually performs I/O, over the DOS file API. Unlike `ramfile` and `bfiofile`
there is no base to trim -- the module *is* the disk file class -- so the
pre-pass keeps every member body and changes only what the translation cannot
carry:

* `wwfile.h`'s `FileClass` is a data-less abstract base, and with it in place
  cpp2rust lowers the class with an *empty* impl: every member is a `virtual`
  override, so the bodies are dropped. The base is therefore dropped from the
  derivation and the class de-virtualised -- the same trim `prepare_ramfile.py`
  applies, and for the same measured reason.
* The Win32/`_dos_*` header block and the DOS include block are routed at
  `rawfilestub.h`, which spells the DOS file API over stdio (see that header for
  the two DOS-only pieces that have no stdio equivalent).
* The filename member is `char const * const` in the shipped header and
  re-assigns through a `((char *&)Filename)` cast. cpp2rust cannot carry a const
  member, and the cast is undefined behaviour; the member becomes a plain
  pointer, exactly as the Tiberian Dawn copy of the same file already spells it.
* `unsigned Allocated:1` is a bitfield, and cpp2rust lowers bitfields to
  full-width fields -- the trap the Base64 slice documents. It is a boolean, so
  it is spelled `bool`.
* Win32 `long` is pinned to 32 bits in the six signatures that use it: on
  x86_64 Linux it would be 64-bit and every byte count and seek wrong.

Idempotent: it rewrites the checked-in extraction in place and asserts the post
state, so a second run is a no-op.

Usage: prepare_rawfile.py [DIR]
"""
import re
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "rawfile"

# The shipped Win32/DOS spelling of the handle, replaced by the stub's.
WIN32_BLOCK = re.compile(
    r'#ifdef WIN32\n#include\t<windows\.h>\n\n#define\tNULL_HANDLE.*?'
    r'#include\t"wwfile\.h"\n', re.S)

# The DOS include block in the .cpp. The flag it declares lives in the stub.
DOS_INCLUDES = re.compile(
    r'#ifndef WIN32\n#include\t<fcntl\.h>\n#include\t<io\.h>\n#include\t<dos\.h>\n'
    r'extern short Hard_Error_Occured;\n#endif\n')

# The dead error-number list, inside `#ifdef NEVER`.
NEVER_BLOCK = re.compile(r'#ifdef NEVER\n.*?\n#endif\n', re.S)

# `Is_Open`'s shipped body compares the DOS handle with -1; the stub's handle is
# a `FILE *`, so the comparison is against `NULL_HANDLE`.
IS_OPEN_BODY = re.compile(
    r'#ifdef WIN32\n\treturn\(Handle != INVALID_HANDLE_VALUE\);\n'
    r'#else\n\treturn \(Handle >= 0\);\n#endif')

# The default constructor's handle initializer has the same Win32/DOS split.
HANDLE_INIT = re.compile(
    r'#ifdef WIN32\n\tHandle\(INVALID_HANDLE_VALUE\),\n\t#else\n'
    r'\tHandle\(-1\),\n\t#endif')

CAST_ASSIGNMENT = re.compile(r'\(\(char \*&\)Filename\) = (.*?);')


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def prepare(root: Path) -> None:
    for name in ("rawfile.cpp", "rawfile.h", "rawfilestub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_rawfile: %s is missing" % (root / name))

    header = root / "rawfile.h"
    text = header.read_text()
    text = WIN32_BLOCK.sub('#include "rawfilestub.h"\n', text)
    text = NEVER_BLOCK.sub("", text)
    text = text.replace("class RawFileClass : public FileClass",
                        "class RawFileClass", 1)
    text = IS_OPEN_BODY.sub("\treturn (Handle != NULL_HANDLE);", text)
    text = HANDLE_INIT.sub("\tHandle(NULL_HANDLE),", text)
    text = text.replace("char const * const Filename;",
                        "char const * Filename;", 1)
    text = text.replace("const char *Filename;", "char const * Filename;", 1)
    text = text.replace("char const *Filename;", "char const * Filename;", 1)
    text = text.replace("unsigned Allocated:1;", "bool Allocated;", 1)
    text = re.sub(r"\bvirtual\s+", "", text)
    text = CAST_ASSIGNMENT.sub(r"Filename = \1;", text)
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    header.write_text(text)

    source = root / "rawfile.cpp"
    text = source.read_text()
    text = text.replace("#include\t<direct.h>\n#include\t<share.h>\n", "")
    text = DOS_INCLUDES.sub("", text)
    text = re.sub(r"#pragma warning\([^\n]*\)\n", "", text)
    text = CAST_ASSIGNMENT.sub(r"Filename = \1;", text)
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    source.write_text(text)

    # Nothing the translation cannot carry may survive.
    for name in ("rawfile.cpp", "rawfile.h"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "wwfile.h", "windows.h", "dos.h",
                    "direct.h", "share.h"):
            if re.search(r'#include\s+"%s"' % re.escape(bad), body):
                raise SystemExit("prepare_rawfile: %s still includes %s" % (name, bad))
        if "virtual" in body:
            raise SystemExit("prepare_rawfile: %s still has a `virtual`" % name)
        if "char *&" in body:
            raise SystemExit("prepare_rawfile: %s still has the const cast" % name)
        if re.search(r"\blong\b", body):
            raise SystemExit("prepare_rawfile: %s still has an unpinned `long`" % name)
        if ":1;" in body:
            raise SystemExit("prepare_rawfile: %s still has a bitfield" % name)

    htext = header.read_text()
    for marker in ('#include "rawfilestub.h"', "class RawFileClass\n",
                   "int32_t Read(", "int32_t Seek(", "int32_t Size(",
                   "int32_t Write(", "uint32_t Get_Date_Time(",
                   "bool Set_Date_Time(", "bool Allocated;",
                   "char const * Filename;"):
        if marker not in htext:
            raise SystemExit("prepare_rawfile: %r is missing from the header" % marker)

    ctext = source.read_text()
    for method in ("Set_Name", "Open", "Is_Available", "Close", "Read", "Write",
                   "Seek", "Size", "Create", "Delete", "Get_Date_Time",
                   "Set_Date_Time", "Bias", "Raw_Seek", "Error"):
        if "RawFileClass::%s(" % method not in ctext:
            raise SystemExit("prepare_rawfile: the method `%s` is missing" % method)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_rawfile: %s is not a directory" % root, file=sys.stderr)
        return 1
    prepare(root)
    print("prepare_rawfile: wwfile.h routed at the stdio stub, the class "
          "de-virtualised, the const filename member and the bitfield spelled "
          "plainly, `long` pinned to 32 bits")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
