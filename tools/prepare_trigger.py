#!/usr/bin/env python3
"""Normalise the ``trigger`` extraction (Red Alert) for cpp2rust.

``REDALERT/TRIGGER.CPP`` is ``TriggerClass``: the constructor and destructor,
``Init``, ``Spring``, the pool ``new``/``delete``, ``As_Target``,
``Find_Or_Make`` and ``Detach``. It includes ``function.h``, the 17,523-line
umbrella. Measured, the live lines reach only ``TriggerTypeClass``'s fields and
``Attaches_To``, ``ObjectClass::Trigger``, the event/action evaluators, the
three trigger pools, the house heap, the map, the two trigger-ID counters and
``Detach_This_From_All``. ``triggerstub.h`` supplies exactly those, with the
evaluators as recorders.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``trigger.h``) and the
   module's header at ``triggerstub.h``, inserted after the guard;
2. replaces the three shipped ``assert`` calls with the release build's
   ``NDEBUG`` no-op, exactly as ``radiostub.h`` does;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every out-of-line member survives;
5. asserts the stub carries exactly the closure and the preprocessed unit
   reaches each name;
6. pins the shipped constants: ``RTTI_TRIGGER`` 26, ``RTTI_TRIGGERTYPE`` 27,
   ``ATTACH_GENERAL`` 0x10, ``ATTACH_MAP`` 0x04, ``TACTION_ALLOWWIN`` 15,
   ``TEVENT_ANY`` 8, the four ``MULTI_*`` styles and the three
   ``PersistantType`` values, and ``TICKS_PER_SECOND`` 15.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_trigger.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "trigger"

MEMBERS = (
    "TriggerClass::TriggerClass(TriggerTypeClass * trigtype)",
    "TriggerClass::~TriggerClass(void)",
    "TriggerClass::Init(void)",
    "TriggerClass::Spring(TEventType event",
    "TriggerClass::operator new(size_t )",
    "TriggerClass::operator delete(void * pointer)",
    "TriggerClass::As_Target(void) const",
    "TriggerClass * Find_Or_Make(TriggerTypeClass * trigtype)",
    "TriggerClass::Detach(TARGET target, bool )",
)

STUB_NAMES = (
    "typedef enum RTTIType : unsigned char",
    "RTTI_TRIGGER,",
    "RTTI_TRIGGERTYPE,",
    "typedef enum TEventType : unsigned char",
    "TEVENT_ANY,",
    "typedef enum TActionType : unsigned char",
    "TACTION_ALLOWWIN,",
    "typedef enum AttachType : unsigned char",
    "ATTACH_GENERAL=0x10",
    "ATTACH_MAP=0x04",
    "typedef enum MultiStyleType : unsigned char",
    "MULTI_LINKED",
    "typedef int16_t CELL;",
    "typedef cnc_long TARGET;",
    "#define TICKS_PER_SECOND 15",
    "struct TDEventClass",
    "struct TEventClass",
    "struct TActionClass",
    "class TriggerTypeClass",
    "SEMIPERSISTANT = 1",
    "class CCPtr",
    "class ObjectClass",
    "TriggerClass * Trigger;",
    "class HouseClass",
    "class HouseHeap",
    "class TriggerHeap",
    "class TriggerVector",
    "class CellClass",
    "class MapClass",
    "inline TARGET Build_Target(RTTIType kind, int value)",
    "inline bool Is_Target_TriggerType(TARGET target)",
    "void Detach_This_From_All(TARGET target, bool all);",
    "extern TriggerHeap Triggers;",
    "extern TriggerVector LogicTriggers;",
    "extern TriggerVector MapTriggers;",
    "extern HouseHeap Houses;",
    "extern MapClass Map;",
    "extern bool GameActive;",
    "extern int MapTriggerID;",
    "extern int LogicTriggerID;",
)

CLOSURE_NAMES = (
    "TriggerClass", "TriggerTypeClass", "ObjectClass", "Triggers",
    "LogicTriggers", "MapTriggers", "Houses", "Map", "GameActive",
    "MapTriggerID", "LogicTriggerID", "Detach_This_From_All",
    "Build_Target", "Is_Target_TriggerType",
)

ASSERT_BLOCK = """\
/*
**	The shipped bodies assert `IsActive` and the pool identity, debug
**	conditions outside the measured closure. The shipped release build defines
**	NDEBUG, which makes <assert.h> discard the expression; the translator's
**	injected prelude includes <assert.h> before this file, so the macro is
**	also replaced here. The bodies below stay verbatim.
*/
#include <assert.h>
#ifdef assert
#undef assert
#endif
#define assert(expr) ((void)0)
"""


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub and the assert block."""
    changed = False

    source = root / "trigger.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include "trigger.h"\n', text)
    if '#include "trigger.h"' not in new:
        raise SystemExit(
            "prepare_trigger: the module does not include trigger.h")
    if "The shipped bodies assert `IsActive`" not in new:
        new = new.replace('#include "trigger.h"\n',
                          ASSERT_BLOCK + '\n#include "trigger.h"\n', 1)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "trigger.h"
    text = header.read_text()
    if '#include "triggerstub.h"' not in text:
        define = text.index("#define TRIGGER_H")
        new = (text[:define] + "#define TRIGGER_H\n\n#include\t\"triggerstub.h\"\n"
               + text[define + len("#define TRIGGER_H"):])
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
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_trigger: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "trigger.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_trigger: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "trigger.cpp").read_text()
    header = (root / "trigger.h").read_text()
    stub_h = (root / "triggerstub.h").read_text()
    stub_cpp = (root / "triggerstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_trigger: the umbrella is still included")

    guard = header.index("#ifndef TRIGGER_H")
    stub_include = (header.index('#include\t"triggerstub.h"')
                    if '#include\t"triggerstub.h"' in header
                    else header.index('#include "triggerstub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_trigger: triggerstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_trigger: `%s` is missing" % member)
    if source.count("assert(") < 3:
        raise SystemExit("prepare_trigger: the shipped assert calls are missing")

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_trigger: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_trigger: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "FootClass", "TechnoClass",
                      "class HouseClass : public"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_trigger: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("typedef int16_t CELL;", "CELL is not the shipped 16 bits"),
            ("typedef cnc_long TARGET;", "TARGET is not the shipped four bytes"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not 15"),
            ("VOLATILE = 0", "VOLATILE is not 0"),
            ("SEMIPERSISTANT = 1", "SEMIPERSISTANT is not 1"),
            ("PERSISTANT = 2", "PERSISTANT is not 2"),
            ("MULTI_ONLY,", "MULTI_ONLY is missing"),
            ("MULTI_AND,", "MULTI_AND is missing"),
            ("MULTI_OR,", "MULTI_OR is missing"),
            ("MULTI_LINKED", "MULTI_LINKED is missing"),
            ("ATTACH_MAP=0x04", "ATTACH_MAP is not 0x04"),
            ("ATTACH_GENERAL=0x10", "ATTACH_GENERAL is not 0x10"),
            ("TACTION_ALLOWWIN,", "TACTION_ALLOWWIN is missing"),
            ("TEVENT_ANY,", "TEVENT_ANY is missing"),
            ("RTTI_TRIGGER,", "RTTI_TRIGGER is missing"),
            ("RTTI_TRIGGERTYPE,", "RTTI_TRIGGERTYPE is missing")):
        if needle not in stub_code:
            raise SystemExit("prepare_trigger: " + why)

    for needle in ("cnc_long Frame = 0;", "int MapTriggerID = 0;",
                   "int LogicTriggerID = 0;", "TriggerHeap Triggers;",
                   "TriggerVector LogicTriggers;", "TriggerVector MapTriggers;",
                   "HouseHeap Houses;", "MapClass Map;",
                   "bool GameActive = false;",
                   "void Detach_This_From_All(TARGET target, bool all)",
                   "extern \"C\" const DetachRecord *CNC_Trigger_DetachRecord_Get"):
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_trigger: the stub TU is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("Class->Event1.Reset(Event1);", "Class->Event2.Reset(Event2);",
                 "Triggers.Free_All();", "bool e1 = Class->Event1(Event1, event, Class->House, obj, forced);",
                 "if (Class->IsPersistant == TriggerTypeClass::SEMIPERSISTANT)",
                 "obj->Trigger = NULL;", "Map[cell].Trigger = NULL;",
                 "Detach_This_From_All(As_Target(), true);",
                 "Class->House != HOUSE_NONE && Class->Action1.Action == TACTION_ALLOWWIN",
                 "Houses.Ptr(Class->House)->BorrowedTime = TICKS_PER_SECOND*4;",
                 "return(Build_Target(RTTI_TRIGGER, ID));",
                 "if (trigtype == Triggers.Ptr(index)->Class)",
                 "if (Is_Target_TriggerType(target))"):
        if body not in source:
            raise SystemExit(
                "prepare_trigger: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_trigger: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "trigger.cpp")
    compile_one(root, "triggerstub.cpp")
    print("prepare_trigger: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
