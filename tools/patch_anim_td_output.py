#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/ANIM.CPP (AnimClass, TD).
Hoists base fields (Abstract->Object->Techno->Building/Unit, AbstractType
->ObjectType->AnimType, Abstract into AnimClass which already carries
Object fields), restores base-ctor calls + dropped default ctors,
nested StageClass subobject, hand-restored ~AnimClass (destroy),
Delete_This pool free, pool `new` sites, Render Draw_It dispatch,
pool storage widening, StubMapCells boxing, VTable unaligned read.
Usage: patch_anim_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def fail(m):
    print(f"patch_anim_td: {m}", file=sys.stderr)
    raise SystemExit(1)


ABSTRACT_FIELDS = """    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
"""

OBJECT_FIELDS = """    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsToDisplay: u32,
    pub IsInLimbo: u32,
    pub IsSelected: u32,
    pub IsSelectedMask: u16,
    pub IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Strength: i16,
    pub SaveLoadPadding_ObjectClass: [u8; 16],
    pub StubTypeObj: ObjectTypeClass,
    pub EnterCellResult: MoveType,
    pub DamageResult: ResultType,
    pub LayerVal: LayerType,
    pub MarkCalls: i32,
    pub MarkForRedrawCalls: i32,
    pub LimboCalls: i32,
    pub UnlimboCalls: i32,
    pub DetachAllCalls: i32,
    pub UnselectAllCalls: i32,
    pub HiddenCalls: i32,
    pub FireOutCalls: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageWarhead: WarheadType,
    pub LastDamageSource: *mut TechnoClass,
"""

TECHNO_FIELDS = """    pub House: *mut HouseClass,
    pub RiskValue: i32,
"""

ABSTRACT_TYPE_FIELDS = """    pub ID: i32,
    pub RTTI: RTTIType,
"""

OBJECT_TYPE_FIELDS = """    pub GraphicName: [c_char; 16],
    pub IsFootprint: u32,
    pub IsSentient: u32,
    pub ImageData: *const c_void,
    pub FixupCoord: u32,
"""

DESTROY_BODY = """
        if (*GameActive_64_get_mut()) {
            if (!((*this).Object).is_null()) {
                let to: *mut ObjectClass = (*this).Object;
                (unsafe {
                    MapClass::Remove(
                        &raw mut (*Map_70_get_mut()),
                        this as *const ObjectClass,
                        (unsafe { (*(this).cast_const()).In_Which_Layer() }),
                    )
                });
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe { AnimPoolClass::Count(&raw const (*Anims_92_get_mut())) }))
                {
                    'for_body: {
                        let other: *mut AnimClass = (unsafe {
                            AnimPoolClass::Ptr(&raw const (*Anims_92_get_mut()), index)
                        });
                        if ((other) != (this)) && (((*other).Object) == (to)) {
                            break 'loop_;
                        }
                    }
                    index.postfix_inc();
                }
                if ((index)
                    == (unsafe { AnimPoolClass::Count(&raw const (*Anims_92_get_mut())) }))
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
                    Coord_Add_31(
                        ObjectClass::Center_Coord(&raw const (*to)),
                        (*this).Coord,
                    )
                });
                (*this).Object = std::ptr::null_mut();
            }
            (unsafe { ObjectClass::Limbo(this as *mut ObjectClass) });
        }"""

CONSTRUCT_0 = """
impl AbstractClass {
    pub unsafe fn construct_0(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 8]);
    }
}
impl ObjectClass {
    pub unsafe fn construct_0(this: *mut Self) {
        AbstractClass::construct_0(this as *mut AbstractClass);
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).IsDown).write(0_u32);
        (&raw mut (*this).IsToDamage).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).IsInLimbo).write(1_u32);
        (&raw mut (*this).IsSelected).write(0_u32);
        (&raw mut (*this).IsSelectedMask).write(0_u16);
        (&raw mut (*this).IsAnimAttached).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(255_i16);
        (&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);
        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, std::ptr::null());
        (&raw mut (*this).EnterCellResult).write(MoveType_MOVE_OK);
        (&raw mut (*this).DamageResult).write(ResultType_RESULT_NONE);
        (&raw mut (*this).LayerVal).write(LayerType_LAYER_GROUND);
        (&raw mut (*this).MarkCalls).write(0);
        (&raw mut (*this).MarkForRedrawCalls).write(0);
        (&raw mut (*this).LimboCalls).write(0);
        (&raw mut (*this).UnlimboCalls).write(0);
        (&raw mut (*this).DetachAllCalls).write(0);
        (&raw mut (*this).UnselectAllCalls).write(0);
        (&raw mut (*this).HiddenCalls).write(0);
        (&raw mut (*this).FireOutCalls).write(0);
        (&raw mut (*this).TakeDamageCalls).write(0);
        (&raw mut (*this).LastDamage).write(0);
        (&raw mut (*this).LastDamageWarhead).write(WarheadType_WARHEAD_NONE);
        (&raw mut (*this).LastDamageSource).write(std::ptr::null_mut());
    }
}
impl StageClass {
    pub unsafe fn construct_0(this: *mut Self) {
        (&raw mut (*this).Stage).write(0_u16);
        (&raw mut (*this).StageTimer).write(0_u8);
        (&raw mut (*this).Rate).write(0_u8);
    }
}
impl AnimClass {
    pub unsafe fn construct_0(this: *mut Self) {
        ObjectClass::construct_0(this as *mut ObjectClass);
        StageClass::construct_0(&raw mut (*this).Stage);
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SortTarget).write(0_u16);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Loops).write(0);
        (&raw mut (*this).IsToDelete).write(0_u32);
        (&raw mut (*this).IsBrandNew).write(0_u32);
        (&raw mut (*this).IsAlternate).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).VisibleFlags).write(0_u32);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Delay).write(0_u8);
        (&raw mut (*this).Accum).write(0_u8);
        (&raw mut (*this).VirtualAnim).write(std::ptr::null_mut());
        (&raw mut (*this).KillTime).write(0_u64);
        (&raw mut (*this).SaveLoadPadding_AnimClass).write([0_u8; 24]);
    }
}

pub unsafe fn CNC_IsTechno_RTTI(rtti: RTTIType) -> bool {
    matches!(rtti, RTTIType_RTTI_INFANTRY | RTTIType_RTTI_UNIT | RTTIType_RTTI_AIRCRAFT | RTTIType_RTTI_BUILDING)
}

"""


def replace_once(text, old, new, what):
    if old not in text:
        fail(f"block not found: {what}")
    if text.count(old) != 1:
        fail(f"block not unique ({text.count(old)}): {what}")
    return text.replace(old, new, 1)

def pack_anim_flags(text):
    # ANIM.H:144,150,155,162: four `unsigned :1` in one word, in
    # declaration order, immediately before VisibleFlags.
    fields = (("IsToDelete", 0), ("IsBrandNew", 1), ("IsAlternate", 2), ("IsInvisible", 3))
    bits = dict(fields)
    text = replace_once(text,
        "    pub IsToDelete: u32,\n    pub IsBrandNew: u32,\n    pub IsAlternate: u32,\n    pub IsInvisible: u32,\n",
        "    pub AnimFlags: u32,\n", "AnimClass bitfield word")
    writes = "".join("        (&raw mut (*this).%s).write(0_u32);\n" % n for n, _ in fields)
    if text.count(writes) != 2:
        fail("AnimClass bitfield zero-writes %d != 2" % text.count(writes))
    text = text.replace(writes, "        (&raw mut (*this).AnimFlags).write(0_u32);\n")

    def rhs_reads(rhs, recv):
        for name, bit in fields:
            rhs = re.sub(r"(?<![\w])%s\.%s\b" % (re.escape(recv), name),
                         lambda m, b=bit, r=recv: "((%s.AnimFlags >> %d) & 1)" % (r, b), rhs)
        return rhs

    def assign(m):
        recv, field, rhs = m.group(1), m.group(2), m.group(3).strip()
        bit = bits[field]
        rhs = rhs_reads(rhs, recv)
        return ("(%s).AnimFlags = ((%s).AnimFlags & !%d_u32) | "
                "((((%s) as u32) & 1) << %d);" % (recv, recv, 1 << bit, rhs, bit))

    total = 0
    for recv_pat in (r"\(\*this\)", r"\bself"):
        text, n = re.subn(r"(%s)\.(%s)\s*=\s*([^;]+);" % (recv_pat, "|".join(n for n, _ in fields)), assign, text)
        total += n
    if total != 11:
        fail("AnimClass bitfield assignments %d != 11" % total)
    for name, bit in fields:
        text = re.sub(r"\(\*this\)\.%s\b" % name,
                      lambda m, b=bit: "(((*this).AnimFlags >> %d) & 1)" % b, text)
        text = re.sub(r"\bself\.%s\b" % name,
                      lambda m, b=bit: "((self.AnimFlags >> %d) & 1)" % b, text)
    for name, _ in fields:
        if ".%s" % name in text:
            fail("AnimClass bitfield access survived: %s" % name)
    return text


def main():
    if len(sys.argv) != 3:
        print("usage: patch_anim_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for marker in ("pub struct AbstractClass {", "pub struct ObjectClass {", "pub struct TechnoClass {",
                   "pub struct BuildingClass {", "pub struct UnitClass {", "pub struct AnimClass {",
                   "pub struct StageClass {", "pub struct SmudgeClass {", "pub struct AnimTypeClass {",
                   "pub unsafe fn construct_1(\n        this: *mut Self,\n        mut animnum: AnimType,",
                   "pub unsafe fn Anims_92_get_mut()", "pub unsafe fn GameActive_64_get_mut()",
                   "pub unsafe fn Map_70_get_mut()", "pub unsafe fn VTable_101_get_mut()"):
        if marker not in text:
            fail(f"shape marker missing: {marker!r}")

    # Rename duplicate SaveLoadPadding fields (Abstract [8] keeps the name).
    text = replace_once(text, "    pub SaveLoadPadding: [u8; 16],",
                        "    pub SaveLoadPadding_ObjectClass: [u8; 16],", "ObjectClass padding field")
    text, npad16 = re.subn(r"\(&raw mut \(\*this\)\.SaveLoadPadding\)\.write\(\[0_u8; 16\]\);",
                           "(&raw mut (*this).SaveLoadPadding_ObjectClass).write([0_u8; 16]);", text)
    if npad16 != 2:
        fail(f"padding16 writes {npad16} != 2")
    text, npadm16 = re.subn(r"\(\*this\)\.SaveLoadPadding\.as_mut_ptr\(\) as \*mut c_void\) \};(\s*let mut byte_0 = __tmp_\d+ as \*mut u8;\s*for offset in 0\.\.::std::mem::size_of::<\[u8; 16\]>\(\))",
                            r"(*this).SaveLoadPadding_ObjectClass.as_mut_ptr() as *mut c_void) };\1", text)
    if npadm16 != 2:
        fail(f"padding16 memset {npadm16} != 2")
    text = replace_once(text, "    SaveLoadPadding: [u8; 24],",
                        "    pub SaveLoadPadding_AnimClass: [u8; 24],", "AnimClass padding field")
    text, npad24 = re.subn(r"\(&raw mut \(\*this\)\.SaveLoadPadding\)\.write\(\[0_u8; 24\]\);",
                           "(&raw mut (*this).SaveLoadPadding_AnimClass).write([0_u8; 24]);", text)
    if npad24 != 1:
        fail(f"padding24 writes {npad24} != 1")
    text, npadm24 = re.subn(r"\(\*this\)\.SaveLoadPadding\.as_mut_ptr\(\) as \*mut c_void\) \};(\s*let mut byte_0 = __tmp_\d+ as \*mut u8;\s*for offset in 0\.\.::std::mem::size_of::<\[u8; 24\]>\(\))",
                            r"(*this).SaveLoadPadding_AnimClass.as_mut_ptr() as *mut c_void) };\1", text)
    if npadm24 != 0:
        fail(f"padding24 memset {npadm24} != 0")

    # 1. Base prefixes.
    text = replace_once(text, "pub struct ObjectClass {\n    pub IsDown: u32,",
                        "pub struct ObjectClass {\n" + ABSTRACT_FIELDS + "    pub IsDown: u32,", "ObjectClass prefix")
    text = replace_once(text, "pub struct TechnoClass {\n    pub House: *mut HouseClass,",
                        "pub struct TechnoClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + "    pub House: *mut HouseClass,", "TechnoClass prefix")
    text = replace_once(text, "pub struct BuildingClass {\n    pub Type: StructType,",
                        "pub struct BuildingClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub Type: StructType,", "BuildingClass prefix")
    text = replace_once(text, "pub struct UnitClass {\n    pub Type: UnitType,",
                        "pub struct UnitClass {\n" + ABSTRACT_FIELDS + OBJECT_FIELDS + TECHNO_FIELDS + "    pub Type: UnitType,", "UnitClass prefix")
    text = replace_once(text, "pub struct AnimClass {\n    pub IsDown: u32,",
                        "pub struct AnimClass {\n" + ABSTRACT_FIELDS + "    pub IsDown: u32,", "AnimClass Abstract prefix")
    text = replace_once(text, "    Class: *const AnimTypeClass,",
                        "    pub Stage: StageClass,\n    Class: *const AnimTypeClass,", "AnimClass Stage placement")
    text = replace_once(text, "pub struct ObjectTypeClass {\n    pub GraphicName: [c_char; 16],",
                        "pub struct ObjectTypeClass {\n" + ABSTRACT_TYPE_FIELDS + "    pub GraphicName: [c_char; 16],", "ObjectTypeClass prefix")
    text = replace_once(text, "pub struct AnimTypeClass {\n    pub IsNormalized: u32,",
                        "pub struct AnimTypeClass {\n" + ABSTRACT_TYPE_FIELDS + OBJECT_TYPE_FIELDS + "    pub IsNormalized: u32,", "AnimTypeClass prefix")

    # 2. Base-ctor calls.
    text = replace_once(text,
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        (&raw mut (*this).IsDown).write(0_u32);",
        "pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {\n        AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);\n        ObjectTypeClass::construct_1(&raw mut (*this).StubTypeObj, std::ptr::null());\n        (&raw mut (*this).IsDown).write(0_u32);", "ObjectClass construct_2 base")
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
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);", "BuildingClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);",
        "pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {\n        TechnoClass::construct_1(this as *mut TechnoClass, x);\n        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);", "UnitClass construct_1 base")
    text = replace_once(text,
        "pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {\n        (&raw mut (*this).GraphicName).write([0; 16]);",
        "pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {\n        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, _a0);\n        (&raw mut (*this).GraphicName).write([0; 16]);", "ObjectTypeClass construct_1 base")
    # AnimClass main ctor bases (Object default + Stage default; definitions appended below).
    text = replace_once(text,
        "    ) {\n        (&raw mut (*this).Object).write(std::ptr::null_mut());",
        "    ) {\n        ObjectClass::construct_0(this as *mut ObjectClass);\n        StageClass::construct_0(&raw mut (*this).Stage);\n        (&raw mut (*this).Object).write(std::ptr::null_mut());", "AnimClass construct_1 bases")
    # AbstractClass ctors leave IsActive to operator new's Set_Active.
    n_active = text.count("(&raw mut (*this).IsActive).write(0_u32);\n")
    if n_active != 2:
        fail(f"IsActive write count {n_active} != 2")
    text = text.replace("(&raw mut (*this).IsActive).write(0_u32);\n", "")
    text = text.rstrip() + "\n" + CONSTRUCT_0

    # 3. AnimClass::destroy, inserted before Occupy_List.
    destroy_fn = "    pub unsafe fn destroy(this: *mut Self) {" + DESTROY_BODY + "\n    }\n"
    text = replace_once(text, "unsafe fn Occupy_List(&self) -> *const i16 {",
                        destroy_fn + "pub unsafe fn Occupy_List(&self) -> *const i16 {", "destroy insertion")

    # 4a. Delete_This body -> destroy + operator_delete (pool free).
    text, ndel = re.subn(
        r"pub unsafe fn Delete_This\(this: \*mut Self\) \{.*?Box::from_raw\(__p\)\).*?\}\s*\};\s*\}",
        "pub unsafe fn Delete_This(this: *mut Self) {\n        AnimClass::destroy(this as *mut AnimClass);\n        AnimClass::operator_delete(this as *mut c_void);\n    }",
        text, count=1, flags=re.S)
    if ndel != 1:
        fail(f"Delete_This body not found ({ndel})")
    # 4b. Init: pool new + default construct, unaligned VTable read, destroy+delete.
    text, ninit = re.subn(
        r"ptr = \{\s*let mut __p: \*mut AnimClass = Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);\s*__p\s*\};",
        "ptr = {\n            let mut __p: *mut AnimClass = (AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);\n            if !__p.is_null() { AnimClass::construct_0(__p); }\n            __p\n        };",
        text, count=1)
    if ninit != 1:
        fail(f"Init new site not found ({ninit})")
    text = replace_once(text,
        """        (*VTable_101_get_mut()) =
            (*(((ptr as *mut c_char)
                .offset((::std::mem::size_of::<AbstractClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut c_void)
                .offset((0) as isize));""",
        """        (*VTable_101_get_mut()) = unsafe {
            ((ptr as *mut u8).add(::std::mem::size_of::<AbstractClass>() - 4) as *const *mut c_void).read_unaligned()
        };""", "Init VTable")
    text, ndelinit = re.subn(
        r"\{\s*let mut __p = ptr;\s*if !__p\.is_null\(\) \{\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\}\s*\};",
        "AnimClass::destroy(ptr);\n        AnimClass::operator_delete(ptr as *mut c_void);",
        text, count=1)
    if ndelinit != 1:
        fail(f"Init delete site not found ({ndelinit})")

    # 4c. `new` sites: pool operator new + guarded construction (ctor mis-numbered construct_2).
    text, nctor = re.subn(r"AnimClass::construct_2\(", "AnimClass::construct_1(", text)
    if nctor != 8:
        fail(f"AnimClass construct_2 sites {nctor} != 8")
    text, nanim = re.subn(
        r"(let mut __p: \*mut AnimClass = )Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);(\s*)AnimClass::construct_1\((\s*__p,.*?)\);(\s*)(__p)",
        r"\1(AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass);\2if !__p.is_null() { AnimClass::construct_1(\3); }\4\5",
        text, flags=re.S)
    if nanim != 8:
        fail(f"AnimClass new sites {nanim} != 8")
    text, nsm = re.subn(
        r"(let mut __p: \*mut SmudgeClass =\s*)Box::leak\(Box::new\(std::mem::zeroed\(\)\)\);(\s*)SmudgeClass::construct_2\((\s*__p,.*?)\);(\s*)(__p)",
        r"\1(SmudgeClass::operator_new(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass);\2if !__p.is_null() { SmudgeClass::construct_2(\3); }\4\5",
        text, flags=re.S)
    if nsm != 4:
        fail(f"SmudgeClass new sites {nsm} != 4")

    # 5a. StageClass nested subobject calls.
    text, ns1 = re.subn(r"StageClass::(\w+)\(\(self as \*mut AnimClass\), ", r"StageClass::\1(&raw mut self.Stage, ", text)
    text, ns2 = re.subn(r"StageClass::(\w+)\(\(self as \*mut AnimClass\)\)", r"StageClass::\1(&raw mut self.Stage)", text)
    text, ns3 = re.subn(r"StageClass::(\w+)\(this, ", r"StageClass::\1(&raw mut (*this).Stage, ", text)
    text, ns4 = re.subn(r"StageClass::(\w+)\(this\)", r"StageClass::\1(&raw mut (*this).Stage)", text)
    if ns1 + ns2 + ns3 + ns4 < 8:
        fail(f"Stage nested calls not found ({ns1+ns2+ns3+ns4})")

    # 5b. Derived-to-base casts.
    text, na = re.subn(r"(AbstractClass::\w+)\(this([,)])", r"\1(this as *mut AbstractClass\2", text)
    text, na2 = re.subn(r"(AbstractClass::\w+)\(this\)", r"\1(this as *mut AbstractClass)", text)
    text, no = re.subn(r"(ObjectClass::\w+)\(this([,)])", r"\1(this as *mut ObjectClass\2", text)
    text, no2 = re.subn(r"(ObjectClass::\w+)\(this\)", r"\1(this as *mut ObjectClass)", text)
    text, no3 = re.subn(r"(ObjectClass::\w+)\(\(self as \*mut AnimClass\),", r"\1((self as *mut AnimClass) as *mut ObjectClass,", text)
    text, np1 = re.subn(r"(AbstractClass::\w+)\(&raw mut \(\*\(ptr as \*mut AnimClass\)\)\)", r"\1(&raw mut (*(ptr as *mut AbstractClass)))", text)
    text, ndt = re.subn(r"AbstractClass::Delete_This\(\(self as \*mut AnimClass\)\)", "AbstractClass::Delete_This(((self as *mut AnimClass) as *mut AbstractClass))", text)
    text, ndt2 = re.subn(r"AbstractClass::Delete_This\(&raw mut \(\*self\.VirtualAnim\)\)", "AbstractClass::Delete_This(self.VirtualAnim as *mut AbstractClass)", text)
    text, ncc = re.subn(r"let _object: \*const ObjectClass = \(self as \*mut AnimClass\);", "let _object: *const ObjectClass = (self as *mut AnimClass) as *const ObjectClass;", text)
    if na + na2 + no + no2 + no3 + np1 < 4:
        fail(f"base casts not found ({na+na2+no+no2+no3+np1})")
    if ncc < 1:
        fail(f"CC_Draw cast not found ({ncc})")
    text = replace_once(text, "        return &(*self.Class);",
                        "        return &(*self.Class) as *const AnimTypeClass as *const ObjectTypeClass;", "Class_Of cast")

    text, ngid = re.subn(r"ObjectTypeClass::Get_Image_Data\(&raw const \(\*\(\*this\)\.Class\)\)",
                         "ObjectTypeClass::Get_Image_Data(&raw const (*((*this).Class as *const ObjectTypeClass)))", text)
    text, ngid2 = re.subn(r"ObjectTypeClass::Get_Image_Data\(&raw const \(\*self\.Class\)\)",
                          "ObjectTypeClass::Get_Image_Data(&raw const (*(self.Class as *const ObjectTypeClass)))", text)
    if ngid + ngid2 < 1:
        fail(f"Get_Image_Data casts not found ({ngid+ngid2})")
    text, nobj = re.subn(r"let _object: \*const ObjectClass = this;", "let _object: *const ObjectClass = this as *const ObjectClass;", text)
    text, natt = re.subn(r"AnimClass::Attach_To\(this, unit\)", "AnimClass::Attach_To(this, unit as *mut ObjectClass)", text)
    text, nabsx = re.subn(r"(AbstractClass::\w+)\(&raw const \(\*obj\)\)", r"\1(&raw const (*(obj as *const AbstractClass)))", text)
    text, nabsy = re.subn(r"(AbstractClass::\w+)\(&raw const \(\*self\.Object\)\)", r"\1(&raw const (*(self.Object as *const AbstractClass)))", text)
    text, nexp = re.subn(r"(Explosion_Damage_123\([\s\S]*?\n\s*)building,", r"\1(building as *mut TechnoClass),", text)
    text, nslot = re.subn(r"\.as_mut_ptr\(\)\)\s*\.cast_const\(\)\)", ".as_mut_ptr() as *const u8))", text)
    # 5d. ObjectClass::Render virtual Draw_It dispatch.
    text, nren = re.subn(
        r"\(unsafe \{ ObjectClass::Draw_It\(this as \*mut ObjectClass, x, y, WindowNumberType_WINDOW_TACTICAL\) \}\);",
        """if (((*this).RTTI as i32) == (RTTIType_RTTI_ANIM as i32)) {
                    (unsafe { (*(this as *mut AnimClass)).Draw_It(x, y, WindowNumberType_WINDOW_TACTICAL) });
                } else {
                    (unsafe { ObjectClass::Draw_It(this as *mut ObjectClass, x, y, WindowNumberType_WINDOW_TACTICAL) });
                }""",
        text, count=1)
    if nren != 1:
        fail(f"Render dispatch not found ({nren})")

    # 5c. Middle Logic-scan virtual dispatch (Is_Techno/Owner on ObjectClass*).
    text, ntech = re.subn(r"ObjectClass::Is_Techno\(\s*&raw const \(\*\(obj\)\.cast_const\(\)\),?\s*\)", "(CNC_IsTechno_RTTI((*obj).RTTI))", text)
    if ntech != 2:
        fail(f"scan Is_Techno sites {ntech} != 2")
    text, nown = re.subn(r"ObjectClass::Owner\(&raw const \(\*\(obj\)\.cast_const\(\)\)\)", "TechnoClass::Owner(&raw const (*(obj as *const TechnoClass)))", text)
    if nown != 2:
        fail(f"scan Owner sites {nown} != 2")

    # 6. Widen pool storage (u64 elements keep slot bases 8-aligned).
    text, n = re.subn(r"\[\[u8; 264\]; 32\]", "[[u64; 128]; 32]", text)
    text, n0 = re.subn(r"\[0_u8; 264\](?=; 32\])", "[0_u64; 128]", text)
    if n < 1:
        fail("pool storage not found")

    # 6b. Prefixed structs carry StubTypeObj (not Copy); drop Copy derives.
    for sname in ("TechnoClass", "BuildingClass", "UnitClass"):
        text = replace_once(text, "#[derive(Copy, Clone)]\npub struct " + sname + " {",
                            "#[derive(Clone)]\npub struct " + sname + " {", sname + " derive")

    text = text.replace("*StubMapCells_69_get();", "let _ = StubMapCells_69_get().len();")
    # StubMapCells: box the cell storage.
    text = text.replace("&'static [CellClass; 4096]", "&'static [CellClass]")
    text = text.replace("&'static mut [CellClass; 4096]", "&'static mut [CellClass]")
    text, ncell = re.subn(r"\[CellClass; 4096\]", "Box<[CellClass]>", text)
    text, ncellinit = re.subn(
        r"unsafe fn __static_init_StubMapCells_69\(\)[^\{]*\{.*?std::array::from_fn.*?\n    \}\)\n\}",
        "unsafe fn __static_init_StubMapCells_69() -> StubMapCells_69_SyncCell<Box<[CellClass]>> {\n    StubMapCells_69_SyncCell(vec![CellClass::default(); 4096].into_boxed_slice())\n}",
        text, flags=re.S)
    if ncell < 2 or ncellinit != 1:
        fail(f"StubMapCells boxing failed ({ncell},{ncellinit})")

    # StageClass fields published.
    for field in ("    Stage: u16,", "    StageTimer: u8,", "    Rate: u8,"):
        text = replace_once(text, field, "    pub " + field.strip(), "StageClass field " + field)

    # 7. Publish AnimClass private fields + private methods.
    for field in ("    IsToDelete: u32,", "    IsBrandNew: u32,", "    IsAlternate: u32,",
                  "    IsInvisible: u32,", "    VisibleFlags: u32,", "    Class: *const AnimTypeClass,",
                  "    Delay: u8,", "    Accum: u8,", "    VirtualAnim: *mut AnimClass,",
                  "    KillTime: u64,"):
        text = replace_once(text, field, "    pub " + field.strip(), field)
    text, n_priv = re.subn(r"\nunsafe fn ", "\npub unsafe fn ", text)
    if n_priv < 5:
        fail(f"private method pub-ify count {n_priv}")

    text = pack_anim_flags(text)
    if "Box::from_raw" in text:
        fail("a Box::from_raw survived the patch")
    if "pub unsafe fn destroy" not in text:
        fail("destroy missing")

    dst.write_text(text)
    print("patch_anim_td: base prefixes, ctor chain, destroy, Delete_This, new sites, Stage nested, casts, pool slots")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
