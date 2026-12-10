#!/usr/bin/env python3
"""Semantic fixes the TD IOOBJ translation needs. Usage: IN.rs OUT.rs

cpp2rust drops base classes, leaving derived structs with only their
direct fields -- but the generated base calls pass `this` across,
which only works if the Rust layouts carry the shipped prefixes.
The patch flattens the TD hierarchy to the stub layouts (offsets
verified against the C++ stub TU):

    ObjectClass {Id, Next, Trigger} (24)
    RadioClass +Radio (32); TechnoClass +CargoHold@32, House@40 (48)
    FootClass +Team@48, Member@56, IsActive@64 (72)
    DriveClass +Class@72 (80); Turret/TarCom same; Unit +Tiberium@80 (88)
    Infantry/Aircraft +Class@72 (80); Building Techno+Class@48,Factory@56 (64)
    Bullet Object+Class@24,Payback@32 (40)
    Anim Object+Class@24,Object@32,VirtualAnim@40 (48)
    Overlay/Smudge/Template/Terrain Object+Class@24 (32)
    FactoryClass {Object, House} (StageClass base is empty)

Base-call casts: qualified calls pass `this` cast to the base
(offset 0 on the primary chain); CargoClass adjusts by the 32-byte
RadioClass subobject. As_Target receivers cast to ObjectClass.
"""
import re
import sys
from pathlib import Path

OBJ = """    pub Id: i32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
"""
RADIO = OBJ + "    pub Radio: *mut RadioClass,\n"
TECHNO = RADIO + "    pub CargoHold: *mut FootClass,\n"
FOOT = TECHNO + """    pub House: *mut HouseClass,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
"""
DRIVE = FOOT + "    pub Class: *mut UnitTypeClass,\n"

FLATTEN = {
    """pub struct MissionClass {}""":
    """pub struct MissionClass {
""" + OBJ + """}""",
    """pub struct RadioClass {
    pub Radio: *mut RadioClass,
}""":
    """pub struct RadioClass {
""" + RADIO + """}""",
    """pub struct TechnoClass {
    pub House: *mut HouseClass,
}""":
    """pub struct TechnoClass {
""" + TECHNO + """    pub House: *mut HouseClass,
}""",
    """pub struct FootClass {
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsActive: bool,
}""":
    """pub struct FootClass {
""" + FOOT + """}""",
    """pub struct DriveClass {
    pub Class: *mut UnitTypeClass,
}""":
    """pub struct DriveClass {
""" + DRIVE + """}""",
    """pub struct TurretClass {}""":
    """pub struct TurretClass {
""" + DRIVE + """}""",
    """pub struct TarComClass {}""":
    """pub struct TarComClass {
""" + DRIVE + """}""",
    """pub struct UnitClass {
    pub TiberiumUnloadRefinery: *mut BuildingClass,
}""":
    """pub struct UnitClass {
""" + DRIVE + """    pub TiberiumUnloadRefinery: *mut BuildingClass,
}""",
    """pub struct InfantryClass {
    pub Class: *mut InfantryTypeClass,
}""":
    """pub struct InfantryClass {
""" + FOOT + """    pub Class: *mut InfantryTypeClass,
}""",
    """pub struct AircraftClass {
    pub Class: *mut AircraftTypeClass,
}""":
    """pub struct AircraftClass {
""" + FOOT + """    pub Class: *mut AircraftTypeClass,
}""",
    """pub struct BuildingClass {
    pub Class: *mut BuildingTypeClass,
    pub Factory: *mut FactoryClass,
}""":
    """pub struct BuildingClass {
""" + TECHNO + """    pub House: *mut HouseClass,
    pub Class: *mut BuildingTypeClass,
    pub Factory: *mut FactoryClass,
}""",
    """pub struct BulletClass {
    pub Class: *mut BulletTypeClass,
    pub Payback: *mut TechnoClass,
}""":
    """pub struct BulletClass {
""" + OBJ + """    pub Class: *mut BulletTypeClass,
    pub Payback: *mut TechnoClass,
}""",
    """pub struct AnimClass {
    pub Class: *mut AnimTypeClass,
    pub Object: *mut ObjectClass,
    pub VirtualAnim: *mut AnimClass,
}""":
    """pub struct AnimClass {
""" + OBJ + """    pub Class: *mut AnimTypeClass,
    pub Object: *mut ObjectClass,
    pub VirtualAnim: *mut AnimClass,
}""",
}
for _cls, _ty in (("OverlayClass", "OverlayTypeClass"),
                  ("SmudgeClass", "SmudgeTypeClass"),
                  ("TemplateClass", "TemplateTypeClass"),
                  ("TerrainClass", "TerrainTypeClass")):
    FLATTEN["""pub struct %s {
    pub Class: *mut %s,
}""" % (_cls, _ty)] = """pub struct %s {
""" % _cls + OBJ + """    pub Class: *mut %s,
}""" % _ty

BASES = ("ObjectClass", "MissionClass", "RadioClass", "TechnoClass",
         "FootClass", "DriveClass", "TurretClass", "TarComClass",
         "StageClass", "FlasherClass", "DoorClass", "FlyClass",
         "FuseClass")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for old, new in FLATTEN.items():
        if text.count(old) != 1:
            raise SystemExit(f"patch_ioobj_td: struct shape not found once: {old[:50]!r}")
        text = text.replace(old, new, 1)

    # Qualified base calls: cast `this` to the base (offset 0 primary
    # chain); CargoClass sits at offset 32 in flattened TechnoClass.
    for base in BASES:
        for meth in ("Code_Pointers", "Decode_Pointers"):
            old = "%s::%s(this)" % (base, meth)
            if old in text:
                text = text.replace(old, "%s::%s(this as *mut %s)" % (base, meth, base))
    for meth in ("Code_Pointers", "Decode_Pointers"):
        old = "CargoClass::%s(this)" % meth
        if old in text:
            text = text.replace(
                old,
                "CargoClass::%s((this as *mut u8).add(32) as *mut CargoClass)" % meth)

    # As_Target receivers on derived pointees cast to ObjectClass.
    for field in ("Member", "Radio", "Payback", "Object", "CargoHold",
                  "Next", "Trigger", "VirtualAnim",
                  "TiberiumUnloadRefinery", "Team"):
        pat = re.compile(
            r"ObjectClass::As_Target\(&raw const \(\*\(\*this\)\.%s\)\)" % field)
        text = pat.sub(
            r"ObjectClass::As_Target(&raw const (*(*this).%s) as *const ObjectClass)" % field,
            text)

    # RegisterFoot forwards a FootClass* as TechnoClass*.
    text = text.replace(
        "CNC_IOObj_RegisterTechno_8(ptr)",
        "CNC_IOObj_RegisterTechno_8(ptr as *mut TechnoClass)")

    # TD cpp casts Class fields to const* in Code_Pointers; the Rust
    # fields are *mut. Dropping .cast_const() is safe (*mut coerces
    # to *const at use sites), and the HouseTypeClass cast flips.
    text = text.replace(".cast_const()", "")
    text = text.replace(".House as *const HouseTypeClass",
                        ".House as *mut HouseTypeClass")
    # Registry forwards pass derived pointers as base pointers.
    text = re.sub(r"CNC_IOObj_RegisterTechno_(\d+)\(ptr\)",
                  r"CNC_IOObj_RegisterTechno_\1(ptr as *mut TechnoClass)", text)
    text = re.sub(r"CNC_IOObj_RegisterObject_(\d+)\(ptr\)",
                  r"CNC_IOObj_RegisterObject_\1(ptr as *mut ObjectClass)", text)

    # RadioClass::Decode assigns As_Techno (TechnoClass*) to Radio*.
    text = text.replace(
        "(*this).Radio = (unsafe { As_Techno_31(((*this).Radio as i32), false) });",
        "(*this).Radio = (unsafe { As_Techno_31(((*this).Radio as i32), false) } as *mut RadioClass);")

    # RegisterTechno also registers into the Object table.
    text, n_reg = re.subn(
        r"(RegObjects_\d+_get_mut\(\)\)\s*\[[^\]]*\] = )ptr;",
        r"\1ptr as *mut ObjectClass;", text)
    if n_reg != 2:
        raise SystemExit(f"patch_ioobj_td: RegObjects assignments = {n_reg}, want 2")

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
