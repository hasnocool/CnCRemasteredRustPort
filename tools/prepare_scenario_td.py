#!/usr/bin/env python3
"""Prepare the ``scenario_td`` (Tiberian Dawn) extraction for cpp2rust.

`TIBERIANDAWN/SCENARIO.CPP` includes only `"function.h"` (the umbrella).
Measured with `tools/measure_units.py --defines shipped`: **325 own
live lines**. The TD unit is free functions over globals (no
ScenarioClass, no SCENARIO.H); the stub carries the recorder closure.

What the pre-pass does:

1. derives `scenario.cpp` from the pristine `SCENARIO.CPP`, routing the
   umbrella at `scenstub.h` (the stub carries the recorder closure);
2. asserts every live body is still present;
3. compiles both translation units under the exact flags
   `regen_scenario_td.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_scenario.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "scenario_td"
PRISTINE = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN"

MEMBERS = (
    "bool Start_Scenario(char *root, bool briefing)",
    "void Set_Scenario_Difficulty(int difficulty)",
    "bool Read_Scenario(char *root)",
    "void Fill_In_Data(void)",
    "void Clear_Scenario(void)",
    "void Do_Win(void)",
    "void Do_Lose(void)",
    "void Do_Restart(void)",
    "bool Restate_Mission(char const * name, int button1, int button2)",
    "void Fixup_Scenario(void)",
)

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG",
    "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS",
    "-ftrivial-auto-var-init=zero",
]


def derive_cpp(text: str) -> str:
    old = '#include\t"function.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_scenario_td: function.h include not found once")
    return text.replace(old, '#include "scenstub.h"', 1)


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_scenario_td_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_scenario_td: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    text = derive_cpp((PRISTINE / "SCENARIO.CPP").read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_scenario_td: missing live body {member!r}")
    if '"function.h"' in text:
        raise SystemExit("prepare_scenario_td: umbrella include survived")
    (root / "scenario.cpp").write_text(text)
    for name in ("scenstub.h", "scenstub.cpp"):
        if not (root / name).is_file():
            raise SystemExit(f"prepare_scenario_td: stub TU {name} missing")
    for name in ("scenstub.cpp", "scenario.cpp"):
        compile_check(root, name)
    print(f"prepare_scenario_td: wrote {(root / 'scenario.cpp')} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
