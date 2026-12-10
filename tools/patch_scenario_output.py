#!/usr/bin/env python3
"""Post-cpp2rust fixes for cnc_scenario. Usage: IN.rs OUT.rs

Asserts the shipped shape, then:

1. Adds the recorder-closure fields cpp2rust's flat structs lost
   (`IsInLimbo`/`Strength` on the Techno-derived classes, which live
   on `ObjectClass` in the stub).
2. Casts derived pointers to the base pointers the stub signatures
   name (`CCINIClass` -> `INIClass`, Techno-derived -> `ObjectClass`,
   `MapClass` -> `SidebarClass`): cpp2rust's flat structs have no
   inheritance, so the shipped conversions become explicit casts.
3. Routes `libc::strcasecmp`/`malloc_unsafe` onto the libc shim,
   casts the two `%s` sprintf pointer args for `CrtArg`, and gives
   the empty stub body `Nearby_Location_15` its 0 return.
4. Dereferences the `fixed` values passed by value (the trait impls
   in lib.rs make `fixed` Copy) and stops `__cpp2rust_init_globals`
   moving out of the non-Copy globals.
"""
import re
import sys
from pathlib import Path


def sub(text, pat, repl, why):
    new, n = re.subn(pat, repl, text)
    if n == 0:
        raise SystemExit(f"patch_scenario: not found for {why}: {pat[:80]}")
    print(f"patch_scenario: {why}: {n}")
    return new

def box_zero_static(text, name, ty, must_contain, why):
    # Re-home one huge all-zero static behind a Box so its initializer
    # is written in place on the heap. Returning the value by value
    # through OnceLock::get_or_init made every layer of that call in
    # unoptimised builds reserve a full-size stack slot (MapClass is
    # 524312 bytes: 65536 cells), which overflowed the default 2 MiB
    # test-thread stack. The shape is asserted so a translator change
    # that stops the initializer being all-zero fails here loudly.
    # (Angle brackets via chr(60)/chr(62): keeps markup-like literals
    # out of this patch script's own text.)
    lt, gt = chr(60), chr(62)
    pat = re.compile(
        "unsafe fn __static_init_" + name + r"\(\) -> " + name
        + "_SyncCell" + lt + re.escape(ty) + gt + r" \{([\s\S]*?)\n\}")
    m = pat.search(text)
    if not m:
        raise SystemExit(f"patch_scenario: __static_init_{name} shape missing")
    if must_contain not in m.group(1):
        raise SystemExit(
            f"patch_scenario: __static_init_{name} is not the asserted "
            f"all-zero initializer ({must_contain!r} not in body)")
    new_init = (
        f"unsafe fn __static_init_{name}() -> {name}_SyncCell{lt}Box{lt}{ty}{gt}{gt} {{\n"
        f"    // {why}\n"
        f"    let mut boxed: Box{lt}std::mem::MaybeUninit{lt}{ty}{gt}{gt} = Box::new_uninit();\n"
        f"    unsafe {{ std::ptr::write_bytes(boxed.as_mut_ptr().cast::{lt}{ty}{gt}(), 0, 1); }}\n"
        f"    {name}_SyncCell(unsafe {{ Box::from_raw(Box::into_raw(boxed) as *mut {ty}) }})\n"
        f"}}")
    text = text[:m.start()] + new_init + text[m.end():]
    old_decl = f"pub static {name}: std::sync::OnceLock{lt}{name}_SyncCell{lt}{ty}{gt}{gt}"
    if text.count(old_decl) != 1:
        raise SystemExit(f"patch_scenario: {name} static decl shape missing")
    text = text.replace(
        old_decl,
        f"pub static {name}: std::sync::OnceLock{lt}{name}_SyncCell{lt}Box{lt}{ty}{gt}{gt}{gt}", 1)
    old_ty = f"{name}_SyncCell{lt}{ty}{gt}"
    if text.count(old_ty) != 2:
        raise SystemExit(
            f"patch_scenario: {name} get_mut cast mentions "
            f"{text.count(old_ty)}, expected 2")
    text = text.replace(old_ty, f"{name}_SyncCell{lt}Box{lt}{ty}{gt}{gt}")
    print(f"patch_scenario: boxed huge static {name}")
    return text



def main() -> int:
    text = Path(sys.argv[1]).read_text()
    if "pub struct ScenarioClass {" not in text:
        raise SystemExit("patch_scenario: ScenarioClass struct missing")
    if "pub unsafe fn __cpp2rust_init_globals()" not in text:
        raise SystemExit("patch_scenario: init_globals missing")

    # 3. libc routes + sprintf args + empty body.
    text = sub(text, r"libc::strcasecmp\(", "cnc_strcasecmp(", "strcasecmp route")
    text = sub(text, r"malloc_unsafe\(", "cnc_malloc(", "malloc route")
    text = sub(text, r"\(name\)\.into\(\)", "(name as usize).into()", "sprintf name")
    text = sub(
        text,
        r"\(\(\*VQName_60_get_mut\(\)\)\s*\[\(\(\*Scen_40_get_mut\(\)\)\.BriefMovie\)\s*as usize\]\)\s*\.into\(\)\]",
        "(((*VQName_60_get_mut())[((*Scen_40_get_mut()).BriefMovie) as usize] as usize).into())]",
        "sprintf VQName",
    )
    text = sub(
        text,
        r"(pub unsafe fn Nearby_Location_15\(\s*this: \*mut Self,[^)]*\) -> i16 \{\n)    \}",
        r"\g<1>        return 0_i16;\n    }",
        "Nearby_Location_15 return",
    )

    # 1. Lost ObjectClass fields on Techno-derived flat structs.
    for cls in ("UnitClass", "InfantryClass", "VesselClass"):
        empty = f"pub struct {cls} {{}}"
        typed = f"pub struct {cls} {{\n    pub Type: InfantryType,\n}}"
        if empty in text:
            text = text.replace(empty, f"pub struct {cls} {{\n    pub IsInLimbo: bool,\n    pub Strength: i32,\n}}", 1)
        elif typed in text:
            text = text.replace(typed, f"pub struct {cls} {{\n    pub IsInLimbo: bool,\n    pub Strength: i32,\n    pub Type: InfantryType,\n}}", 1)
        else:
            raise SystemExit(f"patch_scenario: {cls} struct shape missing")
    print("patch_scenario: IsInLimbo/Strength fields: 3")

    # 2a. CCINIClass -> INIClass at INIClass:: calls.
    text = sub(text, r"&raw mut ini(?![\w])", "(&raw mut ini) as *mut INIClass", "ini cast")
    text = sub(text, r"(CCINIClass::\w+\(\s*)\(&raw mut ini\) as \*mut INIClass", r"\g<1>&raw mut ini", "ini uncast")
    # 2b. Map -> SidebarClass.
    text = sub(
        text,
        r"SidebarClass::Activate\(\s*&raw mut \(\*Map_117_get_mut\(\)\)",
        "SidebarClass::Activate(\n                (&raw mut (*Map_117_get_mut())) as *mut SidebarClass",
        "sidebar cast",
    )
    # 2c. ObjectClass base casts.
    text = sub(text, r"ObjectClass::Unlimbo\(\s*&raw mut \(\*obj\)", "ObjectClass::Unlimbo(\n                            (&raw mut (*obj)) as *mut ObjectClass", "unlimbo obj cast")
    text = sub(text, r"ObjectClass::What_Am_I\(&raw mut \(\*techno\)\)", "ObjectClass::What_Am_I((&raw mut (*techno)) as *mut ObjectClass)", "whatami techno cast")
    text = sub(text, r"ObjectClass::What_Am_I\(&raw mut \(\*obj\)\)", "ObjectClass::What_Am_I((&raw mut (*obj)) as *mut ObjectClass)", "whatami obj cast")
    text = sub(text, r"Scan_Place_Object_176\(obj,", "Scan_Place_Object_176(obj as *mut ObjectClass,", "scan place cast")
    text = sub(text, r"\(obj as \*mut UnitClass\)", "(obj as *mut ObjectClass)", "flag attach cast")
    # 2d. __p Unit/Infantry/Vessel blocks assigned to TechnoClass* obj.
    out = []
    last = 0
    n = 0
    for m in re.finditer(r"__p\n(\s*\};)", text):
        window = text[max(0, m.start() - 3000):m.start()]
        if re.search(r"let mut __p: \*mut (UnitClass|InfantryClass|VesselClass)", window):
            out.append(text[last:m.start()])
            out.append("__p as *mut TechnoClass\n" + m.group(1))
            last = m.end()
            n += 1
    if n == 0:
        raise SystemExit("patch_scenario: no __p techno casts found")
    out.append(text[last:])
    text = "".join(out)
    print(f"patch_scenario: __p techno casts: {n}")

    # 4a. fixed by-value args.
    text = sub(text, r"std::ptr::write\(&raw mut _arg3, &newsat\)", "std::ptr::write(&raw mut _arg3, newsat)", "newsat arg")
    text = sub(text, r"std::ptr::write\(&raw mut _d, &\(\*Scen_40_get_mut\(\)\)\.CarryOverPercent\)", "std::ptr::write(&raw mut _d, (*Scen_40_get_mut()).CarryOverPercent)", "carryover arg")

    # 4b. init_globals non-Copy globals.
    for name in ("OriginalPalette_112", "GamePalette_113", "Options_114", "Theme_115",
                 "Session_116", "Map_117", "ColorRemaps_118", "Triggers_111", "Sidebar_109",
                 "Scen_40", "Rule_43"):
        old = f"    *{name}_get();\n"
        if old not in text:
            raise SystemExit(f"patch_scenario: init_globals line missing for {name}")
        text = text.replace(old, f"    let _ = {name}_get();\n", 1)
    print("patch_scenario: init_globals lets: 9")
    # 5. Restore ScenarioClass::construct (normaliser dropped it).
    construct = '''
pub unsafe fn construct(this: *mut Self) {
        (*this).Difficulty = DiffType_DIFF_NORMAL;
        (*this).CDifficulty = DiffType_DIFF_NORMAL;
        TTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Timer, 0);
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).MissionTimer, 0);
        {
            let sr = (*Rule_43_get_mut()).ShroudRate;
            let v = operator_mul_1(900, &sr);
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).ShroudTimer, v);
        }
        (*this).Scenario = 1;
        (*this).Theater = TheaterType_THEATER_TEMPERATE;
        (*this).IntroMovie = VQType_VQ_NONE;
        (*this).BriefMovie = VQType_VQ_NONE;
        (*this).WinMovie = VQType_VQ_NONE;
        (*this).WinMovie2 = VQType_VQ_NONE;
        (*this).WinMovie3 = VQType_VQ_NONE;
        (*this).WinMovie4 = VQType_VQ_NONE;
        (*this).LoseMovie = VQType_VQ_NONE;
        (*this).ActionMovie = VQType_VQ_NONE;
        (*this).TransitTheme = ThemeType_THEME_NONE;
        (*this).PlayerHouse = HousesType_HOUSE_GREECE;
        (*this).CarryOverPercent = std::mem::zeroed();
        (*this).CarryOverMoney = 0;
        (*this).CarryOverCap = 0;
        (*this).Percent = 0;
        (*this).BridgeCount = 0;
        (*this).CarryOverTimer = 0;
        (*this).IsBridgeChanged = 0;
        (*this).IsGlobalChanged = 0;
        (*this).IsToCarryOver = 0;
        (*this).IsToInherit = 0;
        (*this).IsTanyaEvac = 0;
        (*this).IsFadingBW = 0;
        (*this).IsFadingColor = 0;
        (*this).IsEndOfGame = 0;
        (*this).IsInheritTimer = 0;
        (*this).IsNoSpyPlane = 0;
        (*this).IsSkipScore = 0;
        (*this).IsOneTimeOnly = 0;
        (*this).IsNoMapSel = 0;
        (*this).IsTruckCrate = 0;
        (*this).IsMoneyTiberium = 0;
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).FadeTimer, 0);
        for index in 0..101usize {
            (*this).Waypoint[index] = -1;
        }
        (*this).Description[0] = 0;
        (*this).ScenarioName[0] = 0;
        (*this).BriefingText[0] = 0;
        for flag in (*this).GlobalFlags.iter_mut() {
            *flag = false;
        }
        for view in (*this).Views.iter_mut() {
            *view = 0;
        }
    }
'''
    anchor = "impl ScenarioClass {\n"
    if anchor not in text:
        raise SystemExit("patch_scenario: impl ScenarioClass missing")
    text = text.replace(anchor, anchor + construct, 1)
    print("patch_scenario: ScenarioClass::construct restored")

    # 6. Publish fixed::Data for the lib.rs snapshot (shipped union member).
    text = sub(text, r"pub struct fixed \{\n    Data: anon_28,\n\}", "pub struct fixed {\n    pub Data: anon_28,\n}", "fixed Data pub")
    # 7. Box the 512 KiB Map static (see box_zero_static).
    text = box_zero_static(
        text, "Map_117", "MapClass", "std::mem::zeroed",
        "Boxed by patch_scenario_output.py: MapClass is 524312 bytes; returning it by value through OnceLock overflowed debug test-thread stacks, so zero-initialise in place on the heap.")

    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
