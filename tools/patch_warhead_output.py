#!/usr/bin/env python3
"""Pin the translated `WarheadTypeClass` and repair its dropped constructors.

``REDALERT/WARHEAD.CPP`` is 53 own live lines: the constructor, the two heap
operators, ``As_Pointer`` and ``Read_INI``. The normaliser drops cpp2rust's
``DefaultConstructibleUnsafe`` trait impls, which is where the translator put
the heap's default constructor and the empty ``fixed`` default constructor
that ``WarheadTypeClass``'s derived ``Default`` needs. This pass:

1. **asserts the shipped shape** -- both enums, the heap's boundary constants
   and every field of ``WarheadTypeClass`` in declaration order;
2. **reads the translated bodies back** and asserts every shipped constant and
   call the unit owns (``SpreadFactor`` 1, the four false flags, the
   ``Modifier`` loop, ``ExplosionSet``/``InfantryDeath`` 0, the seven INI
   keys, the ``ARMOR_STEEL`` organic test);
3. **restores the heap default constructor** so the checked-in translation is
   not a zeroed stub (``fixed`` already keeps the translator's zeroed one,
   which ``FIXED.H:87``'s empty body makes unobservable), and makes the
   ``Warheads`` static use it;
4. removes the residual ``libcc2rs::register_static_destructor`` call the
   normaliser could not lower.

Usage: patch_warhead_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `WARHEAD.H:40-117`, in declaration order, with the translated width.
FIELDS = (
    ("ID", "i32"),
    ("IniName", "*const c_char"),
    ("SpreadFactor", "i32"),
    ("IsWallDestroyer", "bool"),
    ("IsWoodDestroyer", "bool"),
    ("IsTiberiumDestroyer", "bool"),
    ("IsOrganic", "bool"),
    ("Modifier", "[fixed; 5]"),
    ("ExplosionSet", "i32"),
    ("InfantryDeath", "i32"),
)

ARMOR = (
    ("ARMOR_NONE", 0), ("ARMOR_WOOD", 1), ("ARMOR_ALUMINUM", 2),
    ("ARMOR_STEEL", 3), ("ARMOR_CONCRETE", 4), ("ARMOR_COUNT", 5),
)

WARHEAD_TYPES = (
    ("WARHEAD_NONE", -1), ("WARHEAD_SA", 0), ("WARHEAD_HE", 1),
    ("WARHEAD_AP", 2), ("WARHEAD_FIRE", 3), ("WARHEAD_HOLLOW_POINT", 4),
    ("WARHEAD_TESLA", 5), ("WARHEAD_DOG", 6), ("WARHEAD_NUKE", 7),
    ("WARHEAD_COUNT", 8),
)

HEAP_DEFAULT = '''impl Default for TFixedIHeapClass {
    fn default() -> Self {
        Self {
            Storage: WarheadHeapStorage::default(),
            FreeFlag: [false; 16],
            ActivePointers: [std::ptr::null_mut(); 16],
            ActiveCount: 0,
            Size: anon_8_WARHEAD_HEAP_SLOT as i32,
        }
    }
}
'''

def fail(message: str) -> None:
    raise SystemExit("patch_warhead_output: " + message)


def assert_shape(text: str) -> None:
    for name, value in ARMOR:
        if "pub const ArmorType_%s: ArmorType = %d;" % (name, value) not in text:
            fail("ArmorType::%s is not the shipped %d" % (name, value))
    for name, value in WARHEAD_TYPES:
        if "pub const WarheadType_%s: WarheadType = %d;" % (name, value) not in text:
            fail("WarheadType::%s is not the shipped %d" % (name, value))

    if "pub struct fixed {\n    pub Raw: u32,\n}" not in text:
        fail("fixed is not the shipped 32-bit word")
    for constant, value in (("anon_8_WARHEAD_HEAP_CAPACITY", 16),
                            ("anon_8_WARHEAD_HEAP_SLOT", 128)):
        if "pub const %s: anon_8 = %d;" % (constant, value) not in text:
            fail("%s is not the pinned %d" % (constant, value))

    start = text.find("pub struct WarheadTypeClass {")
    if start < 0:
        fail("WarheadTypeClass is missing")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl WarheadTypeClass", body_start)
    if body_end < 0:
        fail("WarheadTypeClass's body is not followed by its impl")
    body = text[body_start:body_end]
    wanted = "".join("\n    pub %s: %s," % pair for pair in FIELDS)
    if body.rstrip("\n") != wanted:
        fail("WarheadTypeClass's fields are not the shipped declaration order")


def assert_bodies(text: str) -> None:
    checks = (
        ("SpreadFactor", "(&raw mut (*this).SpreadFactor).write(1);"),
        ("IsWallDestroyer", "(&raw mut (*this).IsWallDestroyer).write(false);"),
        ("IsWoodDestroyer", "(&raw mut (*this).IsWoodDestroyer).write(false);"),
        ("IsTiberiumDestroyer",
         "(&raw mut (*this).IsTiberiumDestroyer).write(false);"),
        ("IsOrganic", "(&raw mut (*this).IsOrganic).write(false);"),
        ("ExplosionSet", "(&raw mut (*this).ExplosionSet).write(0);"),
        ("InfantryDeath", "(&raw mut (*this).InfantryDeath).write(0);"),
        ("Modifier loop", "fixed::construct_1(&raw mut _rvalue, 1);"),
        ("organic test",
         "fixed::operator_eq_7(\n                    &raw const (*this).Modifier[(ArmorType_ARMOR_STEEL) as usize],\n                    0,\n                )"),
    )
    for what, needle in checks:
        if needle not in text:
            fail("the constructor lost %s" % what)

    for key in ('c"Spread"', 'c"Wall"', 'c"Wood"', 'c"Ore"',
                'c"Explosion"', 'c"InfDeath"', 'c"Verses"'):
        if text.count(key) != 1:
            fail("Read_INI does not read %s once" % key)
    if text.count('c"100%%,100%%,100%%,100%%,100%%"') != 1:
        fail("Read_INI's shipped Verses default is missing")
    if "warhead_strtok_4(" not in text:
        fail("Read_INI does not tokenize through warhead_strtok")
    if "strtok_10(" in text:
        fail("an unresolved strtok call survived")
    if "WarheadType::As_Pointer" in text or "fn As_Pointer" not in text:
        fail("As_Pointer is not translated")


def restore_defaults(text: str) -> str:
    start = text.find("unsafe fn __static_init_Warheads_9()")
    if start < 0:
        fail("the Warheads static initialiser is missing")
    end = text.find("\n}\n", start)
    if end < 0:
        fail("the Warheads static initialiser has no end")
    replacement = (
        "unsafe fn __static_init_Warheads_9() -> Warheads_9_SyncCell<TFixedIHeapClass> {\n"
        "    Warheads_9_SyncCell(<TFixedIHeapClass as Default>::default())\n"
        "}"
    )
    text = text[:start] + replacement + text[end + 3:]
    if "register_static_destructor" in text:
        fail("a register_static_destructor call survived")
    if "<TFixedIHeapClass as Default>::default()" not in text:
        fail("the Warheads static does not use the heap default")

    if "    *Warheads_9_get();\n" not in text:
        fail("the globals initialiser does not force Warheads")
    text = text.replace("    *Warheads_9_get();\n",
                        "    let _ = Warheads_9_get();\n", 1)

    text = text.rstrip("\n") + "\n\n" + HEAP_DEFAULT
    if text.count("impl Default for TFixedIHeapClass {") != 1:
        fail("the heap default is duplicated")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)
    assert_bodies(text)
    text = restore_defaults(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")
    if any("LazyCell" in line for line in text.splitlines()
           if not line.lstrip().startswith("///")):
        fail("a LazyCell spelling survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_warhead_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
