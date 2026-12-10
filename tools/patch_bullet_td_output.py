#!/usr/bin/env python3
"""Apply the closure-specific fixes the TD `BulletClass` translation needs.

The translator's raw output (after normalize) drops base-class fields and
base-ctor calls for the Object/Fly/Fuse hierarchy (the unit/factory
pattern), drops the no-arg default constructors (BulletClass/ObjectClass/
FlyClass/FuseClass trait wrappers), and lowers `delete this` (inside
AbstractClass::Delete_This) and `delete ptr` (Init) to Box drops. Every
rewrite is asserted against the exact block cpp2rust emitted.

1. Base prefixes: Abstract fields into ObjectClass; Abstract+Object into
   TechnoClass and AnimClass; Abstract+Object+Techno into Aircraft/
   Building/Unit; Abstract+Object plus nested Fly/Fuse subobjects into
   BulletClass (Fly/Fuse are secondary bases; nested fields keep their
   C++ offsets exact). AbstractType+ObjectType fields into the type
   classes; Radar+Display fields into Display/MapClass.
2. Base-ctor calls restored at each construct head (the cascade reaches
   AbstractClass once); default constructors restored for ObjectClass
   (TD shipped defaults), BulletClass (raw trait body), FlyClass and
   FuseClass, with FacingClass default at the Bullet ctor heads.
3. BulletClass::destroy restored from the raw trait body
   (`if (GameActive) Limbo()`), AbstractClass::Delete_This restored to
   destroy + operator_delete (pool free; the Watcom vptr word has no
   Rust analogue), and Init's `delete ptr` likewise. Init's VTable
   scrape (`sizeof(AbstractClass)-4` word) is assigned null: no Rust
   analogue, and the harness does not compare it.
4. Fly/Fuse calls on BulletClass* rewritten to the nested subobjects;
   Abstract/Object/Techno derived-to-base casts restored.
5. Pool slot storage widened (Rust structs are larger than C++ sizeof).
6. BulletClass private fields and &self methods published.

Usage: patch_bullet_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ABSTRACT_FIELDS = """    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
"""

OBJECT_FIELDS = """    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u32,
    pub IsAnimAttached: u32,
    pub IsFalling: u32,
    pub FallRiser: i32,
    pub Strength: i16,
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub PerCellCalls: i32,
    pub LastPerCell: PCPType,
    pub FireOutCalls: i32,
    pub SelectCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
"""

TECHNO_FIELDS = """    pub House: *mut HouseClass,
    pub Type: *mut TechnoTypeClass,
    pub RiskValue: i32,
    pub InRangeResult: bool,
    pub InRangeCalls: i32,
    pub WeaponRangeCalls: i32,
    pub WeaponRange0: i32,
    pub WeaponRange1: i32,
"""

ABSTRACT_TYPE_FIELDS = """    pub IniName: [c_char; 9],
    pub Name: i32,
"""

OBJECT_TYPE_FIELDS = """    pub ObjectTypeFlags: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
"""

RADAR_FIELDS = """    pub RadarActive: bool,
    pub RadarActivateCalls: i32,
    pub FlagToRedrawCalls: i32,
    pub LastFlagComplete: bool,
"""

DISPLAY_FIELDS = """    pub MapCellCalls: i32,
    pub LastMapCell: i16,
    pub RefreshCalls: i32,
    pub LastRefreshCell: i16,
    pub RemoveCalls: i32,
    pub LastRemoveObj: *const ObjectClass,
    pub LastRemoveLayer: LayerType,
    pub SubmitCalls: i32,
    pub LastSubmitObj: *const ObjectClass,
    pub LastSubmitLayer: LayerType,
    pub CoordToPixelResult: bool,
    pub PixelX: i32,
    pub PixelY: i32,
    pub CoordToPixelCalls: i32,
"""

SHAPE = (
    "pub struct AbstractClass {",
    "pub struct ObjectClass {",
    "pub struct TechnoClass {",
    "pub struct AircraftClass {",
    "pub struct BuildingClass {",
    "pub struct UnitClass {}",
    "pub struct AnimClass {",
    "pub struct BulletClass {",
    "pub struct FlyClass {",
    "pub struct FuseClass {",
    "pub unsafe fn construct_1(this: *mut Self, mut id: BulletType) {",
    "pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {",
    "pub unsafe fn Delete_This(this: *mut Self) {",
    "pub unsafe fn Init() {",
    "pub unsafe fn Bullets_111_get_mut()",
    "pub unsafe fn Anims_110_get_mut()",
    "pub unsafe fn GameActive_75_get_mut()",
    "pub unsafe fn ScenarioInit_76_get_mut()",
    "pub unsafe fn Map_88_get_mut()",
)


def replace_once(text, old, new, what):
    if old not in text:
        raise SystemExit("patch_bullet_td_output: block not found: %s" % what)
    if text.count(old) != 1:
        raise SystemExit("patch_bullet_td_output: block not unique: %s" % what)
    return text.replace(old, new, 1)

def pack_bullet_flags(text):
    # BULLET.H:111,116 (BulletClass, one word before Altitude) and
    # BULLET.H:142 (IsLocked, own word after TarCom); TYPE.H:1202-1275
    # (BulletTypeClass, twelve bits in one word before Type). The
    # OverlayTypeClass IsHigh field is a different member and stays.
    # TYPE.H:280-327 (ObjectTypeClass, eight bits in one word before
    # Armor; IsSentient is bit 7). Restored with the shipped base layout.
    type_fields = (("IsHigh", 0), ("IsArcing", 1), ("IsHoming", 2), ("IsDropping", 3),
                   ("IsInvisible", 4), ("IsProximityArmed", 5), ("IsFlameEquipped", 6),
                   ("IsFueled", 7), ("IsFaceless", 8), ("IsInaccurate", 9),
                   ("IsTranslucent", 10), ("IsAntiAircraft", 11))
    bullet_map = {"IsInaccurate": ("BulletFlags", 0), "IsToAnimate": ("BulletFlags", 1),
                  "IsLocked": ("BulletLockedFlags", 0)}
    type_block = "".join("    pub %s: u32,\n" % n for n, _ in type_fields)
    text = replace_once(text, type_block, "    pub BulletTypeFlags: u32,\n",
                        "BulletTypeClass bitfield word")
    text = replace_once(text, "    pub IsInaccurate: u32,\n    pub IsToAnimate: u32,\n",
                        "    pub BulletFlags: u32,\n", "BulletClass bitfield word")
    text = replace_once(text, "    pub IsLocked: u32,\n",
                        "    pub BulletLockedFlags: u32,\n", "BulletClass locked word")
    type_writes = "".join("        (&raw mut (*this).%s).write(0_u32);\n" % n for n, _ in type_fields)
    if text.count(type_writes) != 1:
        raise SystemExit("patch_bullet_td_output: BulletTypeClass zero-writes %d != 1" % text.count(type_writes))
    text = text.replace(type_writes, "        (&raw mut (*this).BulletTypeFlags).write(0_u32);\n")
    obj_fields = (("IsCrushable", 0), ("IsStealthy", 1), ("IsSelectable", 2),
                  ("IsLegalTarget", 3), ("IsInsignificant", 4), ("IsImmune", 5),
                  ("IsFlammable", 6), ("IsSentient", 7))
    obj_block = "".join("    pub %s: u32,\n" % n for n, _ in obj_fields)
    text = replace_once(text, obj_block, "    pub ObjectTypeFlags: u32,\n",
                        "ObjectTypeClass bitfield word")
    obj_writes = "".join("        (&raw mut (*this).%s).write(0_u32);\n" % n for n, _ in obj_fields)
    if text.count(obj_writes) != 1:
        raise SystemExit("patch_bullet_td_output: ObjectTypeClass zero-writes %d != 1" % text.count(obj_writes))
    text = text.replace(obj_writes, "        (&raw mut (*this).ObjectTypeFlags).write(0_u32);\n")
    bullet_writes = ("        (&raw mut (*this).IsInaccurate).write(0_u32);\n"
                     "        (&raw mut (*this).IsToAnimate).write(0_u32);\n")
    if text.count(bullet_writes) != 2:
        raise SystemExit("patch_bullet_td_output: BulletClass zero-writes %d != 2" % text.count(bullet_writes))
    text = text.replace(bullet_writes, "        (&raw mut (*this).BulletFlags).write(0_u32);\n")
    locked_write = "        (&raw mut (*this).IsLocked).write(0_u32);\n"
    if text.count(locked_write) != 2:
        raise SystemExit("patch_bullet_td_output: IsLocked zero-writes %d != 2" % text.count(locked_write))
    text = text.replace(locked_write, "        (&raw mut (*this).BulletLockedFlags).write(0_u32);\n")

    def rhs_reads(rhs, recv, packed):
        for name, (pk, bit) in bullet_map.items():
            if pk == packed:
                rhs = re.sub(r"(?<![\w])%s\.%s\b" % (re.escape(recv), name),
                             lambda m, b=bit, r=recv, p=pk: "((%s.%s >> %d) & 1)" % (r, p, b), rhs)
        return rhs

    def assign(m):
        recv, field, rhs = m.group(1), m.group(2), m.group(3).strip()
        packed, bit = bullet_map[field]
        rhs = rhs_reads(rhs, recv, packed)
        return ("(%s).%s = ((%s).%s & !%d_u32) | "
                "((((%s) as u32) & 1) << %d);" % (recv, packed, recv, packed, 1 << bit, rhs, bit))

    total = 0
    for recv_pat in (r"\(\*this\)", r"\bself"):
        text, n = re.subn(r"(%s)\.(%s)\s*=\s*([^;]+);" % (recv_pat, "|".join(bullet_map)), assign, text)
        total += n
    if total != 7:
        raise SystemExit("patch_bullet_td_output: BulletClass bitfield assignments %d != 7" % total)
    for name, bit in type_fields:
        text = re.sub(r"\(\*self\.Class\)\.%s\b" % name,
                      lambda m, b=bit: "(((*self.Class).BulletTypeFlags >> %d) & 1)" % b, text)
    for name, (packed, bit) in bullet_map.items():
        if packed == "BulletFlags":
            text = re.sub(r"\bself\.%s\b" % name,
                          lambda m, b=bit, p=packed: "((self.%s >> %d) & 1)" % (p, b), text)
    sent_recv = r"\(\*\(unsafe \{ ObjectClass::Class_Of\(\(this\)\.cast_const\(\)\) \}\)\)"
    text, n_sent = re.subn(r"(%s)\.IsSentient\b" % sent_recv,
        r"((\1.ObjectTypeFlags >> 7) & 1)", text)
    if n_sent != 2:
        raise SystemExit("patch_bullet_td_output: IsSentient reads %d != 2" % n_sent)
    for name in ("IsArcing", "IsHoming", "IsDropping", "IsInvisible", "IsProximityArmed",
                 "IsFlameEquipped", "IsFueled", "IsFaceless", "IsInaccurate",
                 "IsTranslucent", "IsAntiAircraft", "IsToAnimate", "IsLocked",
                 "IsCrushable", "IsStealthy", "IsSelectable", "IsLegalTarget",
                 "IsInsignificant", "IsImmune", "IsFlammable", "IsSentient",
                 "IsFootprint", "FixupCoord"):
        if re.search(r"\.%s\b" % name, text):
            raise SystemExit("patch_bullet_td_output: a widened bullet bitfield survived: %s" % name)
    if text.count(".IsHigh") != 1 or text.count("    pub IsHigh: u32,\n") != 1:
        raise SystemExit("patch_bullet_td_output: OverlayTypeClass IsHigh shape moved")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_bullet_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for marker in SHAPE:
        if marker not in text:
            raise SystemExit("patch_bullet_td_output: shape marker missing: %r" % marker)

    # 1. Base prefixes.
    text = replace_once(text, "pub struct ObjectClass {\n    pub IsDown: u32,",
                        "pub struct ObjectClass {\n" + ABSTRACT_FIELDS + "    pub IsDown: u32,", "ObjectClass prefix")
    text = replace_once(text, "pub struct TechnoClass {\n    pub House: *mut HouseClass,",
                        "pub struct TechnoClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + "    pub House: *mut HouseClass,", "TechnoClass prefix")
    text = replace_once(text, "pub struct AircraftClass {\n    pub LayerResult: LayerType,",
                        "pub struct AircraftClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub LayerResult: LayerType,", "AircraftClass prefix")
    text = replace_once(text, "pub struct BuildingClass {\n    pub Class: *mut BuildingTypeClass,",
                        "pub struct BuildingClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub Class: *mut BuildingTypeClass,", "BuildingClass prefix")
    text = replace_once(text, "pub struct UnitClass {}",
                        "pub struct UnitClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub Dummy: u8,\n}", "UnitClass prefix")
    text = replace_once(text, "pub struct AnimClass {\n    pub Type: AnimType,",
                        "pub struct AnimClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + "    pub Type: AnimType,", "AnimClass prefix")
    text = replace_once(text, "pub struct BulletClass {\n    pub IsDown: u32,",
                        "pub struct BulletClass {\n" + ABSTRACT_FIELDS + "    pub IsDown: u32,", "BulletClass prefix")
    text = replace_once(text, "    pub Class: *const BulletTypeClass,",
                        "    pub Fly: FlyClass,\n    pub Fuse: FuseClass,\n    pub Class: *const BulletTypeClass,", "BulletClass Fly/Fuse placement")

    # 1b. Type-class and Map hierarchy prefixes.
    # ObjectTypeClass already carries the AbstractTypeClass prefix in the
    # translator output (IniName/Name flattened); assert that shape.
    text = replace_once(text, "pub struct ObjectTypeClass {\n" + ABSTRACT_TYPE_FIELDS,
                        "pub struct ObjectTypeClass {\n" + ABSTRACT_TYPE_FIELDS, "ObjectTypeClass prefix")
    text = replace_once(text, "pub struct TechnoTypeClass {}",
                        "pub struct TechnoTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "}", "TechnoTypeClass prefix")
    text = replace_once(text, "pub struct BulletTypeClass {\n    pub IsHigh: u32,",
                        "pub struct BulletTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub IsHigh: u32,", "BulletTypeClass prefix")
    text = replace_once(text, "pub struct OverlayTypeClass {\n    pub IsHigh: u32,",
                        "pub struct OverlayTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub IsHigh: u32,", "OverlayTypeClass prefix")
    text = replace_once(text, "pub struct BuildingTypeClass {\n    pub WidthVal: i32,",
                        "pub struct BuildingTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub WidthVal: i32,", "BuildingTypeClass prefix")
    text = replace_once(text, "pub struct DisplayClass {\n    pub MapCellCalls: i32,",
                        "pub struct DisplayClass {\n" + RADAR_FIELDS + "    pub MapCellCalls: i32,", "DisplayClass prefix")
    text = replace_once(text, "pub struct MapClass {\n    pub NearbyResult: i16,",
                        "pub struct MapClass {\n" + RADAR_FIELDS + DISPLAY_FIELDS + "    pub NearbyResult: i16,", "MapClass prefix")
    # Prefixed structs carry StubTypeObj (not Copy); drop Copy derives.
    for sname in ("TechnoClass", "AircraftClass", "BuildingClass", "UnitClass"):
        text = replace_once(text, "#[derive(Copy, Clone)]\npub struct " + sname + " {",
                            "#[derive(Clone)]\npub struct " + sname + " {", sname + " derive")

    # 2. Base-ctor calls.
    text = replace_once(text,
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).IsDown).write(0_u32);",
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);\n        (&raw mut (*this).IsDown).write(0_u32);", "ObjectClass construct_2 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).IsDown).write(0_u32);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        AbstractClass::construct_1(this as *mut AbstractClass, x);\n        (&raw mut (*this).IsDown).write(0_u32);", "ObjectClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).House).write(std::ptr::null_mut());",
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        ObjectClass::construct_2(this as *mut ObjectClass, rtti, id);\n        (&raw mut (*this).House).write(std::ptr::null_mut());", "TechnoClass construct_2 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).House).write(std::ptr::null_mut());",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectClass::construct_1(this as *mut ObjectClass, x);\n        (&raw mut (*this).House).write(std::ptr::null_mut());", "TechnoClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).LayerResult).write(LayerType_LAYER_TOP);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n        (&raw mut (*this).LayerResult).write(LayerType_LAYER_TOP);", "AircraftClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).Class).write(std::ptr::null_mut());\n        (&raw mut (*this).StructId).write(-1_i32);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n        (&raw mut (*this).Class).write(std::ptr::null_mut());\n        (&raw mut (*this).StructId).write(-1_i32);", "BuildingClass construct_1 base")
    text = replace_once(text, "impl Default for UnitClass {",
        "impl UnitClass {\n    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n    }\n}\nimpl Default for UnitClass {", "UnitClass construct_1")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).Type).write(AnimType_ANIM_NONE);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectClass::construct_1(this as *mut ObjectClass, x);\n        (&raw mut (*this).Type).write(AnimType_ANIM_NONE);", "AnimClass construct_1 base")
    text = replace_once(text,
        "        mut loop_: c_char,\n    ) {\n        (&raw mut (*this).Type).write(animnum);",
        "        mut loop_: c_char,\n    ) {\n        ObjectClass::construct_2(this as *mut ObjectClass, RTTIType_RTTI_ANIM, unsafe { AnimPoolClass::ID(&raw const (*Anims_110_get_mut()), this) });\n        (&raw mut (*this).Type).write(animnum);", "AnimClass construct_2 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut id: BulletType) {\n        (&raw mut (*this).Class).write((unsafe { BulletTypeClass::As_Reference(id) }));",
        "pub unsafe fn construct_1(this: *mut Self, mut id: BulletType) {\n        ObjectClass::construct_default(this as *mut ObjectClass);\n        FlyClass::construct_default(&raw mut (*this).Fly);\n        FuseClass::construct_default(&raw mut (*this).Fuse);\n        FacingClass::construct_2(&raw mut (*this).PrimaryFacing, std::ptr::null());\n        (&raw mut (*this).Class).write((unsafe { BulletTypeClass::As_Reference(id) }));", "BulletClass construct_1 bases")

    # 2b. Default constructors (normalizer drops the trait wrappers).
    text = replace_once(text,
        "impl ObjectClass {\npub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {",
        "impl ObjectClass {\npub unsafe fn construct_default(this: *mut Self) {\n        ObjectClass::construct_1(this, std::ptr::null());\n        (*this).Coord = 4294967295_u32;\n        (*this).IsInLimbo = (true as u32);\n        (*this).Strength = 255_i16;\n    }\npub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {", "ObjectClass construct_default")
    bullet_default = """pub unsafe fn construct_default(this: *mut Self) {
        ObjectClass::construct_default(this as *mut ObjectClass);
        FlyClass::construct_default(&raw mut (*this).Fly);
        FuseClass::construct_default(&raw mut (*this).Fuse);
        FacingClass::construct_2(&raw mut (*this).PrimaryFacing, std::ptr::null());
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Payback).write(std::ptr::null_mut());
        (&raw mut (*this).IsInaccurate).write(0_u32);
        (&raw mut (*this).IsToAnimate).write(0_u32);
        (&raw mut (*this).Altitude).write(0_i32);
        (&raw mut (*this).Riser).write(0_i8);
        (&raw mut (*this).TarCom).write(0_i32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).Payback = std::ptr::null_mut();
        (*this).IsToAnimate = (false as u32);
        (*this).Altitude = 0;
        (*this).Riser = 0_i8;
        (*this).TarCom = (0 as i32);
        (*this).Strength = 0_i16;
        (*this).IsLocked = (true as u32);
        (*this).IsInaccurate = (false as u32);
    }
pub unsafe fn construct_1(this: *mut Self, mut id: BulletType) {"""
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut id: BulletType) {",
        bullet_default, "BulletClass construct_default")
    text = replace_once(text,
        "impl FlyClass {\n    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {",
        "impl FlyClass {\n    pub unsafe fn construct_default(this: *mut Self) {\n        (&raw mut (*this).SpeedAccum).write(0_u32);\n        (&raw mut (*this).SpeedAdd).write(0_u8);\n    }\n    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {", "FlyClass construct_default")
    text = replace_once(text,
        "impl FuseClass {\n    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {",
        "impl FuseClass {\n    pub unsafe fn construct_default(this: *mut Self) {\n        (&raw mut (*this).Timer).write(0_u8);\n        (&raw mut (*this).Arming).write(0_u8);\n        (&raw mut (*this).HeadTo).write(0_u32);\n        (&raw mut (*this).Proximity).write(0_i16);\n    }\n    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {", "FuseClass construct_default")

    # Type-class ctor chain.
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).IsCrushable).write(0_u32);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, x);\n        (&raw mut (*this).IsCrushable).write(0_u32);", "ObjectTypeClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {}",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectTypeClass::construct_1(this as *mut ObjectTypeClass, x);\n    }", "TechnoTypeClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).IsHigh).write(0_u32);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectTypeClass::construct_1(this as *mut ObjectTypeClass, x);\n        (&raw mut (*this).IsHigh).write(0_u32);", "BulletTypeClass construct_1 base")

    # 3. BulletClass::destroy, inserted before Occupy_List.
    destroy_fn = """pub unsafe fn destroy(this: *mut Self) {
        if (*GameActive_75_get_mut()) {
            (unsafe { ObjectClass::Limbo(this as *mut ObjectClass) });
        }
    }
unsafe fn Occupy_List(&self) -> *const i16 {"""
    text = replace_once(text, "unsafe fn Occupy_List(&self) -> *const i16 {",
                        destroy_fn, "destroy insertion")

    # 3b. Delete_This restored to destroy + operator_delete.
    delete_this_old = """pub unsafe fn Delete_This(this: *mut Self) {
        let mut this_ptr: *mut u64 = (this as *mut u64);
        let mut vtable_ptr: u64 = (*this_ptr);
        {
            let mut __p = this;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this_ptr) = vtable_ptr;
    }"""
    delete_this_new = """pub unsafe fn Delete_This(this: *mut Self) {
        BulletClass::destroy(this as *mut BulletClass);
        BulletClass::operator_delete(this as *mut BulletClass as *mut c_void);
    }"""
    text = replace_once(text, delete_this_old, delete_this_new, "Delete_This body")

    # 3c. Init: pool-allocate the default bullet, null the VTable scrape,
    # and destroy+free instead of the Box drop.
    text = replace_once(text,
        "        ptr = {\n            let mut __p: *mut BulletClass = Box::leak(Box::new(std::mem::zeroed()));",
        "        ptr = {\n            let mut __p: *mut BulletClass = (BulletClass::operator_new(std::mem::size_of::<BulletClass>()) as *mut BulletClass);\n            if !__p.is_null() { BulletClass::construct_default(__p); }", "Init pool allocate")
    text = replace_once(text,
        """        (*VTable_112_get_mut()) =
            (*(((ptr as *mut c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut c_void)
                .offset((0) as isize));""",
        "        (*VTable_112_get_mut()) = std::ptr::null_mut();", "Init VTable scrape")
    text = replace_once(text,
        """        {
            let mut __p = ptr;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };""",
        """        {
            let mut __p = ptr;
            if !__p.is_null() {
                BulletClass::destroy(__p);
                BulletClass::operator_delete(__p as *mut c_void);
            }
        };""", "Init delete ptr")

    # 4a. Fly/Fuse nested subobject calls.
    text, n_fly = re.subn(r"FlyClass::(\w+)\(\(self as \*mut BulletClass\)", r"FlyClass::\1(&raw mut (*self).Fly", text)
    text, n_fuse = re.subn(r"FuseClass::(\w+)\(\(self as \*mut BulletClass\)", r"FuseClass::\1(&raw mut (*self).Fuse", text)
    text, n_fly2 = re.subn(r"FlyClass::(\w+)\(this as \*mut BulletClass\)", r"FlyClass::\1(&raw mut (*this).Fly)", text)
    text, n_fuse2 = re.subn(r"FuseClass::(\w+)\(this\)", r"FuseClass::\1(&raw mut (*this).Fuse)", text)
    text, n_fuse3 = re.subn(r"FuseClass::(\w+)\(\(this as \*mut BulletClass\)", r"FuseClass::\1(&raw mut (*this).Fuse", text)
    if n_fly + n_fuse + n_fly2 + n_fuse2 + n_fuse3 < 4:
        raise SystemExit("patch_bullet_td_output: Fly/Fuse nested calls not found")

    # 4b0. cast_const() forms first (a cast cannot be followed by a method call).
    for base in ("AbstractClass", "ObjectClass", "TechnoClass"):
        text, _n = re.subn(r"(%s::\w+)\(this\)\.cast_const\(\)" % base, r"\1(this as *const %s)" % base, text)
        text, _n = re.subn(r"(%s::\w+)\(\(self as \*const BulletClass\)\.cast_const\(\)\)" % base,
                           r"\1(((self as *const BulletClass) as *const %s).cast_const())" % base, text)
        text, _n = re.subn(r"(%s::\w+)\(\(self as \*mut BulletClass\)\.cast_const\(\)\)" % base,
                           r"\1(((self as *mut BulletClass) as *mut %s).cast_const())" % base, text)
        text, _n = re.subn(r"(%s::\w+)\(\(self as \*const AnimClass\)\.cast_const\(\)\)" % base,
                           r"\1(((self as *const AnimClass) as *const %s).cast_const())" % base, text)
    # 4b. Derived-to-base casts (Abstract/Object/Techno on this/self).
    text, na = re.subn(r"(AbstractClass::\w+)\(this([,)])", r"\1(this as *mut AbstractClass\2", text)
    text, na2 = re.subn(r"(AbstractClass::\w+)\(this\)", r"\1(this as *mut AbstractClass)", text)
    text, no = re.subn(r"(ObjectClass::\w+)\(this([,)])", r"\1(this as *mut ObjectClass\2", text)
    text, no2 = re.subn(r"(ObjectClass::\w+)\(this\)", r"\1(this as *mut ObjectClass)", text)
    text, nt = re.subn(r"(TechnoClass::\w+)\(this([,)])", r"\1(this as *mut TechnoClass\2", text)
    text, ns = re.subn(r"(AbstractClass::\w+)\(\(self as \*mut BulletClass\)", r"\1((self as *mut BulletClass) as *mut AbstractClass", text)
    text, ns2 = re.subn(r"(AbstractClass::\w+)\(\(self as \*const BulletClass\)", r"\1((self as *const BulletClass) as *const AbstractClass", text)
    text, ns3 = re.subn(r"(ObjectClass::\w+)\(\(self as \*mut BulletClass\)", r"\1((self as *mut BulletClass) as *mut ObjectClass", text)
    text, ns4 = re.subn(r"(ObjectClass::\w+)\(\(self as \*const BulletClass\)", r"\1((self as *const BulletClass) as *const ObjectClass", text)
    text, np1 = re.subn(r"(AbstractClass::\w+)\(&raw mut \(\*\(ptr as \*mut BulletClass\)\)\)", r"\1(&raw mut (*(ptr as *mut AbstractClass)))", text)
    text, np2 = re.subn(r"(AbstractClass::\w+)\(&raw mut \(\*\(ptr as \*mut AnimClass\)\)\)", r"\1(&raw mut (*(ptr as *mut AbstractClass)))", text)
    text, npay = re.subn(r"AbstractClass::(\w+)\(&raw const \(\*self\.Payback\)\)", r"AbstractClass::\1(&raw const (*((self).Payback as *mut AbstractClass)))", text)
    text, npay2 = re.subn(r"AbstractClass::(\w+)\(&raw const \(\*\(\*this\)\.Payback\)\)", r"\1&raw const (*(((*this).Payback) as *mut AbstractClass)))", text)
    if na + na2 + no + no2 + nt + ns + ns2 + ns3 + ns4 + np1 + np2 + npay + npay2 < 10:
        raise SystemExit("patch_bullet_td_output: base casts not found")

    # Map hierarchy casts on the Map global.
    text, nmap1 = re.subn(r"(DisplayClass::\w+\()\s*&raw mut \(\*Map_88_get_mut\(\)\)", r"\1&raw mut (*(Map_88_get_mut() as *mut MapClass as *mut DisplayClass))", text)
    text, nmap2 = re.subn(r"(RadarClass::\w+\()\s*&raw mut \(\*Map_88_get_mut\(\)\)", r"\1&raw mut (*(Map_88_get_mut() as *mut MapClass as *mut RadarClass))", text)
    text, nmap3 = re.subn(r"(DisplayClass::\w+\()\s*&raw const \(\*Map_88_get_mut\(\)\)", r"\1&raw const (*(Map_88_get_mut() as *mut MapClass as *const DisplayClass))", text)
    text, nmap4 = re.subn(r"(RadarClass::\w+\()\s*&raw const \(\*Map_88_get_mut\(\)\)", r"\1&raw const (*(Map_88_get_mut() as *mut MapClass as *const RadarClass))", text)
    if nmap1 + nmap2 + nmap3 + nmap4 < 2:
        raise SystemExit("patch_bullet_td_output: Map casts not found")

    # CC_Draw_Shape object overload first arg: BulletClass* -> ObjectClass*.
    text, ncc = re.subn(r"(CC_Draw_Shape_\d+\()\s*\(self as \*mut BulletClass\)", r"\1((self as *mut BulletClass) as *const ObjectClass)", text)
    text, ncc2 = re.subn(r"(CC_Draw_Shape_\d+\()\s*\(self as \*const BulletClass\)", r"\1((self as *const BulletClass) as *const ObjectClass)", text)
    if ncc + ncc2 < 1:
        raise SystemExit("patch_bullet_td_output: CC_Draw casts not found")

    # Detach Payback compare: ObjectClass* == TechnoClass*.
    text = replace_once(text, "if ((obj) == (self.Payback)) {",
                        "if ((obj) == ((self).Payback as *mut ObjectClass)) {", "Detach compare")

    # 4c. Remaining derived-to-base sites + fixed copy multiply.
    text, narm = re.subn(r"(FuseClass::\w+\()\s*\(self as \*mut BulletClass\)", r"\1&raw mut (*self).Fuse", text)
    text, narm2 = re.subn(r"(FlyClass::\w+\()\s*\(self as \*mut BulletClass\)", r"\1&raw mut (*self).Fly", text)
    text, ntd = re.subn(r"(ObjectClass::Take_Damage\()\s*&raw mut \(\*object\)", r"\1&raw mut (*(object as *mut ObjectClass))", text)
    text = replace_once(text,
        "return &(*self.Class);",
        "return (&(*self.Class) as *const BulletTypeClass) as *const ObjectTypeClass;", "Class_Of cast")
    text = replace_once(text,
        "ObjectTypeClass::Get_Image_Data(&raw const (*self.Class))",
        "ObjectTypeClass::Get_Image_Data(&raw const (*(self.Class as *const ObjectTypeClass)))", "Get_Image_Data cast")
    mul_block = """    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        return (*(unsafe { fixed::operator_mul_assign(&mut (*this), rvalue) }));
    }"""
    mul_body = """    /// `fixed(*this) *= rvalue`, on a copy.
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut copy: fixed = *this;
        fixed::operator_mul_assign(&mut copy, rvalue);
        return copy;
    }"""
    text = replace_once(text, mul_block, mul_body, "fixed operator_mul")
    if narm + narm2 + ntd < 1:
        raise SystemExit("patch_bullet_td_output: late casts not found")

    # Render const_cast write behind *const this.
    text, nren = re.subn(r"\(\*this\)\.IsToDisplay = \(false as u32\);\s*\n(\s*)if \(unsafe \{\s*DisplayClass::Coord_To_Pixel\(",
                         r"(*(this as *mut ObjectClass)).IsToDisplay = (false as u32);\n\1if (unsafe { DisplayClass::Coord_To_Pixel(", text, count=1)
    if nren != 1:
        raise SystemExit("patch_bullet_td_output: Render const_cast write not found")

    text, nreg = re.subn(r"BulletPoolClass::Raw_Ptr\(\s*&raw const \(\*Bullets_111_get_mut\(\)\),\s*val,\s*\)",
                         "BulletPoolClass::Raw_Ptr(&raw const (*Bullets_111_get_mut()), val) as *mut ObjectClass", text)
    if nreg < 1:
        raise SystemExit("patch_bullet_td_output: Registry_Find cast not found")

    # AbstractClass(rtti,id) leaves IsActive to operator new's Set_Active
    # (shipped init list omits it; cpp2rust zero-writes every field).
    text = replace_once(text,
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).RTTI).write(rtti);\n        (&raw mut (*this).ID).write(id);\n        (&raw mut (*this).Coord).write(4294967295_u32);\n        (&raw mut (*this).Height).write(0);\n        (&raw mut (*this).IsActive).write(0_u32);\n        (&raw mut (*this).IsRecentlyCreated).write(0_u32);",
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).RTTI).write(rtti);\n        (&raw mut (*this).ID).write(id);\n        (&raw mut (*this).Coord).write(4294967295_u32);\n        (&raw mut (*this).Height).write(0);",
        "AbstractClass construct_2 IsActive")

    # AbstractClass(NoInit) likewise leaves IsActive to operator new's
    # Set_Active: ObjectClass::construct_default (TD Bullet ctor chain)
    # goes through construct_1, and the shipped TD AbstractClass()
    # default ctor writes only Coord.
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);\n        (&raw mut (*this).ID).write(0);\n        (&raw mut (*this).Coord).write(0_u32);\n        (&raw mut (*this).Height).write(0);\n        (&raw mut (*this).IsActive).write(0_u32);\n        (&raw mut (*this).IsRecentlyCreated).write(0_u32);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);\n        (&raw mut (*this).ID).write(0);\n        (&raw mut (*this).Coord).write(0_u32);\n        (&raw mut (*this).Height).write(0);",
        "AbstractClass construct_1 IsActive")

    # ObjectClass(rtti,id) default-constructs StubTypeObj (cpp2rust drops it
    # in construct_2); without this, reused pool slots leak stale ImageData.
    text = replace_once(text,
        "AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);\n        (&raw mut (*this).IsDown).write(0_u32);",
        "AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);\n        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, std::ptr::null());\n        (&raw mut (*this).IsDown).write(0_u32);",
        "ObjectClass StubTypeObj construct")

    # `new AnimClass` lowered to Box::leak bypasses the pool operator new;
    # restore pool allocation with the C++ null-skip-construction guard.
    text, nanim = re.subn(
        r"(let mut __p: \*mut AnimClass =\s*)Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);(\s*)AnimClass::construct_2\((\s*__p,.*?)\);(\s*)(__p)",
        r"\1(AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);\2if !__p.is_null() { AnimClass::construct_2(\3); }\4\5",
        text, flags=re.S)
    if nanim != 2:
        raise SystemExit("patch_bullet_td_output: AnimClass new sites %d != 2" % nanim)

    # StubMapCells: [CellClass; 16384] by value overflows debug stacks;
    # box the cell storage (getters coerce &Box to &slice).
    text = text.replace("&'static [CellClass; 16384]", "&'static [CellClass]")
    text = text.replace("&'static mut [CellClass; 16384]", "&'static mut [CellClass]")
    text, ncell = re.subn(r"\[CellClass; 16384\]", "Box<[CellClass]>", text)
    text, ncellinit = re.subn(
        r"unsafe fn __static_init_StubMapCells_\d+\(\)[^\{]*\{.*?std::array::from_fn.*?\n    \}\)\n\}",
        "unsafe fn __static_init_StubMapCells_83() -> StubMapCells_83_SyncCell<Box<[CellClass]>> {\n    StubMapCells_83_SyncCell(vec![CellClass::default(); 16384].into_boxed_slice())\n}",
        text, flags=re.S)
    text = text.replace("*StubMapCells_83_get();", "let _ = StubMapCells_83_get().len();")
    if ncell < 2 or ncellinit != 1:
        raise SystemExit("patch_bullet_td_output: StubMapCells boxing failed (%d,%d)" % (ncell, ncellinit))

    # 5. Widen pool storage (u64 elements keep slot bases 8-aligned: the
    # translated structs carry pointer fields at 8-aligned offsets).
    text, n = re.subn(r"\[\[u8; \d+\]; 32\]", "[[u64; 128]; 32]", text)
    text, n0 = re.subn(r"\[0_u8; \d+\](?=; 32\])", "[0_u64; 128]", text)
    text, ndum = re.subn(r"\[u8; \d+\](?=[^\[]*AnimDummyStorage)", "[u64; 128]", text)
    text, ndum2 = re.subn(r"(AnimDummyStorage_\d+_SyncCell\(unsafe \{\s*)\[0_u8; \d+\]", r"\1[0_u64; 128]", text)
    if n < 1:
        raise SystemExit("patch_bullet_td_output: pool storage not found")
    text, nslot = re.subn(r"\.as_mut_ptr\(\)\)\s*\.cast_const\(\)\)", ".as_mut_ptr() as *const u8))", text)
    if nslot != 2:
        raise SystemExit("patch_bullet_td_output: slot index casts %d != 2" % nslot)
    text = text.replace("[u8; 216]", "[u64; 128]")

    # 6. Publish BulletClass private fields.
    for field in ("    IsToAnimate: u32,", "    Altitude: i32,", "    Riser: i8,",
                  "    TarCom: i32,", "    IsLocked: u32,", "    SaveLoadPadding: [u8; 32],"):
        text = replace_once(text, field, "    pub " + field.strip(), field)
    # Publish the &self/&mut self BulletClass methods (normalizer drops pub).
    for sig in ("unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
                "unsafe fn AI(&mut self) {",
                "unsafe fn Draw_It(&mut self, mut x: i32, mut y: i32, window: WindowNumberType) {",
                "unsafe fn Detach(&mut self, target: i32, all: bool) {",
                "unsafe fn Unlimbo(&mut self, mut coord: u32, mut dir: u8) -> bool {",
                "unsafe fn As_Target(&self) -> i32 {",
                "unsafe fn What_Am_I(&self) -> RTTIType {",
                "unsafe fn Assign_Target(&mut self, target: i32) {",
                "unsafe fn In_Which_Layer(&self) -> LayerType {",
                "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {",
                "unsafe fn Overlap_List(&self) -> *const i16 {",
                "unsafe fn Occupy_List(&self) -> *const i16 {"):
        text = replace_once(text, sig, "pub " + sig, sig)

    # FlyClass private fields published for the crate snapshot.
    text = replace_once(text, "    SpeedAccum: u32,", "    pub SpeedAccum: u32,", "SpeedAccum pub")
    text = replace_once(text, "    SpeedAdd: MPHType,", "    pub SpeedAdd: MPHType,", "SpeedAdd pub")

    text = pack_bullet_flags(text)
    if "Box::from_raw" in text:
        raise SystemExit("patch_bullet_td_output: a Box::from_raw survived the patch")
    if "pub unsafe fn destroy" not in text:
        raise SystemExit("patch_bullet_td_output: destroy missing")

    dst.write_text(text)
    print("patch_bullet_td_output: base prefixes, ctor chain, defaults, destroy/Delete_This, nested Fly/Fuse, casts, pool slots")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
