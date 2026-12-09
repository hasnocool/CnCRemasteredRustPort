#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert interpolation-palette
translation needs.

`REDALERT/INTERPAL.CPP` is 126 own live lines: five functions' worth of source,
four of them live --

* `Read_Interpolation_Palette` loads a 256x256 colour-match table through
  `CCFileClass` when the file is available, and clears
  `InterpolationPaletteChanged` only on that path;
* `Write_Interpolation_Palette` writes the table when the file is *not*
  already available, and never touches the flag;
* `Create_Palette_Interpolation_Table` is live in the Red Alert copy: the
  O(n^3) midpoint matcher runs over `InterpolationPalette` and fills
  `PaletteInterpolationTable`, then clears the flag (`#if (1)`);
* `Increase_Palette_Luminance` adds each channel's own percentage (integer
  division truncates) and clamps at `cap`;
* `Interpolate_2X_Scale` is entirely inside `#ifdef WIN32`, so it is not in
  the live TU and the translation must not carry it.

`tools/prepare_interpal.py` supplies the closure: a de-virtualised
`CCFileClass` over stdio, the two dead surface parameter types and `MIN`.

What the translation still needs, in the order this script does it:

1. **Assert the shape before rewriting.** The struct, its members, the four
   functions, `MIN`, the four statics and their accessors must survive, and
   `Interpolate_2X_Scale` must not appear.
2. **Assert every shipped constant VALUE before any rewrite.** The palette
   size is 256; both file transfers are `256*256` bytes; the matcher starts at
   `closest_distance = 500000` and stores `PaletteInterpolationTable[i][j]`;
   the luminance loop steps three bytes and divides by 100; `READ`/`WRITE` are
   1/2 and the modes are `"rb"`/`"wb"`; the availability guard's default
   argument is `false`; the flag is cleared by the read path and the create
   path.
3. **Publish the state** the wrapper reads (`Handle` is the struct's own).
4. **Route the file layer's stdio onto the shim** (`libc` is not linked).
5. **Emit the stable entry aliases** the wrapper, the harness ABI and the
   parity tests call: the translator's numeric suffixes shift when the
   closure changes, so the aliases are captured from this output.

Usage: patch_interpal_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

PUBLISHED = ("Name", "Handle")


def require(text: str, needle: str, name: str, detail: str) -> None:
    """A constant or member that must be present at its shipped value."""
    if needle not in text:
        raise SystemExit(
            "patch_interpal_output: `%s` disagrees with the shipped "
            "Red Alert value -- expected %s, and the translation does "
            "not carry it" % (name, detail))


def assert_shape(text: str) -> None:
    if "pub struct CCFileClass {" not in text:
        raise SystemExit("patch_interpal_output: CCFileClass is missing")
    for method in ("construct_1", "Set_Name", "Is_Open", "Is_Available",
                   "Open_6", "Open_7", "Read", "Write", "Close", "Error"):
        if not re.search(r"fn %s\(" % method, text):
            raise SystemExit(
                "patch_interpal_output: the CCFileClass method `%s` is "
                "missing" % method)
    for name in ("MIN_0",):
        if not re.search(r"fn %s\(" % name, text):
            raise SystemExit(
                "patch_interpal_output: the closure function `%s` is "
                "missing" % name)
    for base in ("Read_Interpolation_Palette", "Write_Interpolation_Palette",
                 "Create_Palette_Interpolation_Table",
                 "Increase_Palette_Luminance"):
        if not re.search(r"pub unsafe fn %s_\d+\(" % base, text):
            raise SystemExit(
                "patch_interpal_output: the unit function `%s` is missing"
                % base)
    if re.search(r"fn Interpolate_2X_Scale_\d+\(", text):
        raise SystemExit(
            "patch_interpal_output: Interpolate_2X_Scale leaked into the "
            "live translation (it is inside `#ifdef WIN32`)")
    for name in ("InterpolationPaletteChanged", "PaletteInterpolationTable",
                 "InterpolationPalette", "CopyType"):
        if not re.search(r"pub unsafe fn %s_\d+_get\(\)" % name, text):
            raise SystemExit(
                "patch_interpal_output: the static `%s` is missing" % name)
    for kind in ("pub struct GraphicBufferClass {",
                 "pub struct GraphicViewPortClass {"):
        if kind not in text:
            raise SystemExit(
                "patch_interpal_output: the dead parameter type `%s` is "
                "missing" % kind[len("pub "):-3])


def assert_shipped_values(text: str) -> None:
    """Every constant this unit carries, at the value the RA source spells."""
    # SIZE_OF_PALETTE: the unit's own `#define SIZE_OF_PALETTE 256`, as both
    # file transfers and as the matcher bounds.
    if text.count("(256) * (256)") != 2:
        raise SystemExit(
            "patch_interpal_output: the palette transfer disagrees with "
            "the shipped Red Alert value -- expected `256*256` in both "
            "Read_Interpolation_Palette and Write_Interpolation_Palette")
    require(text, "(256) * (3)", "SIZE_OF_PALETTE * 3",
            "the luminance loop's 768-byte palette walk")
    # The live matcher: bounds, midpoint shifts, initial distance and store.
    require(text, "(i) < (256)", "SIZE_OF_PALETTE i-bound",
            "the matcher's outer palette loop")
    require(text, "(j) < (256)", "SIZE_OF_PALETTE j-bound",
            "the matcher's inner palette loop")
    require(text, "(p) < (256)", "SIZE_OF_PALETTE p-bound",
            "the matcher's closest-colour loop")
    require(text, ">> (1)", "the midpoint shift", "`(first + second) >> 1`")
    require(text, "closest_distance = 500000;", "the initial closest distance",
            "`closest_distance = 500000;`")
    require(text, "[(i) as usize][(j) as usize] = (index_of_closest_color as u8);",
            "the matcher store",
            "`PaletteInterpolationTable[i][j] = (unsigned char) index;`")
    # The luminance arithmetic.
    if text.count("wrapping_div(100_u32)") != 3:
        raise SystemExit(
            "patch_interpal_output: the percentages disagree with the "
            "shipped Red Alert value -- expected the `/100` in all three "
            "channels")
    # The access modes, from the stub's `READ`/`WRITE` (WWFILE.H:42-43).
    require(text, "Open_7(&raw mut palette_file, 1)", "READ (1)",
            "the read access mode in Read_Interpolation_Palette")
    require(text, "Open_7(&raw mut palette_file, 2)", "WRITE (2)",
            "the write access mode in Write_Interpolation_Palette")
    require(text, 'mode = c"rb".as_ptr();', "READ (1)",
            'the "rb" mode for READ')
    require(text, 'mode = c"wb".as_ptr();', "WRITE (2)",
            'the "wb" mode for WRITE')
    # The availability guard's shipped default argument.
    require(text, "Is_Available(&raw mut palette_file, (false as i32))",
            "Is_Available's default", "the `forced=false` default argument")
    # MIN: WIN32LIB/WWSTD.H's template, verbatim.
    require(text, "return if ((b) < (a)) { b } else { a };",
            "MIN (WIN32LIB/WWSTD.H)", "`return (b < a) ? b : a;`")
    # The flag is cleared by the read path and the create path, each as FALSE.
    if len(re.findall(r"\*InterpolationPaletteChanged_\d+_get_mut\(\)\) = 0;",
                      text)) != 2:
        raise SystemExit(
            "patch_interpal_output: the flag disagrees with the shipped "
            "Red Alert value -- expected exactly the read and create "
            "paths to clear it")
    # The initialiser of the flag is the shipped FALSE.
    if not re.search(r"InterpolationPaletteChanged_\d+_SyncCell\(unsafe \{  0 \n    \}\)",
                     text):
        raise SystemExit(
            "patch_interpal_output: the flag initialiser disagrees with the "
            "shipped Red Alert value -- expected the `= FALSE` definition")


def publish_state(text: str) -> str:
    """Make the struct's own state reachable from the wrapper."""
    i = text.index("pub struct CCFileClass {")
    j = text.index("\n}\n", i)
    body = text[i:j]
    for name in PUBLISHED:
        body = re.sub(r"\n(\s*)(pub\s+)?%s:" % re.escape(name),
                      lambda m: "\n%spub %s:" % (m.group(1), name), body)
    text = text[:i] + body + text[j:]
    for name in PUBLISHED:
        if re.search(r"\n\s*pub %s\s*:" % re.escape(name), text) is None:
            raise SystemExit("patch_interpal_output: %s is still private" % name)
    return text


def route_libc(text: str) -> str:
    """`libc` spellings onto the shim's names."""
    text = text.replace("fread_unsafe(", "cnc_fread(")
    text = text.replace("fwrite_unsafe(", "cnc_fwrite(")
    for name in ("fopen", "fclose", "fflush", "fseek", "ftell"):
        text = text.replace("libc::%s(" % name, "cnc_%s(" % name)
    text = text.replace("::libc::c_long", "i64")
    text = text.replace("::libc::FILE", "c_void")
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_interpal_output: a libc-qualified name survived")
    return text


def emit_aliases(text: str) -> str:
    """Stable entries: the translator's numeric suffixes shift when the
    closure changes; the wrapper, the harness ABI and the parity tests call
    these names, which this script captures from the output it just checked."""
    names = {}
    for base in ("Read_Interpolation_Palette", "Write_Interpolation_Palette",
                 "Create_Palette_Interpolation_Table",
                 "Increase_Palette_Luminance"):
        match = re.search(r"pub unsafe fn %s_(\d+)\(" % base, text)
        if not match:
            raise SystemExit(
                "patch_interpal_output: the %s entry is absent" % base)
        names[base] = match.group(1)
    statics = {}
    for name in ("InterpolationPaletteChanged", "PaletteInterpolationTable",
                 "InterpolationPalette", "CopyType"):
        match = re.search(r"pub unsafe fn %s_(\d+)_get\(\)" % name, text)
        if not match:
            raise SystemExit(
                "patch_interpal_output: the static `%s` is absent" % name)
        statics[name] = match.group(1)

    aliases = """// Stable entries: the translator's numeric suffixes shift when the
// closure changes; the wrapper and the parity tests call these names.
pub unsafe fn cnc_interpal_read(name: *const c_char) {
    Read_Interpolation_Palette_%(read)s(name)
}
pub unsafe fn cnc_interpal_write(name: *const c_char) {
    Write_Interpolation_Palette_%(write)s(name)
}
pub unsafe fn cnc_interpal_create_table() {
    Create_Palette_Interpolation_Table_%(create)s()
}
pub unsafe fn cnc_interpal_increase_luminance(
    palette: *mut u8,
    red_percentage: i32,
    green_percentage: i32,
    blue_percentage: i32,
    cap: i32,
) {
    Increase_Palette_Luminance_%(luminance)s(
        palette,
        red_percentage,
        green_percentage,
        blue_percentage,
        cap,
    )
}
pub unsafe fn cnc_interpal_changed() -> i32 {
    *InterpolationPaletteChanged_%(changed)s_get()
}
pub unsafe fn cnc_interpal_set_changed(value: i32) {
    *InterpolationPaletteChanged_%(changed)s_get_mut() = value;
}
pub unsafe fn cnc_interpal_copy_type() -> i32 {
    *CopyType_%(copytype)s_get()
}
pub unsafe fn cnc_interpal_set_copy_type(value: i32) {
    *CopyType_%(copytype)s_get_mut() = value;
}
pub unsafe fn cnc_interpal_interpolation_palette() -> *mut u8 {
    *InterpolationPalette_%(interp)s_get()
}
pub unsafe fn cnc_interpal_set_interpolation_palette(value: *mut u8) {
    *InterpolationPalette_%(interp)s_get_mut() = value;
}
pub unsafe fn cnc_interpal_table() -> *mut u8 {
    (*PaletteInterpolationTable_%(table)s_get_mut()).as_mut_ptr().cast()
}
/// The shipped initial state: the flag FALSE, `CopyType` 0, the pointer null
/// and the table zeroed.
pub unsafe fn cnc_interpal_reset() {
    cnc_interpal_set_changed(0);
    cnc_interpal_set_copy_type(0);
    cnc_interpal_set_interpolation_palette(std::ptr::null_mut());
    std::ptr::write_bytes(cnc_interpal_table(), 0, 256 * 256);
}

""" % {
        "read": names["Read_Interpolation_Palette"],
        "write": names["Write_Interpolation_Palette"],
        "create": names["Create_Palette_Interpolation_Table"],
        "luminance": names["Increase_Palette_Luminance"],
        "changed": statics["InterpolationPaletteChanged"],
        "copytype": statics["CopyType"],
        "interp": statics["InterpolationPalette"],
        "table": statics["PaletteInterpolationTable"],
    }
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_interpal_output: __cpp2rust_init_globals is absent")
    return text.replace(marker, aliases + marker, 1)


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
    text = emit_aliases(text)

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_interpal_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_interpal_output: published %d fields, routed the stdio "
        "onto the shim, emitted 11 stable entries, %d bytes written to %s"
        % (len(PUBLISHED), len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
