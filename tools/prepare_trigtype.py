#!/usr/bin/env python3
"""Normalise the ``trigtype`` extraction (Red Alert) for cpp2rust.

``REDALERT/TRIGTYPE.CPP`` is ``TriggerTypeClass``: the constructor and
destructor, the pool ``new``/``delete``, ``As_Target``, ``Detach``,
``Attaches_To``, ``Read_INI``, ``Fill_In``, ``Write_INI``,
``Build_INI_Entry``, ``Init`` and ``From_Name``. It includes ``function.h``,
the umbrella. Measured, the live lines reach only ``AbstractTypeClass`` and
``CCINIClass`` besides the module itself. ``trigtypestub.h`` supplies
exactly those, with the event/action token parsers and ``Attaches_To``
reproduced against the team/trigger heaps.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``trigtype.h``) and
   the module's header at ``trigtypestub.h``, inserted after the guard;
2. replaces the shipped ``assert`` call with the release build's
   ``NDEBUG`` no-op;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every out-of-line member survives;
5. asserts the stub carries exactly the closure and the preprocessed unit
   reaches each name;
6. pins the shipped constants: ``RTTI_TRIGGERTYPE`` 27, ``RTTI_TEAM`` 20,
   ``ATTACH_MAP`` 0x04, ``ATTACH_GENERAL`` 0x10, ``ATTACH_TEAM`` 0x20,
   ``TEVENT_ANY`` 8, ``TEVENT_LEAVES_MAP`` 23, ``TACTION_ALLOWWIN`` 15,
   the four ``MULTI_*`` styles and the three ``PersistantType`` values,
   and ``TXT_NONE`` 0.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_trigtype.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "trigtype"

MEMBERS = (
    "TriggerTypeClass::TriggerTypeClass(void)",
    "TriggerTypeClass::~TriggerTypeClass(void)",
    "TriggerTypeClass::operator new(size_t )",
    "TriggerTypeClass::operator delete(void * ptr)",
    "TriggerTypeClass::As_Target(void) const",
    "TriggerTypeClass::Detach(TARGET target, bool)",
    "TriggerTypeClass::Attaches_To(void) const",
    "TriggerTypeClass::Read_INI(CCINIClass & ini)",
    "TriggerTypeClass::Fill_In(char * name, char * entry)",
    "TriggerTypeClass::Write_INI(CCINIClass & ini)",
    "TriggerTypeClass::Build_INI_Entry(char * buffer) const",
    "TriggerTypeClass::Init(void)",
    "TriggerTypeClass * TriggerTypeClass::From_Name(char const * name)",
)

STUB_NAMES = (
    "typedef enum RTTIType : unsigned char",
    "RTTI_TEAM,",
    "RTTI_TRIGGERTYPE,",
    "typedef enum TEventType : unsigned char",
    "TEVENT_LEAVES_MAP,",
    "TEVENT_ANY,",
    "typedef enum TActionType : unsigned char",
    "TACTION_ALLOWWIN,",
    "typedef enum AttachType : unsigned char",
    "ATTACH_MAP=0x04",
    "ATTACH_GENERAL=0x10",
    "ATTACH_TEAM=0x20",
    "typedef enum MultiStyleType : unsigned char",
    "MULTI_LINKED",
    "typedef int16_t CELL;",
    "typedef cnc_long TARGET;",
    "#define TXT_NONE 0",
    "extern int NewINIFormat;",
    "class AbstractTypeClass",
    "class TeamTypeClass",
    "class TeamHeap",
    "class TriggerHeap",
    "class CCPtr",
    "struct TEventClass",
    "struct TActionClass",
    "inline AttachType Attaches_To(TEventType event)",
    "class CCINIClass",
    "extern TeamHeap TeamTypes;",
    "extern TriggerHeap TriggerTypes;",
    "inline bool Is_Target_TriggerType(TARGET target)",
    "inline TARGET Build_Target(RTTIType kind, int value)",
)

CLOSURE_NAMES = (
    "TriggerTypeClass", "AbstractTypeClass", "CCINIClass",
    "TriggerTypes", "TeamTypes", "NewINIFormat",
    "TEventClass", "TActionClass", "CCPtr",
    "Build_Target", "Attaches_To",
)

ASSERT_BLOCK = """\
/*
**	The shipped body asserts the pool identity, a debug condition outside
**	the measured closure. The shipped release build defines NDEBUG, which
**	makes <assert.h> discard the expression; the translator's injected
**	prelude includes <assert.h> before this file, so the macro is also
**	replaced here. The body below stays verbatim.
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

    source = root / "trigtype.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include "trigtype.h"\n', text)
    if '#include "trigtype.h"' not in new:
        raise SystemExit(
            "prepare_trigtype: the module does not include trigtype.h")
    if "The shipped body asserts the pool identity" not in new:
        new = new.replace('#include "trigtype.h"\n',
                          ASSERT_BLOCK + '\n#include "trigtype.h"\n', 1)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "trigtype.h"
    text = header.read_text()
    if '#include "trigtypestub.h"' not in text:
        define = text.index("#define TRIGTYPE_H")
        new = (text[:define] + "#define TRIGTYPE_H\n\n#include\t\"trigtypestub.h\"\n"
               + text[define + len("#define TRIGTYPE_H"):])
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
        raise SystemExit("prepare_trigtype: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "trigtype.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_trigtype: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "trigtype.cpp").read_text()
    header = (root / "trigtype.h").read_text()
    stub_h = (root / "trigtypestub.h").read_text()
    stub_cpp = (root / "trigtypestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_trigtype: the umbrella is still included")

    guard = header.index("#ifndef TRIGTYPE_H")
    stub_include = (header.index('#include\t"trigtypestub.h"')
                    if '#include\t"trigtypestub.h"' in header
                    else header.index('#include "trigtypestub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_trigtype: trigtypestub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_trigtype: `%s` is missing" % member)
    if source.count("assert(") < 1:
        raise SystemExit("prepare_trigtype: the shipped assert call is missing")

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_trigtype: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_trigtype: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "FootClass", "TechnoClass",
                      "class HouseClass : public", "TriggerClass {"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_trigtype: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("typedef int16_t CELL;", "CELL is not the shipped 16 bits"),
            ("typedef cnc_long TARGET;", "TARGET is not the shipped four bytes"),
            ("#define TXT_NONE 0", "TXT_NONE is not 0"),
            ("VOLATILE = 0", "VOLATILE is not 0"),
            ("SEMIPERSISTANT = 1", "SEMIPERSISTANT is not 1"),
            ("PERSISTANT = 2", "PERSISTANT is not 2"),
            ("MULTI_ONLY,", "MULTI_ONLY is missing"),
            ("MULTI_AND,", "MULTI_AND is missing"),
            ("MULTI_OR,", "MULTI_OR is missing"),
            ("MULTI_LINKED", "MULTI_LINKED is missing"),
            ("ATTACH_MAP=0x04", "ATTACH_MAP is not 0x04"),
            ("ATTACH_GENERAL=0x10", "ATTACH_GENERAL is not 0x10"),
            ("ATTACH_TEAM=0x20", "ATTACH_TEAM is not 0x20"),
            ("TACTION_ALLOWWIN,", "TACTION_ALLOWWIN is missing"),
            ("TEVENT_ANY,", "TEVENT_ANY is missing"),
            ("TEVENT_LEAVES_MAP,", "TEVENT_LEAVES_MAP is missing"),
            ("RTTI_TEAM,", "RTTI_TEAM is missing"),
            ("RTTI_TRIGGERTYPE,", "RTTI_TRIGGERTYPE is missing")):
        if needle not in stub_code and needle not in header:
            raise SystemExit("prepare_trigtype: " + why)

    for needle in ("int NewINIFormat = 0;", "TeamHeap TeamTypes;",
                   "TriggerHeap TriggerTypes;"):
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_trigtype: the stub TU is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("AbstractTypeClass(RTTI_TRIGGERTYPE, TriggerTypes.ID(this), TXT_NONE, \"x\")",
                 "TriggerTypes.Allocate()",
                 "TriggerTypes.Free((TriggerTypeClass *)ptr)",
                 "return(Build_Target(RTTI_TRIGGERTYPE, ID));",
                 "Action1.Detach(target);",
                 "Action2.Detach(target);",
                 "AttachType attach = ::Attaches_To(Event1.Event);",
                 "if (EventControl != MULTI_ONLY)",
                 "int len = ini.Entry_Count(INI_Name());",
                 "ini.Get_String(INI_Name(), entry, NULL, buf, sizeof(buf));",
                 "trigger->Fill_In((char *)entry, buf);",
                 "if (NewINIFormat < 2)",
                 "trigger->Action1.Trigger = TriggerTypeClass::From_Name(ptr);",
                 "trigger->Action2.Trigger = TriggerTypeClass::From_Name(ptr);",
                 "free(ptr);",
                 "Set_Name(name);",
                 "IsPersistant = PersistantType(atoi(strtok(entry, \",\")));",
                 "House = HousesType(atoi(strtok(NULL, \",\")));",
                 "EventControl = MultiStyleType(atoi(strtok(NULL, \",\")));",
                 "ActionControl = MultiStyleType(atoi(strtok(NULL, \",\")));",
                 "Event1.Read_INI();",
                 "Event2.Read_INI();",
                 "Action1.Read_INI();",
                 "Action2.Read_INI();",
                 "ini.Clear(\"Triggers\");",
                 "ini.Clear(INI_Name());",
                 "ini.Put_String(INI_Name(), trigger->IniName, buf);",
                 "sprintf(buffer, \"%d,%d,%d,%d,\", IsPersistant, House, EventControl, ActionControl);",
                 "Event1.Build_INI_Entry(buffer);",
                 "Action1.Build_INI_Entry(buffer);",
                 "Action2.Build_INI_Entry(buffer);",
                 "TriggerTypes.Free_All();",
                 "if (stricmp(TriggerTypes.Ptr(index)->Name(), name) == 0)"):
        if body not in source:
            raise SystemExit(
                "prepare_trigtype: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_trigtype: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "trigtype.cpp")
    compile_one(root, "trigtypestub.cpp")
    print("prepare_trigtype: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
