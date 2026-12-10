#!/usr/bin/env python3
"""Normalise the ``factory`` extraction (Red Alert) for cpp2rust.

``REDALERT/FACTORY.CPP`` defines ``FactoryClass``, the production head: the
pool-backed constructor/destructor, the per-tick AI money draw, Set/Start/
Suspend/Abandon/Completed and the completion queries. It includes
``function.h``, the umbrella that pulls in the whole object model; measured
with ``tools/measure_units.py --defines shipped REDALERT/FACTORY.CPP`` the
unit is 225 own live lines and its own lines spell BuildingClass,
FactoryClass, HouseClass, TechnoClass and TechnoTypeClass.

The pre-pass is small because the closure was narrowed rather than the
umbrella dropped:

* ``factory.cpp``'s ``#include "function.h"`` is routed at ``factory.h``;
* ``factory.h``'s ``#include "stage.h"`` is routed at ``factorystub.h`` and
  its ``private StageClass`` base is made ``public`` (access only: cpp2rust
  drops a private base's fields, as it flattens a public one -- the mission
  pattern; every reached call is a member call, so behaviour is unchanged),
  which supplies the shipped ``StageClass`` bodies, the flattened
  ``CDTimerClass<FrameTimerClass>``, the HouseClass money surface, the
  TechnoTypeClass/TechnoClass recorders (BuildingClass's IsToRebuild
  flattened into TechnoClass), ``fixed``, ``min``, ``Bound``, the RTTI/
  Houses/SpecialWeapon enums, ``GameActive``/``ScenarioInit`` and the
  ``Factories`` pool declaration, with Win32 widths pinned to 32 bits;
* ``factorystub.cpp`` holds the definitions (``Frame``, ``GameActive``,
  ``ScenarioInit`` and the 16-slot pool storage).

Idempotent: every rewrite is guarded and the post-state is what is asserted.

Usage: prepare_factory.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "factory"

# The nineteen members the shipped `.cpp` defines, plus the header's inline
# accessors. All of them are the unit's own code and must survive.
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
    "FactoryClass(NoInitClass const & x)",
    "bool Is_Building(void) const {return(Fetch_Rate() != 0);}",
    "STEP_COUNT=54",
)

# The closure `factorystub.h` must carry, spelled the way the shipped source
# needs it.
CLOSURE = (
    "typedef enum RTTIType : unsigned char",
    "RTTI_FACTORY,",
    "typedef enum HousesType : char",
    "HOUSE_NONE=-1,",
    "typedef enum SpecialWeaponType : char",
    "SPC_NONE=-1,",
    "extern int Frame;",
    "extern bool GameActive;",
    "extern int ScenarioInit;",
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
    """Errors from the exact flags `compile_commands.json` uses."""
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c",
         str(root / source), "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=300)
    return out.stderr.count("error:")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_factory: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("factory.cpp", "factory.h", "factorystub.h", "factorystub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_factory: %s is missing" % (root / name))

    # The umbrella goes; the module's own header takes its place.
    cpp = root / "factory.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "factory.h"\n', text, flags=re.I)
    text = re.sub(r'#include "factory\.h"\n(#include "factory\.h"\n)+',
                  '#include "factory.h"\n', text)
    cpp.write_text(text)
    if '#include "factory.h"' not in cpp.read_text():
        raise SystemExit("prepare_factory: factory.cpp is not routed at factory.h")

    # `factory.h` reaches the closure stub instead of stage.h, and the base
    # is public so the translator carries its fields (see the docstring).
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
        raise SystemExit("prepare_factory: factory.h is not routed at factorystub.h")
    if 'class FactoryClass : public StageClass' not in header.read_text():
        raise SystemExit("prepare_factory: StageClass base is not public")

    # Nothing the translation cannot carry may survive.
    for name in ("factory.cpp", "factory.h"):
        body = strip_comments((root / name).read_text())
        for bad in FORBIDDEN:
            for spelling in ('#include "%s"' % bad, '#include\t"%s"' % bad):
                if spelling in body:
                    raise SystemExit(
                        "prepare_factory: %s still includes %s" % (name, bad))

    # The unit's own code is still there.
    source = strip_comments(cpp.read_text())
    for marker in CPP_MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_factory: %r is missing from the source" % marker)
    hsource = strip_comments(header.read_text())
    for marker in HEADER_MEMBERS:
        if marker not in hsource:
            raise SystemExit(
                "prepare_factory: %r is missing from the header" % marker)

    # The stub carries exactly the closure the live code reaches.
    stub = strip_comments((root / "factorystub.h").read_text())
    for marker in CLOSURE:
        if marker not in stub:
            raise SystemExit(
                "prepare_factory: the stub does not carry %r" % marker)
    for widened in ("unsigned long Started", "unsigned long DelayTime",
                    "extern long Frame"):
        if widened in stub:
            raise SystemExit(
                "prepare_factory: the stub carries an unpinned width (%r)"
                % widened)

    for tu in ("factory.cpp", "factorystub.cpp"):
        errors = compile_errors(root, tu)
        if errors:
            raise SystemExit(
                "prepare_factory: %d errors remain in %s" % (errors, tu))

    print("prepare_factory: function.h routed at factory.h, stage.h at the "
          "closure stub; extraction compiles to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
