#!/usr/bin/env python3
"""Apply the closure-specific fixes the `CarryoverClass` translation needs.

`REDALERT/CARRY.CPP` is 64 own live lines: the `CarryoverClass` constructor and
`Create`. It derives from `LinkClass` and reads the object model through
`function.h`. cpp2rust cannot spell concrete inheritance, so the raw
translation emits `CarryoverClass` without the base's two pointers, each
constructed object without the `TechnoClass` prefix its own cast reads, and a
`ScenarioInit` that no translation unit defines.

This pass asserts the shipped shape before it rewrites anything, then:

1. **Flattens `LinkClass` into `CarryoverClass`.** The base's `Next`/`Prev`
   become the first fields, and the constructor initialises them the way the
   shipped `LinkClass` default constructor does. `Construct_2` is the
   `NoInitClass` constructor, whose shipped base deliberately leaves the two
   pointers alone; a Rust struct cannot be left uninitialised, so it zeroes
   them and the harness does not compare those two bytes for that constructor.
2. **Flattens `TechnoClass` into the four constructed objects.** `Create` casts
   the base pointer to `UnitClass *`/`InfantryClass *`/`BuildingClass *`/
   `VesselClass *` and reads `Class->Type`; the cast is only sound when the
   whole base is the derived object's prefix. The base's six fields are put
   first, and each constructor runs the base initialiser it dropped.
3. **Restores the upcast.** `new UnitClass(...)` is stored into a
   `TechnoClass *`; the translation assigns the derived pointer directly.
4. **Defines the two globals the object model owned.** `ScenarioInit` is
   `EXTERNS.H:315`'s `int`; `As_Reference` is the four type-table lookups the
   translation calls but cpp2rust did not see defined. Both are given Rust
   definitions whose behaviour is the shipped one.
5. **Records what `Create` did.** `Unlimbo` notes the object it was called on
   and `ScenarioInit`'s value at that moment, so the differential harness can
   compare the created kind, type, house, strength, coordinate and the
   infantry-only flag clear/restore against the C++ side.

Usage: patch_carry_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped `CarryoverClass` members and their widths. `RTTI` is a 1-byte
# `unsigned char` enum, `Type` a union of four 1-byte `char` type numbers,
# `Cell` a `signed short`, `Strength` an `int` -- and `House` a 1-byte `char`
# enum.
FIELDS = (
    ("RTTI", "RTTIType"),
    ("Type", "anon_3"),
    ("Cell", "i16"),
    ("Strength", "i32"),
    ("House", "HousesType"),
)

# The four object kinds and the RTTI each constructor stamps.
KINDS = (
    ("Unit", "UnitTypeClass", "RTTI_UNIT", 28),
    ("Infantry", "InfantryTypeClass", "RTTI_INFANTRY", 13),
    ("Building", "BuildingTypeClass", "RTTI_BUILDING", 5),
    ("Vessel", "VesselTypeClass", "RTTI_VESSEL", 30),
)

# `TechnoClass`'s fields, in the shipped declaration order.
BASE_FIELDS = (
    ("RTTI", "RTTIType"),
    ("House", "HousesType"),
    ("Strength", "i32"),
    ("Coord", "u32"),
    ("UnlimboCalls", "i32"),
    ("LastUnlimbo", "u32"),
)

GLOBALS = '''
// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
// ---------------------------------------------------------------------------

/// `EXTERNS.H:315`'s `ScenarioInit`.
///
/// The scenario loader sets it while it is placing objects. `Create` saves it,
/// clears it for an infantry `Unlimbo`, and restores it -- measured, the
/// infantry is the only kind that touches it.
pub static mut ScenarioInit: i32 = 0;

/// The object `Create` constructed most recently, or null when the carried
/// type has no constructor (every RTTI other than the four).
pub static mut CNC_CARRY_LAST_TECHNO: *mut TechnoClass = std::ptr::null_mut();

/// `ScenarioInit`'s value at the moment `Unlimbo` ran. For an infantry kind it
/// is zero; for every other kind it is whatever the caller set.
pub static mut CNC_CARRY_UNLIMBO_SCENARIO: i32 = 0;

/// The four `As_Reference` lookups, whose bodies live outside the translated
/// unit. Each answers a leaked one-field table entry, which is the value the
/// shipped lookup returns for that type number; `Create` computes the pointer
/// but never reads through it.
impl UnitTypeClass {
    pub unsafe fn As_Reference(type_: c_char) -> *const UnitTypeClass {
        Box::leak(Box::new(UnitTypeClass { Type: type_ }))
    }
}

impl InfantryTypeClass {
    pub unsafe fn As_Reference(type_: c_char) -> *const InfantryTypeClass {
        Box::leak(Box::new(InfantryTypeClass { Type: type_ }))
    }
}

impl BuildingTypeClass {
    pub unsafe fn As_Reference(type_: c_char) -> *const BuildingTypeClass {
        Box::leak(Box::new(BuildingTypeClass { Type: type_ }))
    }
}

impl VesselTypeClass {
    pub unsafe fn As_Reference(type_: c_char) -> *const VesselTypeClass {
        Box::leak(Box::new(VesselTypeClass { Type: type_ }))
    }
}
'''

BASE_INIT = "        TechnoClass::construct((&raw mut (*this)) as *mut TechnoClass, %s, house);\n"

SCENARIO_READ = re.compile(
    r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut ScenarioInit_\d+\)\)")


def struct_body(text: str, name: str) -> str:
    for keyword in ("struct", "union"):
        marker = "pub %s %s {" % (keyword, name)
        if marker in text:
            i = text.index(marker)
            j = text.index("\n}\n", i)
            return text[i:j]
    raise SystemExit("patch_carry_output: the %s type is missing" % name)


def impl_body(text: str, name: str) -> str:
    marker = "impl %s {" % name
    if marker not in text:
        raise SystemExit("patch_carry_output: the %s impl is missing" % name)
    i = text.index(marker) + len(marker) - 1
    depth = 0
    for k in range(i, len(text)):
        if text[k] == "{":
            depth += 1
        elif text[k] == "}":
            depth -= 1
            if depth == 0:
                return text[i:k]
    raise SystemExit("patch_carry_output: the %s impl is unterminated" % name)


def assert_shape(text: str) -> None:
    """The shipped members, widths, constructors and switch, before rewrite."""
    body = struct_body(text, "CarryoverClass")
    seen = re.findall(r"\n\s*pub (\w+): ([^,]+),", body)
    if seen != list(FIELDS):
        raise SystemExit(
            "patch_carry_output: CarryoverClass fields are %r, the shipped ones "
            "are %r" % (seen, list(FIELDS)))

    union = struct_body(text, "anon_3")
    members = re.findall(r"\n\s*pub (\w+): ([^,]+),", union)
    if members != [("Building", "c_char"), ("Unit", "c_char"),
                   ("Infantry", "c_char"), ("Vessel", "c_char")]:
        raise SystemExit(
            "patch_carry_output: the Type union is %r, the shipped one is four "
            "char members" % (members,))

    link = struct_body(text, "LinkClass")
    for field, width in (("Next", "*mut LinkClass"), ("Prev", "*mut LinkClass")):
        if not re.search(r"\n\s*pub %s: %s," % (field, re.escape(width)), link):
            raise SystemExit(
                "patch_carry_output: LinkClass::%s is not the shipped pointer"
                % field)

    carry = impl_body(text, "CarryoverClass")
    for fn in ("construct_1", "construct_2", "Create"):
        count = len(re.findall(r"pub unsafe fn %s\(" % fn, carry))
        if count != 1:
            raise SystemExit(
                "patch_carry_output: CarryoverClass::%s appears %d times, the "
                "shipped header has one" % (fn, count))
    if not re.search(r"pub unsafe fn construct_1\(this: \*mut Self, "
                     r"mut techno: \*mut TechnoClass\)", carry):
        raise SystemExit(
            "patch_carry_output: the constructor signature changed")
    if not re.search(r"pub unsafe fn Create\(this: \*const Self\) -> bool", carry):
        raise SystemExit("patch_carry_output: Create's signature changed")

    # The shipped switch labels, read off `CARRY.CPP`.
    for _, _, constant, value in KINDS:
        if not re.search(r"pub const RTTIType_%s: RTTIType = %d;" % (constant, value),
                         text):
            raise SystemExit(
                "patch_carry_output: %s is not %d" % (constant, value))
    for constant, value in (("RTTI_NONE", 0), ("RTTI_COUNT", 32)):
        if not re.search(r"pub const RTTIType_%s: RTTIType = %d;" % (constant, value),
                         text):
            raise SystemExit(
                "patch_carry_output: %s is not %d" % (constant, value))
    if not re.search(r"pub const HousesType_HOUSE_NONE: HousesType = -1;", text):
        raise SystemExit("patch_carry_output: HOUSE_NONE is not -1")

    # The constructor's reads and `Create`'s arithmetic, all present.
    for wanted in ("What_Am_I", "Owner", "Coord_Cell_", "Unlimbo",
                   "Cell_Coord_", "ScenarioInit_"):
        if wanted not in carry:
            raise SystemExit(
                "patch_carry_output: %s is missing from the two members" % wanted)
    if "return (false);" not in carry:
        raise SystemExit("patch_carry_output: Create's constant answer was lost")
    for name in ("Coord_Cell", "Cell_Coord"):
        if not re.search(r"pub unsafe fn %s_\d+\(" % name, text):
            raise SystemExit("patch_carry_output: %s is missing" % name)


def stable_names(text: str) -> str:
    """Name the two conversions by their shipped names.

    cpp2rust appends a global sequence number to every function it translates,
    and that number shifts whenever the closure's declaration order changes --
    adding the harness recorder moved `Coord_Cell` from `_0` to `_1`. The two
    conversions are this unit's own arithmetic and both sides of the harness
    name them, so they are pinned to the shipped spelling.
    """
    for name in ("Coord_Cell", "Cell_Coord"):
        found = re.findall(r"\b%s_(\d+)\b" % name, text)
        if len(found) < 2:
            raise SystemExit(
                "patch_carry_output: %s was translated %d times, expected its "
                "definition and call" % (name, len(found)))
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
        if re.search(r"\b%s_\d+\b" % name, text):
            raise SystemExit(
                "patch_carry_output: %s kept a numeric suffix" % name)
    return text


def flatten_link(text: str) -> str:
    body = struct_body(text, "CarryoverClass")
    if "pub Next:" in body:
        return text                       # already flattened: idempotent
    text = text.replace(
        "pub struct CarryoverClass {\n",
        "pub struct CarryoverClass {\n"
        "    pub Next: *mut LinkClass,\n"
        "    pub Prev: *mut LinkClass,\n", 1)
    init = ("        (&raw mut (*this).Next).write(std::ptr::null_mut());\n"
            "        (&raw mut (*this).Prev).write(std::ptr::null_mut());\n")
    for marker in ("        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);\n",
                   "        (&raw mut (*this).RTTI).write(0_u8);\n"):
        if marker not in text:
            raise SystemExit(
                "patch_carry_output: the constructor's first assignment moved")
        text = text.replace(marker, init + marker, 1)
    if "pub Next:" not in struct_body(text, "CarryoverClass"):
        raise SystemExit("patch_carry_output: the base was not flattened")
    return text


def flatten_techno(text: str) -> str:
    for kind, type_class, constant, _ in KINDS:
        cls = kind + "Class"
        body = struct_body(text, cls)
        if "pub RTTI:" in body:
            continue                      # already flattened: idempotent
        fields = "".join("    pub %s: %s,\n" % (f, t) for f, t in BASE_FIELDS)
        text = text.replace(
            "pub struct %s {\n" % cls,
            "pub struct %s {\n%s" % (cls, fields), 1)
        marker = "        (&raw mut (*this).Class).write(std::ptr::null());\n"
        impl = impl_body(text, cls)
        if marker not in impl:
            raise SystemExit(
                "patch_carry_output: %s::construct lost its Class assignment" % cls)
        # Replace only inside this class's impl.
        start = text.index("impl %s {" % cls)
        end = start + len("impl %s {" % cls) + len(impl)
        body_text = text[start:end]
        body_text = body_text.replace(
            marker, (BASE_INIT % ("RTTIType_" + constant)) + marker, 1)
        text = text[:start] + body_text + text[end:]
    for kind, _, _, _ in KINDS:
        cls = kind + "Class"
        if not re.search(r"pub struct %s \{\n    pub RTTI:" % cls, text):
            raise SystemExit("patch_carry_output: %s's base prefix is missing" % cls)
    return text


def restore_upcast(text: str) -> str:
    """`new UnitClass(...)` is a `TechnoClass *`; add the missing upcast."""
    count = 0
    for kind, _, _, _ in KINDS:
        cls = kind + "Class"
        old = ("                        %s::construct(__p, (*this).Type.%s, "
               "(*this).House);\n                        __p\n"
               % (cls, kind))
        new = ("                        %s::construct(__p, (*this).Type.%s, "
               "(*this).House);\n                        __p as *mut TechnoClass\n"
               % (cls, kind))
        if old in text:
            text = text.replace(old, new, 1)
            count += 1
    if count != 4:
        if not re.search(r"__p as \*mut TechnoClass", text):
            raise SystemExit(
                "patch_carry_output: only %d of the four constructions were "
                "upcast" % count)
    return text


def define_globals(text: str) -> str:
    if "pub static mut ScenarioInit:" not in text:
        # The translation spells the extern as a `LazyCell` force through a
        # name it never defined; give the name the shipped global's value.
        if not SCENARIO_READ.search(text):
            raise SystemExit(
                "patch_carry_output: the ScenarioInit reads moved")
        text = SCENARIO_READ.sub("ScenarioInit", text)
        anchor = "\npub unsafe fn __cpp2rust_init_globals() {}"
        if anchor not in text:
            raise SystemExit("patch_carry_output: the translation's tail is missing")
        text = text.replace(anchor, GLOBALS + anchor, 1)
    if SCENARIO_READ.search(text):
        raise SystemExit(
            "patch_carry_output: an unrewritten ScenarioInit read survived")
    return text


def cast_ttype(text: str) -> str:
    """`As_Reference` answers the specific type class; `ttype` is the base."""
    for kind, type_class, _, _ in KINDS:
        old = "ttype = (unsafe { %s::As_Reference((*this).Type.%s) });" % (
            type_class, kind)
        new = ("ttype = (unsafe { %s::As_Reference((*this).Type.%s) "
               "as *const TechnoTypeClass });" % (type_class, kind))
        if old in text:
            text = text.replace(old, new, 1)
    if text.count("as *const TechnoTypeClass") != 4:
        raise SystemExit(
            "patch_carry_output: a type-table pointer was not widened")
    if re.search(r"As_Reference\(\(\*this\)\.Type\.\w+\) \}\);", text):
        raise SystemExit(
            "patch_carry_output: a type-table pointer survived unwidened")
    return text


def record_unlimbo(text: str) -> str:
    """Record the object and the flag state at the moment `Unlimbo` runs."""
    marker = ("    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32) -> bool {\n"
              "        (*this).LastUnlimbo = coord;\n"
              "        (*this).UnlimboCalls.postfix_inc();\n")
    if marker not in text:
        if "CNC_CARRY_LAST_TECHNO = this;" in text:
            return text                   # already recorded: idempotent
        raise SystemExit(
            "patch_carry_output: the Unlimbo body moved; cannot record it")
    text = text.replace(
        marker,
        marker
        + "        CNC_CARRY_LAST_TECHNO = this;\n"
          "        CNC_CARRY_UNLIMBO_SCENARIO = ScenarioInit;\n", 1)
    return text


def clear_creation(text: str) -> str:
    """Start every `Create` with no remembered object, so a stale one cannot
    be mistaken for a construction."""
    marker = ("        let mut ttype: *const TechnoTypeClass = "
              "std::ptr::null();\n")
    if marker not in text:
        raise SystemExit(
            "patch_carry_output: Create's local declarations moved")
    if "CNC_CARRY_LAST_TECHNO = std::ptr::null_mut();" not in text:
        text = text.replace(
            marker, marker + "        CNC_CARRY_LAST_TECHNO = "
            "std::ptr::null_mut();\n", 1)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    text = stable_names(text)
    text = flatten_link(text)
    text = flatten_techno(text)
    text = restore_upcast(text)
    text = define_globals(text)
    text = cast_ttype(text)
    text = record_unlimbo(text)
    text = clear_creation(text)

    # The shipped widths, asserted in the translation itself. A coordinate is
    # pinned to four bytes (the shipped `unsigned long` on Win32), a cell to
    # two, and the type numbers to one.
    assertion = (
        "\n\n/// The packed widths, asserted: the RTTI tag, a house and each\n"
        "/// carried object type number are one byte, a cell two, a coordinate\n"
        "/// four, which is what the shipped Win32 build spells.\n"
        "const _: () = {\n"
        "    assert!(std::mem::size_of::<RTTIType>() == 1);\n"
        "    assert!(std::mem::size_of::<HousesType>() == 1);\n"
        "    assert!(std::mem::size_of::<anon_3>() == 1);\n"
        "    assert!(std::mem::size_of::<i16>() == 2);\n"
        "    assert!(std::mem::size_of::<u32>() == 4);\n"
        "};\n")
    if "size_of::<anon_3>() == 1" not in text:
        text = text + assertion

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_carry_output: a libc-qualified name survived")
    if re.search(r"LazyCell", text):
        raise SystemExit("patch_carry_output: a LazyCell spelling survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_carry_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_carry_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
