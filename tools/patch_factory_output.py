#!/usr/bin/env python3
"""Apply the closure-specific fixes the `FactoryClass` translation needs.

The translator's raw output (after `normalize_cpp2rust.py`) is faithful to
the extraction except for the points below. Every rewrite is asserted
against the exact block cpp2rust emitted, so a translator change fails
loudly here instead of silently changing behaviour.

1. **The StageClass base fields.** cpp2rust drops the private base's fields
   from `FactoryClass` (the shipped base is `private StageClass` with
   private fields; the mission pattern only carries a base whose fields are
   reached through its constructors). Every Stage call in the unit is made
   on `this` cast to `StageClass*`, so the base subobject must prefix the
   struct, exactly as in the C++ layout. The patch inserts the three fields
   and the base call in the NoInit constructor (whose shipped form is
   `: StageClass(x)`).

2. **The default constructor and destructor.** cpp2rust wraps both in the
   `DefaultConstructibleUnsafe`/`DestructibleUnsafe` trait impls, which the
   normalizer drops (the super/mission pattern). They are restored here as
   inherent methods with the raw bodies: `construct_default` (the shipped
   init list plus Set_Rate(0)/Set_Stage(0)) and `destroy`
   (`if (GameActive) Abandon();`).

3. **The `delete Object` in Abandon.** cpp2rust lowers it to
   `Box::from_raw` drop, which frees the fixture and never reaches the
   recorder. The shipped delete calls `TechnoClass::operator delete`, the
   recorder that counts the deletion; the patch restores that call (the
   stub destructor is empty, so nothing else is lost).

4. **Field publication.** The shipped private members the crate and the
   harness observe (Balance, Object, House, ...) are published.

5. **Pool slot size.** The generated storage stride is the C++ sizeof
   (104). The Rust struct carries each bitfield as a full word plus the
   restored base prefix, so it is larger; slots are widened to 256 bytes so
   placement construction at a slot start cannot overrun into the next
   slot. Slot identity (the pool ID) is by index, unaffected.

Usage: patch_factory_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

STRUCT_BLOCK = """pub struct FactoryClass {
    pub RTTI: RTTIType,"""
STRUCT_BODY = """pub struct FactoryClass {
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
    pub RTTI: RTTIType,"""

NOINIT_HEAD = """pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);"""
NOINIT_BODY = """pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        StageClass::construct_1((this as *mut FactoryClass) as *mut StageClass, x);
        (&raw mut (*this).RTTI).write(0_u8);"""

# The restored default constructor and destructor, inserted after the
# NoInit constructor's closing write of SaveLoadPadding.
CTOR_TAIL = """        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
pub unsafe fn operator_new_5("""
CTOR_BODY = """        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
    }
    /// The shipped `FactoryClass(void)` (`FACTORY.CPP:70-84`), restored from
    /// the raw trait-wrapped body: the init list, then `Set_Rate(0)` and
    /// `Set_Stage(0)`. `IsActive` is not in the init list -- the shipped
    /// operator new sets it before construction and the constructor leaves
    /// it -- so the raw body's zero write is dropped here. The Stage
    /// subobject's own default state is written by `Set_Rate(0)`/`Set_Stage(0)`,
    /// exactly as in the raw body.
    pub unsafe fn construct_default(this: *mut Self) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_FACTORY);
        (&raw mut (*this).ID).write(
            (unsafe {
                FactoryPoolClass::ID(
                    &raw const (*Factories_7_get_mut()),
                    (this).cast_const(),
                )
            }),
        );
        (&raw mut (*this).IsSuspended).write((false as u32));
        (&raw mut (*this).IsDifferent).write((false as u32));
        (&raw mut (*this).IsBlocked).write((false as u32));
        (&raw mut (*this).Balance).write(0);
        (&raw mut (*this).OriginalBalance).write(0);
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).SpecialItem).write((SpecialWeaponType_SPC_NONE as i32));
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (unsafe { StageClass::Set_Rate(this, 0) });
        (unsafe { StageClass::Set_Stage(this, 0) });
    }
    /// The shipped `~FactoryClass` (`FACTORY.CPP:102-107`), restored from the
    /// raw trait-wrapped body.
    pub unsafe fn destroy(this: *mut Self) {
        if (*GameActive_1_get_mut()) {
            (unsafe { FactoryClass::Abandon(this) });
        }
    }
pub unsafe fn operator_new_5("""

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

STORAGE_RE = re.compile(r"\[\[u8; 104\]; 16\]")
STORAGE_BODY = "[[u8; 256]; 16]"

# Markers pinning the shipped shape the patch relies on.
SHAPE = (
    "pub struct StageClass {",
    "pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {",
    "pub unsafe fn operator_new_4(mut _a0: usize) -> *mut c_void {",
    "pub unsafe fn operator_delete(mut ptr: *mut c_void) {",
    "pub unsafe fn Set_17(",
    "pub unsafe fn Set_25(this: *mut Self, object: *mut TechnoClass) {",
    "pub unsafe fn Start(this: *mut Self) -> bool {",
    "pub unsafe fn Abandon(this: *mut Self) -> bool {",
    "pub unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {" if False else "unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {",
    "pub unsafe fn Completed(this: *mut Self) -> bool {",
    "pub unsafe fn Factories_7_get_mut()",
    "pub unsafe fn Frame_0_get_mut()",
    "pub unsafe fn GameActive_1_get_mut()",
    "pub unsafe fn ScenarioInit_2_get_mut()",
    "pub unsafe fn operator_mul_4(mut lvalue: i32, rvalue: *const fixed) -> i32 {",
    "FactoryClass_StepCountEnum_STEP_COUNT: FactoryClass_StepCountEnum = 54;",
    "SpecialWeaponType_SPC_NONE: SpecialWeaponType = -1;",
    "RTTIType_RTTI_FACTORY: RTTIType = 10;",
)


def replace_once(text, old, new, what):
    if old not in text:
        raise SystemExit("patch_factory_output: block not found: %s" % what)
    if text.count(old) != 1:
        raise SystemExit("patch_factory_output: block not unique: %s" % what)
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_factory_output.py IN.rs OUT.rs", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for marker in SHAPE:
        if marker not in text:
            raise SystemExit("patch_factory_output: shape marker missing: %r" % marker)

    # 1. The StageClass base prefix.
    text = replace_once(text, STRUCT_BLOCK, STRUCT_BODY, "FactoryClass struct head")
    text = replace_once(text, NOINIT_HEAD, NOINIT_BODY, "NoInit constructor head")

    # 2. The restored default constructor and destructor.
    text = replace_once(text, CTOR_TAIL, CTOR_BODY, "default ctor insertion point")

    # 3. The recorded delete.
    text, n = DELETE_RE.subn(DELETE_BODY, text, count=1)
    if n != 1:
        raise SystemExit("patch_factory_output: delete block not found")

    # 4. Publish the observed fields.
    for field in PUBLISHED:
        text = replace_once(text, field, "    pub " + field.strip(), field)

    # 5. Widen the pool slots.
    text, n = STORAGE_RE.subn(STORAGE_BODY, text)
    text, n0 = re.subn(r"\[0_u8; 104\]", "[0_u8; 256]", text)
    n += n0
    if n < 2:
        raise SystemExit("patch_factory_output: pool storage not found (%d)" % n)

    # 6. Restore the StageClass upcasts. cpp2rust emits the base calls on
    # `this` uncast (the mission patch restores the same upcasts); with the
    # base prefix restored in step 1 the cast is the C++ derived-to-base
    # conversion and lands on the prefix fields.
    text, n_mut = re.subn(
        r"StageClass::(Set_Rate|Set_Stage|Graphic_Logic)\((this)([,)])",
        r"StageClass::\1(this as *mut StageClass\3", text)
    text, n_const = re.subn(
        r"StageClass::(Fetch_Stage|Fetch_Rate|About_To_Change)\(this\)",
        r"StageClass::\1(this as *const StageClass)", text)
    if n_mut + n_const < 10:
        raise SystemExit(
            "patch_factory_output: upcasts not found (%d+%d)" % (n_mut, n_const))

    # 8. Restore the copy `fixed` multiplication makes: the shipped
    # `operator *` is `fixed(*this) *= rvalue` on a copy, but cpp2rust wrote
    # through the `*const` it was handed (the super patch does the same).
    mul_block = """    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        return (*(unsafe { fixed::operator_mul_assign(&mut (*this), rvalue) }));
    }"""
    mul_body = """    /// `fixed(*this) *= rvalue`, on a copy: the shipped `operator *`
    /// returns the copy's value and leaves `*this` untouched.
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut copy: fixed = *this;
        fixed::operator_mul_assign(&mut copy, rvalue);
        return copy;
    }"""
    text = replace_once(text, mul_block, mul_body, "fixed operator_mul")

    # 7. Publish Cost_Per_Tick (protected in the shipped header).
    text = replace_once(text, "unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {",
                        "pub unsafe fn Cost_Per_Tick(this: *mut Self) -> i32 {",
                        "Cost_Per_Tick visibility")

    if "Box::from_raw" in text:
        raise SystemExit("patch_factory_output: a Box::from_raw survived the patch")
    if "construct_default" not in text or "pub unsafe fn destroy" not in text:
        raise SystemExit("patch_factory_output: restored ctor/dtor missing")

    dst.write_text(text)
    print("patch_factory_output: base prefix, ctor/dtor, recorded delete, "
          "published fields, pool slots")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
