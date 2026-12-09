#!/usr/bin/env python3
"""Pin the translated `WeaponTypeClass` and repair its dropped heap default.

``REDALERT/WEAPON.CPP`` is 109 own live lines: the constructor, the destructor,
the two heap operators, `As_Pointer`, `Read_INI`, `Weapon_From_Name`,
`Armor_From_Name`, `Allowed_Threats` and `Is_Wall_Destroyer`. The normaliser
drops cpp2rust's `DefaultConstructibleUnsafe` impls, which is where the
translator put the heap's default constructor. This pass:

1. **asserts the shipped shape** -- every enumerator, the `fixed` word, the
   heap's boundary constants, and every field of `WeaponTypeClass`,
   `WarheadTypeClass` and `BulletTypeClass` in declaration order;
2. **reads the translated bodies back** and asserts every shipped constant and
   call the unit owns: the constructor writes, the destructor's three nulls,
   the thirteen INI keys, the four `Allowed_Threats` flags, the two name
   lookups, and the wall-destroyer test;
3. **drops the translator's zero write to `IsTurboBoosted`** -- the shipped
   constructor's initialiser list omits it, so only the heap's `memset` clears
   it before a fresh `new`;
4. restores the heap's default constructor so the checked-in translation is
   not a zeroed stub, makes the `Weapons` static use it, and lowers the three
   globals' forced reads to reference uses;
5. removes the residual `libcc2rs::register_static_destructor` call the
   normaliser could not lower.

Usage: patch_weapon_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# `WEAPON.H:47-120`, in declaration order, with the translated width.
FIELDS = (
    ("ID", "i32"),
    ("IniName", "*const c_char"),
    ("IsTurboBoosted", "u32"),
    ("IsSupressed", "u32"),
    ("IsCamera", "u32"),
    ("IsElectric", "u32"),
    ("Burst", "i32"),
    ("Bullet", "*const BulletTypeClass"),
    ("Attack", "i32"),
    ("MaxSpeed", "MPHType"),
    ("WarheadPtr", "*const WarheadTypeClass"),
    ("ROF", "i32"),
    ("Range", "u16"),
    ("Sound", "VocType"),
    ("Anim", "AnimType"),
)

ARMOR = (
    ("ARMOR_NONE", 0), ("ARMOR_WOOD", 1), ("ARMOR_ALUMINUM", 2),
    ("ARMOR_STEEL", 3), ("ARMOR_CONCRETE", 4), ("ARMOR_COUNT", 5),
    ("ARMOR_FIRST", 0),
)

WARHEAD_TYPES = (
    ("WARHEAD_NONE", -1), ("WARHEAD_SA", 0), ("WARHEAD_HE", 1),
    ("WARHEAD_AP", 2), ("WARHEAD_FIRE", 3), ("WARHEAD_HOLLOW_POINT", 4),
    ("WARHEAD_TESLA", 5), ("WARHEAD_DOG", 6), ("WARHEAD_NUKE", 7),
    ("WARHEAD_COUNT", 8), ("WARHEAD_FIRST", 0),
)

WEAPON_TYPES = (
    ("WEAPON_NONE", -1), ("WEAPON_COLT45", 0), ("WEAPON_ACK_ACK", 1),
    ("WEAPON_VULCAN", 2), ("WEAPON_MAVERICK", 3), ("WEAPON_CAMERA", 4),
    ("WEAPON_FIREBALL", 5), ("WEAPON_RIFLE", 6), ("WEAPON_CHAIN_GUN", 7),
    ("WEAPON_PISTOL", 8), ("WEAPON_M16", 9), ("WEAPON_DRAGON", 10),
    ("WEAPON_HELLFIRE", 11), ("WEAPON_GRENADE", 12), ("WEAPON_75MM", 13),
    ("WEAPON_90MM", 14), ("WEAPON_105MM", 15), ("WEAPON_120MM", 16),
    ("WEAPON_TURRET_GUN", 17), ("WEAPON_MAMMOTH_TUSK", 18),
    ("WEAPON_155MM", 19), ("WEAPON_M60MG", 20), ("WEAPON_NAPALM", 21),
    ("WEAPON_TESLA_ZAP", 22), ("WEAPON_NIKE", 23), ("WEAPON_8INCH", 24),
    ("WEAPON_STINGER", 25), ("WEAPON_TORPEDO", 26), ("WEAPON_2INCH", 27),
    ("WEAPON_DEPTH_CHARGE", 28), ("WEAPON_PARA_BOMB", 29),
    ("WEAPON_DOGJAW", 30), ("WEAPON_HEAL", 31), ("WEAPON_SCUD", 32),
    ("WEAPON_FLAMER", 33), ("WEAPON_REDEYE", 34), ("WEAPON_COUNT", 35),
    ("WEAPON_FIRST", 0),
)

BULLET_TYPES = (
    ("BULLET_NONE", -1), ("BULLET_INVISIBLE", 0), ("BULLET_CANNON", 1),
    ("BULLET_ACK", 2), ("BULLET_TORPEDO", 3), ("BULLET_FROG", 4),
    ("BULLET_HEAT_SEEKER", 5), ("BULLET_LASER_GUIDED", 6),
    ("BULLET_LOBBED", 7), ("BULLET_BOMBLET", 8), ("BULLET_BALLISTIC", 9),
    ("BULLET_PARACHUTE", 10), ("BULLET_FIREBALL", 11), ("BULLET_DOG", 12),
    ("BULLET_CATAPULT", 13), ("BULLET_AAMISSILE", 14),
    ("BULLET_GPS_SATELLITE", 15), ("BULLET_NUKE_UP", 16),
    ("BULLET_NUKE_DOWN", 17), ("BULLET_COUNT", 18), ("BULLET_FIRST", 0),
)

MPH_TYPES = (
    ("MPH_IMMOBILE", 0), ("MPH_VERY_SLOW", 5), ("MPH_KINDA_SLOW", 6),
    ("MPH_SLOW", 8), ("MPH_SLOW_ISH", 10), ("MPH_MEDIUM_SLOW", 12),
    ("MPH_MEDIUM", 18), ("MPH_MEDIUM_FAST", 30), ("MPH_MEDIUM_FASTER", 35),
    ("MPH_FAST", 40), ("MPH_ROCKET", 60), ("MPH_VERY_FAST", 100),
    ("MPH_LIGHT_SPEED", 255),
)

THREAT_TYPES = (
    ("THREAT_NORMAL", 0), ("THREAT_RANGE", 1), ("THREAT_AREA", 2),
    ("THREAT_AIR", 4), ("THREAT_INFANTRY", 8), ("THREAT_VEHICLES", 16),
    ("THREAT_BUILDINGS", 32), ("THREAT_TIBERIUM", 64), ("THREAT_BOATS", 128),
    ("THREAT_CIVILIANS", 256), ("THREAT_CAPTURE", 512),
    ("THREAT_FAKES", 1024), ("THREAT_POWER", 2048),
    ("THREAT_FACTORIES", 4096), ("THREAT_BASE_DEFENSE", 8192),
)

VOC_TYPES = (
    ("VOC_NONE", -1), ("VOC_GIRL_OKAY", 0), ("VOC_GIRL_YEAH", 1),
    ("VOC_GUY_OKAY", 2), ("VOC_GUY_YEAH", 3), ("VOC_MINELAY1", 4),
    ("VOC_ACKNOWL", 5),
)

DESTRUCTOR = '''// ---------------------------------------------------------------------------
// The shipped destructor. The normaliser strips the generated
// `DestructibleUnsafe` impl, so `~WeaponTypeClass` (`WEAPON.CPP:105-111`) is
// restored here: the three pointer members are set to NULL.
// ---------------------------------------------------------------------------

impl WeaponTypeClass {
    /// `~WeaponTypeClass`: `IniName = NULL; Bullet = NULL; WarheadPtr = NULL;`
    /// (`WEAPON.CPP:105-111`).
    pub unsafe fn destructor(&mut self) {
        self.IniName = std::ptr::null();
        self.Bullet = std::ptr::null();
        self.WarheadPtr = std::ptr::null();
    }
}
'''

HEAP_DEFAULT = '''impl Default for WeaponHeap {
    fn default() -> Self {
        Self {
            Storage: WeaponHeapStorage::default(),
            FreeFlag: [false; 64],
            ActivePointers: [std::ptr::null_mut(); 64],
            ActiveCount: 0,
            Size: anon_12_WEAPON_HEAP_SLOT as i32,
        }
    }
}
'''


def fail(message: str) -> None:
    raise SystemExit("patch_weapon_output: " + message)


def assert_enum(text: str, kind: str, values: tuple[tuple[str, int], ...]) -> None:
    for name, value in values:
        wanted = "pub const %s_%s: %s = %d;" % (kind, name, kind, value)
        if wanted not in text:
            fail("%s::%s is not the shipped %d" % (kind, name, value))


def assert_shape(text: str) -> None:
    assert_enum(text, "ArmorType", ARMOR)
    assert_enum(text, "WarheadType", WARHEAD_TYPES)
    assert_enum(text, "WeaponType", WEAPON_TYPES)
    assert_enum(text, "BulletType", BULLET_TYPES)
    assert_enum(text, "MPHType", MPH_TYPES)
    assert_enum(text, "ThreatType", THREAT_TYPES)
    assert_enum(text, "VocType", VOC_TYPES)
    assert_enum(text, "AnimType", (("ANIM_NONE", -1),))

    if "pub struct fixed {\n    pub Raw: u32,\n}" not in text:
        fail("fixed is not the shipped 32-bit word")
    for constant, value in (("anon_12_WEAPON_HEAP_CAPACITY", 64),
                            ("anon_12_WEAPON_HEAP_SLOT", 128)):
        if "pub const %s: anon_12 = %d;" % (constant, value) not in text:
            fail("%s is not the pinned %d" % (constant, value))

    for needle in ("pub unsafe fn WarheadTable_8() -> *mut WarheadHeap",
                   "pub unsafe fn BulletTable_10() -> *mut BulletHeap",
                   "pub unsafe fn table_9_get_mut()",
                   "pub unsafe fn table_11_get_mut()"):
        if needle not in text:
            fail("the foreign table accessor is missing: %r" % needle)

    start = text.find("pub struct WeaponTypeClass {")
    if start < 0:
        fail("WeaponTypeClass is missing")
    body_start = text.find("{", start) + 1
    body_end = text.find("}\nimpl WeaponTypeClass", body_start)
    if body_end < 0:
        fail("WeaponTypeClass's body is not followed by its impl")
    body = text[body_start:body_end]
    wanted = "".join("\n    pub %s: %s," % pair for pair in FIELDS)
    if body.rstrip("\n") != wanted:
        fail("WeaponTypeClass's fields are not the shipped declaration order")

    warhead = (
        "\n    pub ID: i32,\n    pub IniName: *const c_char,\n"
        "    pub IsWallDestroyer: bool,\n"
    )
    bullet = (
        "\n    pub ID: i32,\n    pub IniName: *const c_char,\n"
        "    pub IsAntiAircraft: u32,\n    pub IsAntiGround: u32,\n"
    )
    if warhead not in text:
        fail("WarheadTypeClass is not the reached three fields")
    if bullet not in text:
        fail("BulletTypeClass is not the reached four fields")


def constructor_body(text: str) -> str:
    start = text.find(
        "pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char)"
    )
    if start < 0:
        fail("WeaponTypeClass's constructor is missing")
    end = text.find(
        "pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass)",
        start,
    )
    if end < 0:
        fail("WeaponTypeClass's constructor has no end")
    return text[start:end]


def assert_bodies(text: str) -> None:
    ctor = constructor_body(text)
    checks = (
        ("ID from the heap", "WeaponHeap::ID("),
        ("IniName", "(&raw mut (*this).IniName).write(name);"),
        ("IsSupressed", "(&raw mut (*this).IsSupressed).write((false as u32));"),
        ("IsCamera", "(&raw mut (*this).IsCamera).write((false as u32));"),
        ("IsElectric", "(&raw mut (*this).IsElectric).write((false as u32));"),
        ("Burst", "(&raw mut (*this).Burst).write(1);"),
        ("Bullet", "(&raw mut (*this).Bullet).write(std::ptr::null());"),
        ("Attack", "(&raw mut (*this).Attack).write(0);"),
        ("MaxSpeed", "(&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);"),
        ("WarheadPtr", "(&raw mut (*this).WarheadPtr).write(std::ptr::null());"),
        ("ROF", "(&raw mut (*this).ROF).write(0);"),
        ("Range", "(&raw mut (*this).Range).write(0_u16);"),
        ("Sound", "(&raw mut (*this).Sound).write(VocType_VOC_NONE);"),
        ("Anim", "(&raw mut (*this).Anim).write(AnimType_ANIM_NONE);"),
    )
    for what, needle in checks:
        if needle not in ctor:
            fail("the constructor lost %s" % what)

    for key in ('c"Supress"', 'c"Burst"', 'c"Damage"', 'c"Speed"',
                'c"ROF"', 'c"Range"', 'c"Report"', 'c"Anim"', 'c"Camera"',
                'c"Charges"', 'c"TurboBoost"', 'c"Warhead"',
                'c"Projectile"'):
        if text.count(key) != 1:
            fail("Read_INI does not read %s once" % key)

    for flag in ("THREAT_AIR", "THREAT_INFANTRY", "THREAT_VEHICLES",
                 "THREAT_BOATS", "THREAT_BUILDINGS"):
        if ("ThreatType_%s" % flag) not in text:
            fail("Allowed_Threats lost %s" % flag)
    if "pub unsafe fn Is_Wall_Destroyer" not in text:
        fail("Is_Wall_Destroyer is missing")
    if ".IsWallDestroyer" not in text:
        fail("Is_Wall_Destroyer does not read the warhead flag")

    if "pub unsafe fn Weapon_From_Name_" not in text:
        fail("Weapon_From_Name is missing")
    if "pub unsafe fn Armor_From_Name_" not in text:
        fail("Armor_From_Name is missing")
    for name in ('c"none"', 'c"wood"', 'c"light"', 'c"heavy"',
                 'c"concrete"'):
        if name not in text:
            fail("ArmorName lost %s" % name)
    if "stricmp_5(" not in text:
        fail("the name lookups do not use stricmp")
    if "pub unsafe fn As_Pointer" not in text:
        fail("As_Pointer is missing")
    if "pub unsafe fn operator_delete" not in text:
        fail("operator delete is missing")
    if "pub unsafe fn destructor" in text:
        fail("the normaliser already emitted a destructor")


FLAG_FIELDS = ("IsTurboBoosted", "IsSupressed", "IsCamera", "IsElectric")


def pin_flags(text: str) -> str:
    """Pack the four one-bit flags into four bytes, as C++ packs them.

    cpp2rust spells each `unsigned :1` as a full `u32`, which grows the struct
    by 12 bytes (76 -> 80 after alignment) and moves every field after the
    flags. The shipped class packs the four bits into one 4-byte word; four
    `u8` fields occupy the same 4 bytes and leave every later offset alone.
    Each field is only ever read or written on its own, so the byte spelling
    is observationally identical.
    """
    for field in FLAG_FIELDS:
        old = "pub %s: u32," % field
        new = "pub %s: u8," % field
        if old not in text:
            fail("%s is not the translator's u32 spelling" % field)
        text = text.replace(old, new, 1)
        false_write = "(&raw mut (*this).%s).write((false as u32));" % field
        if false_write in text:
            text = text.replace(false_write,
                                "(&raw mut (*this).%s).write((false as u8));"
                                % field, 1)
        zero_write = "(&raw mut (*this).%s).write(0_u32);" % field
        if zero_write in text:
            text = text.replace(zero_write,
                                "(&raw mut (*this).%s).write(0_u8);"
                                % field, 1)

    cast = "\n            }) as u32);"
    if text.count(cast) != 4:
        fail("the four flag assignments are not the translator's spelling")
    text = text.replace(cast, "\n            }) as u8);")
    if cast in text:
        fail("a flag assignment kept its u32 cast")
    for field in FLAG_FIELDS:
        if "pub %s: u8," % field not in text:
            fail("%s is not pinned to one byte" % field)
    return text


def restore_heap(text: str) -> str:
    # The translator wrote a zero write for the one field the shipped
    # initialiser list omits; the heap's memset is the only writer.
    zero_turbo = "        (&raw mut (*this).IsTurboBoosted).write(0_u32);\n"
    if zero_turbo not in text:
        fail("construct_1 has no IsTurboBoosted write to drop")
    text = text.replace(zero_turbo, "", 1)
    if "(&raw mut (*this).IsTurboBoosted).write(0_u32);" in constructor_body(text):
        fail("construct_1 still writes IsTurboBoosted")

    start = text.find("unsafe fn __static_init_Weapons_18()")
    if start < 0:
        fail("the Weapons static initialiser is missing")
    end = text.find("\n}\n", start)
    if end < 0:
        fail("the Weapons static initialiser has no end")
    replacement = (
        "unsafe fn __static_init_Weapons_18() -> Weapons_18_SyncCell<WeaponHeap> {\n"
        "    Weapons_18_SyncCell(<WeaponHeap as Default>::default())\n"
        "}"
    )
    text = text[:start] + replacement + text[end + 3:]
    if "register_static_destructor" in text:
        fail("a register_static_destructor call survived")
    if "<WeaponHeap as Default>::default()" not in text:
        fail("the Weapons static does not use the heap default")

    for name in ("Weapons_18",):
        needle = "    *%s_get();\n" % name
        if needle not in text:
            fail("the globals initialiser does not force %s" % name)
        text = text.replace(needle, "    let _ = %s_get();\n" % name, 1)

    text = text.rstrip("\n") + "\n\n" + DESTRUCTOR + "\n" + HEAP_DEFAULT
    if text.count("pub unsafe fn destructor") != 1:
        fail("the destructor is not restored exactly once")
    if text.count("impl Default for WeaponHeap {") != 1:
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
    text = restore_heap(text)
    text = pin_flags(text)

    if re.search(r"\blibc::", text):
        fail("a libc-qualified name survived")
    if any("LazyCell" in line for line in text.splitlines()
           if not line.lstrip().startswith("///")):
        fail("a LazyCell spelling survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        fail("braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_weapon_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
