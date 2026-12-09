#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `target_td` needs.

`TIBERIANDAWN/TARGET.CPP` resolves a target value into the runtime object it
names: the twelve `As_*` conversions, `Target_Legal`, `As_Cell`, `As_Coord`
and `As_Movement_Coord`. It includes the whole object model through
`function.h`; measured, the live lines reach only the target encoding
(`TARGET.H:44-80`), the ten object pools (`EXTERNS.H:141-154`), the
`IsActive` flag, the `Is_Techno` predicate, the two virtual coordinate
queries, `IsBadReadPtr`, `Coord_Cell` and `Cell_Coord`.

This pass asserts the shipped shape **before** it rewrites anything:

1. **The target encoding.** `KindType` 0..12 in the shipped order
   (`KIND_NONE` through `KIND_TEAMTYPE`), `TARGET_MANTISSA` 12, and
   `TARGET` the shipped two-byte `unsigned short`.
2. **The conversions.** Every `As_*` body still answers its kind test and
   pool lookup; `As_Object` carries the seven object-kind arms; `As_Techno`
   keeps the `Is_Techno` gate; `Target_Legal` keeps the `TARGET_NONE` and
   `IsActive` tests.
3. **The recorders.** `ObjectClass::Is_Techno`, `Target_Coord` and
   `Docking_Coord` still carry their fixture value and call counter.

Then it:

  * flattens the `ObjectClass` prefix into each derived runtime struct --
    cpp2rust emits the derived types empty, but the shipped layout has the
    base at offset zero and the pointer casts depend on it;
  * restores the explicit base upcasts in `As_Object`;
  * defines the ten pools the shipped `EXTERNS.H` supplied;
  * leaves no `libc`/shim route and asserts the braces balance.

Usage: patch_target_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `TARGET.H:44-58`, the shipped kind numbering.
KIND_VALUES = (
    ("KIND_NONE", 0),
    ("KIND_CELL", 1),
    ("KIND_UNIT", 2),
    ("KIND_INFANTRY", 3),
    ("KIND_BUILDING", 4),
    ("KIND_TERRAIN", 5),
    ("KIND_AIRCRAFT", 6),
    ("KIND_TEMPLATE", 7),
    ("KIND_BULLET", 8),
    ("KIND_ANIMATION", 9),
    ("KIND_TRIGGER", 10),
    ("KIND_TEAM", 11),
    ("KIND_TEAMTYPE", 12),
)

DERIVED = (
    "TechnoClass", "InfantryClass", "UnitClass", "BuildingClass",
    "AircraftClass", "BulletClass", "AnimClass", "TerrainClass",
)

POOLS = (
    ("Units", "UnitClass"),
    ("Terrains", "TerrainClass"),
    ("Infantry", "InfantryClass"),
    ("Bullets", "BulletClass"),
    ("Buildings", "BuildingClass"),
    ("Anims", "AnimClass"),
    ("Aircraft", "AircraftClass"),
    ("Triggers", "TriggerClass"),
    ("TeamTypes", "TeamTypeClass"),
    ("Teams", "TeamClass"),
)

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `TARGET.CPP` resolves targets through the ten object pools (`EXTERNS.H`).
// They are defined here so the shipped bodies keep their spelling; `lib.rs`
// drives them through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/target_td/targetstub.cpp`.
// ---------------------------------------------------------------------------

"""

MARKER = "// The object-model state the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit(
            "patch_target_td_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_constants(text: str) -> None:
    for name, value in KIND_VALUES:
        pattern = r"pub const KindType_%s: KindType = %d;" % (
            re.escape(name), value)
        if not re.search(pattern, text):
            found = re.search(
                r"pub const KindType_%s: KindType = ([^;]+);" % re.escape(name),
                text)
            seen = found.group(1) if found else "absent"
            raise SystemExit(
                "patch_target_td_output: %s is %s, the shipped value is %d"
                % (name, seen, value))

    # `TARGET_MANTISSA` is 12 (`TARGET.H:48`): the kind lives in the top
    # nibble of the two-byte target.
    for needle, why in (
            ("((a as u32) >> (12))", "Target_Kind does not shift by 12"),
            ("((a as u32) & ((!((!0) << (12))) as u32))",
             "Target_Value does not mask 12 bits"),
            ("((((kind as u32) << (12)) | (value as u32)) as u16)",
             "Build_Target does not pack the shipped word")):
        if needle not in text:
            raise SystemExit("patch_target_td_output: " + why)

    # The twelve conversions and the coordinate helpers survive.
    for name in ("As_Trigger", "As_Team", "As_TeamType", "As_Animation",
                 "As_Bullet", "As_Aircraft", "As_Techno", "As_Object",
                 "As_Unit", "As_Infantry", "As_Building", "Target_Legal",
                 "As_Cell", "As_Coord", "As_Movement_Coord", "IsBadReadPtr",
                 "Coord_Cell", "Cell_Coord"):
        if not re.search(r"pub unsafe fn %s_\d+\(" % re.escape(name), text):
            raise SystemExit(
                "patch_target_td_output: `%s` is missing" % name)

    for kind in ("KIND_INFANTRY", "KIND_UNIT", "KIND_BUILDING",
                 "KIND_AIRCRAFT", "KIND_TERRAIN", "KIND_BULLET",
                 "KIND_ANIMATION"):
        if ("KindType_%s as i32" % kind) not in text:
            raise SystemExit(
                "patch_target_td_output: the %s arm is missing" % kind)

    # The recorders keep the shipped surface: fixture value plus call count.
    for needle, why in (
            ("pub unsafe fn Is_Techno(this: *const Self) -> bool",
             "the Is_Techno recorder is missing"),
            ("IsTechnoCalls", "the Is_Techno counter is missing"),
            ("pub unsafe fn Target_Coord(this: *const Self) -> u32",
             "the Target_Coord recorder is missing"),
            ("TargetCoordCalls", "the Target_Coord counter is missing"),
            ("pub unsafe fn Docking_Coord(this: *const Self) -> u32",
             "the Docking_Coord recorder is missing"),
            ("DockingCoordCalls", "the Docking_Coord counter is missing")):
        if needle not in text:
            raise SystemExit("patch_target_td_output: " + why)

    # `As_Techno` keeps the `Is_Techno` gate and the base cast.
    techno = text[text.index("pub unsafe fn As_Techno_"):
                  text.index("pub unsafe fn As_Object_")]
    if "ObjectClass::Is_Techno" not in techno:
        raise SystemExit(
            "patch_target_td_output: As_Techno lost the Is_Techno gate")
    if "(obj as *mut TechnoClass)" not in techno:
        raise SystemExit(
            "patch_target_td_output: As_Techno lost the Techno cast")

    # `Target_Legal`'s two shipped tests.
    legal = text[text.index("pub unsafe fn Target_Legal_"):
                 text.index("pub unsafe fn As_Cell_")]
    for needle, why in (("(0_u16) as i32", "the TARGET_NONE test is missing"),
                        ("IsActive", "the IsActive test is missing")):
        if needle not in legal:
            raise SystemExit("patch_target_td_output: " + why)


def flatten_derived(text: str) -> str:
    body = struct_body(text, "ObjectClass")
    fields = body[body.index("{") + 1:].rstrip()
    for name in DERIVED:
        old = "pub struct %s {}" % name
        if text.count(old) != 1:
            raise SystemExit(
                "patch_target_td_output: the raw %s struct is missing or "
                "duplicated" % name)
        text = text.replace(
            old, "pub struct %s {%s\n}" % (name, fields), 1)
    return text


def fix_upcasts(text: str) -> str:
    start = text.index("pub unsafe fn As_Object_")
    end = text.index("\npub unsafe fn ", start + 10)
    body = text[start:end]
    pattern = re.compile(r"object = \(unsafe \{\n(.*?)\n                \}\);",
                         re.S)
    new, count = pattern.subn(
        lambda m: "object = ((unsafe {\n%s\n                }) as *mut ObjectClass);"
        % m.group(1), body)
    if count != 7:
        raise SystemExit(
            "patch_target_td_output: As_Object has %d kind arms, the shipped "
            "switch has 7" % count)
    return text[:start] + new + text[end:]


def append_raft(text: str) -> str:
    if MARKER in text:
        raise SystemExit(
            "patch_target_td_output: the raft block is already present")
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_target_td_output: the cpp2rust globals hook is missing")
    raft = RAFT_HEADER
    for index, (global_name, class_name) in enumerate(POOLS):
        raft += (
            "/// `EXTERNS.H:141-154`'s `%s` pool.\n"
            "pub static mut %s_%d: std::cell::LazyCell<TFixedIHeapClass_%s_> =\n"
            "    std::cell::LazyCell::new(|| TFixedIHeapClass_%s_::default());\n"
            % (global_name, global_name, index, class_name, class_name))
    i = text.index(marker)
    return text[:i] + raft + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_target_td_output: a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::", text):
        raise SystemExit(
            "patch_target_td_output: a dropped runtime trait is still called")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_target_td_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_target_td_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_target_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_constants(text)
    text = flatten_derived(text)
    text = fix_upcasts(text)
    text = append_raft(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_target_td_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
