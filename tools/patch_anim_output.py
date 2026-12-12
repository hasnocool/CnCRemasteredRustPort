#!/usr/bin/env python3
"""Apply the closure-specific fixes the `AnimClass` translation needs.

The translator's raw output (after normalize) drops base-class fields and
base-ctor calls for the Abstract/Object hierarchy and the StageClass
secondary base, drops ~AnimClass entirely, lowers `new` to Box::leak
and `delete this` to a Box drop, and mis-numbers the 4-arg constructor
at the `new` sites (construct_3 calls vs construct_2 definition).
Every rewrite is asserted against the exact block cpp2rust emitted.

1. Base prefixes: Abstract fields into ObjectClass; Abstract+Object into
   TechnoClass and AnimClass; Abstract+Object+Techno into Infantry/
   Aircraft/Vessel/Building/Unit; nested StageClass subobject in
   AnimClass (secondary base; Stage calls rewritten to the subobject).
2. Base-ctor calls restored at each construct head (the cascade reaches
   AbstractClass once); StageClass default ctor restored.
3. AnimClass::destroy hand-restored from the shipped ~AnimClass body
   (cpp2rust drops the destructor).
4. `delete this` sites restored to destroy + operator_delete (pool
   free); `new AnimClass`/`new SmudgeClass` sites restored to pool
   operator new + guarded construction.
5. Derived-to-base casts restored; ObjectClass::Render dispatches
   Draw_It to AnimClass for RTTI_ANIM (cpp2rust de-virtualises the
   stub's virtual call to the ObjectClass no-op).
6. Pool slot storage widened (Rust structs are larger than C++ sizeof).
7. AnimClass private fields and &self methods published.

Usage: patch_anim_output.py IN.rs OUT.rs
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
        if (*GameActive_72_get_mut()) {
            if (unsafe { Target_Legal_121((*this).xObject) }
                && !(unsafe { As_Object_123((*this).xObject, true) }).is_null())
            {
                let to: *mut ObjectClass = (unsafe { As_Object_123((*this).xObject, true) });
                (unsafe {
                    DisplayClass::Remove(
                        &raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass)),
                        this as *const ObjectClass,
                        (unsafe { (*(this).cast_const()).In_Which_Layer() }),
                    )
                });
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { AnimPoolClass::Count(&raw const (*Anims_106_get_mut())) }))
                {
                    'for_body: {
                        let other: *mut AnimClass = (unsafe {
                            AnimPoolClass::Ptr(&raw const (*Anims_106_get_mut()), index)
                        });
                        if ((other) != (this)) && (((*other).xObject) == ((*this).xObject)) {
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
                if ((index)
                    == (unsafe { AnimPoolClass::Count(&raw const (*Anims_106_get_mut())) }))
                {
                    (unsafe { ObjectClass::Fire_Out(to) });
                    if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*to)) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe { ObjectClass::Mark(to, MarkType_MARK_OVERLAP_UP) });
                    }
                    (*to).IsAnimAttached = (false as u32);
                    if (((unsafe { ObjectClass::In_Which_Layer(&raw const (*to)) }) as i32)
                        == (LayerType_LAYER_GROUND as i32))
                    {
                        (unsafe { ObjectClass::Mark(to, MarkType_MARK_OVERLAP_DOWN) });
                    }
                }
                (*this).Coord = (unsafe {
                    Coord_Add_34(
                        ObjectClass::Center_Coord(&raw const (*to)),
                        (*this).Coord,
                    )
                });
                (*this).xObject = (0 as i32);
            }
            (unsafe { ObjectClass::Limbo(this as *mut ObjectClass) });
        }
        (*this).xObject = (0 as i32);
        (unsafe {
            CCPtr_AnimTypeClass_::operator_assign_10(&raw mut (*this).Class, std::ptr::null_mut())
        });
        (*this).ID = -1;"""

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
    "pub struct StageClass {",
    "pub struct CDTimerClass_FrameTimerClass_ {",
    "pub struct SmudgeClass {",
    "pub unsafe fn construct_2(\n        this: *mut Self,\n        mut animnum: AnimType,",
    "pub unsafe fn operator_new_5(mut _a0: usize) -> *mut c_void {",
    "pub unsafe fn Anims_106_get_mut()",
    "pub unsafe fn GameActive_72_get_mut()",
    "pub unsafe fn Map_84_get_mut()",
    "pub unsafe fn AnimTypes_119_get_mut()",
)


def replace_once(text, old, new, what):
    if old not in text:
        raise SystemExit("patch_anim_output: block not found: %s" % what)
    if text.count(old) != 1:
        raise SystemExit("patch_anim_output: block not unique: %s" % what)
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_anim_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for marker in SHAPE:
        if marker not in text:
            raise SystemExit("patch_anim_output: shape marker missing: %r" % marker)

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
    text = replace_once(text, "pub struct AnimClass {\n    pub IsDown: u32,",
                        "pub struct AnimClass {\n" + ABSTRACT_FIELDS + "    pub IsDown: u32,", "AnimClass Abstract prefix")
    text = replace_once(text, "    Class: CCPtr_AnimTypeClass_,",
                        "    pub Stage: StageClass,\n    Class: CCPtr_AnimTypeClass_,", "AnimClass Stage placement")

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
    text = replace_once(text, "pub struct AnimTypeClass {\n    pub IsNormalized: u32,",
                        "pub struct AnimTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub IsNormalized: u32,", "AnimTypeClass prefix")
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
    text = replace_once(text, "impl Default for UnitClass {",
        "impl UnitClass {\n    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n    }\n}\nimpl Default for UnitClass {", "UnitClass construct_1")
    text = replace_once(text,
        "    ) {\n        (&raw mut (*this).Class).write(\n            (unsafe {\n                AnimTypeHeap::Ptr(",
        "    ) {\n        ObjectClass::construct_2(this as *mut ObjectClass, RTTIType_RTTI_ANIM, unsafe { AnimPoolClass::ID(&raw const (*Anims_106_get_mut()), this) });\n        StageClass::construct_default(&raw mut (*this).Stage);\n        (&raw mut (*this).Class).write(\n            (unsafe {\n                AnimTypeHeap::Ptr(", "AnimClass construct_2 bases")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        CCPtr_AnimTypeClass_::construct_1(&raw mut (*this).Class, x);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectClass::construct_1(this as *mut ObjectClass, x);\n        StageClass::construct_1(&raw mut (*this).Stage, x);\n        CCPtr_AnimTypeClass_::construct_1(&raw mut (*this).Class, x);", "AnimClass construct_1 bases")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {\n        (&raw mut (*this).GraphicName).write([0; 16]);",
        "pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {\n        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, _a0);\n        (&raw mut (*this).GraphicName).write([0; 16]);", "ObjectTypeClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {}",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        ObjectTypeClass::construct_1(this as *mut ObjectTypeClass, x);\n    }", "TechnoTypeClass construct_1 base")
    # AbstractClass(rtti,id) leaves IsActive to operator new's Set_Active.
    text = replace_once(text,
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).RTTI).write(rtti);\n        (&raw mut (*this).ID).write(id);\n        (&raw mut (*this).Coord).write(4294967295_u32);\n        (&raw mut (*this).Height).write(0);\n        (&raw mut (*this).IsActive).write(0_u32);\n        (&raw mut (*this).IsRecentlyCreated).write(0_u32);",
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).RTTI).write(rtti);\n        (&raw mut (*this).ID).write(id);\n        (&raw mut (*this).Coord).write(4294967295_u32);\n        (&raw mut (*this).Height).write(0);",
        "AbstractClass construct_2 IsActive")
    text = replace_once(text,
        "AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);\n        (&raw mut (*this).IsDown).write(0_u32);",
        "AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);\n        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, std::ptr::null());\n        (&raw mut (*this).IsDown).write(0_u32);",
        "ObjectClass StubTypeObj construct")

    # 2b. StageClass default constructor (normalizer drops it).
    text = replace_once(text,
        "impl StageClass {\n    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {",
        "impl StageClass {\n    pub unsafe fn construct_default(this: *mut Self) {\n        (&raw mut (*this).Stage).write(0_u32);\n        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u64);\n        (&raw mut (*this).Rate).write(0);\n    }\n    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {", "StageClass construct_default")

    # 3. AnimClass::destroy, inserted before Occupy_List.
    destroy_fn = "    pub unsafe fn destroy(this: *mut Self) {" + DESTROY_BODY + "    }\n"
    text = replace_once(text, "unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {",
                        destroy_fn + "pub unsafe fn Occupy_List(&self, _a0: bool) -> *const i16 {", "destroy insertion")

    # 4a. delete this sites (self).
    text, n = re.subn(
        r"\{\s*\n\s*let mut __p = \(self as \*mut AnimClass\);\s*\n\s*if !__p\.is_null\(\) \{\s*\n\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\n\s*\}\s*\n\s*\};",
        "AnimClass::destroy(self as *mut AnimClass);\n                            AnimClass::operator_delete(self as *mut AnimClass as *mut c_void);",
        text)
    if n < 3:
        raise SystemExit("patch_anim_output: delete-this sites not found (%d)" % n)
    # 4b. delete virtual anim site (AI damage path).
    text = replace_once(text,
        """                                {
                                    let mut __p =
                                        (unsafe { As_Animation_122(self.VirtualAnimTarget, true) });
                                    if !__p.is_null() {

                                        ::std::mem::drop(Box::from_raw(__p))
                                    }
                                };""",
        """                                AnimClass::destroy((unsafe { As_Animation_122(self.VirtualAnimTarget, true) }));
                                AnimClass::operator_delete((unsafe { As_Animation_122(self.VirtualAnimTarget, true) }) as *mut c_void);""",
        "virtual anim delete site")

    # 4c. `new` sites lowered to Box::leak bypass the pool operator new;
    # restore pool allocation with the C++ null-skip-construction guard.
    # (cpp2rust mis-numbers the 4-arg ctor at the sites: construct_3.)
    text, nctor = re.subn(r"AnimClass::construct_3\(", "AnimClass::construct_2(", text)
    if nctor != 5:
        raise SystemExit("patch_anim_output: construct_3 sites %d != 5" % nctor)
    text, nanim = re.subn(
        r"(let mut __p: \*mut AnimClass = )Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);(\s*)AnimClass::construct_2\((\s*__p,.*?)\);(\s*)(__p)",
        r"\1(AnimClass::operator_new_5(std::mem::size_of::<AnimClass>()) as *mut AnimClass);\2if !__p.is_null() { AnimClass::construct_2(\3); }\4\5",
        text, flags=re.S)
    if nanim != 5:
        raise SystemExit("patch_anim_output: AnimClass new sites %d != 5" % nanim)
    text, nsm = re.subn(
        r"(let mut __p: \*mut SmudgeClass = )Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);(\s*)SmudgeClass::construct_2\((\s*__p,.*?)\);(\s*)(__p)",
        r"\1(SmudgeClass::operator_new(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass);\2if !__p.is_null() { SmudgeClass::construct_2(\3); }\4\5",
        text, flags=re.S)
    if nsm != 2:
        raise SystemExit("patch_anim_output: SmudgeClass new sites %d != 2" % nsm)

    # 5a. StageClass nested subobject calls.
    text, ns1 = re.subn(r"StageClass::(\w+)\(this, ", r"StageClass::\1(&raw mut (*this).Stage, ", text)
    text, ns2 = re.subn(r"StageClass::(\w+)\(this\)", r"StageClass::\1(&raw mut (*this).Stage)", text)
    text, ns3 = re.subn(r"StageClass::(\w+)\(\(self as \*const AnimClass\)\)", r"StageClass::\1(&raw const self.Stage)", text)
    text, ns4 = re.subn(r"StageClass::(\w+)\(\(self as \*mut AnimClass\)", r"StageClass::\1(&raw mut self.Stage", text)
    text, ns5 = re.subn(r"StageClass::(\w+)\(\(self as \*mut AnimClass\)\)", r"StageClass::\1(&raw mut self.Stage)", text)
    if ns1 + ns2 + ns3 + ns4 + ns5 < 8:
        raise SystemExit("patch_anim_output: Stage nested calls not found (%d)" % (ns1+ns2+ns3+ns4+ns5))

    # 5b. Derived-to-base casts (this/self in AnimClass bodies).
    text, na = re.subn(r"(AbstractClass::\w+)\(this([,)])", r"\1(this as *mut AbstractClass\2", text)
    text, na2 = re.subn(r"(AbstractClass::\w+)\(this\)", r"\1(this as *mut AbstractClass)", text)
    text, no = re.subn(r"(ObjectClass::\w+)\(this([,)])", r"\1(this as *mut ObjectClass\2", text)
    text, no2 = re.subn(r"(ObjectClass::\w+)\(this\)", r"\1(this as *mut ObjectClass)", text)
    text, ns_ = re.subn(r"(ObjectClass::\w+)\(\(self as \*mut AnimClass\)", r"\1((self as *mut AnimClass) as *mut ObjectClass", text)
    text, ns_3 = re.subn(r"(ObjectClass::\w+)\(\(self as \*const AnimClass\)\.cast_const\(\)",
                         r"\1(((self as *const AnimClass) as *const ObjectClass)", text)
    text, ns_2 = re.subn(r"(ObjectClass::\w+)\(\(self as \*const AnimClass\)", r"\1((self as *const AnimClass) as *const ObjectClass", text)
    text, np1 = re.subn(r"(AbstractClass::\w+)\(&raw mut \(\*\(ptr as \*mut AnimClass\)\)\)", r"\1(&raw mut (*(ptr as *mut AbstractClass)))", text)
    if na + na2 + no + no2 + ns_ + ns_2 + ns_3 + np1 < 6:
        raise SystemExit("patch_anim_output: base casts not found (%d)" % (na+na2+no+no2+ns_+ns_2+ns_3+np1))

    # 5c. Map hierarchy casts on the Map global.
    text, nmap1 = re.subn(r"(DisplayClass::\w+\()\s*&raw mut \(\*Map_84_get_mut\(\)\)", r"\1&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut DisplayClass))", text)
    text, nmap2 = re.subn(r"(RadarClass::\w+\()\s*&raw mut \(\*Map_84_get_mut\(\)\)", r"\1&raw mut (*(Map_84_get_mut() as *mut MapClass as *mut RadarClass))", text)
    text, nmap3 = re.subn(r"(DisplayClass::\w+\()\s*&raw const \(\*Map_84_get_mut\(\)\)", r"\1&raw const (*(Map_84_get_mut() as *mut MapClass as *const DisplayClass))", text)
    text, nmap4 = re.subn(r"(RadarClass::\w+\()\s*&raw const \(\*Map_84_get_mut\(\)\)", r"\1&raw const (*(Map_84_get_mut() as *mut MapClass as *const RadarClass))", text)
    if nmap1 + nmap2 + nmap3 + nmap4 < 3:
        raise SystemExit("patch_anim_output: Map casts not found")
    # CC_Draw_Shape first-arg and _object lets: AnimClass* -> ObjectClass*.
    text, ncc = re.subn(r"(CC_Draw_Shape_129\()\s*\(self as \*const AnimClass\)", r"\1((self as *const AnimClass) as *const ObjectClass)", text)
    text, ncc2 = re.subn(r"let _object: \*const ObjectClass = \(self as \*mut AnimClass\);", "let _object: *const ObjectClass = (self as *mut AnimClass) as *const ObjectClass;", text)
    text, ncc2b = re.subn(r"let _object: \*const ObjectClass = \(self as \*const AnimClass\);", "let _object: *const ObjectClass = (self as *const AnimClass) as *const ObjectClass;", text)
    text, ncc3 = re.subn(r"let _object: \*const ObjectClass = \(this as \*mut AnimClass\);", "let _object: *const ObjectClass = (this as *mut AnimClass) as *const ObjectClass;", text)
    if ncc + ncc2 + ncc2b + ncc3 < 1:
        raise SystemExit("patch_anim_output: CC_Draw casts not found")
    text = replace_once(text,
        "return &(*(unsafe { CCPtr_AnimTypeClass_::operator_deref(&raw const self.Class) }));",
        "return &(*(unsafe { CCPtr_AnimTypeClass_::operator_deref(&raw const self.Class) } as *const AnimTypeClass as *const ObjectTypeClass));",
        "Class_Of cast")

    # 5d. ObjectClass::Render virtual Draw_It dispatch (see docstring 5).
    text, nren = re.subn(
        r"\(unsafe \{ ObjectClass::Draw_It\(this as \*mut ObjectClass, x, y, WindowNumberType_WINDOW_TACTICAL\) \}\);",
        """if (((*this).RTTI as i32) == (RTTIType_RTTI_ANIM as i32)) {
                    (unsafe { (*(this as *const AnimClass)).Draw_It(x, y, WindowNumberType_WINDOW_TACTICAL) });
                } else {
                    (unsafe { ObjectClass::Draw_It(this as *mut ObjectClass, x, y, WindowNumberType_WINDOW_TACTICAL) });
                }""",
        text, count=1)
    if nren != 1:
        raise SystemExit("patch_anim_output: Render dispatch not found")

    # AbstractClass queries on AnimClass*/ObjectClass* receivers.
    text, nabs1 = re.subn(r"(AbstractClass::\w+)\(&raw const \(\*virtual_anim\)\)", r"\1(&raw const (*(virtual_anim as *mut AbstractClass)))", text)
    text, nabs2 = re.subn(r"(AbstractClass::\w+)\(&raw const \(\*obj\)\)", r"\1(&raw const (*(obj as *mut AbstractClass)))", text)
    text = replace_once(text,
        """                rawdamage,
                building,
                WarheadType_WARHEAD_FIRE,""",
        """                rawdamage,
                (building as *mut TechnoClass),
                WarheadType_WARHEAD_FIRE,""", "WideArea building cast")
    if nabs1 + nabs2 < 2:
        raise SystemExit("patch_anim_output: Abstract receiver casts not found")

    # AnimClass::Render: shipped const_cast writes IsToDisplay behind a
    # const this. As an &self method the write through a pointer derived
    # from the shared reference is UB in Rust (LLVM caches the load and
    # the store vanishes), so restore the raw-this signature the shipped
    # const_cast implies.
    text = replace_once(text,
        """unsafe fn Render(&self, forced: bool) -> bool {
        ();
        ();
        if (self.Delay != 0) {
            return (false);
        }
        if (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*Map_84_get_mut()),
                (unsafe { self.Center_Coord() }),
            )
        }))
        .IsVisible
        {
            self.IsToDisplay = (true as u32);
        }
        return (unsafe { ObjectClass::Render(((self as *const AnimClass) as *const ObjectClass), forced) });
    }""",
        """pub unsafe fn Render(this: *mut Self, forced: bool) -> bool {
        ();
        ();
        if ((*this).Delay != 0) {
            return (false);
        }
        if (*(unsafe {
            MapClass::operator_index_2(
                &raw mut (*Map_84_get_mut()),
                (unsafe { (*(this).cast_const()).Center_Coord() }),
            )
        }))
        .IsVisible
        {
            (*(this as *mut ObjectClass)).IsToDisplay = (true as u32);
        }
        return (unsafe { ObjectClass::Render(this as *const ObjectClass, forced) });
    }""",
        "AnimClass Render raw-this")

    # Render const_cast write behind *const this (bullet pattern).
    text, nren = re.subn(r"\(\*this\)\.IsToDisplay = \(false as u32\);\s*\n(\s*)if \(unsafe \{\s*DisplayClass::Coord_To_Pixel\(",
                         r"(*(this as *mut ObjectClass)).IsToDisplay = (false as u32);\n\1if (unsafe { DisplayClass::Coord_To_Pixel(", text, count=1)
    if nren != 1:
        raise SystemExit("patch_anim_output: Render const_cast write not found")

    # fixed copy multiply (bullet pattern).
    mul_block = """    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        return (*(unsafe { fixed::operator_mul_assign(&mut (*this), rvalue) }));
    }"""
    mul_body = """    /// `fixed(*this) *= rvalue`, on a copy.
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut copy: fixed = *this;
        fixed::operator_mul_assign(&mut copy, rvalue);
        return copy;
    }"""
    if mul_block in text:
        text = replace_once(text, mul_block, mul_body, "fixed operator_mul")

    # 6. Widen pool storage (u64 elements keep slot bases 8-aligned).
    text, n = re.subn(r"\[\[u8; \d+\]; 32\]", "[[u64; 128]; 32]", text)
    text, n0 = re.subn(r"\[0_u8; \d+\](?=; 32\])", "[0_u64; 128]", text)
    if n < 1:
        raise SystemExit("patch_anim_output: pool storage not found")
    text, nslot = re.subn(r"\.as_mut_ptr\(\)\)\s*\.cast_const\(\)\)", ".as_mut_ptr() as *const u8))", text)

    # 6b. Prefixed structs carry StubTypeObj (not Copy); drop Copy derives.
    for sname in ("TechnoClass", "InfantryClass", "AircraftClass", "VesselClass", "BuildingClass", "UnitClass"):
        text = replace_once(text, "#[derive(Copy, Clone)]\npub struct " + sname + " {",
                            "#[derive(Clone)]\npub struct " + sname + " {", sname + " derive")

    # StubMapCells: box the cell storage (getters coerce &Box to &slice).
    text = text.replace("&'static [CellClass; 16384]", "&'static [CellClass]")
    text = text.replace("&'static mut [CellClass; 16384]", "&'static mut [CellClass]")
    text, ncell = re.subn(r"\[CellClass; 16384\]", "Box<[CellClass]>", text)
    text, ncellinit = re.subn(
        r"unsafe fn __static_init_StubMapCells_\d+\(\)[^\{]*\{.*?std::array::from_fn.*?\n    \}\)\n\}",
        "unsafe fn __static_init_StubMapCells_79() -> StubMapCells_79_SyncCell<Box<[CellClass]>> {\n    StubMapCells_79_SyncCell(vec![CellClass::default(); 16384].into_boxed_slice())\n}",
        text, flags=re.S)
    text = text.replace("*StubMapCells_79_get();", "let _ = StubMapCells_79_get().len();")
    if ncell < 2 or ncellinit != 1:
        raise SystemExit("patch_anim_output: StubMapCells boxing failed (%d,%d)" % (ncell, ncellinit))

    # Publish fixed::Raw and StageClass fields for the crate snapshot.
    text = replace_once(text, "pub struct fixed {\n    Raw: u32,\n}", "pub struct fixed {\n    pub Raw: u32,\n}", "fixed Raw pub")
    for field in ("    Stage: u32,", "    Timer: CDTimerClass_FrameTimerClass_,", "    Rate: i32,"):
        text = replace_once(text, field, "    pub " + field.strip(), "StageClass field " + field)

    # 7. Publish AnimClass private fields.
    for field in ("    Class: CCPtr_AnimTypeClass_,", "    IsToDelete: u32,", "    IsBrandNew: u32,",
                  "    IsInvisible: u32,", "    VisibleFlags: u32,", "    Delay: i32,",
                  "    Accum: fixed,", "    AttachLayer: LayerType,", "    VirtualAnimTarget: i32,",
                  "    KillTime: u64,", "    SaveLoadPadding: [u8; 24],"):
        text = replace_once(text, field, "    pub " + field.strip(), field)
    # Publish the &self-style AnimClass methods (normalizer drops pub).
    for sig in ("unsafe fn Mark(&mut self, mark: MarkType) -> bool {",
                "unsafe fn AI(&mut self) {",
                "unsafe fn Draw_It(&self, mut x: i32, mut y: i32, window: WindowNumberType) {",
                "unsafe fn Detach(&mut self, target: i32, all: bool) {",
                "unsafe fn Sort_Y(&self) -> u32 {",
                "unsafe fn Center_Coord(&self) -> u32 {",

                "unsafe fn In_Which_Layer(&self) -> LayerType {",
                "unsafe fn Overlap_List(&self) -> *const i16 {",
                "unsafe fn Set_Owner(&mut self, owner: HousesType) {",
                "unsafe fn Start(this: *mut Self) {",
                "unsafe fn Middle(this: *mut Self) {",
                "unsafe fn Chain(this: *mut Self) {"):
        text = replace_once(text, sig, "pub " + sig, sig)
    # StageClass default ctor: Timer construct_1 takes u32 (pinned long).
    text = replace_once(text, "CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u64)",
                        "CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0_u32)", "StageClass Timer 0_u32")

    if "Box::from_raw" in text:
        raise SystemExit("patch_anim_output: a Box::from_raw survived the patch")
    if "pub unsafe fn destroy" not in text:
        raise SystemExit("patch_anim_output: destroy missing")

    dst.write_text(text)
    print("patch_anim_output: base prefixes, ctor chain, destroy, delete-this, new sites, Stage nested, casts, pool slots")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
