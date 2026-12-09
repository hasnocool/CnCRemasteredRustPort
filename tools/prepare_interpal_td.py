#!/usr/bin/env python3
"""Normalise the ``interpal_td`` extraction for cpp2rust.

``TIBERIANDAWN/INTERPAL.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured (``tools/measure_units.py --defines
shipped``): the unit is 70 own live lines, and the ``*Class`` set is
``CCFileClass`` (the palette file I/O), ``GraphicBufferClass`` and
``GraphicViewPortClass`` -- the last two only as the dead parameters of
``Interpolate_2X_Scale``, whose entire body the shipped file carries under
``#if (0)``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``interpal.h``), which
   includes ``interpalstub.h`` before the shipped ``INTERPAL.CPP`` section;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses (the module is the only TU: every stub
   member is inline);
3. asserts the shipped bodies are still there -- the two file-palette
   functions' guard/open/read-write/close sequences, the luminance loop's
   percentage adds, the ``MIN (cap,(int)...)`` clamps and the dead
   ``Interpolate_2X_Scale`` signature;
4. asserts every closure name survives the preprocessor and that the stub
   carries exactly that closure -- no ``function.h``, ``ccfile.h``,
   ``mixfile.h``, ``cdfile.h``, ``wwfile.h``, ``windows.h`` or ``defines.h``;
5. pins the shipped values: ``SIZE_OF_PALETTE`` 256, ``READ`` 1, ``WRITE`` 2,
   the 100-divisor percentages, the ``256*256`` file transfers, ``FALSE``
   written into ``InterpolationPaletteChanged`` by both the read and the
   create paths, and ``CopyType``'s 0.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_interpal_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "interpal_td"

CLOSURE = (
    "CCFileClass", "Is_Available", "Is_Open", "Set_Name", "Open", "Read",
    "Write", "Close",
    "GraphicBufferClass", "GraphicViewPortClass",
    "InterpolationPaletteChanged", "PaletteInterpolationTable",
    "InterpolationPalette", "CopyType",
    "Read_Interpolation_Palette", "Write_Interpolation_Palette",
    "Create_Palette_Interpolation_Table", "Increase_Palette_Luminance",
    "Interpolate_2X_Scale", "MIN", "MAX",
)

SOURCE_BODIES = (
    "BOOL\tInterpolationPaletteChanged = FALSE;",
    "CCFileClass palette_file(palette_file_name);",
    "if (palette_file.Is_Available()){",
    "palette_file.Open(READ);",
    "palette_file.Read(&PaletteInterpolationTable[0][0],256*256);",
    "palette_file.Close();",
    "InterpolationPaletteChanged = FALSE;",
    "if (!palette_file.Is_Available()){",
    "palette_file.Open(WRITE);",
    "palette_file.Write(&PaletteInterpolationTable[0][0],256*256);",
    "int\tCopyType\t=0;",
    "void Interpolate_2X_Scale( GraphicBufferClass *source, GraphicViewPortClass *dest ,char const *palette_file_name)",
    "red \t+= red*red_percentage/100;",
    "green\t+= green*green_percentage/100;",
    "blue\t+= blue*blue_percentage/100;",
    "red \t= MIN (cap,(int)red);",
    "green\t= MIN (cap,(int)green);",
    "blue\t= MIN (cap,(int)blue);",
)

STUB_NAMES = (
    "#define TRUE 1",
    "#define FALSE 0",
    "typedef int BOOL;",
    "#define READ  1",
    "#define WRITE 2",
    "typedef int32_t cnc_long;",
    "template<class T> T MIN(T a, T b)",
    "return (b < a) ? b : a;",
    "template<class T> T MAX(T a, T b)",
    "return (b > a) ? b : a;",
    "class GraphicBufferClass",
    "class GraphicViewPortClass",
    "typedef FILE * HANDLE_TYPE;",
    "#define\tNULL_HANDLE\t\t((FILE *)NULL)",
    "class CCFileClass",
    "CCFileClass(void)",
    "CCFileClass(char const *filename)",
    "char const * Set_Name(char const *filename)",
    "int Is_Open(void) const",
    "int Is_Available(int forced=false)",
    "int Open(char const *filename, int rights=READ)",
    "int Open(int rights=READ)",
    "cnc_long Read(void *buffer, cnc_long size)",
    "cnc_long Write(void const *buffer, cnc_long size)",
    "void Close(void)",
    "char Name[64];",
)

HEADER_NAMES = (
    "#define SIZE_OF_PALETTE 256",
    'extern\t"C" unsigned char *InterpolationPalette;',
    "extern\tBOOL\tInterpolationPaletteChanged;",
    "extern\tvoid \tInterpolate_2X_Scale( GraphicBufferClass *source, GraphicViewPortClass *dest ,char const *palette_file_name);",
    "void Read_Interpolation_Palette (char const *palette_file_name);",
    "void Write_Interpolation_Palette (char const *palette_file_name);",
    "void Increase_Palette_Luminance(unsigned char *InterpolationPalette ,\tint RedPercentage ,int GreenPercentage ,int BluePercentage ,int cap);",
    "extern unsigned char PaletteInterpolationTable[SIZE_OF_PALETTE][SIZE_OF_PALETTE];",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "interpal.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"interpal.h"\n', text)
    if '#include\t"interpal.h"' not in new and '#include "interpal.h"' not in new:
        raise SystemExit(
            "prepare_interpal_td: the module no longer includes interpal.h")
    if new != text:
        source.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_interpal_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "interpal.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_interpal_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "interpal.cpp").read_text()
    header = (root / "interpal.h").read_text()
    stub_h = (root / "interpalstub.h").read_text()

    if "function.h" in strip_comments(source):
        raise SystemExit("prepare_interpal_td: the umbrella is still included")
    if '#include\t"interpalstub.h"' not in header and \
            '#include "interpalstub.h"' not in header:
        raise SystemExit(
            "prepare_interpal_td: interpal.h no longer includes the stub")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_interpal_td: the shipped body `%s` is missing" % body)

    # The shipped unit writes FALSE into the flag in its definition, on the
    # read path and on the create path -- never on the write path.
    stripped = strip_comments(source)
    if stripped.count("InterpolationPaletteChanged = FALSE;") != 3:
        raise SystemExit(
            "prepare_interpal_td: expected the flag cleared on exactly the "
            "read and create paths")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_interpal_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_interpal_td: the stub is missing `%s`" % name)
    for name in HEADER_NAMES:
        if name not in header:
            raise SystemExit(
                "prepare_interpal_td: the header is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "ccfile.h", "mixfile.h", "cdfile.h",
                      "wwfile.h", "windows.h", "defines.h", "graphdd.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_interpal_td: the stub carries the foreign `%s`"
                % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_interpal_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "interpal.cpp")
    assert_closure(root)

    print("prepare_interpal_td: umbrella routed at interpalstub.h; "
          "0 errors, 1 TU, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
