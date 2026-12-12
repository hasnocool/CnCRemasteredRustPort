#!/usr/bin/env python3
"""Normalise the ``scroll_td`` extraction for cpp2rust.

``TIBERIANDAWN/SCROLL.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 25 own live lines, and the three
``*Class`` names it reaches are ``ScrollClass`` (the module), ``HelpClass``
(its base) and ``CountDownTimerClass`` (the type of the static counter). The
base and the clock are supplied by ``scrollstub.h`` de-virtualised: the
constructor plus the reached members ``AI`` (``HELP.CPP:158``), ``Init_IO``,
``Code_Pointers``/``Decode_Pointers`` (``IOMAP.CPP:569-596``), recorded in
``scrollstub.cpp`` because the help/tab/sidebar chain behind them is UI state
outside this unit.

What the pre-pass does:

1. routes the umbrella at the module's own header (``scroll.h``);
2. inserts ``#include "scrollstub.h"`` where the shipped ``help.h`` was;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both TUs;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``TabClass``, ``SidebarClass`` or
   ``function.h``;
5. pins the shipped values: ``SCROLL_DELAY`` 1, the constructor's
   ``IsAutoScroll = true`` / ``Counter.Set(SCROLL_DELAY)`` / ``Inertia = 0`` /
   ``Counter.Start()``, the ``Init_IO`` counter-before-base shape, and the
   ``Set_Autoscroll`` toggle/assign/return-old shape.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_scroll_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "scroll_td"

CLOSURE = (
    "ScrollClass", "HelpClass", "CountDownTimerClass",
    "ScrollClass::Counter", "IsAutoScroll", "Inertia",
    "ScrollClass::Set_Autoscroll", "ScrollClass::AI", "HelpClass::AI",
    "HelpClass::Init_IO", "KN_NONE", "KN_BUTTON",
)

STUB_NAMES = (
    "typedef enum KeyNumType",
    "KN_NONE   = 0",
    "KN_BUTTON = 0x8000",
    "typedef enum BaseTimerEnum",
    "class TimerClass",
    "class CountDownTimerClass",
    "cnc_long DelayTime;",  # cnc_long pin: long -> cnc_long (i32)
    "class HelpClass",
    "virtual void AI(KeyNumType &input, int x, int y);",
    "virtual void Init_IO(void);",
    "virtual void Code_Pointers(void);",
    "virtual void Decode_Pointers(void);",
)

STUB_DEFINES = (
    "void HelpClass::AI(KeyNumType &input, int x, int y)",
    "void HelpClass::Init_IO(void)",
    "void HelpClass::Code_Pointers(void)",
    "void HelpClass::Decode_Pointers(void)",
    "void ScrollClass::Code_Pointers(void)",
    "void ScrollClass::Decode_Pointers(void)",
    "CNC_Scroll_Base_Record_Get",
    "CNC_Scroll_Base_Record_Reset",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and swap the shipped include for the stub."""
    changed = False

    source = root / "scroll.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "scroll.h"\n', text)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "scroll.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"help\.h"\s*\n', '#include "scrollstub.h"\n', text)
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
        raise SystemExit("prepare_scroll_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path, name: str) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / name)],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_scroll_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "scroll.cpp").read_text()
    header = (root / "scroll.h").read_text()
    stub_h = (root / "scrollstub.h").read_text()
    stub_cpp = (root / "scrollstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_scroll_td: the umbrella is still included")
    if "help.h" in header:
        raise SystemExit("prepare_scroll_td: the shipped help.h is still included")
    if '#include "scrollstub.h"' not in header:
        raise SystemExit("prepare_scroll_td: scrollstub.h is not included")
    if '#include "scroll.h"' not in source:
        raise SystemExit("prepare_scroll_td: the module does not include scroll.h")

    for member, where in (
            ("CountDownTimerClass ScrollClass::Counter;", source),
            ("ScrollClass::ScrollClass(void)", source),
            ("bool ScrollClass::Set_Autoscroll(int control)", source),
            ("void ScrollClass::AI(KeyNumType &input, int x, int y)", source),
            ("class ScrollClass: public HelpClass", header),
            ("virtual void AI(KeyNumType &input, int x, int y);", header),
            ("virtual void Init_IO(void) {Counter.Set(0);HelpClass::Init_IO();};",
             header),
            ("virtual void Code_Pointers(void);", header),
            ("virtual void Decode_Pointers(void);", header)):
        if member not in where:
            raise SystemExit("prepare_scroll_td: `%s` is missing" % member)

    text = preprocess(root, "scroll.cpp")
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_scroll_td: the closure name `%s` is no longer reached"
                % name)
    for name in ("HelpClass::AI(input, x, y);", "HelpClass::Init_IO()"):
        if name not in source and name not in header:
            raise SystemExit(
                "prepare_scroll_td: the closure call `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_scroll_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_scroll_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("TabClass", "SidebarClass", "PowerClass",
                      "function.h", "help.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_scroll_td: the stub carries the foreign `%s`" % forbidden)

    # The shipped unconditional delay and the constructor body that arms it.
    if re.search(r"#define\s+SCROLL_DELAY\s+1", source) is None:
        raise SystemExit(
            "prepare_scroll_td: SCROLL_DELAY is not the shipped 1")
    if "SCROLL_DELAY\t2" in source or "SCROLL_DELAY 2" in source:
        raise SystemExit(
            "prepare_scroll_td: the RA delay branch leaked into the TD unit")

    for needle, why in (
            ("IsAutoScroll = true;", "the constructor does not start autoscroll on"),
            ("Counter.Set(SCROLL_DELAY);", "the constructor does not arm the counter"),
            ("Inertia = 0;", "the constructor does not clear inertia"),
            ("Counter.Start();", "the constructor does not start the counter"),
            ("bool old = IsAutoScroll;",
             "Set_Autoscroll does not read the old flag first"),
            ("case -1:", "Set_Autoscroll's toggle case is missing"),
            ("IsAutoScroll = !IsAutoScroll;",
             "Set_Autoscroll(-1) does not toggle"),
            ("IsAutoScroll = control;",
             "Set_Autoscroll's assignment branch changed"),
            ("return(old);", "Set_Autoscroll does not return the old flag")):
        if needle not in source:
            raise SystemExit("prepare_scroll_td: " + why)

    # The live AI body: everything else is inside the shipped `#if 0`.
    if "#if 0" not in source or "#endif" not in source:
        raise SystemExit("prepare_scroll_td: the shipped disabled block is gone")
    if source.rstrip().splitlines()[-1].strip() != "}":
        raise SystemExit("prepare_scroll_td: the module's tail changed")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_scroll_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    # cnc_long pin: rewrite bare long to 32-bit typedefs before asserts
    # (regen re-pins idempotently after prepare).
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    changed = route(root)
    compile_one(root, "scroll.cpp")
    compile_one(root, "scrollstub.cpp")
    assert_closure(root)

    print("prepare_scroll_td: umbrella routed at scrollstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
