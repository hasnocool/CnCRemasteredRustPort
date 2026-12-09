#!/usr/bin/env python3
"""Apply the closure-specific fixes the ``tracker`` translation needs.

``REDALERT/TRACKER.CPP`` translates to one function,
``Detach_This_From_All_16``. Three things are not in the translation unit:

1. **The globals.** The unit reaches the ten object collections, ``Map``,
   ``Logic``, ``ChronalVortex``, ``Triggers`` and ``TriggerTypes`` as ``extern``
   declarations. cpp2rust leaves each reference as
   ``LazyCell::force_mut(&mut *&raw mut Houses_1)`` with no cell defined; the
   crate's model owns those objects, so each reference is rebound to its
   ``crate::*_mut()`` accessor.
2. **The closure functions.** ``Target_Legal`` and ``As_TriggerType`` are
   declared only; they are supplied by the crate's model. The generated names
   are wired to it at the end of the file.
3. **`delete tp`.** cpp2rust spells it as
   ``drop(Box::from_raw(__p))``, which would free the model's embedded trigger.
   The shipped ``TriggerClass`` destructor (``TRIGGER.CPP:152-177``) sets
   ``ID = -1``; the model does the same in ``crate::destroy_trigger`` and keeps
   the storage. The ``Box::from_raw`` is replaced by that call.

The shipped constants asserted here are ``TRACKER_RTTI_TRIGGER`` 26 and
``TRACKER_RTTI_TRIGGERTYPE`` 27 (the enumerators are zero-based through
``DEFINES.H:421-451``), and the ``Build_Target`` shift is 24
(``DEFINES.H:589``).

Usage: patch_tracker_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GLOBALS = {
    "Houses": "houses",
    "Teams": "teams",
    "TeamTypes": "team_types",
    "Units": "units",
    "Vessels": "vessels",
    "Aircraft": "aircraft",
    "Buildings": "buildings",
    "Bullets": "bullets",
    "Infantry": "infantry",
    "Anims": "anims",
    "Map": "map",
    "Logic": "logic",
    "ChronalVortex": "chronal_vortex",
    "Triggers": "triggers",
    "TriggerTypes": "trigger_types",
}

GLOBAL_RE = re.compile(
    r"\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut\s+"
    r"([A-Za-z_][A-Za-z0-9_]*)_\d+\s*,?\s*\)")

DELETE_OLD = "::std::mem::drop(Box::from_raw(__p))"
DELETE_NEW = "crate::destroy_trigger(__p);"

APPENDIX = """
// The two closure functions the module calls but does not define. The model in
// `lib.rs` owns `Target_Legal`'s predicate and `As_TriggerType`'s RTTI test.
pub unsafe fn Target_Legal_17(target: i64) -> bool {
    crate::target_legal(target)
}

pub unsafe fn As_TriggerType_18(target: i64) -> *mut TriggerTypeClass {
    crate::as_trigger_type(target)
}
"""


def rewrite_globals(text: str) -> str:
    seen = {}

    def repl(match: re.Match) -> str:
        base = match.group(1)
        fn = GLOBALS.get(base)
        if fn is None:
            raise SystemExit(
                "patch_tracker_output: the global `%s` has no model accessor" % base)
        seen[base] = seen.get(base, 0) + 1
        return "*crate::%s()" % fn

    text = GLOBAL_RE.sub(repl, text)
    missing = [base for base in GLOBALS if base not in seen]
    if missing:
        raise SystemExit(
            "patch_tracker_output: the unit no longer reaches %s" % ", ".join(missing))
    return text


def assert_shape(text: str) -> None:
    if "pub unsafe fn Detach_This_From_All_16(" not in text:
        raise SystemExit("patch_tracker_output: Detach_This_From_All is missing")
    if "pub const TrackerRTTIType_TRACKER_RTTI_TRIGGER: TrackerRTTIType = 26;" not in text:
        raise SystemExit(
            "patch_tracker_output: RTTI_TRIGGER is not the shipped 26")
    if "pub const TrackerRTTIType_TRACKER_RTTI_TRIGGERTYPE: TrackerRTTIType = 27;" not in text:
        raise SystemExit(
            "patch_tracker_output: RTTI_TRIGGERTYPE is not the shipped 27")
    if text.count("<< (24)") < 1:
        raise SystemExit(
            "patch_tracker_output: Build_Target no longer shifts by TARGET_MANTISSA 24")
    if text.count("TrackerVortexClass::Detach(") != 1:
        raise SystemExit(
            "patch_tracker_output: the one-argument vortex Detach is missing or duplicated")
    if text.count("TrackerMapClass::Detach(") != 2:
        raise SystemExit(
            "patch_tracker_output: the two-argument Map/Logic Detach pair is missing")
    if text.count("Detach_This_From_All_16(") != 2:
        raise SystemExit(
            "patch_tracker_output: the recursive call and the definition are not exactly two")
    if text.count(DELETE_OLD) != 1:
        raise SystemExit(
            "patch_tracker_output: the trigger `delete` shape changed")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = rewrite_globals(text)
    if "LazyCell::force_mut" in text:
        raise SystemExit(
            "patch_tracker_output: an unmodelled global accessor survived")

    text = text.replace(DELETE_OLD, DELETE_NEW)
    if "Box::from_raw" in text:
        raise SystemExit(
            "patch_tracker_output: the embedded trigger is still freed")

    if "wrapping_sub(1_u32)" not in text:
        raise SystemExit(
            "patch_tracker_output: Build_Target no longer masks the 24-bit mantissa")

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if marker not in text:
        raise SystemExit("patch_tracker_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + APPENDIX)

    for needle, why in (
            ("crate::target_legal(target)", "the Target_Legal binding is missing"),
            ("crate::as_trigger_type(target)", "the As_TriggerType binding is missing"),
            ("crate::destroy_trigger(__p);", "the destructor-only delete is missing")):
        if needle not in text:
            raise SystemExit("patch_tracker_output: " + why)

    if text.count("{") - text.count("}") != 0:
        raise SystemExit("patch_tracker_output: braces unbalanced by %d"
                         % (text.count("{") - text.count("}")))

    dest.write_text(text)
    print("patch_tracker_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
