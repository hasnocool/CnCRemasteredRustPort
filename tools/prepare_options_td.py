#!/usr/bin/env python3
"""Normalise the ``options_td`` extraction for cpp2rust.

``TIBERIANDAWN/OPTIONS.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model, plus its own ``options.h``. Measured, the unit is
**239 own live lines** and its class set is ``CCFileClass`` and
``OptionsClass``. ``optionsstub.h`` supplies the engine closure: the two
COORDA.ASM conversions, the ``Bound`` clamp, the timer pair, the palette and
sound calls and the ``SpecialClass`` bits.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``options.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts the member set survived, that the stub carries exactly the closure,
   and pins the shipped constructor defaults in the source.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "options_td"

# The definitions the shipped unit owns.
MEMBERS = (
    "OptionsClass::OptionsClass",
    "OptionsClass::One_Time",
    "OptionsClass::Process",
    "OptionsClass::Set_Shuffle",
    "OptionsClass::Set_Repeat",
    "OptionsClass::Set_Score_Volume",
    "OptionsClass::Set_Sound_Volume",
    "OptionsClass::Set_Brightness",
    "OptionsClass::Get_Brightness",
    "OptionsClass::Set_Color",
    "OptionsClass::Get_Color",
    "OptionsClass::Set_Contrast",
    "OptionsClass::Get_Contrast",
    "OptionsClass::Set_Tint",
    "OptionsClass::Get_Tint",
    "OptionsClass::Adjust_Palette",
    "OptionsClass::Load_Settings",
    "OptionsClass::Save_Settings",
    "OptionsClass::Set",
    "OptionsClass::Normalize_Delay",
    "OptionsClass::Fixup_Palette",
    "OptionsClass::Normalize_Sound",
)

# The shipped defaults this build must still carry (`OPTIONS.CPP:78-100`).
SOURCE_REQUIRED = (
    "GameSpeed = TIMER_SECOND / TICKS_PER_SECOND;",
    "ScrollRate = TIMER_SECOND / TICKS_PER_SECOND;",
    "Volume = 0xE0;",
    "ScoreVolume = 0x90;",
    "Brightness = 0x80;",
    "Tint = 0x80;",
    "Color = 0x80;",
    "Contrast = 0x80;",
    "AutoScroll = true;",
    "IsScoreRepeat = false;",
    "IsScoreShuffle = false;",
    "IsFreeScroll = false;",
)

# The stub's exact closure.
STUB_REQUIRED = (
    "inline unsigned int Cardinal_To_Fixed",
    "inline unsigned int Fixed_To_Cardinal",
    "#define TICKS_PER_SECOND 15",
    "#define TIMER_SECOND 60",
    "#define Bound(v, lo, hi)",
    "class CCFileClass {",
    "extern char _ShapeBuffer[];",
    "int WWGetPrivateProfileInt",
    "int WWGetPrivateProfileString",
    "void WWWritePrivateProfileInt",
    "long Obfuscate(char const *string);",
    "class SpecialClass {",
    "extern SpecialClass Special;",
    "#define PARM_TRUENAME   0xB1A34435",
    "#define PARM_SCROLLING  0xC084AE82",
)

UMBRELLA_NAMES = ("function.h",)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "options.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "options.cpp"
    text = cpp.read_text()
    if re.search(r'#include\s+"function\.h"', text):
        text = re.sub(r'#include(\s+)"function\.h"',
                      r'#include\1"options.h"', text)
        cpp.write_text(text)


def insert_stub(root: Path) -> None:
    header = root / "options.h"
    text = header.read_text()
    if '#include "optionsstub.h"' in text:
        return
    guard = "#ifndef OPTIONS_H\n#define OPTIONS_H"
    if guard in text:
        header.write_text(text.replace(
            guard,
            '#ifndef OPTIONS_H\n#include "optionsstub.h"\n#define OPTIONS_H', 1))


def assert_post_state(root: Path) -> None:
    cpp = (root / "options.cpp").read_text()
    header = (root / "options.h").read_text()
    stub = (root / "optionsstub.h").read_text()

    if not re.search(r'#include\s+"options\.h"', cpp):
        raise SystemExit("prepare_options_td: options.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_options_td: the umbrella include survived")
    if not re.search(r'#ifndef OPTIONS_H\n#include "optionsstub\.h"\n#define OPTIONS_H',
                     header):
        raise SystemExit("prepare_options_td: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_options_td: %s did not survive" % member)
    for wanted in SOURCE_REQUIRED:
        if wanted not in cpp:
            raise SystemExit(
                "prepare_options_td: the shipped default %r did not survive"
                % wanted)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_options_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_options_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_options_td: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_options_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
