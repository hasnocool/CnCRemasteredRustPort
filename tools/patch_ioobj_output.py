#!/usr/bin/env python3
"""Semantic fixes the IOOBJ translation needs. Usage: IN.rs OUT.rs

cpp2rust drops base classes, leaving derived structs with only their
own fields -- but the generated base calls pass `this` across, which
only works if the Rust layouts carry the shipped prefixes. The patch:

1. **Flattens the hierarchy** to the shipped C++ layouts (verified
   against the stub TU): MissionClass {Id, Next}, RadioClass
   {Id, Next, Radio}, TechnoClass {Id, Next, Radio, CargoHold},
   FootClass {..., Member, IsActive}, BulletClass {Id, Next, Payback}.
   CargoClass stays {CargoHold}: as TechnoClass's second base its
   subobject sits at offset 24, applied at the call site.
2. **Base-call casts.** Foot->Techno, Radio/Bullet->Object and
   Techno->Radio pass `this` cast to the base (offset 0); Techno->Cargo
   adjusts by the 24-byte RadioClass subobject, exactly as the C++
   compiler adjusts for the second base.
3. **`As_Target` receiver casts** for the Foot/Techno-typed pointees.
4. **RegisterFoot** passes its pointer as TechnoClass.
"""
import sys
from pathlib import Path

FLATTEN = {
    """pub struct MissionClass {}""":
    """pub struct MissionClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
}""",
    """pub struct RadioClass {
    pub Radio: *mut RadioClass,
}""":
    """pub struct RadioClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Radio: *mut RadioClass,
}""",
    """pub struct TechnoClass {}""":
    """pub struct TechnoClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
}""",
    """pub struct FootClass {
    pub Member: *mut FootClass,
    pub IsActive: bool,
}""":
    """pub struct FootClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Radio: *mut RadioClass,
    pub CargoHold: *mut FootClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
}""",
    """pub struct BulletClass {
    pub Payback: *mut TechnoClass,
}""":
    """pub struct BulletClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Payback: *mut TechnoClass,
}""",
}

CASTS = (
    ("TechnoClass::Code_Pointers(this)", "TechnoClass::Code_Pointers(this as *mut TechnoClass)", 1),
    ("TechnoClass::Decode_Pointers(this)", "TechnoClass::Decode_Pointers(this as *mut TechnoClass)", 1),
    ("ObjectClass::Code_Pointers(this)", "ObjectClass::Code_Pointers(this as *mut ObjectClass)", 2),
    ("ObjectClass::Decode_Pointers(this)", "ObjectClass::Decode_Pointers(this as *mut ObjectClass)", 2),
    ("RadioClass::Code_Pointers(this)", "RadioClass::Code_Pointers(this as *mut RadioClass)", 1),
    ("RadioClass::Decode_Pointers(this)", "RadioClass::Decode_Pointers(this as *mut RadioClass)", 1),
    ("CargoClass::Code_Pointers(this)", "CargoClass::Code_Pointers((this as *mut u8).add(24) as *mut CargoClass)", 1),
    ("CargoClass::Decode_Pointers(this)", "CargoClass::Decode_Pointers((this as *mut u8).add(24) as *mut CargoClass)", 1),
    ("CNC_IOObj_RegisterTechno_8(ptr)", "CNC_IOObj_RegisterTechno_8(ptr as *mut TechnoClass)", 1),
    ("[(((*ptr).Id) & (127)) as usize] = ptr;\n        (*RegTechnos_1_get_mut())",
     "[(((*ptr).Id) & (127)) as usize] = ptr as *mut ObjectClass;\n        (*RegTechnos_1_get_mut())", 1),
    ("(*this).Radio = (unsafe { As_Techno_4(((*this).Radio as i32), false) });",
     "(*this).Radio = (unsafe { As_Techno_4(((*this).Radio as i32), false) } as *mut RadioClass);", 1),
)

AS_TARGET_CASTS = (
    ("ObjectClass::As_Target(&raw const (*(*this).Member))",
     "ObjectClass::As_Target(&raw const (*(*this).Member) as *const ObjectClass)", 2),
    ("ObjectClass::As_Target(&raw const (*(*this).Radio))",
     "ObjectClass::As_Target(&raw const (*(*this).Radio) as *const ObjectClass)", 1),
    ("ObjectClass::As_Target(&raw const (*(*this).Payback))",
     "ObjectClass::As_Target(&raw const (*(*this).Payback) as *const ObjectClass)", 1),
    ("ObjectClass::As_Target(&raw const (*(*this).Object))",
     "ObjectClass::As_Target(&raw const (*(*this).Object) as *const ObjectClass)", 1),
    ("ObjectClass::As_Target(&raw const (*(*this).CargoHold))",
     "ObjectClass::As_Target(&raw const (*(*this).CargoHold) as *const ObjectClass)", 1),
)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for old, new in FLATTEN.items():
        if text.count(old) != 1:
            raise SystemExit(f"patch_ioobj: struct shape not found once: {old[:40]!r}")
        text = text.replace(old, new, 1)

    for old, new, want in CASTS + AS_TARGET_CASTS:
        n = text.count(old)
        if n != want:
            raise SystemExit(f"patch_ioobj: {old!r} found {n}, want {want}")
        text = text.replace(old, new)

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
