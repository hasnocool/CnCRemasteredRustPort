#!/usr/bin/env python3
"""Normalise the ``factory_td`` extraction (Tiberian Dawn) for cpp2rust.

``TIBERIANDAWN/FACTORY.CPP`` defines ``FactoryClass`` (255 own live lines
under shipped defines; classes FactoryClass/HouseClass/TechnoClass/
TechnoTypeClass). Mirrors tools/prepare_factory.py (RA) with TD differences:
STEP_COUNT=108, AI factory-count acceleration + Debug_Instant_Build +
MIN/MAX, Start special time TICKS_PER_MINUTE*5, no RTTI/ID fields, no
NoInit ctor, Validate() compiled out without CHEAT_KEYS.

Idempotent: every rewrite is guarded and the post-state is asserted.
Usage: prepare_factory_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "factory_td"

CPP_MEMBERS = (
    "FactoryClass::FactoryClass",
    "FactoryClass::~FactoryClass",
    "FactoryClass::Init",
    "FactoryClass::operator new",
    "FactoryClass::operator delete",
    "FactoryClass::AI",
    "FactoryClass::Force_Complete",
    "FactoryClass::Has_Changed",
    "FactoryClass::Set(TechnoTypeClass const & object, HouseClass & house)",
    "FactoryClass::Set(int const & type, HouseClass & house)",
    "FactoryClass::Set(TechnoClass & object)",
    "FactoryClass::Suspend",
    "FactoryClass::Start",
    "FactoryClass::Abandon",
    "FactoryClass::Completion",
    "FactoryClass::Has_Completed",
    "FactoryClass::Get_Object",
    "FactoryClass::Get_Special_Item",
    "FactoryClass::Cost_Per_Tick",
    "FactoryClass::Completed",
)
HEADER_MEMBERS = (
    "Is_Building(void) const",
    "STEP_COUNT=108",
)

CLOSURE = (
    "typedef enum RTTIType : unsigned char",
    "RTTI_INFANTRY,",
    "typedef enum HousesType : char",
    "HOUSE_NONE=-1,",
    "typedef enum SpecialWeaponType : unsigned char",
    "SPC_ION_CANNON,",
    "extern int Frame;",
    "extern bool GameActive;",
    "extern int ScenarioInit;",
    "extern bool Debug_Instant_Build;",
    "#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)",
    "class FrameTimerClass",
    "class CDTimerClass",
    "class fixed",
    "inline int min(int value1, int value2)",
    "inline int Bound(int original, int minval, int maxval)",
    "class StageClass",
    "bool Graphic_Logic(void)",
    "class HouseTypeClass",
    "int Available_Money(void) const",
    "void Spend_Money(unsigned money)",
    "void Refund_Money(unsigned money)",
    "int AircraftFactories;",
    "class TechnoTypeClass",
    "int Cost_Of(void) const",
    "int Time_To_Build(HousesType house) const",
    "class TechnoClass",
    "static void operator delete(void * ptr)",
    "typedef TechnoClass BuildingClass;",
    "class FactoryPoolClass",
    "extern FactoryPoolClass Factories;",
)

FORBIDDEN = ("function.h", "FUNCTION.H", "stage.h", "STAGE.H", "ftimer.h",
             "FTIMER.H", "jshell.h", "JSHELL.H", "house.h", "HOUSE.H",
             "techno.h", "TECHNO.H", "type.h", "TYPE.H")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path, source: str) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c",
         str(root / source), "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=300)
    return out.stderr.count("error:")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_factory_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("factory.cpp", "factory.h", "factorystub.h", "factorystub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_factory_td: %s is missing" % (root / name))

    cpp = root / "factory.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "factory.h"\n', text, flags=re.I)
    text = re.sub(r'#include "factory\.h"\n(#include "factory\.h"\n)+',
                  '#include "factory.h"\n', text)
    cpp.write_text(text)
    if '#include "factory.h"' not in cpp.read_text():
        raise SystemExit("prepare_factory_td: factory.cpp is not routed at factory.h")

    header = root / "factory.h"
    htext = header.read_text()
    htext = re.sub(r'class FactoryClass : private StageClass',
                   'class FactoryClass : public StageClass', htext)
    htext = re.sub(r'#include[ \t]*"stage\.h"[ \t]*\n',
                   '#include "factorystub.h"\n', htext, flags=re.I)
    htext = re.sub(r'#include "factorystub\.h"\n(#include "factorystub\.h"\n)+',
                   '#include "factorystub.h"\n', htext)
    header.write_text(htext)
    if '#include "factorystub.h"' not in header.read_text():
        raise SystemExit("prepare_factory_td: factory.h is not routed at factorystub.h")
    if 'class FactoryClass : public StageClass' not in header.read_text():
        raise SystemExit("prepare_factory_td: StageClass base is not public")

    for name in ("factory.cpp", "factory.h"):
        body = strip_comments((root / name).read_text())
        for bad in FORBIDDEN:
            for spelling in ('#include "%s"' % bad, '#include\t"%s"' % bad):
                if spelling in body:
                    raise SystemExit(
                        "prepare_factory_td: %s still includes %s" % (name, bad))

    source = strip_comments(cpp.read_text())
    for marker in CPP_MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_factory_td: %r is missing from the source" % marker)
    hsource = strip_comments(header.read_text())
    for marker in HEADER_MEMBERS:
        if marker not in hsource:
            raise SystemExit(
                "prepare_factory_td: %r is missing from the header" % marker)

    stub = strip_comments((root / "factorystub.h").read_text())
    for marker in CLOSURE:
        if marker not in stub:
            raise SystemExit(
                "prepare_factory_td: the stub does not carry %r" % marker)
    for widened in ("unsigned long Started", "unsigned long DelayTime",
                    "extern long Frame"):
        if widened in stub:
            raise SystemExit(
                "prepare_factory_td: the stub carries an unpinned width (%r)"
                % widened)

    for tu in ("factory.cpp", "factorystub.cpp"):
        errors = compile_errors(root, tu)
        if errors:
            raise SystemExit(
                "prepare_factory_td: %d errors remain in %s" % (errors, tu))

    print("prepare_factory_td: function.h routed at factory.h, stage.h at the "
          "closure stub; extraction compiles to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
