#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `FuseClass` translation needs.

`TIBERIANDAWN/FUSE.CPP` is the Tiberian Dawn twin of the `function.h`-blocked
`FuseClass` unit. Measured: the unit is 46 own live lines whose only external
names are `COORDINATE`, `Distance`, `MAX`, `MIN`, `ICON_LEPTON_W`, `Coord_X`,
`Coord_Y` and `FileClass`. `tools/prepare_fuse_td.py` supplies them and the
translation that comes out is complete: the class's five members, the file layer,
`Distance`, the two coordinate readers and the upper-case `MAX`/`MIN` pair.

**This is not the Red Alert unit, and the patch re-derives the TD values rather
than copying the RA patch.** The TD copy reaches `WIN32LIB/WWSTD.H`'s upper-case
`MAX`/`MIN` (the RA copy uses `JSHELL.H`'s lower-case pair), and its `Distance`
is the `FUNCTION.H` `#ifdef NEVER` fallback around the inline-assembly
`Distance_Coord` -- the same near-metric the RA `COORD.CPP` body spells.

What the translation still needs, in the order this script does it:

1. **Assert the shape before rewriting.** Both structs, every `FileClass` and
   `FuseClass` member, and the five closure functions must survive.
2. **Assert every shipped constant VALUE before any rewrite.** `COORDINATE` is
   32 bits (the Win32 `unsigned long`; on this host it is 64, and `HeadTo` would
   disagree with the C++ half); `ICON_LEPTON_W` is 256; the closeness threshold
   is 16 (`0x0010`); both clamps are 255 (`0xFF`); `READ`/`WRITE` are 1/2 and
   `SEEK_SET`/`SEEK_CUR`/`SEEK_END` are 0/1/2; the serialised widths are four
   bytes for `HeadTo`, one for each counter and two for the proximity. A constant
   that disagrees is named and the script exits non-zero.
3. **Publish the state** the wrapper reads.
4. **Route the file layer's stdio onto the shim** (`libc` is not linked).
5. **Route `Distance` onto `cnc_coord`**, which already owns that arithmetic --
   the twin must not duplicate a migrated crate.

Usage: patch_fuse_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = ("Rights", "Handle", "Filename", "Allocated",
             "Timer", "Arming", "HeadTo", "Proximity")


def require(text: str, needle: str, name: str, detail: str) -> None:
    """A constant or member that must be present at its shipped value."""
    if needle not in text:
        raise SystemExit(
            "patch_fuse_td_output: `%s` disagrees with the shipped Tiberian Dawn "
            "value -- expected %s, and the translation does not carry it"
            % (name, detail))


def assert_shape(text: str) -> None:
    for marker in ("pub struct FileClass {", "pub struct FuseClass {"):
        if marker not in text:
            raise SystemExit(
                "patch_fuse_td_output: `%s` is missing" % marker[4:-2])
    for method in ("construct_1", "File_Name", "Set_Name", "Is_Available",
                   "Is_Open", "Open_7", "Open_8", "Read", "Write", "Seek",
                   "Size", "Close", "Error"):
        if not re.search(r"fn %s\(" % method, text):
            raise SystemExit(
                "patch_fuse_td_output: the FileClass method `%s` is missing"
                % method)
    for method in ("Fuse_Target", "Arm_Fuse", "Fuse_Checkup", "Fuse_Write",
                   "Fuse_Read"):
        if not re.search(r"fn %s\(" % method, text):
            raise SystemExit(
                "patch_fuse_td_output: the FuseClass method `%s` is missing"
                % method)
    for name in ("Coord_X_0", "Coord_Y_1", "MIN_2", "MAX_3", "Distance_4"):
        if not re.search(r"fn %s\(" % name, text):
            raise SystemExit(
                "patch_fuse_td_output: the closure function `%s` is missing"
                % name)


def assert_shipped_values(text: str) -> None:
    """Every constant this unit carries, at the value the TD source spells."""
    # COORDINATE: DEFINES.H's `unsigned long`, the Win32 32-bit width.
    body = text[text.index("pub struct FuseClass {"):
                text.index("\n}\n", text.index("pub struct FuseClass {"))]
    require(body, "HeadTo: u32", "COORDINATE",
            "`HeadTo: u32` (unsigned long pinned to the Win32 32 bits)")
    for signature in (
        "mut location: u32",
        "mut target: u32",
        "mut newlocation: u32",
        "mut coord: u32",
        "mut coord1: u32",
    ):
        require(text, signature, "COORDINATE", "a 32-bit coordinate parameter")

    # ICON_LEPTON_W: DISPLAY.H's 256.
    require(text, "(proximity) < (256)", "ICON_LEPTON_W",
            "the 256-lepton icon width in Fuse_Checkup")
    # The hard closeness threshold: `if (proximity < 0x0010) return(true);`
    require(text, "(proximity) < (16)", "CLOSENESS_LEPTON (0x0010)",
            "the sixteen-lepton hard threshold")
    # The byte clamps: `Timer = min(timeto, 0xFF)` and `Arming = min(arming, 0xFF)`.
    require(text, "MIN_2(timeto, 255)", "TIMER_CLAMP (0xFF)",
            "the 255 byte clamp on the time")
    require(text, "MIN_2(arming, 255)", "ARMING_CLAMP (0xFF)",
            "the 255 byte clamp on the arming delay")
    # MAX/MIN: WIN32LIB/WWSTD.H's upper-case templates, verbatim.
    require(text, "return if ((b) > (a)) { b } else { a };", "MAX (WIN32LIB/WWSTD.H)",
            "`return (b > a) ? b : a;`")
    require(text, "return if ((b) < (a)) { b } else { a };", "MIN (WIN32LIB/WWSTD.H)",
            "`return (b < a) ? b : a;`")

    # The serialised widths: Timer u8, Arming u8, HeadTo u32, Proximity i16.
    for (ty, name, detail) in (
        ("u8", "Timer/Arming width", "one byte"),
        ("u32", "HeadTo width", "four bytes -- the pinned COORDINATE"),
        ("i16", "Proximity width", "the shipped signed short"),
    ):
        needle = "size_of::<%s>()" % ty
        if text.count(needle) < 2:
            raise SystemExit(
                "patch_fuse_td_output: `%s` disagrees with the shipped Tiberian "
                "Dawn value -- expected %s in both Fuse_Write and Fuse_Read"
                % (name, detail))

    # The access modes, from the stub's `READ`/`WRITE`, and the stdio origins.
    require(text, "Open_8(this, 1)", "READ (1)", "the read access mode")
    require(text, "Open_8(this, 2)", "WRITE (2)", "the write access mode")
    require(text, 'mode = c"rb".as_ptr();', "READ (1)",
            'the "rb" mode for READ')
    require(text, 'mode = c"wb".as_ptr();', "WRITE (2)",
            'the "wb" mode for WRITE')
    require(text, 'mode = c"rb+".as_ptr();', "READ|WRITE (1|2)",
            'the "rb+" mode for READ|WRITE')

    # The seek origins, before they are rewritten to their numeric values.
    require(text, "::libc::SEEK_CUR", "SEEK_CUR (1)", "the seek origin")
    require(text, "::libc::SEEK_END", "SEEK_END (2)", "the seek origin")
    require(text, "::libc::SEEK_SET", "SEEK_SET (0)", "the seek origin")

    # Distance: the near-metric, larger axis plus half the smaller.
    if text.count("wrapping_div(2_u32)") != 2:
        raise SystemExit(
            "patch_fuse_td_output: `Distance` disagrees with the shipped "
            "Tiberian Dawn value -- expected the near-metric's two `>> 1` "
            "half-axis divisions")

    # The file layer's size type is the pinned Win32 long.
    if "::libc::c_long" not in text:
        raise SystemExit(
            "patch_fuse_td_output: `cnc_long` disagrees with the shipped "
            "Tiberian Dawn value -- expected the Win32 32-bit `long` in "
            "FileClass::Seek")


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
            raise SystemExit("patch_fuse_td_output: %s is still private" % name)
    return text


def route_libc(text: str) -> str:
    """`libc` spellings onto the shim's names."""
    text = text.replace("free_unsafe(", "cnc_free(")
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
        raise SystemExit("patch_fuse_td_output: a libc-qualified name survived")
    return text


def route_distance(text: str) -> str:
    """`Distance` onto `cnc_coord`, which already migrates `COORD.CPP`."""
    start = text.index("pub unsafe fn Distance_4(")
    end = text.index("\n}\n", start) + len("\n}\n")
    replacement = (
        "pub unsafe fn Distance_4(mut coord1: u32, mut coord2: u32) -> i32 {\n"
        "    // Routed onto the already-migrated `COORD.CPP` crate rather than\n"
        "    // duplicated here: `cnc_coord::distance` is this same near-metric.\n"
        "    return cnc_coord::distance(coord1, coord2);\n"
        "}\n"
    )
    return text[:start] + replacement + text[end:]


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    assert_shipped_values(text)
    text = publish_state(text)
    text = route_libc(text)
    text = route_distance(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_fuse_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_fuse_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
