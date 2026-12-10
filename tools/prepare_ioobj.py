#!/usr/bin/env python3
"""Prepare the `ioobj` extraction for cpp2rust.

`REDALERT/IOOBJ.CPP` includes `function.h` (umbrella): 194 own live
lines -- the Code_Pointers/Decode_Pointers family plus LayerClass
Load/Save. The include routes at `ioobjstub.h`; the stub closure
(id-registry As_Target/As_Techno/As_Object/As_TechnoType, Straw/Pipe
byte cursors, the reduced object hierarchy) is translated with the
unit from `ioobjstub.cpp`. Asserts every member is present and
compiles both TUs under the exact regen flags.

Usage: prepare_ioobj.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "ioobj"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "IOOBJ.CPP"

MEMBERS = (
    "void TeamTypeClass::Code_Pointers(void)",
    "void TeamTypeClass::Decode_Pointers(void)",
    "void TeamClass::Code_Pointers(void)",
    "void TeamClass::Decode_Pointers(void)",
    "void TriggerTypeClass::Code_Pointers(void)",
    "void TriggerTypeClass::Decode_Pointers(void)",
    "void BulletClass::Code_Pointers(void)",
    "void BulletClass::Decode_Pointers(void)",
    "void FactoryClass::Code_Pointers(void)",
    "void FactoryClass::Decode_Pointers(void)",
    "bool LayerClass::Load(Straw & file)",
    "bool LayerClass::Save(Pipe & file) const",
    "void LayerClass::Code_Pointers(void)",
    "void LayerClass::Decode_Pointers(void)",
    "void HouseClass::Code_Pointers(void)",
    "void HouseClass::Decode_Pointers(void)",
    "void ScoreClass::Code_Pointers(void)",
    "void ScoreClass::Decode_Pointers(void)",
    "void FootClass::Code_Pointers(void)",
    "void FootClass::Decode_Pointers(void)",
    "void RadioClass::Code_Pointers(void)",
    "void RadioClass::Decode_Pointers(void)",
    "void TechnoClass::Code_Pointers(void)",
    "void TechnoClass::Decode_Pointers(void)",
    "void CargoClass::Code_Pointers(void)",
    "void CargoClass::Decode_Pointers(void)",
    "void ObjectClass::Code_Pointers(void)",
    "void ObjectClass::Decode_Pointers(void)",
)


def derive_cpp(text: str) -> str:
    old = '#include "function.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_ioobj: function.h include not found once")
    return text.replace(old, '#include "ioobjstub.h"', 1)


def compile_check(root: Path):
    for src in ("ioobjstub.cpp", "ioobj.cpp"):
        cmd = [
            "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
            "-DTRUE_FALSE_DEFINED", "-I", str(root),
            "-isystem", str(ROOT / "cpp" / "win32shim"),
            "-c", str(root / src), "-o", "/tmp/cnc_ioobj_prepare.o",
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            raise SystemExit(f"prepare_ioobj: compile check failed for {src}\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    text = derive_cpp(PRISTINE_CPP.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_ioobj: missing body {member!r}")
    if '#include "function.h"' in text:
        raise SystemExit("prepare_ioobj: umbrella survived")
    dest = root / "ioobj.cpp"
    dest.write_text(text)
    compile_check(root)
    print(f"prepare_ioobj: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
