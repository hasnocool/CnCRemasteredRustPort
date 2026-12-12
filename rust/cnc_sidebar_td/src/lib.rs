//! `SidebarClass` from `TIBERIANDAWN/SIDEBAR.CPP` / `SIDEBAR.H`.
//!
//! The Tiberian Dawn sidebar: repair/upgrade/zoom buttons plus two build
//! strips with scroll/flash/production logic and cameo rendering.
//! Measured with `tools/measure_units.py --defines shipped`: 1092 own
//! live lines reaching BuildingClass, BuildingTypeClass, CCFileClass,
//! ControlClass, EventClass, FactoryClass, MixFileClass, ObjectTypeClass,
//! PowerClass, SBGadgetClass, SelectClass, ShapeButtonClass,
//! SidebarClass, StripClass, TechnoClass and TechnoTypeClass.
//!
//! The closure those lines reach (gadget chain, power/display surface,
//! factories, house, techno types, events, MFCD shapes, palette tables,
//! the `Map` display object) is carried by
//! `cpp/extracted/sidebar_td/sidebarstub.h`, `sidebarmapstub.h` and
//! `sidebarstub.cpp`, translated with the unit, so both halves of the
//! differential harness run the same closure. The shipped one-bit fields
//! are flattened to full-width `u32` (every use is boolean). Pinned
//! shipped values are documented in `sidebarstub.h` and asserted by
//! `tools/prepare_sidebar_td.py` / `tools/patch_sidebar_td.py`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

macro_rules! switch {
    ($e:expr) => {{
        $e
    }};
}

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;

    /// `snprintf(dst, size, "%s%s", a, b)`, the only form the closure uses
    /// (`Fading_Table_Name` in sidebarstub.cpp).
    ///
    /// # Safety
    /// `dst` must be writable for `size` bytes; `a`/`b` NUL-terminated.
    pub unsafe fn cnc_snprintf(
        dst: *mut std::ffi::c_char,
        size: usize,
        _fmt: *const std::ffi::c_char,
        a: *const std::ffi::c_char,
        b: *const std::ffi::c_char,
    ) {
        unsafe {
            if dst.is_null() || size == 0 {
                return;
            }
            let mut count: usize = 0;
            for v in [a, b] {
                let bytes: &[u8] = if v.is_null() {
                    b""
                } else {
                    std::ffi::CStr::from_ptr(v).to_bytes()
                };
                let take = bytes.len().min(size - 1 - count);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst.add(count) as *mut u8, take);
                count += take;
            }
            *dst.add(count) = 0;
        }
    }

    include!("generated.rs");
}

pub use generated::*;

/// One strip in the shipped `StripClass(InitClass const &)` state
/// (`SIDEBAR.CPP:1090-1111`). `LastSlid` is not in the shipped init list;
/// it is excluded from snapshots.
pub fn init_strip_shipped(strip: &mut SidebarClass_StripClass) {
    // TD `StripClass()` (`SIDEBAR.CPP:1063-1077`) sets only the scrolling
    // flags, TopIndex/Slid/BuildableCount and the buildable slots; the
    // StageClass base ctor zeroes Stage/Timer/Rate. Remaining fields are
    // indeterminate in shipped code; zeroed here (documented narrowing,
    // harness placement-news C++ objects on zeroed memory to match).
    strip.Stage = 0;
    strip.Timer = 0;
    strip.Rate = 0;
    strip.ObjectWidth = 0;
    strip.ObjectHeight = 0;
    strip.StripWidth = 0;
    strip.LeftEdgeOffset = 0;
    strip.ButtonSpacingOffset = 0;
    strip.X = 0;
    strip.Y = 0;
    strip.ID = 0;
    strip.set_IsToRedraw(0);
    strip.set_IsBuilding(0);
    strip.set_IsScrollingDown(0);
    strip.set_IsScrolling(0);
    strip.Flasher = 0;
    strip.TopIndex = 0;
    strip.Scroller = 0;
    strip.Slid = 0;
    strip.BuildableCount = 0;
    for b in strip.Buildables.iter_mut() {
        b.BuildableID = 0;
        b.BuildableType = RTTIType_RTTI_NONE;
        b.Factory = -1;
        b.BuildableViaCapture = false;
    }
}

/// A `SidebarClass` in the shipped freshly-constructed state
/// (`SIDEBAR.CPP:142-172`): flags off except IsToRedraw, the sidebar
/// window rect, strips placement-newed with InitClass, column origins.
pub fn new_sidebar() -> Box<SidebarClass> {
    // TD `SidebarClass()` (`SIDEBAR.CPP:145-153`) sets only the five flags;
    // strips are default-constructed members. No window rect (One_Time
    // computes it from SeenBuff/Map geometry).
    let mut sb = Box::new(SidebarClass::default());
    sb.set_IsSidebarActive(0);
    sb.set_IsToRedraw(1);
    sb.set_IsRepairActive(0);
    sb.set_IsUpgradeActive(0);
    sb.set_IsDemolishActive(0);
    for col in sb.Column.iter_mut() {
        init_strip_shipped(col);
    }
    sb
}

fn strip_snapshot(col: &SidebarClass_StripClass, out: &mut Vec<i64>) {
    out.push(col.ObjectWidth as i64);
    out.push(col.ObjectHeight as i64);
    out.push(col.StripWidth as i64);
    out.push(col.LeftEdgeOffset as i64);
    out.push(col.ButtonSpacingOffset as i64);
    out.push(col.X as i64);
    out.push(col.Y as i64);
    out.push(col.ID as i64);
    out.push(col.get_IsToRedraw() as i64);
    out.push(col.get_IsBuilding() as i64);
    out.push(col.get_IsScrollingDown() as i64);
    out.push(col.get_IsScrolling() as i64);
    out.push(col.Flasher as i64);
    out.push(col.TopIndex as i64);
    out.push(col.Scroller as i64);
    out.push(col.Slid as i64);
    out.push(col.BuildableCount as i64);
    for b in col.Buildables.iter() {
        out.push(b.BuildableID as i64);
        out.push(b.BuildableType as i64);
        out.push(b.Factory as i64);
        out.push(b.BuildableViaCapture as i64);
    }
}

/// `[8 flags, 2 x 137 strip fields]` = 282 values (TD strip has no
/// LastSlid; 30 buildables).
pub fn snapshot(sb: &SidebarClass) -> Vec<i64> {
    let mut out = vec![
        sb.get_IsSidebarActive() as i64,
        sb.get_IsToRedraw() as i64,
        sb.get_IsRepairActive() as i64,
        sb.get_IsUpgradeActive() as i64,
        sb.get_IsDemolishActive() as i64,
        sb.IsRadarActive as i64,
        sb.IsRepairMode as i64,
        sb.IsSellMode as i64,
    ];
    for col in sb.Column.iter() {
        strip_snapshot(col, &mut out);
    }
    out
}

fn button_snapshot(b: &ShapeButtonClass, out: &mut Vec<i64>) {
    out.push(b.ID as i64);
    out.push(b.X as i64);
    out.push(b.Y as i64);
    out.push(b.Width as i64);
    out.push(b.Height as i64);
    out.push(b.Flags as i64);
    out.push(b.IsSticky as i64);
    out.push(b.IsDisabled as i64);
    out.push(b.IsPressed as i64);
    out.push(b.IsOn as i64);
    out.push(b.IsToggleType as i64);
    out.push(b.ReflectButtonState as i64);
    out.push(b.ShapeData as usize as i64);
}

/// Cross-side identity tag for a sidebar button pointer: the statics have
/// different addresses on each side, so the harness compares identities.
pub fn button_tag(ptr: usize) -> i64 {
    if ptr == 0 {
        return -1;
    }
    unsafe {
        if ptr == Repair_41_get() as *const ShapeButtonClass as usize {
            return 0;
        }
        if ptr == Upgrade_42_get() as *const ShapeButtonClass as usize {
            return 1;
        }
        if ptr == Zoom_43_get() as *const ShapeButtonClass as usize {
            return 2;
        }
        if ptr == Background_44_get() as *const SidebarClass_SBGadgetClass as usize {
            return 3;
        }
        let map = Map_55_get();
        if ptr == &map.RadarButton as *const ShapeButtonClass as usize {
            return 4;
        }
        if ptr == &map.PowerButton as *const ShapeButtonClass as usize {
            return 5;
        }
        for i in 0..2 {
            if ptr == &UpButton_51_get()[i] as *const ShapeButtonClass as usize {
                return (10 + i) as i64;
            }
            if ptr == &DownButton_52_get()[i] as *const ShapeButtonClass as usize {
                return (20 + i) as i64;
            }
        }
        for c in 0..2 {
            for i in 0..4 {
                if ptr
                    == &SelectButton_53_get()[c][i] as *const SidebarClass_StripClass_SelectClass
                        as usize
                {
                    return (30 + c * 4 + i) as i64;
                }
            }
        }
    }
    -2
}

fn strip_tag(ptr: *mut SidebarClass_StripClass, sb: Option<&SidebarClass>) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    if let Some(sb) = sb {
        if ptr == &sb.Column[0] as *const SidebarClass_StripClass as *mut _ {
            return 0;
        }
        if ptr == &sb.Column[1] as *const SidebarClass_StripClass as *mut _ {
            return 1;
        }
    }
    -2
}

/// Static button/shape/window snapshot (201 values; see harness mirror).
/// `sb` only resolves SelectButton Strip tags; pass None for -2 there.
pub fn statics_snapshot(sb: Option<&SidebarClass>) -> Vec<i64> {
    let mut out = Vec::new();
    unsafe {
        button_snapshot(Repair_41_get(), &mut out);
        button_snapshot(Upgrade_42_get(), &mut out);
        button_snapshot(Zoom_43_get(), &mut out);
        for i in 0..2 {
            button_snapshot(&UpButton_51_get()[i], &mut out);
        }
        for i in 0..2 {
            button_snapshot(&DownButton_52_get()[i], &mut out);
        }
        for c in 0..2 {
            for i in 0..4 {
                let s = &SelectButton_53_get()[c][i];
                out.push(s.ID as i64);
                out.push(s.X as i64);
                out.push(s.Y as i64);
                out.push(s.Width as i64);
                out.push(s.Height as i64);
                out.push(s.Flags as i64);
                out.push(s.IsSticky as i64);
                out.push(s.IsDisabled as i64);
                out.push(s.Index as i64);
                out.push(strip_tag(s.Strip, sb));
                out.push(s.IsToRepaint as i64);
            }
        }
        let bg = Background_44_get();
        out.push(bg.X as i64);
        out.push(bg.Y as i64);
        out.push(bg.Width as i64);
        out.push(bg.Height as i64);
        out.push(bg.Flags as i64);
        out.push(*SidebarShape1_45_get() as usize as i64);
        out.push(*SidebarShape2_46_get() as usize as i64);
        out.push(*LogoShapes_47_get() as usize as i64);
        out.push(*ClockShapes_48_get() as usize as i64);
        for i in 0..3 {
            out.push(SpecialShapes_49_get()[i] as usize as i64);
        }
        let wl = WindowList_15_get();
        for i in 0..4 {
            out.push(wl[WindowNumberType_WINDOW_SIDEBAR as usize][i] as i64);
        }
        out.push(*SidebarRedraws_14_get() as i64);
    }
    out
}

/// Recorder snapshot (95 values; order mirrors the C++ harness).
pub fn stub_snapshot() -> Vec<i64> {
    unsafe {
        let mut v = vec![
            Stub_Speak_Count_212() as i64,
            Stub_Speak_Last_213() as i64,
            Stub_Sound_Count_214() as i64,
            Stub_Sound_Last_215() as i64,
            Stub_Event_Count_216() as i64,
            Stub_Event_Last_Type_217() as i64,
            Stub_Event_Last_ID_218() as i64,
            Stub_Event_Last_Param_219() as i64,
            Stub_Manual_Place_Count_220() as i64,
            Stub_Power_One_Time_Count_221() as i64,
            Stub_Power_Init_Clear_Count_222() as i64,
            Stub_Power_Init_IO_Count_223() as i64,
            Stub_Power_Init_Theater_Count_224() as i64,
            Stub_Power_Init_Theater_Last_225() as i64,
            Stub_Power_Draw_It_Count_226() as i64,
            Stub_Power_Draw_It_Last_227() as i64,
            Stub_Power_AI_Count_228() as i64,
            Stub_Power_Refresh_Count_229() as i64,
            Stub_Flag_Redraw_Count_230() as i64,
            Stub_Flag_Redraw_Last_231() as i64,
            Stub_Add_Button_Count_232() as i64,
            button_tag(Stub_Add_Button_Last_233() as usize),
            Stub_Remove_Button_Count_234() as i64,
            button_tag(Stub_Remove_Button_Last_235() as usize),
            Stub_View_Dims_Count_236() as i64,
            Stub_View_Dims_Last_X_237() as i64,
            Stub_View_Dims_Last_Y_238() as i64,
            Stub_View_Dims_Last_W_239() as i64,
            Stub_View_Dims_Last_H_240() as i64,
            Stub_Help_Text_Count_241() as i64,
            Stub_Help_Text_Last_Text_242() as i64,
            Stub_Help_Text_Last_X_243() as i64,
            Stub_Help_Text_Last_Y_244() as i64,
            Stub_Help_Text_Last_Color_245() as i64,
            Stub_Help_Text_Last_Try_246() as i64,
            Stub_Help_Text_Last_Str_Sum_247() as i64,
            Stub_Help_Text_Last_Str_Len_248() as i64,
            Stub_Repair_Mode_Count_249() as i64,
            Stub_Repair_Mode_Last_250() as i64,
            Stub_Sell_Mode_Count_251() as i64,
            Stub_Sell_Mode_Last_252() as i64,
            Stub_Set_Default_Mouse_Count_253() as i64,
            Stub_Set_Default_Mouse_Last_254() as i64,
            Stub_Set_Default_Mouse_Last_Hide_255() as i64,
            Stub_Unselect_All_Count_256() as i64,
            Stub_Coord_Cell_Count_257() as i64,
            Stub_Coord_Cell_Last_258() as i64,
            Stub_Player_Names_Count_259() as i64,
            Stub_Player_Names_Last_260() as i64,
            Stub_Zoom_Mode_Count_261() as i64,
            Stub_Zoom_Mode_Last_262() as i64,
            Stub_BStart_Count_263() as i64,
            Stub_BEnd_Count_264() as i64,
            Stub_Bench_Last_265() as i64,
            Stub_Draw_Count_266() as i64,
            Stub_Draw_Last_Shape_267() as i64,
            Stub_Draw_Last_Num_268() as i64,
            Stub_Draw_Last_X_269() as i64,
            Stub_Draw_Last_Y_270() as i64,
            Stub_Draw_Last_Window_271() as i64,
            Stub_Draw_Last_Flags_272() as i64,
            Stub_Draw_Last_Has_Remap_273() as i64,
            Stub_Draw_Last_Has_Trans_274() as i64,
            Stub_MFCD_Count_275() as i64,
            Stub_MFCD_Last_Len_276() as i64,
            Stub_MFCD_Last_Checksum_277() as i64,
            Stub_Translucent_Count_278() as i64,
            Stub_Translucent_Last_Count_279() as i64,
            Stub_Translucent_Last_Dest_Nonnull_280() as i64,
            Stub_Translucent_Last_Cycle_Sum_281() as i64,
            Stub_Fading_Count_282() as i64,
            Stub_Fading_Last_Color_283() as i64,
            Stub_Fading_Last_Frac_284() as i64,
            Stub_Lock_Count_285() as i64,
            Stub_Unlock_Count_286() as i64,
            Stub_Override_Mouse_Count_287() as i64,
            Stub_Override_Mouse_Last_288() as i64,
            Stub_Override_Mouse_Last_Hide_289() as i64,
            Stub_Set_Cost_Count_290() as i64,
            Stub_Set_Cost_Last_291() as i64,
            Stub_Set_Cursor_Count_292() as i64,
            Stub_Set_Cursor_Last_293() as i64,
            *Stub_Gadget_Zap_Count_29_get() as i64,
            *Stub_Gadget_Flag_Redraw_Count_30_get() as i64,
            *Stub_Control_Action_Count_31_get() as i64,
            *Stub_Shape_Draw_Count_32_get() as i64,
            *Stub_Shape_Last_Data_33_get() as i64,
        ];
        for i in 0..4 {
            v.push(FactoryPool_156_get_mut()[i].AbandonCount as i64);
        }
        v.push(StubFactory_151_get_mut().AbandonCount as i64);
        v.push(*Debug_Map_11_get() as i64);
        v.push(*ScenarioInit_12_get() as i64);
        v.push(*RunningAsDLL_13_get() as i64);
        v
    }
}

/// Reset every recorder and the scenario globals the harness resets.
pub fn reset_recorders() {
    unsafe {
        Stub_Reset_Recorders_211();
        *Debug_Map_11_get_mut() = false;
        *ScenarioInit_12_get_mut() = false;
        *RunningAsDLL_13_get_mut() = false;
        *SidebarRedraws_14_get_mut() = 0;
    }
}

pub fn set_debug_map(v: bool) {
    unsafe { *Debug_Map_11_get_mut() = v }
}
pub fn set_scenario_init(v: bool) {
    unsafe { *ScenarioInit_12_get_mut() = v }
}
pub fn set_running_as_dll(v: bool) {
    unsafe { *RunningAsDLL_13_get_mut() = v }
}
pub fn set_sidebar_redraws(v: i32) {
    unsafe { *SidebarRedraws_14_get_mut() = v }
}

/// Configure the Fetch_Techno_Type recorder slot.
pub fn set_tech(present: bool, can_build: bool, remap: i32, cost: i32, cameo: usize) {
    unsafe {
        Stub_Set_Tech_Present_200(present as i32);
        Stub_Set_Tech_Can_Build_201(can_build as i32);
        Stub_Set_Tech_Remap_202(remap);
        Stub_Set_Tech_Cost_203(cost);
        Stub_Set_Tech_Cameo_204(cameo as *const std::ffi::c_void);
    }
}

pub fn set_factory_present(v: bool) {
    unsafe { Stub_Set_Factory_Present_205(v as i32) }
}
pub fn set_hack_prevented(v: bool) {
    unsafe { Stub_Set_Hack_Prevented_206(v as i32) }
}
pub fn set_builder_present(v: bool) {
    unsafe { Stub_Set_Builder_Present_207(v as i32) }
}
pub fn set_lock_result(v: bool) {
    unsafe { Stub_Set_Lock_Result_208(v as i32) }
}
pub fn set_is_zoomable(v: bool) {
    unsafe { Stub_Set_Is_Zoomable_209(v as i32) }
}

/// Zoom-mode recorder flags: (Is_Zoomed, Spy_Next_House, Spying_On_House,
/// Is_Player_Names).
pub fn set_zoom_flags(zoomed: bool, spy_next: bool, spying: bool, player_names: bool) {
    unsafe {
        Stub_Set_Zoom_Flags_210(
            zoomed as i32,
            spy_next as i32,
            spying as i32,
            player_names as i32,
        );
    }
}

/// Write the Fetch_Factory recorder factory's fields.
pub fn set_stub_factory(
    changed: bool,
    blocked: bool,
    completed: bool,
    building: bool,
    object_rtti: i32,
    special: bool,
    stage: i32,
) {
    unsafe {
        let f = StubFactory_151_get_mut();
        f.Changed = changed;
        f.Blocked = blocked;
        f.Completed = completed;
        f.Building = building;
        f.ObjectRTTI = object_rtti;
        f.SpecialItem = special;
        f.Stage = stage;
    }
}

/// Write one Factories.Raw_Ptr(id) pool slot's fields.
pub fn set_factory_pool(
    id: usize,
    changed: bool,
    blocked: bool,
    completed: bool,
    building: bool,
    object_rtti: i32,
    stage: i32,
) {
    unsafe {
        let f = &mut FactoryPool_156_get_mut()[id];
        f.Changed = changed;
        f.Blocked = blocked;
        f.Completed = completed;
        f.Building = building;
        f.ObjectRTTI = object_rtti;
        f.Stage = stage;
    }
}

/// A fresh recorder house (zeroed; Class null until set).
pub fn new_house() -> Box<HouseClass> {
    Box::new(HouseClass::default())
}

/// Point house.Class at a fresh HouseTypeStub{ House = value }.
pub fn set_house_class_house(house: *mut HouseClass, value: i32) {
    unsafe {
        let t = Box::new(HouseTypeStub {
            House: value as HousesType,
        });
        (*house).Class = Box::leak(t);
    }
}

/// Set one SuperWeapon[idx] recorder slot.
pub fn set_house_super(house: *mut HouseClass, idx: usize, present: bool, ready: bool, stage: i32) {
    unsafe {
        let s = &mut (*house).SuperWeapon[idx];
        s.Present = present;
        s.Ready = ready;
        s.Stage = stage;
    }
}

/// Set ActLike/BScan/CostBias recorder fields.
pub fn set_house_fields(house: *mut HouseClass, act_like: i32, bscan: bool, cost_bias: i32) {
    unsafe {
        (*house).ActLike = act_like;
        (*house).BScan = bscan;
        (*house).CostBias = cost_bias;
    }
}

/// Set one TD special-weapon recorder slot: 0 IonCannon, 1 NukeStrike,
/// 2 AirStrike (TD Recalc SPC switch).
pub fn set_house_spc(house: *mut HouseClass, which: usize, present: bool, ready: bool, stage: i32) {
    unsafe {
        let sp = match which {
            0 => &mut (*house).IonCannon,
            1 => &mut (*house).NukeStrike,
            _ => &mut (*house).AirStrike,
        };
        sp.Present = present;
        sp.Ready = ready;
        sp.Stage = stage;
    }
}

/// Set the TD house factory-id recorder fields (-1 = free).
pub fn set_house_factories(
    house: *mut HouseClass,
    infantry: i32,
    unit: i32,
    building: i32,
    aircraft: i32,
) {
    unsafe {
        (*house).InfantryFactory = infantry;
        (*house).UnitFactory = unit;
        (*house).BuildingFactory = building;
        (*house).AircraftFactory = aircraft;
    }
}

/// The ShapeButton static selected by `which` (0 Repair, 1 Upgrade,
/// 2 Zoom, 3 UpButton[0], 4 UpButton[1], 5 DownButton[0], 6 DownButton[1]).
pub fn button_mut(which: i32) -> *mut ShapeButtonClass {
    unsafe {
        match which {
            0 => Repair_41_get_mut(),
            1 => Upgrade_42_get_mut(),
            2 => Zoom_43_get_mut(),
            3 => &mut UpButton_51_get_mut()[0],
            4 => &mut UpButton_51_get_mut()[1],
            5 => &mut DownButton_52_get_mut()[0],
            _ => &mut DownButton_52_get_mut()[1],
        }
    }
}

/// Set the Map recorder fields the Select action writes.
pub fn set_map_fields(fading_tag: usize, targetting: i32, pending_object: i32, pending_house: i32) {
    unsafe {
        let m = Map_55_get_mut();
        m.FadingLight = fading_tag as *const std::ffi::c_void;
        m.IsTargettingMode = targetting;
        m.PendingObject = pending_object;
        m.PendingHouse = pending_house as HousesType;
    }
}

// ---------------- C ABI ----------------

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_new() -> *mut SidebarClass {
    Box::into_raw(new_sidebar())
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_free(sb: *mut SidebarClass) {
    if !sb.is_null() {
        drop(Box::from_raw(sb));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_one_time(sb: *mut SidebarClass) {
    SidebarClass::One_Time(&mut *sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_init_clear(sb: *mut SidebarClass) {
    SidebarClass::Init_Clear(&mut *sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_init_io(sb: *mut SidebarClass) {
    SidebarClass::Init_IO(&mut *sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_init_theater(sb: *mut SidebarClass, theater: i32) {
    SidebarClass::Init_Theater(&mut *sb, theater as TheaterType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_refresh_cells(
    sb: *mut SidebarClass,
    cell: i32,
    list: *const i16,
) {
    SidebarClass::Refresh_Cells(&mut *sb, cell, list)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_ai(sb: *mut SidebarClass, input: *mut i32, x: i32, y: i32) {
    SidebarClass::AI(&mut *sb, input as *mut KeyNumType, x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_draw_it(sb: *mut SidebarClass, complete: i32) {
    SidebarClass::Draw_It(&mut *sb, complete != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_add(
    sb: *mut SidebarClass,
    type_: u32,
    id: i32,
    via: i32,
) -> i32 {
    SidebarClass::Add(sb, type_, id, via != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_scroll(sb: *mut SidebarClass, up: i32, column: i32) -> i32 {
    SidebarClass::Scroll(sb, up != 0, column) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_recalc(sb: *mut SidebarClass) {
    SidebarClass::Recalc(sb)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_activate(sb: *mut SidebarClass, control: i32) -> i32 {
    SidebarClass::Activate(sb, control) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_abandon_production(
    sb: *mut SidebarClass,
    type_: u32,
    factory: i32,
) -> i32 {
    SidebarClass::Abandon_Production(sb, type_, factory) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_factory_link(
    sb: *mut SidebarClass,
    factory: i32,
    type_: u32,
    id: i32,
) -> i32 {
    SidebarClass::Factory_Link(sb, factory, type_, id) as i32
}

fn col_ptr(sb: *mut SidebarClass, col: i32) -> *mut SidebarClass_StripClass {
    unsafe { &mut (*sb).Column[col as usize] }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_init_clear(sb: *mut SidebarClass, col: i32) {
    SidebarClass_StripClass::Init_Clear(col_ptr(sb, col))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_init_io(sb: *mut SidebarClass, col: i32, id: i32) {
    SidebarClass_StripClass::Init_IO(col_ptr(sb, col), id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_one_time(sb: *mut SidebarClass, col: i32, id: i32) {
    SidebarClass_StripClass::One_Time(col_ptr(sb, col), id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_init_theater(
    sb: *mut SidebarClass,
    col: i32,
    theater: i32,
) {
    SidebarClass_StripClass::Init_Theater(col_ptr(sb, col), theater as TheaterType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_activate(sb: *mut SidebarClass, col: i32) {
    SidebarClass_StripClass::Activate(col_ptr(sb, col))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_deactivate(sb: *mut SidebarClass, col: i32) {
    SidebarClass_StripClass::Deactivate(col_ptr(sb, col))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_add(
    sb: *mut SidebarClass,
    col: i32,
    type_: u32,
    id: i32,
    via: i32,
) -> i32 {
    SidebarClass_StripClass::Add(col_ptr(sb, col), type_, id, via != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_scroll(
    sb: *mut SidebarClass,
    col: i32,
    up: i32,
) -> i32 {
    SidebarClass_StripClass::Scroll(col_ptr(sb, col), up != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_ai(
    sb: *mut SidebarClass,
    col: i32,
    input: *mut i32,
) -> i32 {
    SidebarClass_StripClass::AI(col_ptr(sb, col), input as *mut KeyNumType, 0, 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_draw_it(
    sb: *mut SidebarClass,
    col: i32,
    complete: i32,
) {
    SidebarClass_StripClass::Draw_It(col_ptr(sb, col), complete != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_recalc(sb: *mut SidebarClass, col: i32) -> i32 {
    SidebarClass_StripClass::Recalc(col_ptr(sb, col)) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_factory_link(
    sb: *mut SidebarClass,
    col: i32,
    factory: i32,
    type_: u32,
    id: i32,
) -> i32 {
    SidebarClass_StripClass::Factory_Link(col_ptr(sb, col), factory, type_, id) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_abandon(
    sb: *mut SidebarClass,
    col: i32,
    factory: i32,
) -> i32 {
    SidebarClass_StripClass::Abandon_Production(col_ptr(sb, col), factory) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_flag_redraw(sb: *mut SidebarClass, col: i32) {
    SidebarClass_StripClass::Flag_To_Redraw(col_ptr(sb, col))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_get_special_cameo(
    sb: *mut SidebarClass,
    col: i32,
    type_: i32,
) -> usize {
    SidebarClass_StripClass::Get_Special_Cameo(col_ptr(sb, col), type_) as usize
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_select_action(
    col: i32,
    idx: i32,
    flags: u32,
    input: *mut i32,
) -> i32 {
    let s = &mut SelectButton_53_get_mut()[col as usize][idx as usize];
    SidebarClass_StripClass_SelectClass::Action(s, flags, input as *mut KeyNumType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_select_set_owner(
    col: i32,
    idx: i32,
    sb: *mut SidebarClass,
    strip_col: i32,
) {
    let s = &mut SelectButton_53_get_mut()[col as usize][idx as usize];
    SidebarClass_StripClass_SelectClass::Set_Owner(s, col_ptr(sb, strip_col), idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_select_set(
    col: i32,
    idx: i32,
    id: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u32,
    is_sticky: i32,
    is_disabled: i32,
    is_to_repaint: i32,
) {
    let s = &mut SelectButton_53_get_mut()[col as usize][idx as usize];
    s.ID = id;
    s.X = x;
    s.Y = y;
    s.Width = w;
    s.Height = h;
    s.Flags = flags;
    s.IsSticky = is_sticky as u32;
    s.IsDisabled = is_disabled as u32;
    s.IsToRepaint = is_to_repaint as u32;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_select_set_strip(
    col: i32,
    idx: i32,
    sb: *mut SidebarClass,
    strip_col: i32,
) {
    let s = &mut SelectButton_53_get_mut()[col as usize][idx as usize];
    s.Strip = if sb.is_null() {
        std::ptr::null_mut()
    } else {
        col_ptr(sb, strip_col)
    };
    s.Index = idx;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_sbgadget_action(flags: u32, input: *mut i32) -> i32 {
    SidebarClass_SBGadgetClass::Action(Background_44_get_mut(), flags, input as *mut KeyNumType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_button_set(
    which: i32,
    id: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    flags: u32,
    is_pressed: i32,
    is_on: i32,
    is_toggle: i32,
    is_sticky: i32,
    is_disabled: i32,
    reflect: i32,
) {
    let b = &mut *button_mut(which);
    b.ID = id;
    b.X = x;
    b.Y = y;
    b.Width = w;
    b.Height = h;
    b.Flags = flags;
    b.IsPressed = is_pressed as u32;
    b.IsOn = is_on as u32;
    b.IsToggleType = is_toggle as u32;
    b.IsSticky = is_sticky as u32;
    b.IsDisabled = is_disabled as u32;
    b.ReflectButtonState = reflect as u32;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_button_set_shape(which: i32, tag: usize) {
    (*button_mut(which)).ShapeData = tag as *const std::ffi::c_void;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_background_set(x: i32, y: i32, w: i32, h: i32, flags: u32) {
    let b = Background_44_get_mut();
    b.X = x;
    b.Y = y;
    b.Width = w;
    b.Height = h;
    b.Flags = flags;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_snapshot(
    sb: *const SidebarClass,
    out: *mut i64,
    len: i32,
) -> i32 {
    let snap = snapshot(&*sb);
    let n = std::cmp::min(snap.len() as i32, len);
    for i in 0..n as usize {
        *out.add(i) = snap[i];
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_statics_snapshot(
    sb: *const SidebarClass,
    out: *mut i64,
    len: i32,
) -> i32 {
    let opt = if sb.is_null() { None } else { Some(&*sb) };
    let snap = statics_snapshot(opt);
    let n = std::cmp::min(snap.len() as i32, len);
    for i in 0..n as usize {
        *out.add(i) = snap[i];
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_snapshot(out: *mut i64, len: i32) -> i32 {
    let snap = stub_snapshot();
    let n = std::cmp::min(snap.len() as i32, len);
    for i in 0..n as usize {
        *out.add(i) = snap[i];
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_new() -> *mut HouseClass {
    Box::into_raw(new_house())
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_free(house: *mut HouseClass) {
    if !house.is_null() {
        drop(Box::from_raw(house));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_set_class_house(house: *mut HouseClass, value: i32) {
    set_house_class_house(house, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_set_super(
    house: *mut HouseClass,
    idx: i32,
    present: i32,
    ready: i32,
    stage: i32,
) {
    set_house_super(house, idx as usize, present != 0, ready != 0, stage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_set_fields(
    house: *mut HouseClass,
    act_like: i32,
    bscan: i32,
    cost_bias: i32,
) {
    set_house_fields(house, act_like, bscan != 0, cost_bias)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_set_spc(
    house: *mut HouseClass,
    which: i32,
    present: i32,
    ready: i32,
    stage: i32,
) {
    set_house_spc(house, which as usize, present != 0, ready != 0, stage)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_set_factories(
    house: *mut HouseClass,
    infantry: i32,
    unit: i32,
    building: i32,
    aircraft: i32,
) {
    set_house_factories(house, infantry, unit, building, aircraft)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_as_pointer(value: i32) -> *mut HouseClass {
    HouseClass::As_Pointer(value as HousesType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_house_class_house(house: *const HouseClass) -> i32 {
    let cls = (*house).Class;
    if cls.is_null() {
        return -99;
    }
    (*cls).House as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_techno_new(type_: i32) -> *mut TechnoClass {
    let mut t = Box::new(TechnoClass::default());
    t.Type = type_ as RTTIType;
    Box::into_raw(t)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_techno_free(t: *mut TechnoClass) {
    if !t.is_null() {
        drop(Box::from_raw(t));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_debug_map(v: i32) {
    set_debug_map(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_scenario_init(v: i32) {
    set_scenario_init(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_running_as_dll(v: i32) {
    set_running_as_dll(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_sidebar_redraws(v: i32) {
    set_sidebar_redraws(v)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_seen_size(w: i32, h: i32) {
    unsafe { Stub_Set_Seen_Size_194(w, h) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_resolution_factor(v: i32) {
    unsafe { Stub_Set_Resolution_Factor_195(v) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_pow_width(v: i32) {
    unsafe { Stub_Set_PowWidth_196(v) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_game_to_play(v: i32) {
    unsafe { Stub_Set_GameToPlay_197(v) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_playback_game(v: i32) {
    unsafe { Stub_Set_PlaybackGame_198(v) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_building_is_wall(v: i32) {
    unsafe { Stub_Set_Building_IsWall_199(v) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_session(type_: i32, play: i32) {
    unsafe {
        let s = Session_28_get_mut();
        s.Type = type_;
        s.Play = play;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_player_ptr(house: *mut HouseClass) {
    unsafe { *PlayerPtr_19_get_mut() = house }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_last_theater(v: i32) {
    unsafe { *LastTheater_16_get_mut() = v as TheaterType }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_tactical_coord(v: i32) {
    unsafe { *TacticalCoord_17_get_mut() = v }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_logic_page_on_seen(on_seen: i32) {
    unsafe {
        *LogicPage_37_get_mut() = if on_seen != 0 {
            SeenBuff_38_get_mut()
        } else {
            OtherPage_158_get_mut()
        };
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_reset() {
    reset_recorders()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_set_tech(
    present: i32,
    can: i32,
    remap: i32,
    cost: i32,
    cameo: usize,
) {
    set_tech(present != 0, can != 0, remap, cost, cameo)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_set_factory_present(v: i32) {
    set_factory_present(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_set_hack(v: i32) {
    set_hack_prevented(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_set_builder(v: i32) {
    set_builder_present(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_set_lock_result(v: i32) {
    set_lock_result(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_set_is_zoomable(v: i32) {
    set_is_zoomable(v != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_set_zoom_flags(
    zoomed: i32,
    spy_next: i32,
    spying: i32,
    player_names: i32,
) {
    set_zoom_flags(zoomed != 0, spy_next != 0, spying != 0, player_names != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_factory_set(
    changed: i32,
    blocked: i32,
    completed: i32,
    building: i32,
    object_rtti: i32,
    special: i32,
    stage: i32,
) {
    set_stub_factory(
        changed != 0,
        blocked != 0,
        completed != 0,
        building != 0,
        object_rtti,
        special != 0,
        stage,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_stub_factory_pool_set(
    id: i32,
    changed: i32,
    blocked: i32,
    completed: i32,
    building: i32,
    object_rtti: i32,
    stage: i32,
) {
    set_factory_pool(
        id as usize,
        changed != 0,
        blocked != 0,
        completed != 0,
        building != 0,
        object_rtti,
        stage,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_map_set_fields(
    fading_tag: usize,
    targetting: i32,
    pending_object: i32,
    pending_house: i32,
) {
    set_map_fields(fading_tag, targetting, pending_object, pending_house)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_map_set_pending_ptr(ptr: *mut TechnoClass) {
    unsafe { Map_55_get_mut().PendingObjectPtr = ptr }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_map_targetting() -> i32 {
    unsafe { Map_55_get().IsTargettingMode }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_map_pending_house() -> i32 {
    unsafe { Map_55_get().PendingHouse as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_map_pending_object() -> i32 {
    unsafe { Map_55_get().PendingObject }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_map_pending_ptr_null() -> i32 {
    unsafe { Map_55_get().PendingObjectPtr.is_null() as i32 }
}

// ---------------- harness helpers ----------------

/// Null the shape-pointer statics and Map scalar fields (the harness
/// resets these between cases on both sides).
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_reset_statics() {
    *SidebarShape1_45_get_mut() = std::ptr::null();
    *SidebarShape2_46_get_mut() = std::ptr::null();
    *LogoShapes_47_get_mut() = std::ptr::null();
    *ClockShapes_48_get_mut() = std::ptr::null();
    for sp in SpecialShapes_49_get_mut().iter_mut() {
        *sp = std::ptr::null();
    }
    *PlayerPtr_19_get_mut() = std::ptr::null_mut();
    *Session_28_get_mut() = SessionStub { Type: 0, Play: 0 };
    *LastTheater_16_get_mut() = TheaterType_THEATER_NONE;
    let m = Map_55_get_mut();
    m.IsTargettingMode = -1;
    m.PendingObjectPtr = std::ptr::null_mut();
    m.PendingObject = 0;
    m.PendingHouse = HousesType_HOUSE_NONE;
    m.FadingLight = std::ptr::null();
    m.RadY = 0;
    m.RadHeight = 0;
    m.TabHeight = 0;
    for c in SelectButton_53_get_mut().iter_mut() {
        for sel in c.iter_mut() {
            sel.Strip = std::ptr::null_mut();
        }
    }
    let bg = Background_44_get_mut();
    bg.X = 0;
    bg.Y = 0;
    bg.Width = 0;
    bg.Height = 0;
    bg.Flags = 8;
}

/// Set a shape-pointer static by index: 0 SidebarShape1, 1 SidebarShape2,
/// 3 LogoShapes, 4 ClockShapes, 10+i SpecialShapes[i] (TD SpecialShapes[3]).
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_ptr_static(which: i32, tag: usize) {
    let p = tag as *const std::ffi::c_void;
    match which {
        0 => *SidebarShape1_45_get_mut() = p,
        1 => *SidebarShape2_46_get_mut() = p,
        3 => *LogoShapes_47_get_mut() = p,
        4 => *ClockShapes_48_get_mut() = p,
        _ => {
            if which >= 10 && which < 13 {
                SpecialShapes_49_get_mut()[(which - 10) as usize] = p;
            }
        }
    }
}

/// Set the eight SidebarClass flag fields at once (harness setup).
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_set_flags(
    sb: *mut SidebarClass,
    active: i32,
    redraw: i32,
    repair: i32,
    upgrade: i32,
    demolish: i32,
    radar: i32,
    repair_mode: i32,
    sell_mode: i32,
) {
    let s = &mut *sb;
    s.set_IsSidebarActive(active as u32);
    s.set_IsToRedraw(redraw as u32);
    s.set_IsRepairActive(repair as u32);
    s.set_IsUpgradeActive(upgrade as u32);
    s.set_IsDemolishActive(demolish as u32);
    s.IsRadarActive = radar != 0;
    s.IsRepairMode = repair_mode != 0;
    s.IsSellMode = sell_mode != 0;
}

/// Set strip scalar fields at once (harness setup for AI/Draw cases).
#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_strip_set(
    sb: *mut SidebarClass,
    col: i32,
    x: i32,
    y: i32,
    id: i32,
    is_to_redraw: i32,
    is_building: i32,
    is_scrolling_down: i32,
    is_scrolling: i32,
    flasher: i32,
    top_index: i32,
    scroller: i32,
    slid: i32,
    stage: i32,
    timer: i32,
    rate: i32,
) {
    let c = &mut (*sb).Column[col as usize];
    c.X = x;
    c.Y = y;
    c.ID = id;
    c.set_IsToRedraw(is_to_redraw as u32);
    c.set_IsBuilding(is_building as u32);
    c.set_IsScrollingDown(is_scrolling_down as u32);
    c.set_IsScrolling(is_scrolling as u32);
    c.Flasher = flasher;
    c.TopIndex = top_index;
    c.Scroller = scroller;
    c.Slid = slid;
    c.Stage = stage;
    c.Timer = timer;
    c.Rate = rate;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_activate_repair(
    sb: *mut SidebarClass,
    control: i32,
) -> i32 {
    SidebarClass::Activate_Repair(sb, control) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_activate_upgrade(
    sb: *mut SidebarClass,
    control: i32,
) -> i32 {
    SidebarClass::Activate_Upgrade(sb, control) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sidebar_td_activate_demolish(
    sb: *mut SidebarClass,
    control: i32,
) -> i32 {
    SidebarClass::Activate_Demolish(sb, control) as i32
}
