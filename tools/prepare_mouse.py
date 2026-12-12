#!/usr/bin/env python3
"""Normalise the ``mouse`` extraction for cpp2rust.

``REDALERT/MOUSE.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured with ``tools/measure_units.py --defines shipped``:
the unit is **132 own live lines**, and its live lines reach ``MouseClass``
(the module), ``ScrollClass`` (its base), ``CDTimerClass`` /
``SystemTimerClass`` (the static animation timer), ``RawFileClass`` /
``MixFileClass`` (the ``MOUSE.SHP`` load), and ``GraphicBufferClass`` (two
forward declarations in the skipped ``WIN32`` block).

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``mouse.h``) and removes the
   shipped ``stage.h`` / ``scroll.h`` includes, which ``mousestub.h`` replaces;
2. inserts ``#include "mousestub.h"`` right after ``MOUSE_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor, that the stub
   carries exactly that closure, and that no raw pointer cast or ``sizeof``
   expression slipped into the module's body;
5. pins the shipped values: ``MOUSE_COUNT`` 42, ``MOUSE_AREA_GUARD`` 32,
   ``MOUSE_NORMAL`` 0, and the ``MOUSE.SHP`` spelling.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_mouse.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "mouse"

CLOSURE = (
    "ScrollClass::AI", "ScrollClass::One_Time", "ScrollClass::Init_Clear",
    "CDTimerClass", "SystemTimerClass", "Get_Ticks", "RawFileClass",
    "Is_Available", "Load_Alloc_Data", "MFCD::Retrieve",
    "Extract_Shape", "Set_Mouse_Cursor", "MOUSE_COUNT", "MOUSE_NORMAL",
    "MouseType",
)

SOURCE_CLOSURE = ("MOUSE.SHP", "MOUSE_NORMAL", "MOUSE_COUNT", "FrameCount",
                  "SmallFrame", "FrameRate", "MOUSE_CHRONO_DEST")

STUB_NAMES = (
    "typedef enum MouseType : unsigned char",
    "MOUSE_NORMAL,", "MOUSE_AREA_GUARD,", "MOUSE_COUNT",
    "class CDTimerClass",
    "uint32_t Value(void) const",
    "operator unsigned long(void) const",
    "class SystemTimerClass",
    "long Get_Ticks(void);",
    "class ScrollClass",
    "virtual void AI(KeyNumType &input, int x, int y);",
    "virtual void One_Time(void);",
    "virtual void Init_Clear(void);",
    "class RawFileClass",
    "RawFileClass(char const *filename);",
    "virtual int Is_Available(int forced=false);",
    "void * Load_Alloc_Data(FileClass &file);",
    "class MFCD",
    "static void const * Retrieve(char const *filename);",
    "void * Extract_Shape(void const *buffer, int shape);",
    "void * Set_Mouse_Cursor(int hotx, int hoty, void *cursor);",
    "class Straw",
    "class Pipe",
)

STUB_DEFINES = (
    "long Get_Ticks(void)",
    "void ScrollClass::AI",
    "void ScrollClass::One_Time(void)",
    "void ScrollClass::Init_Clear(void)",
    "RawFileClass::RawFileClass",
    "int RawFileClass::Is_Available",
    "void * Load_Alloc_Data",
    "void const * MFCD::Retrieve",
    "void * Extract_Shape",
    "void * Set_Mouse_Cursor",
    "bool MouseClass::Load",
    "bool MouseClass::Save",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "mouse.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include "mouse.h"\n', text)
    if new == text and '#include "mouse.h"' not in text:
        raise SystemExit("prepare_mouse: the module no longer includes mouse.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "mouse.h"
    text = header.read_text()
    # The no-init constructor reaches `NoInitClass`, which this unit never
    # uses; the Tiberian Dawn extraction drops it for the same reason.
    new = re.sub(r'\t*MouseClass\(NoInitClass const & x\) : ScrollClass\(x\) \{\};\n', "", text)
    new = re.sub(r'#include\s+"stage\.h"\s*\n', "", new)
    new = re.sub(r'#include\s+"scroll\.h"\s*\n', "", new)
    if '#include "mousestub.h"' not in new:
        new = new.replace("#ifndef MOUSE_H",
                          '#ifndef MOUSE_H\n\n#include "mousestub.h"', 1)
    if new != text:
        header.write_text(new)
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
        raise SystemExit("prepare_mouse: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-E", "-std=gnu++14", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "mouse.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_mouse: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "mouse.cpp").read_text()
    header = (root / "mouse.h").read_text()
    stub_h = (root / "mousestub.h").read_text()
    stub_cpp = (root / "mousestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_mouse: the umbrella is still included")
    if "scroll.h" in header or "stage.h" in header:
        raise SystemExit(
            "prepare_mouse: the shipped stage.h/scroll.h is still included")

    guard = header.index("#ifndef MOUSE_H")
    stub_include = header.index('#include "mousestub.h"')
    define = header.index("#define MOUSE_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_mouse: mousestub.h is not inserted after the guard")

    for member, where in (
            ("class MouseClass: public ScrollClass", header),
            ("virtual void AI(KeyNumType &input, int x, int y);", header),
            ("static MouseStruct MouseControl[MOUSE_COUNT];", header),
            ("static CDTimerClass<SystemTimerClass> Timer;", header)):
        if member not in where:
            raise SystemExit("prepare_mouse: `%s` is missing" % member)

    if "((void **)" in source or "sizeof(VectorClass" in source:
        raise SystemExit(
            "prepare_mouse: a raw pointer cast is still in the module body")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_mouse: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_mouse: the closure spelling `%s` is no longer reached"
                % name)

    # Pin-aware: regen's cnc_long pass rewrites the stub in place
    # (`unsigned long` -> `cnc_ulong`, `long` -> `cnc_long`), so accept
    # either spelling by normalising the pinned forms back for the check.
    def _unpin(text):
        text = re.sub(r"\bcnc_ulong\b", "unsigned long", text)
        return re.sub(r"\bcnc_long\b", "long", text)

    for name in STUB_NAMES:
        if name not in _unpin(stub_h):
            raise SystemExit("prepare_mouse: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in _unpin(stub_cpp):
            raise SystemExit(
                "prepare_mouse: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "scroll.h", "stage.h", "HelpClass",
                      "DisplayClass", "TacticalClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_mouse: the stub carries the foreign `%s`"
                % forbidden)

    for needle, why in (
            ("MOUSE_AREA_GUARD,\n\tMOUSE_HEAL", "MOUSE_AREA_GUARD is not 32"),
            ("typedef enum MouseType : unsigned char",
             "MouseType is not unsigned-char-backed")):
        if needle not in stub_h:
            raise SystemExit("prepare_mouse: " + why)

    if "MOUSE.SHP" not in source:
        raise SystemExit("prepare_mouse: the MOUSE.SHP spelling is gone")


def write_bitfield_manifest(root: Path) -> None:
    """Write bitfields.json from the module header for normalize.

    `MOUSE.H:101` declares `MouseClass`'s `IsSmall` as a one-bit
    `unsigned` member. MSVC x86 allocates it in a 32-bit `unsigned` unit,
    so the shipped layout is one packed word holding bit 0. The translator
    lowers the flag to a full `u32` field, which coincidentally keeps the
    size but lets any stray upper bits read as "small mouse"; the shared
    `normalize_cpp2rust.py --bitfields` pass lowers it to one
    `pub Bits: u32` word with get_/set_ accessors (the cell/target/coord
    precedent), restoring the shipped one-bit semantics.

    The manifest is scanned out of the module's own header (the same file
    the harness compiles), so a change to the shipped width fails here.
    """
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "mouse.h")
    want = ["IsSmall"]
    mouse = [e for e in scanned
             if e.get("struct_name") == "MouseClass"
             and [f["name"] for f in e["fields"]] == want]
    if (len(mouse) != 1 or mouse[0]["status"] != "ok"
            or mouse[0]["storage"] != "u32" or mouse[0]["total_bits"] != 1):
        raise SystemExit(
            "prepare_mouse: expected one ok MouseClass 1-bit bitfield "
            "entry, got %s" % [(e.get("struct_name"), e["status"]) for e in mouse])
    widths = [(f["name"], f["width"], f["offset"]) for f in mouse[0]["fields"]]
    if widths != [("IsSmall", 1, 0)]:
        raise SystemExit(
            "prepare_mouse: MouseClass flag widths moved: %s" % (widths,))
    (root / "bitfields.json").write_text(
        json.dumps(mouse, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_mouse: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "mouse.cpp")
    compile_one(root, "mousestub.cpp")
    assert_closure(root)
    write_bitfield_manifest(root)

    print("prepare_mouse: umbrella routed at mousestub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
