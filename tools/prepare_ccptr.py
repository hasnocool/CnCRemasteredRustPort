#!/usr/bin/env python3
"""Prepare the `ccptr` extraction for cpp2rust.

`REDALERT/CCPTR.CPP` is the game's save/load-safe smart pointer: a template
class, its static heap pointer, thirty-one explicit instantiations over the
game object model, and two out-of-line member bodies. `function.h` is only the
umbrella that supplies the object model; measured, the unit actually reaches:

  * `FixedIHeapClass::Length()` and `operator[]` (the ID-to-pointer lookup);
  * the object's `ID` field (read by the constructor);
  * the object's `Name()` method (called by `operator >` and compared with
    `stricmp`);
  * `NoInitClass`.

`ccptrstub.h` carries exactly that closure, flattening each of the thirty-one
game classes to `ID`, a name buffer and `Name()`; `ccptrstub.cpp` supplies the
heap's out-of-line members for the C++ harness. The shipped template itself is
kept, because that is what the harness compiles and compares.

The one translation consequence of the template: `cpp2rust` has no template
support -- measured, translating the shipped file exits with
`ERROR: empty output file`. `ccptr_translate.cpp` is therefore the same class
over one concrete object shape (`CCPtrObject`) and the two shipped bodies
verbatim; `ccptr.cpp` remains the shipped file for the harness.

Idempotent: every rewrite is guarded, and the script asserts the post state --
the umbrella gone from every source, the stub's closure exact, all members and
all thirty-one instantiations present, and all three translation units
compiling with the exact flags `compile_commands.json` uses.

Usage: prepare_ccptr.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ccptr"

# The shipped unit's shape.
MEMBERS = (
    "FixedIHeapClass* CCPtr<T>::Heap",
    "CCPtr<T>::CCPtr(T * ptr)",
    "CCPtr<T>::operator >",
)

# The thirty-one explicit instantiations, in the shipped order.
INSTANTIATIONS = (
    "AircraftClass", "AircraftTypeClass", "AnimClass", "AnimTypeClass",
    "BuildingClass", "BuildingTypeClass", "BulletClass", "BulletTypeClass",
    "FactoryClass", "HouseClass", "HouseTypeClass", "InfantryClass",
    "InfantryTypeClass", "OverlayClass", "OverlayTypeClass", "SmudgeClass",
    "SmudgeTypeClass", "TeamClass", "TeamTypeClass", "TemplateClass",
    "TemplateTypeClass", "TerrainClass", "TerrainTypeClass", "TriggerClass",
    "TriggerTypeClass", "UnitClass", "UnitTypeClass", "VesselClass",
    "VesselTypeClass", "WarheadTypeClass", "WeaponTypeClass",
)

# The closure the measurement named, and the members of it the source reaches.
CLOSURE_CLASSES = ("FixedIHeapClass", "NoInitClass") + INSTANTIATIONS
CLOSURE_MEMBERS = (
    "int Length(void) const",
    "void * operator [] (int index) const",
    "int ID;",
    "char const * Name(void) const",
    "#define stricmp cnc_strcasecmp",
)

# The translation source carries the two shipped bodies, word for word.
TRANSLATED_BODIES = (
    "CCPtr::CCPtr(CCPtrObject * ptr) : ID(-1)",
    "ID = ptr->ID;",
    "bool CCPtr::operator > (CCPtr const & rvalue) const",
    "return (stricmp((*this)->Name(), rvalue->Name()) > 0);",
)

SOURCES = ("ccptr.cpp", "ccptrstub.cpp", "ccptr_translate.cpp")
COMPILE_FLAGS = (
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-I.", "-c",
)
# The four headers the translation must not reach: the umbrella and the three
# DOS/Watcom spellings it used to pick up with it.
FORBIDDEN_INCLUDES = ("function.h", "FUNCTION.H", "conio.h", "dos.h")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_unit(directory: Path, name: str) -> None:
    argv = list(COMPILE_FLAGS) + [name, "-o", "/tmp/cnc_ccptr_prepare.o"]
    result = subprocess.run(argv, cwd=directory, capture_output=True, text=True)
    if result.returncode != 0:
        sys.stderr.write(result.stderr)
        raise SystemExit(
            "prepare_ccptr: %s does not compile with the harness flags" % name)


def check_cpp(text: str) -> None:
    source = strip_comments(text)
    if '#include\t"function.h"' in source or '#include "function.h"' in source:
        raise SystemExit("prepare_ccptr: ccptr.cpp still includes function.h")
    if '#include\t"ccptr.h"' not in source and '#include "ccptr.h"' not in source:
        raise SystemExit("prepare_ccptr: ccptr.cpp does not include ccptr.h")
    for marker in MEMBERS:
        if marker not in source:
            raise SystemExit("prepare_ccptr: %r is missing" % marker)
    found = re.findall(r"^template class CCPtr<([A-Za-z0-9_]+)>;", text, re.M)
    if tuple(found) != INSTANTIATIONS:
        raise SystemExit(
            "prepare_ccptr: the explicit instantiations changed (%d found, %d "
            "expected)" % (len(found), len(INSTANTIATIONS)))
    if "__asm" in source or "#pragma aux" in source:
        raise SystemExit("prepare_ccptr: an `__asm` or `#pragma aux` survived")
    # Clang does not defer the class-level instantiation to the end of the
    # translation unit the way Watcom/MSVC do, so the constructor is
    # instantiated at member level after its definition.
    constructor = "template CCPtr<UnitClass>::CCPtr(UnitClass *);"
    if constructor not in source:
        raise SystemExit(
            "prepare_ccptr: the constructor's member instantiation is missing")
    if source.index(constructor) < source.rindex("CCPtr<T>::CCPtr(T * ptr)"):
        raise SystemExit(
            "prepare_ccptr: the member instantiation precedes the definition")


def check_header(text: str) -> None:
    source = strip_comments(text)
    if '#include "ccptrstub.h"' not in source:
        raise SystemExit("prepare_ccptr: ccptr.h does not route at ccptrstub.h")
    if source.index('#include "ccptrstub.h"') > source.index("#define CCPTR_H"):
        raise SystemExit(
            "prepare_ccptr: the stub include is not inside the include guard")
    if "template<class T>" not in source or "class CCPtr" not in source:
        raise SystemExit("prepare_ccptr: the shipped template is missing")
    if "operator > (CCPtr<T> const & rvalue) const;" not in source:
        raise SystemExit("prepare_ccptr: operator > is missing its declaration")


def check_stub(text: str) -> None:
    source = strip_comments(text)
    for marker in CLOSURE_MEMBERS:
        if marker not in source:
            raise SystemExit("prepare_ccptr: the stub lost %r" % marker)
    if source.count("CCPTR_STUB_OBJECT(") != len(INSTANTIATIONS) + 1:
        raise SystemExit(
            "prepare_ccptr: the stub's object macro is not the closure's "
            "shape")
    measured = set(re.findall(r"\b[A-Z][A-Za-z0-9_]*Class\b", source))
    if measured != set(CLOSURE_CLASSES):
        extra = sorted(measured - set(CLOSURE_CLASSES))
        missing = sorted(set(CLOSURE_CLASSES) - measured)
        raise SystemExit(
            "prepare_ccptr: the stub's closure is not exact (extra %r, "
            "missing %r)" % (extra, missing))
    for name in INSTANTIATIONS:
        if not re.search(r"CCPTR_STUB_OBJECT\(%s\);" % name, source):
            raise SystemExit(
                "prepare_ccptr: the stub does not flatten %s" % name)


def check_translation(text: str) -> None:
    source = strip_comments(text)
    for marker in TRANSLATED_BODIES:
        if marker not in source:
            raise SystemExit(
                "prepare_ccptr: the translation lost the shipped body %r"
                % marker)
    if "template" in source:
        raise SystemExit(
            "prepare_ccptr: the translation unit still carries a template")
    if "CCPTR_TRANSLATION_UNIT" not in text:
        raise SystemExit(
            "prepare_ccptr: the translation unit does not select the lean stub")
    if "struct CCPtrObject" not in source:
        raise SystemExit("prepare_ccptr: CCPtrObject is missing")


def main() -> int:
    directory = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    cpp = directory / "ccptr.cpp"
    header = directory / "ccptr.h"
    stub = directory / "ccptrstub.h"
    translate = directory / "ccptr_translate.cpp"
    for path in (cpp, header, stub, translate, directory / "ccptrstub.cpp"):
        if not path.is_file():
            raise SystemExit("prepare_ccptr: %s is missing" % path)

    texts = {p.name: p.read_text() for p in
             [cpp, header, stub, translate, directory / "ccptrstub.cpp"]}
    for name, text in texts.items():
        source = strip_comments(text)
        for bad in FORBIDDEN_INCLUDES:
            if ('#include "%s"' % bad) in source or \
               ('#include\t"%s"' % bad) in source:
                raise SystemExit(
                    "prepare_ccptr: %s still includes %s" % (name, bad))

    check_cpp(texts["ccptr.cpp"])
    check_header(texts["ccptr.h"])
    check_stub(texts["ccptrstub.h"])
    check_translation(texts["ccptr_translate.cpp"])

    for name in SOURCES:
        compile_unit(directory, name)

    print("prepare_ccptr: function.h routed at the closure stub; the stub "
          "carries %d heap classes and the heap accessors; all three "
          "translation units compile (%d sources)"
          % (len(INSTANTIATIONS), len(SOURCES)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
