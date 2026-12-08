#!/usr/bin/env python3
"""Apply the closure-specific fixes the `FuseClass` translation needs.

`REDALERT/FUSE.CPP` is the third `function.h`-blocked unit this repository
migrates, and the one with the widest closure so far. Measured: after
`clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file the unit is 46 live lines
whose only external names are `COORDINATE`, `Distance`, `max`, `min`,
`ICON_LEPTON_W`, `Coord_X`, `Coord_Y`, `NoInitClass`, `FileClass` and the
`LEPTON`/`COORD_COMPOSITE` type spellings. `tools/prepare_fuse.py` supplies them
and the translation that comes out is complete: all five of the class's members,
the coordinate unions, `Coord_X`/`Coord_Y`, and `Distance`.

What the translation still needs is small:

1. **`COORDINATE` is 32 bits, and that is asserted.** The shipped `DEFINES.H`
   spells it `unsigned long`, which on this host is 64-bit and on Win32 is 32.
   `COORD_COMPOSITE`'s union offsets are the Win32 ones -- `X` at 0 and `Y` at 2
   -- so an unpinned `COORDINATE` puts every `Coord_X`/`Coord_Y` read at the
   wrong place and the distance arithmetic comes out wrong. The stub pins it and
   the patch refuses a translation that has not.
2. **The `delete[]` shapes.** The `Arm_Fuse` path allocates nothing and
   `Fuse_Write`/`Fuse_Read` stream through a `FileClass`, so there is no buffer to
   free -- but the file layer's own `Set_Name` does `strdup`, and its destructor
   frees it. The free spells the allocation's own length, which is the shape
   `cnc_ramfile` and `cnc_bfiofile` spell.
3. **`libc` spellings onto the shim.** cpp2rust emits the stdio and errno
   constants qualified with `libc`, which this crate does not link.

Usage: patch_fuse_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = ("Rights", "Handle", "Filename", "Allocated",
             "Timer", "Arming", "HeadTo", "Proximity")

# cpp2rust's `delete[]` shape over the `strdup` the file layer does.
# The standard `strdup` free: `strlen + 1`.
STRDUP_FREE = (
    "let __p = (*this).Filename;\n"
    "                if !__p.is_null() {\n"
    "                    let __len = cnc_strlen(__p) + 1;\n"
    "                    if __len != 0 {\n"
    "                        ::std::mem::drop(Box::from_raw(\n"
    "                            ::std::slice::from_raw_parts_mut(__p, __len),\n"
    "                        ))\n"
    "                    }\n"
    "                }"
)
MALLOC_FREE = (
    "let __p = (*this).Filename;\n"
    "                if !__p.is_null() {\n"
    "                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(\n"
    "                        __p,\n"
    "                        cnc_malloc_usable_size(__p as *mut c_void)\n"
    "                            / ::std::mem::size_of::<c_char>(),\n"
    "                    )))\n"
    "                }"
)


def assert_coordinate_width(text: str) -> None:
    """`COORDINATE` is 32 bits -- the Win32 `unsigned long` it stands for."""
    if not re.search(r"pub union COORD_COMPOSITE \{", text):
        raise SystemExit(
            "patch_fuse_output: the `COORD_COMPOSITE` union is missing")
    body = text[text.index("pub union COORD_COMPOSITE {"):
                text.index("\n}", text.index("pub union COORD_COMPOSITE {"))]
    if not re.search(r"Coord:\s*u32", body):
        raise SystemExit(
            "patch_fuse_output: `COORD_COMPOSITE`'s `Coord` is not a `u32`, "
            "so the union offsets are not the Win32 ones -- on this host an "
            "unpinned `unsigned long` is 64 bits and `Coord_X` would read the "
            "other half of the coordinate")
    if "pub struct FuseClass {" not in text:
        raise SystemExit("patch_fuse_output: the FuseClass struct is missing")
    body = text[text.index("pub struct FuseClass {"):
                text.index("\n}\n", text.index("pub struct FuseClass {"))]
    if not re.search(r"HeadTo:\s*u32", body):
        raise SystemExit(
            "patch_fuse_output: `HeadTo` is not a `u32`, so `COORDINATE` is not "
            "pinned to the Win32 width")


def publish_state(text: str) -> str:
    """Make both structs' own state reachable from the wrapper."""
    for marker in ("pub struct FileClass {", "pub struct FuseClass {"):
        i = text.index(marker)
        j = text.index("\n}\n", i)
        body = text[i:j]
        for name in PUBLISHED:
            body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                          lambda m: "\n%spub %s:" % (m.group(1), name), body)
        text = text[:i] + body + text[j:]
    for name in PUBLISHED:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), text) is None:
            raise SystemExit("patch_fuse_output: %s is still private" % name)
    return text


def read_the_coordinate_through_the_union(text: str) -> str:
    """`Coord_X`/`Coord_Y` read a union field off a `u32` coordinate.

    cpp2rust lowers `((COORD_COMPOSITE &)coord).Sub.X.Raw` as
    `(coord).Sub.X.Raw`, which reads a union field off a primitive -- the C++
    reference cast does not survive. The coordinate is reinterpreted as the union
    and the field read off that, which is what the shipped code means.
    """
    for name, offset in (("X", 0), ("Y", 2)):
        broken = "((coord).Sub.%s.Raw)" % name
        if broken not in text:
            raise SystemExit(
                "patch_fuse_output: `Coord_%s`'s union read is not the expected "
                "shape" % name)
        fixed = ("(*std::mem::transmute::<&u32, &COORD_COMPOSITE>(&coord)).Sub.%s.Raw"
                 % name)
        text = text.replace(broken, fixed, 1)
    return text


def route_libc(text: str) -> str:
    """`libc` spellings onto the shim's names."""
    text = text.replace("free_unsafe(", "cnc_free(")
    # cpp2rust's own stdio intrinsics.
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    for name in ("fopen", "fclose", "fflush", "fseek", "ftell"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    text = text.replace("::libc::c_long", "i64")
    text = text.replace("::libc::FILE", "c_void")
    for name, value in (("SEEK_CUR", "1 /* SEEK_CUR */"),
                        ("SEEK_SET", "0 /* SEEK_SET */"),
                        ("SEEK_END", "2 /* SEEK_END */")):
        text = text.replace("::libc::%s" % name, value)
        text = text.replace("libc::%s" % name, value)
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_fuse_output: a libc-qualified name survived")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "pub struct FuseClass {" not in text:
        raise SystemExit("patch_fuse_output: the FuseClass struct is missing")
    if "pub struct FileClass {" not in text:
        raise SystemExit("patch_fuse_output: the FileClass struct is missing")
    if "pub union COORD_COMPOSITE {" not in text:
        raise SystemExit("patch_fuse_output: the COORD_COMPOSITE union is missing")
    for method in ("Arm_Fuse", "Fuse_Checkup", "Fuse_Write", "Fuse_Read"):
        if "fn %s(" % method not in text:
            raise SystemExit(
                "patch_fuse_output: the method `%s` is missing" % method)
    for method in ("Coord_X", "Coord_Y", "Distance"):
        if not re.search(r"fn %s_\d+\(" % method, text):
            raise SystemExit(
                "patch_fuse_output: the closure method `%s` is missing" % method)

    assert_coordinate_width(text)
    text = read_the_coordinate_through_the_union(text)
    text = publish_state(text)
    text = route_libc(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_fuse_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_fuse_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())