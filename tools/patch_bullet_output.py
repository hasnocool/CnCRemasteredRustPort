#!/usr/bin/env python3
"""Apply the closure-specific fixes the `BulletClass` translation needs.

The translator's raw output (after normalize) drops base-class fields and
base-ctor calls for the Object/Fly/Fuse hierarchy (the unit/factory
pattern) and lowers `delete this` to a Box drop. Every rewrite is asserted
against the exact block cpp2rust emitted.

1. Base prefixes: Abstract fields into ObjectClass; Abstract+Object into
   TechnoClass and AnimClass; Abstract+Object+Techno into Infantry/
   Aircraft/Vessel/Building/Unit; Abstract+Object plus nested Fly/Fuse
   subobjects into BulletClass (Fly/Fuse are secondary bases; nested fields
   keep their C++ offsets exact).
2. Base-ctor calls restored at each construct head (the cascade reaches
   AbstractClass once).
3. Fly/Fuse default constructors restored (normalizer drops the trait
   wrappers) for BulletClass::construct_2.
4. BulletClass::destroy restored from the raw trait body (dog-payback
   handling), with `delete dog` restored to the InfantryClass recorder.
5. `delete this` sites restored to destroy + operator_delete (pool free).
6. Fly/Fuse calls on BulletClass* rewritten to the nested subobjects;
   Abstract/Object/Techno derived-to-base casts restored.
7. Pool slot storage widened (Rust structs are larger than C++ sizeof).
8. BulletClass private fields and Occupy_List published.

Usage: patch_bullet_output.py IN.rs OUT.rs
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
    pub Riser: i32,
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
"""

DESTROY_BODY = """
        if (*GameActive_69_get_mut()) {
            if ((!(((*this).Payback).is_null()))
                && (((unsafe { AbstractClass::What_Am_I(&raw const (*(*this).Payback)) }) as i32)
                    == (RTTIType_RTTI_INFANTRY as i32)))
                && ((*(*((*this).Payback as *mut InfantryClass)).Class).IsDog != 0)
            {
                let dog: *mut InfantryClass = ((*this).Payback as *mut InfantryClass);
                if !(dog).is_null() {
                    let mut unlimbo: bool = false;
                    let dogface: u8 =
                        (unsafe { FacingClass::to_u8(&raw const (*dog).PrimaryFacing) });
                    let mut newcoord: u32 = (*this).Coord;
                    if (((unsafe {
                        ObjectClass::Can_Enter_Cell(this as *mut ObjectClass, (newcoord as i16), FacingType_FACING_NONE)
                    }) as i32)
                        != (MoveType_MOVE_OK as i32))
                    {
                        newcoord = ((unsafe {
                            MapClass::Nearby_Location(
                                &raw const (*Map_81_get_mut()),
                                (unsafe { Coord_Cell_47(newcoord) }),
                                (*(*dog).Class).Speed,
                                -1_i32,
                                0,
                                false,
                                0,
                            )
                        }) as u32);
                    }
                    {
                        let mut i: i32 = -1_i32;
                        'loop_: while ((i) < (8)) {
                            'for_body: {
                                if ((i) != (-1_i32)) {
                                    newcoord = (unsafe {
                                        Adjacent_Cell_44((*this).Coord, ((i) as FacingType))
                                    });
                                }
                                (*ScenarioInit_70_get_mut())
                                    .postfix_inc();
                                if (unsafe {
                                    let _dir: u8 = (unsafe {
                                        FacingClass::to_u8(&raw const (*dog).PrimaryFacing)
                                    });
                                    InfantryClass::Unlimbo(&raw mut (*dog), newcoord, _dir)
                                }) {
                                    (unsafe {
                                        InfantryClass::Mark(&raw mut (*dog), MarkType_MARK_DOWN)
                                    });
                                    (unsafe {
                                        InfantryClass::Do_Action(
                                            &raw mut (*dog),
                                            DoType_DO_DOG_MAUL,
                                            true,
                                        )
                                    });
                                    if ((*dog).WasSelected != 0) {
                                        (unsafe { InfantryClass::Select(&raw mut (*dog), false) });
                                    }
                                    (*ScenarioInit_70_get_mut())
                                    .postfix_dec();
                                    unlimbo = true;
                                    break 'loop_;
                                }
                                (*ScenarioInit_70_get_mut())
                                    .postfix_dec();
                            }
                            i.postfix_inc();
                        }
                    }
                    (*this).Payback = std::ptr::null_mut();
                    if !(unlimbo) {
                        InfantryClass::operator_delete(dog as *mut c_void);
                    }
                }
            }
            (unsafe { ObjectClass::Limbo(this as *mut ObjectClass) });
        }
        (unsafe {
            CCPtr_BulletTypeClass_::operator_assign_10(&raw mut (*this).Class, std::ptr::null_mut())
        });
        (*this).Payback = std::ptr::null_mut();"""

SHAPE = (
    "pub struct AbstractClass {",
    "pub struct ObjectClass {",
    "pub struct TechnoClass {",
    "pub struct InfantryClass {",
    "pub struct AircraftClass {",
    "pub struct VesselClass {}",
    "pub struct BuildingClass {",
    "pub struct UnitClass {}",
    "pub struct AnimClass {",
    "pub struct BulletClass {",
    "pub struct FlyClass {",
    "pub struct FuseClass {",
    "pub unsafe fn construct_2(\n        this: *mut Self,\n        mut id: BulletType,",
    "pub unsafe fn operator_new_1(mut _a0: usize) -> *mut c_void {",
    "pub unsafe fn Bullet_Explodes(this: *mut Self, mut forced: bool) {",
    "pub unsafe fn Factories" if False else "pub unsafe fn Bullets_107_get_mut()",
    "pub unsafe fn Anims_103_get_mut()",
    "pub unsafe fn GameActive_69_get_mut()",
    "pub unsafe fn ScenarioInit_70_get_mut()",
    "pub unsafe fn Map_81_get_mut()",
)


def replace_once(text, old, new, what):
    if old not in text:
        raise SystemExit("patch_bullet_output: block not found: %s" % what)
    if text.count(old) != 1:
        raise SystemExit("patch_bullet_output: block not unique: %s" % what)
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_bullet_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for marker in SHAPE:
        if marker not in text:
            raise SystemExit("patch_bullet_output: shape marker missing: %r" % marker)

    # 1. Base prefixes.
    text = replace_once(text, "pub struct ObjectClass {\n    pub IsDown: u32,",
                        "pub struct ObjectClass {\n" + ABSTRACT_FIELDS + "    pub IsDown: u32,", "ObjectClass prefix")
    text = replace_once(text, "pub struct TechnoClass {\n    pub House: *mut HouseClass,",
                        "pub struct TechnoClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + "    pub House: *mut HouseClass,", "TechnoClass prefix")
    text = replace_once(text, "pub struct InfantryClass {\n    pub Class: *mut InfantryTypeClass,",
                        "pub struct InfantryClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub Class: *mut InfantryTypeClass,", "InfantryClass prefix")
    text = replace_once(text, "pub struct AircraftClass {\n    pub LayerResult: LayerType,",
                        "pub struct AircraftClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub LayerResult: LayerType,", "AircraftClass prefix")
    text = replace_once(text, "pub struct VesselClass {}",
                        "pub struct VesselClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "}", "VesselClass prefix")
    text = replace_once(text, "pub struct BuildingClass {\n    pub Class: *mut BuildingTypeClass,",
                        "pub struct BuildingClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub Class: *mut BuildingTypeClass,", "BuildingClass prefix")
    text = replace_once(text, "pub struct UnitClass {}",
                        "pub struct UnitClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub Dummy: u8,\n}", "UnitClass prefix")
    text = replace_once(text, "pub struct AnimClass {\n    pub Type: AnimType,",
                        "pub struct AnimClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + "    pub Type: AnimType,", "AnimClass prefix")
    text = replace_once(text, "pub struct BulletClass {\n    pub IsDown: u32,",
                        "pub struct BulletClass {\n" + ABSTRACT_FIELDS + "    pub IsDown: u32,", "BulletClass prefix")
    text = replace_once(text, "    pub Class: CCPtr_BulletTypeClass_,",
                        "    pub Fly: FlyClass,\n    pub Fuse: FuseClass,\n    pub Class: CCPtr_BulletTypeClass_,", "BulletClass Fly/Fuse placement")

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
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).Class).write(std::ptr::null_mut());\n        FacingClass::construct_2(&raw mut (*this).PrimaryFacing, x);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n        (&raw mut (*this).Class).write(std::ptr::null_mut());\n        FacingClass::construct_2(&raw mut (*this).PrimaryFacing, x);", "InfantryClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).LayerResult).write(LayerType_LAYER_TOP);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n        (&raw mut (*this).LayerResult).write(LayerType_LAYER_TOP);", "AircraftClass construct_1 base")
    text = replace_once(text,
        "impl VesselClass {\n    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {}",
        "impl VesselClass {\n    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n    }", "VesselClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).Class).write(std::ptr::null_mut());\n        (&raw mut (*this).StructId).write(-1_i32);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n        (&raw mut (*this).Class).write(std::ptr::null_mut());\n        (&raw mut (*this).StructId).write(-1_i32);", "BuildingClass construct_1 base")
    # UnitClass has no impl in the normalized output; add one with construct_1.
    text = replace_once(text, "impl Default for UnitClass {",
        "impl UnitClass {\n    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n    }\n}\nimpl Default for UnitClass {", "UnitClass construct_1")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).Type).write(AnimType_ANIM_NONE);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectClass::construct_1(this as *mut ObjectClass, x);\n        (&raw mut (*this).Type).write(AnimType_ANIM_NONE);", "AnimClass construct_1 base")
    text = replace_once(text,
        "        mut loop_: c_char,\n    ) {\n        (&raw mut (*this).Type).write(animnum);",
        "        mut loop_: c_char,\n    ) {\n        ObjectClass::construct_2(this as *mut ObjectClass, RTTIType_RTTI_ANIM, unsafe { AnimPoolClass::ID(&raw const (*Anims_103_get_mut()), this) });\n        (&raw mut (*this).Type).write(animnum);", "AnimClass construct_2 base")
    text = replace_once(text,
        "        mut speed: i32,\n    ) {\n        (&raw mut (*this).Class).write(",
        "        mut speed: i32,\n    ) {\n        ObjectClass::construct_2(this as *mut ObjectClass, RTTIType_RTTI_BULLET, unsafe { BulletPoolClass::ID(&raw const (*Bullets_107_get_mut()), this) });\n        FlyClass::construct_default(&raw mut (*this).Fly);\n        FuseClass::construct_default(&raw mut (*this).Fuse);\n        (&raw mut (*this).Class).write(", "BulletClass construct_2 bases")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        CCPtr_BulletTypeClass_::construct_1(&raw mut (*this).Class, x);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectClass::construct_1(this as *mut ObjectClass, x);\n        FlyClass::construct_1(&raw mut (*this).Fly, x);\n        FuseClass::construct_1(&raw mut (*this).Fuse, x);\n        CCPtr_BulletTypeClass_::construct_1(&raw mut (*this).Class, x);", "BulletClass construct_1 bases")

    # 3. Fly/Fuse default constructors.
    text = replace_once(text,
        "impl FlyClass {\n    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {",
        "impl FlyClass {\n    pub unsafe fn construct_default(this: *mut Self) {\n        (&raw mut (*this).SpeedAccum).write(0_u32);\n        (&raw mut (*this).SpeedAdd).write(MPHType_MPH_IMMOBILE);\n    }\n    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {", "FlyClass construct_default")
    text = replace_once(text,
        "impl FuseClass {\n    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {",
        "impl FuseClass {\n    pub unsafe fn construct_default(this: *mut Self) {\n        (&raw mut (*this).Timer).write(0_u8);\n        (&raw mut (*this).Arming).write(0_u8);\n        (&raw mut (*this).HeadTo).write(0_u32);\n        (&raw mut (*this).Proximity).write(0_i16);\n    }\n    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {", "FuseClass construct_default")

    # 4. BulletClass::destroy, inserted before Occupy_List.
    destroy_fn = "    pub unsafe fn destroy(this: *mut Self) {" + DESTROY_BODY + "    }\n"
    text = replace_once(text, "unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {",
                        destroy_fn + "pub unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {", "destroy insertion")

    # 5. delete this sites.
    text, n = re.subn(
        r"\{\s*\n\s*let mut __p = \(self as \*mut BulletClass\);\s*\n\s*if !__p\.is_null\(\) \{\s*\n\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\n\s*\}\s*\n\s*\};",
        "BulletClass::destroy(self as *mut BulletClass);\n                            BulletClass::operator_delete(self as *mut BulletClass as *mut c_void);",
        text)
    if n < 2:
        raise SystemExit("patch_bullet_output: delete-this sites not found (%d)" % n)

    # 6a. Fly/Fuse nested subobject calls.
    text, n_fly = re.subn(r"FlyClass::(\w+)\(\(self as \*mut BulletClass\)", r"FlyClass::\1(&raw mut (*self).Fly", text)
    text, n_fuse = re.subn(r"FuseClass::(\w+)\(\(self as \*mut BulletClass\)", r"FuseClass::\1(&raw mut (*self).Fuse", text)
    text, n_fly2 = re.subn(r"FlyClass::(\w+)\(this as \*mut BulletClass\)", r"FlyClass::\1(&raw mut (*this).Fly)", text)
    text, n_fuse2 = re.subn(r"FuseClass::(\w+)\(this\)", r"FuseClass::\1(&raw mut (*this).Fuse)", text)
    text, n_fuse3 = re.subn(r"FuseClass::(\w+)\(\(this as \*mut BulletClass\)", r"FuseClass::\1(&raw mut (*this).Fuse", text)
    if n_fly + n_fuse + n_fly2 + n_fuse2 + n_fuse3 < 4:
        raise SystemExit("patch_bullet_output: Fly/Fuse nested calls not found")

    # 6b0. cast_const() forms first (a cast cannot be followed by a method call).
    for base in ("AbstractClass", "ObjectClass", "TechnoClass"):
        text, _n = re.subn(r"(%s::\w+)\(this\)\.cast_const\(\)" % base, r"\1(this as *const %s)" % base, text)
        text, _n = re.subn(r"(%s::\w+)\(\(self as \*const BulletClass\)\.cast_const\(\)\)" % base,
                           r"\1(((self as *const BulletClass) as *const %s).cast_const())" % base, text)
        text, _n = re.subn(r"(%s::\w+)\(\(self as \*mut BulletClass\)\.cast_const\(\)\)" % base,
                           r"\1(((self as *mut BulletClass) as *mut %s).cast_const())" % base, text)
        text, _n = re.subn(r"(%s::\w+)\(\(self as \*const AnimClass\)\.cast_const\(\)\)" % base,
                           r"\1(((self as *const AnimClass) as *const %s).cast_const())" % base, text)
    # 6b. Derived-to-base casts (Abstract/Object/Techno on this/self).
    for base in ("AbstractClass", "ObjectClass", "TechnoClass"):
        text, _n = re.subn(r"(?:%s::\w+)\(this([,)])" % base,
                           lambda m: m.group(0).replace("(this", "(this as *mut " + base, 1) if False else m.group(0), text)
    # The lambda above is a no-op guard; do the real rewrites with replacements:
    text, na = re.subn(r"(AbstractClass::\w+)\(this([,)])", r"\1(this as *mut AbstractClass\2", text)
    text, na2 = re.subn(r"(AbstractClass::\w+)\(this\)", r"\1(this as *mut AbstractClass)", text)
    text, no = re.subn(r"(ObjectClass::\w+)\(this([,)])", r"\1(this as *mut ObjectClass\2", text)
    text, no2 = re.subn(r"(ObjectClass::\w+)\(this\)", r"\1(this as *mut ObjectClass)", text)
    text, nt = re.subn(r"(TechnoClass::\w+)\(this([,)])", r"\1(this as *mut TechnoClass\2", text)
    # self casts in BulletClass/AnimClass bodies.
    text, ns = re.subn(r"(AbstractClass::\w+)\(\(self as \*mut BulletClass\)", r"\1((self as *mut BulletClass) as *mut AbstractClass", text)
    text, ns2 = re.subn(r"(AbstractClass::\w+)\(\(self as \*const BulletClass\)", r"\1((self as *const BulletClass) as *const AbstractClass", text)
    text, ns3 = re.subn(r"(ObjectClass::\w+)\(\(self as \*mut BulletClass\)", r"\1((self as *mut BulletClass) as *mut ObjectClass", text)
    text, ns4 = re.subn(r"(ObjectClass::\w+)\(\(self as \*const BulletClass\)", r"\1((self as *const BulletClass) as *const ObjectClass", text)
    # ptr casts (operator new Set_Active).
    text, np1 = re.subn(r"(AbstractClass::\w+)\(&raw mut \(\*\(ptr as \*mut BulletClass\)\)\)", r"\1(&raw mut (*(ptr as *mut AbstractClass)))", text)
    text, np2 = re.subn(r"(AbstractClass::\w+)\(&raw mut \(\*\(ptr as \*mut AnimClass\)\)\)", r"\1(&raw mut (*(ptr as *mut AbstractClass)))", text)
    # Payback casts for Abstract queries.
    text, npay = re.subn(r"AbstractClass::(\w+)\(&raw const \(\*self\.Payback\)\)", r"AbstractClass::\1(&raw const (*((self).Payback as *mut AbstractClass)))", text)
    text, npay2 = re.subn(r"AbstractClass::(\w+)\(&raw const \(\*\(\*this\)\.Payback\)\)", r"AbstractClass::\1(&raw const (*(((*this).Payback) as *mut AbstractClass)))", text)
    if na + na2 + no + no2 + nt + ns + ns2 + ns3 + ns4 + np1 + np2 + npay + npay2 < 10:
        raise SystemExit("patch_bullet_output: base casts not found")

    # 7. Widen pool storage (u64 elements keep slot bases 8-aligned: the
    # translated structs carry pointer fields at 8-aligned offsets).
    text, n = re.subn(r"\[\[u8; \d+\]; 32\]", "[[u64; 128]; 32]", text)
    text, n0 = re.subn(r"\[0_u8; \d+\](?=; 32\])", "[0_u64; 128]", text)
    text, ndum = re.subn(r"\[u8; \d+\](?=[^\[]*AnimDummyStorage)", "[u64; 128]", text)
    text, ndum2 = re.subn(r"(AnimDummyStorage_\d+_SyncCell\(unsafe \{\s*)\[0_u8; \d+\]", r"\1[0_u64; 128]", text)
    text, n1 = re.subn(r"\[0_u8; \d+\](?=[;\n])", lambda m: m.group(0), text)
    if n < 1:
        raise SystemExit("patch_bullet_output: pool storage not found")

    text, nslot = re.subn(r"\.as_mut_ptr\(\)\)\s*\.cast_const\(\)\)", ".as_mut_ptr() as *const u8))", text)
    if nslot != 2:
        raise SystemExit("patch_bullet_output: slot index casts %d != 2" % nslot)
    text = text.replace("[u8; 216]", "[u64; 128]")

    # 7b. Prefixed structs carry StubTypeObj (not Copy); drop Copy derives.
    for sname in ("TechnoClass", "InfantryClass", "AircraftClass", "VesselClass", "BuildingClass", "UnitClass"):
        text = replace_once(text, "#[derive(Copy, Clone)]\npub struct " + sname + " {",
                            "#[derive(Clone)]\npub struct " + sname + " {", sname + " derive")

    # 1b. Type-class and Map hierarchy prefixes.
    ABSTRACT_TYPE_FIELDS = """    pub ID: i32,
    pub RTTI: RTTIType,
"""
    OBJECT_TYPE_FIELDS = """    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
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
    text = replace_once(text, "pub struct ObjectTypeClass {\n    pub GraphicName: [c_char; 16],",
                        "pub struct ObjectTypeClass {\n" + ABSTRACT_TYPE_FIELDS + "    pub GraphicName: [c_char; 16],", "ObjectTypeClass prefix")
    text = replace_once(text, "pub struct TechnoTypeClass {}",
                        "pub struct TechnoTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "}", "TechnoTypeClass prefix")
    text = replace_once(text, "pub struct BulletTypeClass {\n    pub IsHigh: u32,",
                        "pub struct BulletTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub IsHigh: u32,", "BulletTypeClass prefix")
    text = replace_once(text, "pub struct AnimTypeClass {\n    pub Type: AnimType,",
                        "pub struct AnimTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub Type: AnimType,", "AnimTypeClass prefix")
    text = replace_once(text, "pub struct OverlayTypeClass {\n    pub IsHigh: u32,",
                        "pub struct OverlayTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub IsHigh: u32,", "OverlayTypeClass prefix")
    text = replace_once(text, "pub struct InfantryTypeClass {\n    pub IsDog: u32,",
                        "pub struct InfantryTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub IsDog: u32,", "InfantryTypeClass prefix")
    text = replace_once(text, "pub struct BuildingTypeClass {\n    pub WidthVal: i32,",
                        "pub struct BuildingTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub WidthVal: i32,", "BuildingTypeClass prefix")
    text = replace_once(text, "pub struct DisplayClass {\n    pub MapCellCalls: i32,",
                        "pub struct DisplayClass {\n" + RADAR_FIELDS + "    pub MapCellCalls: i32,", "DisplayClass prefix")
    text = replace_once(text, "pub struct MapClass {\n    pub NearbyResult: i16,",
                        "pub struct MapClass {\n" + RADAR_FIELDS + DISPLAY_FIELDS + "    pub NearbyResult: i16,", "MapClass prefix")
    # Type-class ctor chain: ObjectTypeClass construct_1 calls AbstractTypeClass.
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {\n        (&raw mut (*this).GraphicName).write([0; 16]);",
        "pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {\n        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, _a0);\n        (&raw mut (*this).GraphicName).write([0; 16]);", "ObjectTypeClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {}",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectTypeClass::construct_1(this as *mut ObjectTypeClass, x);\n    }", "TechnoTypeClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).IsHigh).write(0_u32);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectTypeClass::construct_1(this as *mut ObjectTypeClass, x);\n        (&raw mut (*this).IsHigh).write(0_u32);", "BulletTypeClass construct_1 base")
    # Map hierarchy casts on the Map global.
    text, nmap1 = re.subn(r"(DisplayClass::\w+\()\s*&raw mut \(\*Map_81_get_mut\(\)\)", r"\1&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut DisplayClass))", text)
    text, nmap2 = re.subn(r"(RadarClass::\w+\()\s*&raw mut \(\*Map_81_get_mut\(\)\)", r"\1&raw mut (*(Map_81_get_mut() as *mut MapClass as *mut RadarClass))", text)
    text, nmap3 = re.subn(r"(DisplayClass::\w+\()\s*&raw const \(\*Map_81_get_mut\(\)\)", r"\1&raw const (*(Map_81_get_mut() as *mut MapClass as *const DisplayClass))", text)
    text, nmap4 = re.subn(r"(RadarClass::\w+\()\s*&raw const \(\*Map_81_get_mut\(\)\)", r"\1&raw const (*(Map_81_get_mut() as *mut MapClass as *const RadarClass))", text)
    if nmap1 + nmap2 + nmap3 + nmap4 < 4:
        raise SystemExit("patch_bullet_output: Map casts not found")
    # CC_Draw_Shape first-arg and _object lets: BulletClass* -> ObjectClass*.
    text, ncc = re.subn(r"(CC_Draw_Shape_\d+\()\s*\(self as \*const BulletClass\)", r"\1((self as *const BulletClass) as *const ObjectClass)", text)
    text, ncc2 = re.subn(r"let _object: \*const ObjectClass = \(self as \*const BulletClass\);", "let _object: *const ObjectClass = (self as *const BulletClass) as *const ObjectClass;", text)
    text, ncc3 = re.subn(r"let _object: \*const ObjectClass = \(self as \*mut BulletClass\);", "let _object: *const ObjectClass = (self as *mut BulletClass) as *const ObjectClass;", text)
    text, ncc4 = re.subn(r"let _object: \*const ObjectClass = \(this as \*mut BulletClass\);", "let _object: *const ObjectClass = (this as *mut BulletClass) as *const ObjectClass;", text)
    # Detach Payback compare: ObjectClass* == TechnoClass*.
    text, ndet = re.subn(r"\(obj\) == \(self\.Payback\)", "(obj) == ((self).Payback as *mut ObjectClass)", text)
    text, ndet2 = re.subn(r"\(obj\) == \(\(\*this\)\.Payback\)", "(obj) == (((*this).Payback) as *mut ObjectClass)", text)
    if ncc + ncc2 + ncc3 + ncc4 < 2:
        raise SystemExit("patch_bullet_output: CC_Draw casts not found")

    # 6c. Remaining derived-to-base sites + fixed copy multiply.
    text, narm = re.subn(r"(FuseClass::\w+\()\s*\(self as \*mut BulletClass\)", r"\1&raw mut (*self).Fuse", text)
    text, narm2 = re.subn(r"(FlyClass::\w+\()\s*\(self as \*mut BulletClass\)", r"\1&raw mut (*self).Fly", text)
    text, natt = re.subn(r"(AnimClass::Attach_To\(&raw mut \(\*anim\), )\(self as \*mut BulletClass\)", r"\1((self as *mut BulletClass) as *mut ObjectClass)", text)
    text, ntc = re.subn(r"&raw const \(\*\(unsafe \{\s*CellClass::Cell_Techno\(&raw const \(\*cellptr\), 0, 0\)\s*\}\)\)",
                        "&raw const (*(unsafe { CellClass::Cell_Techno(&raw const (*cellptr), 0, 0) } as *mut TechnoClass as *const ObjectClass))", text)
    text, ntd = re.subn(r"(ObjectClass::Take_Damage\()\s*&raw mut \(\*object\)", r"\1&raw mut (*(object as *mut ObjectClass))", text)
    text, ncc5 = re.subn(r"(ObjectClass::Center_Coord\()\s*&raw const \(\*\(unsafe \{ As_Vessel_\d+\(\(\*this\)\.TarCom, true\) \}\)\)",
                         r"\1&raw const (*(unsafe { As_Vessel_117((*this).TarCom, true) } as *mut VesselClass as *const ObjectClass))", text)
    text = replace_once(text,
        "return &(*(unsafe { CCPtr_BulletTypeClass_::operator_deref(&raw const self.Class) }));",
        "return &(*(unsafe { CCPtr_BulletTypeClass_::operator_deref(&raw const self.Class) } as *const BulletTypeClass as *const ObjectTypeClass));",
        "Class_Of cast")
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
    if narm + narm2 + natt + ntc + ntd + ncc5 < 3:
        raise SystemExit("patch_bullet_output: late casts not found")

    # Render const_cast write behind *const this.
    text = replace_once(text,
        "(*this).IsToDisplay = (false as u32);\n                if (unsafe { MapClass::Coord_To_Pixel(" if False else "const_cast<ObjectClass*>(this)->IsToDisplay = false;",
        "const_cast<ObjectClass*>(this)->IsToDisplay = false;", "placeholder-noop") if False else text
    text, nren = re.subn(r"\(\*this\)\.IsToDisplay = \(false as u32\);\s*\n(\s*)if \(unsafe \{\s*DisplayClass::Coord_To_Pixel\(",
                         r"(*(this as *mut ObjectClass)).IsToDisplay = (false as u32);\n\1if (unsafe { DisplayClass::Coord_To_Pixel(", text, count=1)
    if nren != 1:
        raise SystemExit("patch_bullet_output: Render const_cast write not found")

    text, nreg = re.subn(r"BulletPoolClass::Raw_Ptr\(\s*&raw const \(\*Bullets_107_get_mut\(\)\),\s*val,\s*\)",
                         "BulletPoolClass::Raw_Ptr(&raw const (*Bullets_107_get_mut()), val) as *mut ObjectClass", text)
    if nreg < 1:
        raise SystemExit("patch_bullet_output: Registry_Find cast not found")

    # AbstractClass(rtti,id) leaves IsActive to operator new's Set_Active
    # (shipped init list omits it; cpp2rust zero-writes every field).
    text = replace_once(text,
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).RTTI).write(rtti);\n        (&raw mut (*this).ID).write(id);\n        (&raw mut (*this).Coord).write(4294967295_u32);\n        (&raw mut (*this).Height).write(0);\n        (&raw mut (*this).IsActive).write(0_u32);\n        (&raw mut (*this).IsRecentlyCreated).write(0_u32);",
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).RTTI).write(rtti);\n        (&raw mut (*this).ID).write(id);\n        (&raw mut (*this).Coord).write(4294967295_u32);\n        (&raw mut (*this).Height).write(0);",
        "AbstractClass construct_2 IsActive")

    # ObjectClass(rtti,id) default-constructs StubTypeObj (cpp2rust drops it
    # in construct_2); without this, reused pool slots leak stale ImageData.
    text = replace_once(text,
        "AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);\n        (&raw mut (*this).IsDown).write(0_u32);",
        "AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);\n        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, std::ptr::null());\n        (&raw mut (*this).IsDown).write(0_u32);",
        "ObjectClass StubTypeObj construct")
    # `new AnimClass` lowered to Box::leak bypasses the pool operator new;
    # restore pool allocation with the C++ null-skip-construction guard.
    text, nanim = re.subn(
        r"(let mut __p: \*mut AnimClass = )Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);(\s*)AnimClass::construct_2\((\s*__p,.*?)\);(\s*)(__p)",
        r"\1(AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);\2if !__p.is_null() { AnimClass::construct_2(\3); }\4\5",
        text, flags=re.S)
    if nanim != 4:
        raise SystemExit("patch_bullet_output: AnimClass new sites %d != 4" % nanim)

    # StubMapCells: [CellClass; 16384] by value overflows debug stacks;
    # box the cell storage (getters coerce &Box to &slice).
    text = text.replace("&'static [CellClass; 16384]", "&'static [CellClass]")
    text = text.replace("&'static mut [CellClass; 16384]", "&'static mut [CellClass]")
    text, ncell = re.subn(r"\[CellClass; 16384\]", "Box<[CellClass]>", text)
    text, ncellinit = re.subn(
        r"unsafe fn __static_init_StubMapCells_\d+\(\)[^\{]*\{.*?std::array::from_fn.*?\n    \}\)\n\}",
        "unsafe fn __static_init_StubMapCells_76() -> StubMapCells_76_SyncCell<Box<[CellClass]>> {\n    StubMapCells_76_SyncCell(vec![CellClass::default(); 16384].into_boxed_slice())\n}",
        text, flags=re.S)
    text = text.replace("*StubMapCells_76_get();", "let _ = StubMapCells_76_get().len();")
    if ncell < 2 or ncellinit != 1:
        raise SystemExit("patch_bullet_output: StubMapCells boxing failed (%d,%d)" % (ncell, ncellinit))

    # 8. Publish BulletClass private fields.
    for field in ("    Payback: *mut TechnoClass,", "    PrimaryFacing: FacingClass,",
                  "    IsToAnimate: u32,", "    IsLocked: u32,", "    TarCom: i32,",
                  "    MaxSpeed: i32,", "    Warhead: WarheadType,", "    SaveLoadPadding: [u8; 32],"):
        text = replace_once(text, field, "    pub " + field.strip(), field)
    # Publish the &self-style BulletClass methods (normalizer drops pub).
    for sig in ("unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
                "unsafe fn AI(&mut self) {",
                "unsafe fn Draw_It(&self, mut x: i32, mut y: i32, window: WindowNumberType) {",
                "unsafe fn Detach(&mut self, target: i32, all: bool) {",
                "unsafe fn Unlimbo(&mut self, mut coord: u32, mut dir: u8) -> bool {",
                "unsafe fn Target_Coord(&self) -> u32 {",
                "unsafe fn Sort_Y(&self) -> u32 {",
                "unsafe fn In_Which_Layer(&self) -> LayerType {",
                "unsafe fn Assign_Target(&mut self, target: i32) {",
                "unsafe fn Class_Of(&self) -> *const ObjectTypeClass {",
                "unsafe fn Overlap_List(&self) -> *const i16 {"):
        text = replace_once(text, sig, "pub " + sig, sig)

    # FlyClass private fields published for the crate snapshot.
    text = replace_once(text, "    SpeedAccum: u32,", "    pub SpeedAccum: u32,", "SpeedAccum pub")
    text = replace_once(text, "    SpeedAdd: MPHType,", "    pub SpeedAdd: MPHType,", "SpeedAdd pub")

    if "Box::from_raw" in text:
        raise SystemExit("patch_bullet_output: a Box::from_raw survived the patch")
    if "pub unsafe fn destroy" not in text:
        raise SystemExit("patch_bullet_output: destroy missing")

    dst.write_text(text)
    print("patch_bullet_output: base prefixes, ctor chain, destroy, delete-this, nested Fly/Fuse, casts, pool slots")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
