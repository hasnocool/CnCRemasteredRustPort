#!/usr/bin/env python3
"""Post-cpp2rust fixes for the Tiberian Dawn ``SidebarClass`` translation.

The unit is 1092 own live lines. cpp2rust follows only direct bases, drops
base initialisers, and lowers qualified base calls to self-calls, so:

1. **Flattened prefixes restored** (declaration order): Gadget+Control
   fields into ToggleClass/ShapeButtonClass/SelectClass, ObjectType fields
   into TechnoTypeClass, Stage fields into StripClass, and the full
   SidebarClass prefix into DisplayStubClass (Map's type).
2. **Constructor chains restored** in Control/Toggle/ShapeButton
   constructs (the Gadget construct is already complete), and the shipped
   static-initialiser state in the `__static_init_*` bodies for Repair,
   Upgrade, Zoom, UpButton, DownButton, SelectButton, Background and Map.
3. **Qualified base calls rebound**: ControlClass::Draw_Me and
   ShapeButtonClass::Draw_Me called themselves; SelectClass::Action called
   itself instead of ControlClass::Action; SidebarClass's virtuals called
   themselves instead of PowerClass's. StageClass/PowerClass pointer casts
   inserted at the translator's uncast sites.
4. **Inherited-method shims** appended: Flag_To_Redraw/Add_A_Button/
   Remove_A_Button/Set_View_Dimensions/Help_Text_14/15 on SidebarClass and
   DisplayStubClass, Flag_To_Redraw on ToggleClass, Zap on ShapeButton/
   Select/SBGadget -- each delegating over the identical flattened prefix.
5. **memcpy over itself** in StripClass::Recalc: non-overlapping intrinsic
   replaced with `ptr::copy` (memcpy semantics).
6. `Fetch_Techno_Type` returns the base pointer type its callers assign to.
7. SidebarClass's C++-private fields widened to pub for the crate API.

Usage: patch_sidebar_td.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GADGET_PREFIX = """    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
"""

SHIMS = '''
// ---- inherited-method shims (patch_sidebar_td.py) -------------------------
// cpp2rust emits SidebarClass/DisplayStubClass calls to the PowerClass
// surface as methods on the derived types. Each shim delegates over the
// identical flattened prefix (PowerClass fields come first in both).

impl SidebarClass {
    pub unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        PowerClass::Flag_To_Redraw(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            complete,
        )
    }
    pub unsafe fn Add_A_Button<T>(&mut self, gadget: &mut T) {
        PowerClass::Add_A_Button(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            gadget as *mut T as *mut GadgetClass,
        )
    }
    pub unsafe fn Remove_A_Button<T>(&mut self, gadget: &mut T) {
        PowerClass::Remove_A_Button(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            gadget as *mut T as *mut GadgetClass,
        )
    }
    pub unsafe fn Set_View_Dimensions(&mut self, x: i32, y: i32, width: i32, height: i32) {
        PowerClass::Set_View_Dimensions(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            x, y, width, height,
        )
    }
    pub unsafe fn Help_Text_14(&mut self, text: i32, x: i32, y: i32, color: i32, try_you: bool) {
        PowerClass::Help_Text_14(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            text, x, y, color, try_you,
        )
    }
    pub unsafe fn Help_Text_15(&mut self, text: *const std::ffi::c_char, x: i32, y: i32, color: i32, try_you: bool) {
        PowerClass::Help_Text_15(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            text, x, y, color, try_you,
        )
    }
    pub unsafe fn Help_Text_16(&mut self, text: *const std::ffi::c_char, x: i32, y: i32, color: i32, try_you: bool, cost: i32) {
        PowerClass::Help_Text_16(
            &mut *(self as *mut SidebarClass as *mut PowerClass),
            text, x, y, color, try_you, cost,
        )
    }
}

impl DisplayStubClass {
    pub unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        PowerClass::Flag_To_Redraw(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            complete,
        )
    }
    pub unsafe fn Add_A_Button<T>(&mut self, gadget: &mut T) {
        PowerClass::Add_A_Button(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            gadget as *mut T as *mut GadgetClass,
        )
    }
    pub unsafe fn Remove_A_Button<T>(&mut self, gadget: &mut T) {
        PowerClass::Remove_A_Button(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            gadget as *mut T as *mut GadgetClass,
        )
    }
    pub unsafe fn Set_View_Dimensions(&mut self, x: i32, y: i32, width: i32, height: i32) {
        PowerClass::Set_View_Dimensions(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            x, y, width, height,
        )
    }
    pub unsafe fn Help_Text_14(&mut self, text: i32, x: i32, y: i32, color: i32, try_you: bool) {
        PowerClass::Help_Text_14(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            text, x, y, color, try_you,
        )
    }
    pub unsafe fn Help_Text_15(&mut self, text: *const std::ffi::c_char, x: i32, y: i32, color: i32, try_you: bool) {
        PowerClass::Help_Text_15(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            text, x, y, color, try_you,
        )
    }
    pub unsafe fn Help_Text_16(&mut self, text: *const std::ffi::c_char, x: i32, y: i32, color: i32, try_you: bool, cost: i32) {
        PowerClass::Help_Text_16(
            &mut *(self as *mut DisplayStubClass as *mut PowerClass),
            text, x, y, color, try_you, cost,
        )
    }
}

impl ToggleClass {
    pub unsafe fn Flag_To_Redraw(&mut self) {
        GadgetClass::Flag_To_Redraw(
            &mut *(self as *mut ToggleClass as *mut GadgetClass),
        )
    }
}

impl ShapeButtonClass {
    pub unsafe fn Zap(&mut self) {
        GadgetClass::Zap(
            &mut *(self as *mut ShapeButtonClass as *mut GadgetClass),
        )
    }
}

impl SidebarClass_StripClass_SelectClass {
    pub unsafe fn Zap(&mut self) {
        GadgetClass::Zap(
            &mut *(self as *mut SidebarClass_StripClass_SelectClass as *mut GadgetClass),
        )
    }
}

impl SidebarClass_SBGadgetClass {
    pub unsafe fn Zap(&mut self) {
        GadgetClass::Zap(
            &mut *(self as *mut SidebarClass_SBGadgetClass as *mut GadgetClass),
        )
    }
}
'''


def need(src: str, needle: str, why: str) -> None:
    if needle not in src:
        raise SystemExit("patch_sidebar_td: %s (missing: %s)" % (why, needle[:80]))


def patch_static_init(src: str, fn_name: str, inserts: str) -> str:
    """Insert field assignments after the zeroed `__v` in one static init."""
    start = src.index("unsafe fn %s" % fn_name)
    zeroed = src.index("std::mem::zeroed();", start)
    line_end = src.index("\n", zeroed)
    return src[:line_end + 1] + inserts + src[line_end + 1:]


def main() -> int:
    src = Path(sys.argv[1]).read_text()

    # 1. Flattened prefixes -------------------------------------------------
    need(src, "pub struct ToggleClass {\n    pub IsPressed: u32,", "ToggleClass shape")
    src = src.replace("pub struct ToggleClass {\n    pub IsPressed: u32,",
                      "pub struct ToggleClass {\n" + GADGET_PREFIX + "    pub IsPressed: u32,", 1)
    need(src, "pub struct ShapeButtonClass {\n    pub IsPressed: u32,", "ShapeButtonClass shape")
    src = src.replace("pub struct ShapeButtonClass {\n    pub IsPressed: u32,",
                      "pub struct ShapeButtonClass {\n" + GADGET_PREFIX + "    pub IsPressed: u32,", 1)
    need(src, "struct SidebarClass_StripClass_SelectClass {\n    pub Strip:", "SelectClass shape")
    src = src.replace("struct SidebarClass_StripClass_SelectClass {\n    pub Strip:",
                      "pub struct SidebarClass_StripClass_SelectClass {\n" + GADGET_PREFIX + "    pub Strip:", 1)
    need(src, "pub struct TechnoTypeClass {\n    pub Remap: i32,", "TechnoTypeClass shape")
    src = src.replace("pub struct TechnoTypeClass {\n    pub Remap: i32,",
                      "pub struct TechnoTypeClass {\n    pub CameoData: *const std::ffi::c_void,\n    pub Cost: i32,\n    pub Remap: i32,", 1)
    need(src, "pub struct SidebarClass_StripClass {\n    pub ObjectWidth: i32,", "StripClass shape")
    src = src.replace("pub struct SidebarClass_StripClass {\n    pub ObjectWidth: i32,",
                      "pub struct SidebarClass_StripClass {\n    pub Stage: i32,\n    pub Timer: i32,\n    pub Rate: i32,\n    pub ObjectWidth: i32,", 1)
    need(src, "pub struct DisplayStubClass {\n    pub RadY: i32,", "DisplayStubClass shape")
    src = src.replace("pub struct DisplayStubClass {\n    pub RadY: i32,",
                      "pub struct DisplayStubClass {\n"
                      "    pub IsRadarActive: bool,\n"
                      "    pub IsRepairMode: bool,\n"
                      "    pub IsSellMode: bool,\n"
                      "    pub SideX: i32,\n"
                      "    pub SideY: i32,\n"
                      "    pub SideBarWidth: i32,\n"
                      "    pub SideWidth: i32,\n"
                      "    pub SideHeight: i32,\n"
                      "    pub TopHeight: i32,\n"
                      "    pub MaxVisible: i32,\n"
                      "    pub ButtonOneWidth: i32,\n"
                      "    pub ButtonTwoWidth: i32,\n"
                      "    pub ButtonThreeWidth: i32,\n"
                      "    pub ButtonHeight: i32,\n"
                      "    pub Column: [SidebarClass_StripClass; 2],\n"
                      "    pub IsSidebarActive: u32,\n"
                      "    pub IsToRedraw: u32,\n"
                      "    pub IsRepairActive: u32,\n"
                      "    pub IsUpgradeActive: u32,\n"
                      "    pub IsDemolishActive: u32,\n"
                      "    pub RadY: i32,", 1)
    for field in ("IsRepairActive", "IsUpgradeActive", "IsDemolishActive"):
        old = "    %s: u32," % field
        if old in src:
            src = src.replace(old, "    pub %s: u32," % field, 1)

    # 2. Constructor chains --------------------------------------------------
    # ControlClass::construct_2 writes only ID; restore the Gadget chain.
    need(src, "        (&raw mut (*this).ID).write(0_u32);\n        (*this).ID = id;", "ControlClass construct_2")
    src = src.replace("        (&raw mut (*this).ID).write(0_u32);\n        (*this).ID = id;",
                      "        (&raw mut (*this).X).write(0_i32);\n"
                      "        (&raw mut (*this).Y).write(0_i32);\n"
                      "        (&raw mut (*this).Width).write(0_i32);\n"
                      "        (&raw mut (*this).Height).write(0_i32);\n"
                      "        (&raw mut (*this).Flags).write(0_u32);\n"
                      "        (&raw mut (*this).IsToRepaint).write(0_u32);\n"
                      "        (&raw mut (*this).IsSticky).write(0_u32);\n"
                      "        (&raw mut (*this).IsDisabled).write(0_u32);\n"
                      "        (*this).X = x;\n        (*this).Y = y;\n"
                      "        (*this).Width = w;\n        (*this).Height = h;\n"
                      "        (*this).Flags = flags;\n"
                      "        (*this).IsToRepaint = (false as u32);\n"
                      "        (*this).IsSticky = (sticky as u32);\n"
                      "        (*this).IsDisabled = (false as u32);\n"
                      "        if ((*this).IsSticky != 0) {\n"
                      "            (*this).Flags |= (((1) | (4)) as u32);\n"
                      "        }\n"
                      "        (&raw mut (*this).ID).write(0_u32);\n"
                      "        (*this).ID = id;", 1)
    # ToggleClass::construct writes only toggle fields; restore chain with
    # ControlClass(id, x, y, w, h, LEFTPRESS|LEFTRELEASE, true).
    need(src, "        (&raw mut (*this).IsPressed).write((false as u32));", "ToggleClass construct")
    src = src.replace("        (&raw mut (*this).IsPressed).write((false as u32));",
                      "        (&raw mut (*this).X).write(x);\n"
                      "        (&raw mut (*this).Y).write(y);\n"
                      "        (&raw mut (*this).Width).write(w);\n"
                      "        (&raw mut (*this).Height).write(h);\n"
                      "        (&raw mut (*this).Flags).write((((1) | (4)) as u32));\n"
                      "        (&raw mut (*this).IsToRepaint).write((false as u32));\n"
                      "        (&raw mut (*this).IsSticky).write((true as u32));\n"
                      "        (&raw mut (*this).IsDisabled).write((false as u32));\n"
                      "        (*this).Flags |= (((1) | (4)) as u32);\n"
                      "        (&raw mut (*this).ID).write(id);\n"
                      "        (&raw mut (*this).IsPressed).write((false as u32));", 1)
    # ShapeButtonClass::construct_1(id, x, y): ToggleClass(id, x, y, 0, 0).
    need(src, "        (&raw mut (*this).ShapeData).write(std::ptr::null());", "ShapeButtonClass construct_1")
    src = src.replace("        (&raw mut (*this).ShapeData).write(std::ptr::null());",
                      "        (&raw mut (*this).X).write(x);\n"
                      "        (&raw mut (*this).Y).write(y);\n"
                      "        (&raw mut (*this).Width).write(0_i32);\n"
                      "        (&raw mut (*this).Height).write(0_i32);\n"
                      "        (&raw mut (*this).Flags).write((((1) | (4)) as u32));\n"
                      "        (&raw mut (*this).IsToRepaint).write((false as u32));\n"
                      "        (&raw mut (*this).IsSticky).write((true as u32));\n"
                      "        (&raw mut (*this).IsDisabled).write((false as u32));\n"
                      "        (&raw mut (*this).ID).write(id);\n"
                      "        (&raw mut (*this).IsPressed).write((false as u32));\n"
                      "        (&raw mut (*this).IsOn).write((false as u32));\n"
                      "        (&raw mut (*this).IsToggleType).write((false as u32));\n"
                      "        (&raw mut (*this).ShapeData).write(std::ptr::null());", 1)
    # SelectClass NoInit construct: TD header has no NoInit ctor and the
    # translator drops the default ctor; patch the prefix zeroing only if
    # the NoInit construct exists in this output.
    sel_construct_needle = "        (&raw mut (*this).Strip).write(std::ptr::null_mut());"
    if sel_construct_needle in src:
        src = src.replace(sel_construct_needle,
                          "        (&raw mut (*this).X).write(0_i32);\n"
                          "        (&raw mut (*this).Y).write(0_i32);\n"
                          "        (&raw mut (*this).Width).write(0_i32);\n"
                          "        (&raw mut (*this).Height).write(0_i32);\n"
                          "        (&raw mut (*this).Flags).write(0_u32);\n"
                          "        (&raw mut (*this).IsToRepaint).write(0_u32);\n"
                          "        (&raw mut (*this).IsSticky).write(0_u32);\n"
                          "        (&raw mut (*this).IsDisabled).write(0_u32);\n"
                          "        (&raw mut (*this).ID).write(0_u32);\n"
                          "        (&raw mut (*this).Strip).write(std::ptr::null_mut());", 1)

    # Static initialisers: shipped default-ctor state.
    shape_init = "            __v.Flags = (5_u32);\n            __v.IsSticky = (1_u32);\n"
    for fn_name in ("__static_init_Repair_41", "__static_init_Upgrade_42",
                    "__static_init_Zoom_43", "__static_init_UpButton_51",
                    "__static_init_DownButton_52"):
        need(src, "unsafe fn %s" % fn_name, fn_name)
        src = patch_static_init(src, fn_name, shape_init)
    need(src, "unsafe fn __static_init_SelectButton_53", "SelectButton init")
    # The translator emits a flat from_fn for the [2][4] array; nest it and
    # stamp the shipped SelectClass ctor state (62x48, LEFTPRESS|RIGHTPRESS|
    # LEFTUP = 25) on every element.
    sel_old = """        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarClass_StripClass_SelectClass =
                std::mem::zeroed();

            __v
        })"""
    sel_new = """        std::array::from_fn::<_, 2, _>(|_| {
            std::array::from_fn::<_, 4, _>(|_| {
                let mut __v: SidebarClass_StripClass_SelectClass =
                    std::mem::zeroed();
                __v.Width = (32_i32);
                __v.Height = (24_i32);
                __v.Flags = (25_u32);
                __v
            })
        })"""
    if sel_old not in src:
        raise SystemExit("patch_sidebar_td: SelectButton static init shape not found")
    src = src.replace(sel_old, sel_new, 1)
    need(src, "unsafe fn __static_init_Background_44", "Background init")
    src = patch_static_init(src, "__static_init_Background_44",
                            "            __v.Flags = (8_u32);\n")
    need(src, "unsafe fn __static_init_Map_55", "Map init")
    src = patch_static_init(src, "__static_init_Map_55",
                            "            __v.IsTargettingMode = (-1_i32);\n"
                            "            __v.PendingHouse = HousesType_HOUSE_NONE;\n"
                            "            __v.RadarButton.Flags = (5_u32);\n"
                            "            __v.RadarButton.IsSticky = (1_u32);\n"
                            "            __v.PowerButton.Flags = (5_u32);\n"
                            "            __v.PowerButton.IsSticky = (1_u32);\n")

    # 3. Qualified base calls ------------------------------------------------
    # ControlClass::Draw_Me and ShapeButtonClass::Draw_Me self-calls (same
    # spelling twice; first is ControlClass, second ShapeButtonClass).
    needle = "        return (unsafe { self.Draw_Me(forced) });"
    if src.count(needle) != 2:
        raise SystemExit("patch_sidebar_td: Draw_Me self-calls = %d, want 2" % src.count(needle))
    src = src.replace(needle,
                      "        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });", 1)
    src = src.replace(needle,
                      "        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ShapeButtonClass as *mut GadgetClass), forced) });", 1)
    # SelectClass::Action qualified ControlClass::Action.
    needle = "(unsafe { self.Action(flags, key) });"
    if src.count(needle) != 2:
        raise SystemExit("patch_sidebar_td: SelectClass Action self-calls = %d, want 2" % src.count(needle))
    src = src.replace(needle,
                      "(unsafe { ControlClass::Action(&mut *(self as *mut SidebarClass_StripClass_SelectClass as *mut ControlClass), flags, key) });")
    # SidebarClass virtuals' qualified PowerClass calls.
    for call, args in (
            ("self.One_Time()", ""),
            ("self.Init_Clear()", ""),
            ("self.Init_IO()", ""),
            ("self.Init_Theater(theater)", "theater"),
            ("self.Refresh_Cells(cell, list)", "cell, list"),
            ("self.Draw_It(complete)", "complete"),
            ("self.AI(input, x, y)", "input, x, y")):
        needle = "(unsafe { %s });" % call
        n = src.count(needle)
        if n == 0:
            raise SystemExit("patch_sidebar_td: missing %s" % needle)
        method = call.split("(")[0].split(".")[1]
        argstr = (", " + args) if args else ""
        src = src.replace(needle,
                          "(unsafe { PowerClass::%s(&mut *(self as *mut SidebarClass as *mut PowerClass)%s) });"
                          % (method, argstr))
    # Uncast PowerClass pointer arguments.
    src2, n = re.subn(r"PowerClass::(\w+)\(\(self as \*mut SidebarClass\)",
                      r"PowerClass::\1((self as *mut SidebarClass as *mut PowerClass)", src)
    if n == 0:
        raise SystemExit("patch_sidebar_td: no uncast PowerClass self arguments")
    src = src2
    # Uncast StageClass arguments in StripClass methods.
    for fnname, cast in (("Graphic_Logic", "this as *mut StageClass"),
                         ("Fetch_Stage", "this as *const StageClass"),
                         ("Set_Rate", "this as *mut StageClass"),
                         ("Set_Stage", "this as *mut StageClass")):
        needle = "StageClass::%s(this" % fnname
        if needle not in src:
            raise SystemExit("patch_sidebar_td: missing StageClass::%s(this)" % fnname)
        src = src.replace(needle, "StageClass::%s(%s" % (fnname, cast))

    # 5. memcpy over itself.
    n = src.count("::std::ptr::copy_nonoverlapping")
    if n == 0:
        raise SystemExit("patch_sidebar_td: no memcpy sites found")
    src = src.replace("::std::ptr::copy_nonoverlapping", "::std::ptr::copy")

    # 6. Fetch_Techno_Type assignments to ObjectTypeClass* variables.
    need(src, "choice = (unsafe { Fetch_Techno_Type_176(otype, oid) });", "choice fetch site")
    src = src.replace("choice = (unsafe { Fetch_Techno_Type_176(otype, oid) });",
                      "choice = (unsafe { Fetch_Techno_Type_176(otype, oid) } as *const ObjectTypeClass);", 1)
    obj_old = """                                obj = (unsafe {
                                    let _type_: RTTIType =
                                        (*this).Buildables[(index) as usize].BuildableType;
                                    let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                                    Fetch_Techno_Type_176(_type_, _id)
                                });"""
    obj_new = """                                obj = (unsafe {
                                    let _type_: RTTIType =
                                        (*this).Buildables[(index) as usize].BuildableType;
                                    let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                                    Fetch_Techno_Type_176(_type_, _id) as *const ObjectTypeClass
                                });"""
    if obj_old not in src:
        raise SystemExit("patch_sidebar_td: obj fetch site not found")
    src = src.replace(obj_old, obj_new, 1)
    # sprintf %s argument: CrtArg::Str (the shim has no From<*const c_char>).
    spr_old = """                            Box::new([((*SpecialWeaponFile_18_get_mut())[(lp) as usize])
                                .into()]),"""
    spr_new = """                            Box::new([CrtArg::Str(
                                (*SpecialWeaponFile_18_get_mut())[(lp) as usize],
                            )]),"""
    # TD One_Time sprintfs from a local _file[] table, not SpecialWeaponFile;
    # patch the site only when this output contains it.
    if spr_old in src:
        src = src.replace(spr_old, spr_new, 1)
    # ToggleClass::Turn_Off on ShapeButton statics: cast to the base.
    for stat in ("Repair_41", "Upgrade_42"):
        pat = r"ToggleClass::Turn_Off\(\s*&raw mut \(\*%s_get_mut\(\)\)," % stat
        src2, n = re.subn(pat, "ToggleClass::Turn_Off(\n                    &raw mut (*%s_get_mut()) as *mut ToggleClass," % stat, src)
        if n != 1:
            raise SystemExit("patch_sidebar_td: Turn_Off site for %s = %d" % (stat, n))
        src = src2

    # TD One_Time/Init_Theater sprintf from local _file[] char* tables:
    # CrtArg has no From<*mut c_char>; wrap every such site in CrtArg::Str.
    src, n_file = re.subn(
        r"\(\(\*_file_(\d+)_get_mut\(\)\)\[\(lp\) as usize\]\)\s*\.into\(\)",
        r"CrtArg::Str(((*_file_\1_get_mut())[(lp) as usize]))", src)
    if n_file == 0:
        raise SystemExit("patch_sidebar_td: no _file sprintf sites found")

    # The one switch!-macro site (StripClass::AI pending-object switch)
    # carries C++ arm-ending `break;` statements; arms already diverge, so
    # drop the two breaks following the switch! (they would need a label).
    sw = src.find("switch!(match")
    if sw >= 0:
        head, tail = src[:sw], src[sw:]
        tail = tail.replace("\n                                                break;", "", 2)
        src = head + tail

    # StripClass::AI pending-object switch: C++ UNIT/AIRCRAFT falls
    # through into the BUILDING arm (VOX_CONSTRUCTION when not blocked);
    # the translator's switch! arms do not fall through, so append the
    # BUILDING speech to the UNIT/AIRCRAFT arm.
    fall_old = """                                                });
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {"""
    fall_new_tmpl = """                                                });
                                                if !(unsafe {
                                                    FactoryClass::Is_Blocked(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                }) {
                                                    (unsafe {
                                                        Speak_%s(VoxType_VOX_CONSTRUCTION)
                                                    });
                                                }
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {"""
    m = re.search(r"Speak_(\d+)\(VoxType_VOX_CONSTRUCTION\)", src)
    if not m or fall_old not in src:
        raise SystemExit("patch_sidebar_td: AI fallthrough site not found")
    src = src.replace(fall_old, fall_new_tmpl % m.group(1), 1)

    # 7. Widen the translator's private &mut-self methods (the virtuals and
    # inline gadget bodies) so the crate API can call them.
    src2, n = re.subn(r"(?m)^(\s*)unsafe fn (\w+)\(&mut self", r"\1pub unsafe fn \2(&mut self", src)
    if n == 0:
        raise SystemExit("patch_sidebar_td: no private &mut-self methods found")
    src = src2
    src2, n = re.subn(r"(?m)^(\s*)unsafe fn (\w+)\(this", r"\1pub unsafe fn \2(this", src)
    if n == 0:
        raise SystemExit("patch_sidebar_td: no private free-fn methods found")
    src = src2

    # 4. Shims (appended last so signature checks above see raw output).
    src = src + SHIMS

    # --- packed SIDEBAR.H bitfield word guards --------------------------------
    # The normalize --bitfields pass (manifest from prepare_sidebar_td.py)
    # lowered SidebarClass's two flag runs and nested StripClass's one run
    # into Bits_* words with get_/set_ accessors. Assert the packed shape
    # in both struct blocks (the IsToRedraw name exists on both structs,
    # in different words, so a whole-text check would be meaningless).
    for sname, words, flags in (
            ("SidebarClass", ("Bits_IsSidebarActive", "Bits_IsRepairActive"),
             ("IsSidebarActive", "IsRepairActive", "IsUpgradeActive",
              "IsDemolishActive")),
            ("SidebarClass_StripClass", ("Bits",),
             ("IsBuilding", "IsScrollingDown", "IsScrolling"))):
        m = re.search(r"pub struct %s \{([\s\S]*?)\n\}" % sname, src)
        if not m:
            raise SystemExit("patch_sidebar_td: the %s struct is missing" % sname)
        body = m.group(1)
        for word in words:
            if "%s: u32," % word not in body:
                raise SystemExit(
                    "patch_sidebar_td: %s does not carry %s" % (sname, word))
        for flag in flags:
            if re.search(r"\n\s*(?:pub\s+)?%s\s*:" % flag, body):
                raise SystemExit(
                    "patch_sidebar_td: %s still declares %s unpacked"
                    % (sname, flag))
    for acc in ("get_IsSidebarActive", "set_IsSidebarActive",
                "get_IsRepairActive", "set_IsRepairActive",
                "get_IsBuilding", "set_IsBuilding",
                "get_IsToRedraw", "set_IsToRedraw"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, src):
            raise SystemExit("patch_sidebar_td: the bitfield accessor %s is missing" % acc)

    Path(sys.argv[2]).write_text(src)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
