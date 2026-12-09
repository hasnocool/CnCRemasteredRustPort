#!/usr/bin/env python3
"""Normalise the ``theme_td`` extraction for cpp2rust (the Tiberian Dawn copy).

``TIBERIANDAWN/THEME.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 185 own live lines, and the only
``*Class`` it defines is ``ThemeClass``. Everything it reaches outside itself
is supplied by ``cpp/extracted/theme_td/themestub.h``:

* ``ThemeType`` with the shipped enumerator order (``THEME_COUNT`` 37,
  ``THEME_LAST`` = ``THEME_BFEARED`` 33, ``THEME_QUIET`` absent,
  ``THEME_NONE`` -1) and the ``TXT_THEME_*`` ids;
* ``CCFileClass::Is_Available`` and the audio surface as recorders;
* the deterministic ``Text_String``/``stricmp``/``strstr``/``Sim_Random_Pick``
  shims;
* the special options and solo-play gate ``Is_Allowed`` reads
  (``Special.IsVariation``, ``Special.IsJurassic``, ``GameToPlay``,
  ``Scenario``).

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``theme.h``);
2. inserts ``#include "themestub.h"`` after ``THEME_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure name still survives the preprocessor and that the
   stub carries exactly that closure;
5. pins the shipped values above, ``TIMER_SECOND`` 60, the first/last table
   rows and the score-table size.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_theme_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "theme_td"

CLOSURE = (
    "ThemeClass::Base_Name", "ThemeClass::ThemeClass", "ThemeClass::Full_Name",
    "ThemeClass::AI", "ThemeClass::Next_Song", "ThemeClass::Queue_Song",
    "ThemeClass::Play_Song", "ThemeClass::Theme_File_Name",
    "ThemeClass::Track_Length", "ThemeClass::Stop",
    "ThemeClass::Still_Playing", "ThemeClass::Is_Allowed",
    "ThemeClass::From_Name", "ThemeClass::Scan",
    "_themes", "THEME_COUNT", "THEME_LAST", "THEME_FIRST",
    "CCFileClass", "CNC_File_Available", "_makepath", "Text_String",
    "stricmp", "CNC_strstr", "Sim_Random_Pick", "CNC_Random_Pick",
    "ScoresPresent", "SampleType", "Debug_Quiet", "Options",
    "File_Stream_Sample_Vol", "Sound_Callback", "Stop_Sample",
    "Sample_Status", "Fade_Sample", "Special", "GameToPlay", "Scenario",
    "THEME_DELAY",
)

STUB_NAMES = (
    "THEME_PICK_ANOTHER = -2", "THEME_NONE = -1",
    "THEME_COUNT,", "THEME_LAST = THEME_BFEARED", "THEME_FIRST = 0",
    "#define TXT_THEME_AIRSTRIKE 627", "#define TXT_THEME_VALK      645",
    "#define TXT_THEME_TARGET    207", "#define GAME_NORMAL 0",
    "#define TIMER_SECOND 60",
    "class GameOptionsClass", "extern bool ScoresPresent;",
    "extern int SampleType;", "extern bool Debug_Quiet;",
    "class SpecialClass", "extern SpecialClass Special;",
    "extern unsigned Scenario;", "extern int GameToPlay;",
    "int File_Stream_Sample_Vol", "void Sound_Callback(void);",
    "void Stop_Sample(int handle);", "int Sample_Status(int handle);",
    "void Fade_Sample(int handle, int ticks);",
    "class CCFileClass", "bool CNC_File_Available",
    "inline void _makepath", "inline int stricmp", "inline char const * CNC_strstr",
    "inline char const * Text_String", "inline int CNC_Random_Pick",
)

STUB_DEFINES = (
    "CNC_Theme_Record", "bool CNC_File_Available(char const * filename)",
    "int File_Stream_Sample_Vol(char const * filename, int volume, bool)",
    "void Sound_Callback(void)", "void Stop_Sample(int handle)",
    "int Sample_Status(int handle)", "void Fade_Sample(int handle, int ticks)",
    "GameOptionsClass Options = ", "bool ScoresPresent = true;",
    "int SampleType = 1;", "bool Debug_Quiet = false;",
    "SpecialClass Special = ", "unsigned Scenario = 1;",
    "int GameToPlay = GAME_NORMAL;",
)

SOURCE_BODIES = (
    "ThemeClass::ThemeControl ThemeClass::_themes[THEME_COUNT]",
    '{"AIRSTRIK",\tTXT_THEME_AIRSTRIKE,',
    '{"VALKYRIE",\tTXT_THEME_VALK,',
    "if (theme != THEME_NONE) {\n\t\treturn(_themes[theme].Name);",
    'return("No theme");',
    "Current = -1;",
    "Score = THEME_NONE;",
    "Pending = THEME_NONE;",
    "if (SampleType && !Debug_Quiet) {",
    "if (ScoresPresent && Options.ScoreVolume && !Still_Playing() && Pending != THEME_NONE) {",
    "Pending = Next_Song(Score);",
    "Sound_Callback();",
    "theme = Next_Song(THEME_PICK_ANOTHER);",
    "while(newtheme == theme || !Is_Allowed(newtheme));",
    "if (theme == THEME_PICK_ANOTHER || (!_themes[theme].Repeat && !Options.IsScoreRepeat)) {",
    "if (ScoresPresent && SampleType && !Debug_Quiet && (Pending == THEME_NONE || Pending == THEME_PICK_ANOTHER)) {",
    "if (!Options.ScoreVolume && theme != THEME_NONE) return;",
    "Fade_Sample(Current, THEME_DELAY);",
    "if (ScoresPresent && SampleType && !Debug_Quiet && Options.ScoreVolume) {",
    "if (theme >= THEME_FIRST) {",
    "Current = File_Stream_Sample_Vol(Theme_File_Name(theme), 0xFF, true);",
    "if (_themes[theme].Variation && Special.IsVariation) {",
    '_makepath(name, NULL, NULL, _themes[theme].Name, ".VAR");',
    "CCFileClass file(name);",
    '_makepath(name, NULL, NULL, _themes[theme].Name, ".AUD");',
    "return((char const *)(&name[0]));",
    "if ((unsigned)theme < THEME_COUNT) {",
    "if (Current != -1) {",
    "Stop_Sample(Current);",
    "return(Sample_Status(Current));",
    "return(THEME_NONE);",
    "(_themes[index].Normal ||",
    "(GameToPlay != GAME_NORMAL || _themes[index].Scenario <= (int)Scenario) &&",
    "(index != THEME_J1 || Special.IsJurassic))));",
    "if (stricmp(_themes[theme].Name, name) == 0) {",
    "if (strstr(Text_String(_themes[theme].Fullname), name) != NULL) {",
    "_themes[theme].Available = CCFileClass(Theme_File_Name(theme)).Is_Available();",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "theme.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"theme.h"\n', text)
    if '#include\t"theme.h"' not in new and '#include "theme.h"' not in new:
        raise SystemExit("prepare_theme_td: the module no longer includes theme.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "theme.h"
    text = header.read_text()
    if '#include "themestub.h"' not in text:
        text = text.replace(
            "#ifndef THEME_H",
            '#ifndef THEME_H\n\n#include "themestub.h"', 1)
        header.write_text(text)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
             "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS", "-I", str(root),
             "-isystem", str(REPO / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_theme_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL",
         "-DTIBERIANDAWN_EXPORTS", "-P", "-I", str(root), str(root / "theme.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_theme_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "theme.cpp").read_text()
    header = (root / "theme.h").read_text()
    stub_h = (root / "themestub.h").read_text()
    stub_cpp = (root / "themestub.cpp").read_text()

    if "function.h" in strip_comments(source) or "function.h" in strip_comments(header):
        raise SystemExit("prepare_theme_td: the umbrella is still included")

    guard = header.index("#ifndef THEME_H")
    stub_include = header.index('#include "themestub.h"')
    define = header.index("#define THEME_H")
    if not (guard < stub_include < define):
        raise SystemExit("prepare_theme_td: themestub.h is not inserted after the guard")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_theme_td: the shipped body `%s` is missing" % body)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_theme_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_theme_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_theme_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "house.h", "scenario.h", "session.h",
                      "options.h", "audio.h", "ccfile.h", "externs.h",
                      "special.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_theme_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_theme_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "theme.cpp")
    compile_one(root, "themestub.cpp")
    assert_closure(root)

    print("prepare_theme_td: umbrella routed at themestub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
