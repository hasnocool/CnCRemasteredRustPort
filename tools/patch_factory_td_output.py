#!/usr/bin/env python3
"""Apply the closure-specific fixes the TD `FactoryClass` translation needs.

Mirrors tools/patch_factory_output.py (RA) with TD differences: no RTTI/ID
fields, no NoInit constructor (so no Stage prefix call there; the restored
default ctor's Set_Rate/Set_Stage calls carry the prefix), STEP_COUNT=108,
SPC_NONE=0, pool storage [[u8; 96]; 32].

1. StageClass base prefix fields inserted into FactoryClass struct.
2. Default ctor/dtor restored (normalizer drops trait wrappers), inserted
   before Is_Building in the first impl block.
3. `delete Object` in Abandon restored to TechnoClass::operator_delete recorder.
4. Observed private fields published.
5. Pool slots widened 96 -> 256 bytes.
6. StageClass upcasts restored on `this`.
7. fixed::operator_mul copy semantics restored.
8. Cost_Per_Tick published.

Usage: patch_factory_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

STRUCT_BLOCK = """pub struct FactoryClass {
    pub IsActive: u32,"""
STRUCT_BODY = """pub struct FactoryClass {
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub IsActive: u32,"""

CTOR_TAIL = """impl FactoryClass {
pub unsafe fn Is_Building(this: *const Self) -> bool {"""
CTOR_BODY = """impl FactoryClass {
    /// Shipped `FactoryClass(void)` (TD FACTORY.CPP): field writes then
    /// Set_Rate(0)/Set_Stage(0). IsActive zero write dropped (operator new
    /// sets it; ctor leaves it), as in the RA patch.
    pub unsafe fn construct_default(this: *mut Self) {
        (&raw mut (*this).IsSuspended).write(0_u32);
        (&raw mut (*this).IsDifferent).write(0_u32);
        (&raw mut (*this).IsBlocked).write(0_u32);
        (&raw mut (*this).Balance).write(0_i32);
        (&raw mut (*this).OriginalBalance).write(0_i32);
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SpecialItem).write(0_i32);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).IsSuspended = (false as u32);
        (*this).IsDifferent = (false as u32);
        (*this).IsBlocked = (false as u32);
        (*this).Balance = 0;
        (*this).SpecialItem = (SpecialWeaponType_SPC_NONE as i32);
        (*this).Object = std::ptr::null_mut();
        (*this).House = std::ptr::null_mut();
        (unsafe { StageClass::Set_Rate(this as *mut StageClass, 0) });
        (unsafe { StageClass::Set_Stage(this as *mut StageClass, 0) });
    }
    /// Shipped `~FactoryClass`: abandon only while game active.
    pub unsafe fn destroy(this: *mut Self) {
        if (*GameActive_1_get_mut()) {
            (unsafe { FactoryClass::Abandon(this) });
        }
    }
pub unsafe fn Is_Building(this: *const Self) -> bool {"""

DELETE_RE = re.compile(
    r"let mut __p = \(\*this\)\.Object;\s*\n"
    r"\s*if !__p\.is_null\(\) \{\s*\n"
    r"\s*::std::mem::drop\(Box::from_raw\(__p\)\)\s*\n"
    r"\s*\}\s*\n\s*\};")
DELETE_BODY = """TechnoClass::operator_delete((*this).Object as *mut c_void);\n                }"""

PUBLISHED = (
    "    IsSuspended: u32,",
    "    IsDifferent: u32,",
    "    IsBlocked: u32,",
    "    Balance: i32,",
    "    OriginalBalance: i32,",
    "    Object: *mut TechnoClass,",
    "    SpecialItem: i32,",
    "    House: *mut HouseClass,",
    "    Raw: u32,",
)

STORAGE_RE = re.compile(r"\[\[u8; 96\]; 32\]")
STORAGE_BODY = "[[u8; 256]; 32]"

SHAPE = (
    "pub struct StageClass {",
    "pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {",
    "pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {",
    "pub unsafe fn operator_delete(mut ptr: *mut c_void) {",
    "pub unsafe fn Set_15(",
    "pub unsafe fn Set_16(this: *mut Self, type_: *const i32, house: *mut HouseClass) -> bool {",
    "pub unsafe fn Set_23(this: *mut Self, object: *mut TechnoClass) {",
    "pub unsafe fn Start(this: *mut Self) -> bool {",
    "pub unsafe fn Abandon(this: *mut Self) -> bool {",
    "unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {",
    "pub unsafe fn Completed(this: *mut Self) -> bool {",
    "pub unsafe fn Factories_8_get_mut()",
    "pub unsafe fn Frame_0_get_mut()",
    "pub unsafe fn GameActive_1_get_mut()",
    "pub unsafe fn ScenarioInit_2_get_mut()",
    "pub unsafe fn Debug_Instant_Build_3_get_mut()",
    "pub unsafe fn operator_mul_5(mut lvalue: i32, rvalue: *const fixed) -> i32 {",
    "FactoryClass_StepCountEnum_STEP_COUNT: FactoryClass_StepCountEnum = 108;",
    "SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;",
    "RTTIType_RTTI_INFANTRY: RTTIType = 1;",
    "RTTIType_RTTI_AIRCRAFT: RTTIType = 5;",
)


def replace_once(text, old, new, what):
    if old not in text:
        raise SystemExit("patch_factory_td_output: block not found: %s" % what)
    if text.count(old) != 1:
        raise SystemExit("patch_factory_td_output: block not unique: %s" % what)
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_factory_td_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for marker in SHAPE:
        if marker not in text:
            raise SystemExit("patch_factory_td_output: shape marker missing: %r" % marker)

    text = replace_once(text, STRUCT_BLOCK, STRUCT_BODY, "FactoryClass struct head")
    text = replace_once(text, CTOR_TAIL, CTOR_BODY, "default ctor insertion point")

    text, n = DELETE_RE.subn(DELETE_BODY, text, count=1)
    if n != 1:
        raise SystemExit("patch_factory_td_output: delete block not found")

    for field in PUBLISHED:
        text = replace_once(text, field, "    pub " + field.strip(), field)

    text, n = STORAGE_RE.subn(STORAGE_BODY, text)
    text, n0 = re.subn(r"\[0_u8; 96\]", "[0_u8; 256]", text)
    n += n0
    if n < 2:
        raise SystemExit("patch_factory_td_output: pool storage not found (%d)" % n)

    text, n_mut = re.subn(
        r"StageClass::(Set_Rate|Set_Stage|Graphic_Logic)\((this)([,)])",
        r"StageClass::\1(this as *mut StageClass\3", text)
    text, n_const = re.subn(
        r"StageClass::(Fetch_Stage|Fetch_Rate|About_To_Change)\(this\)",
        r"StageClass::\1(this as *const StageClass)", text)
    # Multiline form emitted for the Debug_Instant_Build branch.
    text, n_ml = re.subn(
        r"StageClass::(Set_Rate|Set_Stage|Graphic_Logic)\(\s*\n\s*(this)([,)])",
        r"StageClass::\1(this as *mut StageClass\3", text)
    n_mut += n_ml
    if n_mut + n_const < 8:
        raise SystemExit(
            "patch_factory_td_output: upcasts not found (%d+%d)" % (n_mut, n_const))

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

    text = replace_once(text, "unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {",
                        "pub unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {",
                        "Cost_Per_Tick visibility")

    if "Box::from_raw" in text:
        raise SystemExit("patch_factory_td_output: a Box::from_raw survived the patch")
    if "construct_default" not in text or "pub unsafe fn destroy" not in text:
        raise SystemExit("patch_factory_td_output: restored ctor/dtor missing")

    dst.write_text(text)
    print("patch_factory_td_output: base prefix, ctor/dtor, recorded delete, "
          "published fields, pool slots")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
