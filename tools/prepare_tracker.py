#!/usr/bin/env python3
"""Normalise the ``tracker`` extraction for cpp2rust.

``REDALERT/TRACKER.CPP`` includes ``function.h``, the umbrella over the whole
object model. Measured: the unit is **one** own live function,
``Detach_This_From_All``, and the umbrella's only contribution is the ten object
collections, ``Map``, ``Logic``, ``ChronalVortex``, the two trigger collections,
``As_TriggerType`` and ``Target_Legal``. ``trackerstub.h`` spells that closure.

This script:

1. routes ``tracker.cpp``'s ``function.h`` include at ``tracker.h``;
2. compiles both TUs (the module and the stub model) to 0 errors;
3. preprocesses the module and asserts every closure name is still reached,
   with the shipped spellings (``ChronalVortex.Detach(target)`` one-arg,
   ``Build_Target`` and the two RTTI constants, the trigger delete loop).

Usage: prepare_tracker.py [cpp/extracted/tracker]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "tracker"

CLOSURE = (
    "Detach_This_From_All", "Target_Legal", "As_TriggerType",
    "Houses", "Teams", "TeamTypes", "Units", "Vessels", "Aircraft",
    "Buildings", "Bullets", "Infantry", "Anims",
    "Map", "Logic", "ChronalVortex", "Triggers", "TriggerTypes",
    "TriggerClass", "TriggerTypeClass",
)

STUB_NAMES = (
    "typedef cnc_long TARGET;",
    "class TrackerCollection",
    "class TrackerMapClass",
    "class TrackerVortexClass",
    "class TriggerClass",
    "class TriggerTypeClass",
    "class TriggerCollection",
    "class TriggerTypeCollection",
    "void Detach(TARGET target, bool all);",
    "void Detach(TARGET target);",
    "TARGET As_Target(void) const;",
    "extern TrackerCollection Houses;",
    "extern TriggerCollection Triggers;",
    "TriggerTypeClass * As_TriggerType(TARGET target);",
    "bool Target_Legal(TARGET target);",
    "TRACKER_TARGET_MANTISSA 24",
)

STUB_DEFINES = (
    "int TrackerCollection::Count(void)",
    "TrackerObject * TrackerCollection::Ptr(int index)",
    "void TrackerObject::Detach(TARGET target, bool all)",
    "void TrackerMapClass::Detach(TARGET target, bool all)",
    "void TrackerVortexClass::Detach(TARGET target)",
    "TARGET TriggerClass::As_Target(void) const",
    "TARGET TriggerTypeClass::As_Target(void) const",
    "TriggerTypeClass * As_TriggerType(TARGET target)",
    "bool Target_Legal(TARGET target)",
    "void Tracker_Setup(int scenario)",
)

RTTI = (
    ("TRACKER_RTTI_TRIGGER = 26", "RTTI_TRIGGER is not the shipped 26"),
    ("TRACKER_RTTI_TRIGGERTYPE = 27", "RTTI_TRIGGERTYPE is not the shipped 27"),
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella; return whether anything changed."""
    source = root / "tracker.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"', '#include "tracker.h"', text)
    if re.search(r'#include\s+"tracker\.h"', new) is None:
        raise SystemExit("prepare_tracker: the module no longer includes tracker.h")
    if new != text:
        source.write_text(new)
        return True
    return False


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_tracker: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "tracker.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_tracker: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "tracker.cpp").read_text()
    header = (root / "tracker.h").read_text()
    stub_h = (root / "trackerstub.h").read_text()
    stub_cpp = (root / "trackerstub.cpp").read_text()

    if "function.h" in strip_comments(source) or "function.h" in strip_comments(header):
        raise SystemExit("prepare_tracker: the umbrella is still included")
    if '#include "trackerstub.h"' not in header:
        raise SystemExit("prepare_tracker: tracker.h does not include trackerstub.h")

    for member in (
            "Detach_This_From_All(TARGET target, bool all = true);",):
        if member not in header:
            raise SystemExit("prepare_tracker: `%s` is missing" % member)
    for member in (
            "ChronalVortex.Detach(target);",
            "if (As_TriggerType(target) != NULL)",
            "tp->Class->As_Target() == target",
            "Detach_This_From_All(tp->As_Target());",
            "delete tp;",
            "index--;"):
        if member not in source:
            raise SystemExit("prepare_tracker: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_tracker: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_tracker: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit("prepare_tracker: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "ObjectClass", "TechnoClass", "AbstractClass"):
        if forbidden in stub_code:
            raise SystemExit("prepare_tracker: the stub carries the foreign `%s`" % forbidden)

    for needle, why in RTTI:
        if needle not in stub_h:
            raise SystemExit("prepare_tracker: " + why)
    if "typedef cnc_long TARGET;" not in stub_h:
        raise SystemExit("prepare_tracker: TARGET is not DEFINES.H's cnc_long")
    if "ChronalVortex.Detach(target, all)" in source:
        raise SystemExit("prepare_tracker: the one-argument vortex call changed arity")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_tracker: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "tracker.cpp")
    compile_one(root, "trackerstub.cpp")
    assert_closure(root)

    print("prepare_tracker: umbrella routed at trackerstub.h; 0 errors, "
          "2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
