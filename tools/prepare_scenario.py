#!/usr/bin/env python3
"""Prepare the ``scenario`` (Red Alert) extraction for cpp2rust.

`REDALERT/SCENARIO.CPP` includes `"function.h"` (the umbrella) plus, under
`WIN32`, `"tcpip.h"` and `"ccdde.h"`. Measured with
`tools/measure_units.py --defines shipped`: **1713 own live lines**, so it
is translated, not documented away. The `*Class` set reaching it includes
`ScenarioClass` itself plus 34 foreign classes.

What the pre-pass does:

1. derives `scenario.cpp` from the pristine `SCENARIO.CPP`, routing the
   umbrella and the WIN32 includes at `scenstub.h` + `scenario.h` (the
   stub carries the recorder closure the live lines reach);
2. copies `SCENARIO.H` verbatim to `scenario.h`;
3. copies `FIXED.H`/`FIXED.CPP` verbatim (the shipped `fixed` value the
   constructor's `ShroudTimer` initialiser and the fade maths use);
4. asserts every live member is still present;
5. compiles all three translation units under the exact flags
   `regen_scenario.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_scenario.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "scenario"
PRISTINE = ROOT / "CnC_Remastered_Collection" / "REDALERT"

MEMBERS = (
    "ScenarioClass::ScenarioClass(void)",
    "void ScenarioClass::Do_BW_Fade(void)",
    "void ScenarioClass::Do_Fade_AI(void)",
    "bool ScenarioClass::Set_Global_To(int global, bool value)",
    "bool Start_Scenario(char * name, bool briefing)",
    "void Set_Scenario_Difficulty(int difficulty)",
    "bool Read_Scenario(char * name)",
    "void Fill_In_Data(void)",
    "void Post_Load_Game(int load_multi)",
    "void Clear_Scenario(void)",
    "void Do_Win(void)",
    "void Do_Lose(void)",
    "void Do_Draw(void)",
    "void Do_Restart(void)",
    "bool Restate_Mission(char const * name, int button1, int button2)",
    "int BGMessageBox(char const * msg, int btn1, int btn2)",
    "void ScenarioClass::Set_Scenario_Name(int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var)",
    "void ScenarioClass::Set_Scenario_Name(char const * name)",
    "bool Read_Scenario_INI(char * fname, bool )",
    "void Write_Scenario_INI(char * fname)",
    "void Assign_Houses(void)",
    "static void Remove_AI_Players(void)",
    "static void Create_Units(bool official)",
    "int Scan_Place_Object(ObjectClass * obj, CELL cell)",
    "static CELL Clip_Scatter(CELL cell, int maxdist)",
    "static CELL Clip_Move(CELL cell, FacingType facing, int dist)",
    "void Disect_Scenario_Name(char const * name, int & scenario, ScenarioPlayerType & player, ScenarioDirType & dir, ScenarioVarType & var)",
    "int _build_tech[11]",
)

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
    "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
    "-ftrivial-auto-var-init=zero",
]


def derive_cpp(text: str) -> str:
    old = '#include\t"function.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_scenario: function.h include not found once")
    text = text.replace(old, '#include "scenstub.h"\n#include "scenario.h"', 1)
    for inc in ('#include "tcpip.h"', '#include "ccdde.h"'):
        if text.count(inc) != 1:
            raise SystemExit(f"prepare_scenario: {inc} include not found once")
        text = text.replace(inc, "/* routed: scenstub.h */", 1)
    return text


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_scenario_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_scenario: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    (root / "scenario.h").write_text((PRISTINE / "SCENARIO.H").read_text())
    (root / "fixed.h").write_text((PRISTINE / "FIXED.H").read_text())
    (root / "fixed.cpp").write_text((PRISTINE / "FIXED.CPP").read_text())
    text = derive_cpp((PRISTINE / "SCENARIO.CPP").read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_scenario: missing live body {member!r}")
    if '"function.h"' in text or '"tcpip.h"' in text or '"ccdde.h"' in text:
        raise SystemExit("prepare_scenario: umbrella include survived")
    (root / "scenario.cpp").write_text(text)
    for name in ("scenstub.h", "scenstub.cpp"):
        if not (root / name).is_file():
            raise SystemExit(f"prepare_scenario: stub TU {name} missing")
    for name in ("fixed.cpp", "scenstub.cpp", "scenario.cpp"):
        compile_check(root, name)
    print(f"prepare_scenario: wrote {(root / 'scenario.cpp')} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
