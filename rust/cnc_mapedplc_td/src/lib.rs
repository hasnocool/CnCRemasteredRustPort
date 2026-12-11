//! `MapEditClass` placement routines from `TIBERIANDAWN/MAPEDPLC.CPP`,
//! translated.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR`, which the
//! shipped build never defines (measured 0 own live lines with
//! `--defines shipped`); per the `cnc_mapedsel` precedent this unit
//! is translated with the guard defined in the stub header, so the
//! shipped body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mapedplc_td/mapedplctdstub.h`) carries
//! the reached slice over a scripted recorder: the placement state
//! (`Objects`/`ObjCount`/`NumType`/`TypeOffset`, pending object and
//! house, base-building flag), `Prep_For_Add`-fed object-type
//! tables, pooled created objects with scripted
//! Unlimbo/Mark/Can_Enter_Cell results, the cell grid, the AI base
//! node list, scripted dialog controls with an input queue, and
//! drawing/mouse recorders. `tools/patch_mapedplc_td_output.py`
//! flattens the class chains and stabilises the recorder names.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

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
    use crate::cnc_snprintf;
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    BaseClass, BaseNodeClass, BuildingClass, CellClass, GadgetClass, HouseClass, HousesType,
    InfantryClass, ListClass, MapEditClass, MapedplcTdStubRecord, ObjectClass, ObjectTypeClass,
    TechnoClass, TemplateTypeClass, TriggerClass,
};

use std::ffi::{c_char, c_void, CString};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

/// `snprintf` for the one generated site (`"H%d"` into IniName).
pub unsafe fn cnc_snprintf(dest: *mut c_char, size: usize, fmt: *const c_char, arg: i32) -> i32 {
    let f = std::ffi::CStr::from_ptr(fmt).to_string_lossy().into_owned();
    let text = if let Some(pos) = f.find("%d") {
        format!("{}{}{}", &f[..pos], arg, &f[pos + 2..])
    } else {
        f
    };
    let bytes = text.as_bytes();
    let n = bytes.len().min(size.saturating_sub(1));
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), dest as *mut u8, n);
    if size > 0 {
        *dest.add(n) = 0;
    }
    bytes.len() as i32
}

// --- safe wrapper ------------------------------------------------------------

/// One `MapEditClass` editor object (zero-initialised placement state).
pub struct MapEdit {
    raw: *mut MapEditClass,
}

impl MapEdit {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MapEditClass>() }));
        unsafe {
            (*raw).LastHouse = 0; // HOUSE_GOOD (TD enum)
            (*raw).PendingHouse = -1; // HOUSE_NONE (MouseClass field)
            *generated::ActiveEditor_37_get_mut() = raw;
        }
        Self { raw }
    }

    pub fn raw(&self) -> *mut MapEditClass {
        self.raw
    }

    pub fn placement_dialog(&mut self) -> i32 {
        unsafe { MapEditClass::Placement_Dialog(self.raw) }
    }

    pub fn start_placement(&mut self) {
        unsafe { MapEditClass::Start_Placement(self.raw) }
    }

    pub fn place_object(&mut self) -> i32 {
        unsafe { MapEditClass::Place_Object(self.raw) }
    }

    pub fn cancel_placement(&mut self) {
        unsafe { MapEditClass::Cancel_Placement(self.raw) }
    }

    pub fn place_next(&mut self) {
        unsafe { MapEditClass::Place_Next(self.raw) }
    }

    pub fn place_prev(&mut self) {
        unsafe { MapEditClass::Place_Prev(self.raw) }
    }

    pub fn place_next_category(&mut self) {
        unsafe { MapEditClass::Place_Next_Category(self.raw) }
    }

    pub fn place_prev_category(&mut self) {
        unsafe { MapEditClass::Place_Prev_Category(self.raw) }
    }

    pub fn place_home(&mut self) {
        unsafe { MapEditClass::Place_Home(self.raw) }
    }

    pub fn toggle_house(&mut self) {
        unsafe { MapEditClass::Toggle_House(self.raw) }
    }

    pub fn set_house_buttons(&mut self, house: i8, base_id: i32) {
        unsafe { MapEditClass::Set_House_Buttons(self.raw, house, std::ptr::null_mut(), base_id) }
    }

    pub fn start_trigger_placement(&mut self) {
        unsafe { MapEditClass::Start_Trigger_Placement(self.raw) }
    }

    pub fn stop_trigger_placement(&mut self) {
        unsafe { MapEditClass::Stop_Trigger_Placement(self.raw) }
    }

    pub fn place_trigger(&mut self) {
        unsafe { MapEditClass::Place_Trigger(self.raw) }
    }

    pub fn start_base_building(&mut self) {
        unsafe { MapEditClass::Start_Base_Building(self.raw) }
    }

    pub fn cancel_base_building(&mut self) {
        unsafe { MapEditClass::Cancel_Base_Building(self.raw) }
    }

    pub fn build_base_to(&mut self, percent: i32) {
        unsafe { MapEditClass::Build_Base_To(self.raw, percent) }
    }

    pub fn clear_list(&mut self) {
        unsafe { MapEditClass::Clear_List(self.raw) }
    }
}

impl Drop for MapEdit {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MapedplcTdStubRecord {
    init();
    unsafe { generated::CNC_MAPEDPLC_TD_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDPLC_TD_Record_Reset() }
}

pub fn type_count_set(category: i32, count: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_TypeCount_Set(category, count) }
}

pub fn object_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDPLC_TD_Object_Set(idx, field, value) }
}

pub fn object_occupy_set(idx: i32, pos: i32, value: i64) {
    unsafe { generated::CNC_MAPEDPLC_TD_Object_Occupy_Set(idx, pos, value) }
}

pub fn object_name_set(idx: i32, name: &str) {
    let n = match CString::new(name) {
        Ok(n) => n,
        Err(_) => return,
    };
    unsafe { generated::CNC_MAPEDPLC_TD_Object_Name_Set(idx, n.as_ptr()) }
}

pub fn input_set(pos: i32, key: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_Input_Set(pos, key) }
}

pub fn list_index_set(idx: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_ListIndex_Set(idx) }
}

pub fn cell_set(cell: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDPLC_TD_Cell_Set(cell, field, value) }
}

pub fn pooled_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDPLC_TD_Pooled_Set(idx, field, value) }
}

pub fn base_node_set(pos: i32, ty: i32, cell: i64) {
    unsafe { generated::CNC_MAPEDPLC_TD_BaseNode_Set(pos, ty, cell) }
}

pub fn base_house_set(house: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_BaseHouse_Set(house) }
}

pub fn base_built_set(pos: i32, built: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_BaseBuilt_Set(pos, built) }
}

pub fn scen_percent_set(percent: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_ScenPercent_Set(percent) }
}

pub fn verify_house_set(result: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_VerifyHouse_Set(result) }
}

pub fn cycle_house_set(result: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_CycleHouse_Set(result) }
}

pub fn house_null_set(value: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_HouseNull_Set(value) }
}

pub fn can_enter_set(result: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_CanEnter_Set(result) }
}

pub fn spot_free_set(result: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_SpotFree_Set(result) }
}

pub fn closest_spot_set(coord: i64) {
    unsafe { generated::CNC_MAPEDPLC_TD_ClosestSpot_Set(coord) }
}

pub fn pixel_coord_set(coord: i64) {
    unsafe { generated::CNC_MAPEDPLC_TD_PixelCoord_Set(coord) }
}

pub fn cell_object_set(idx: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_CellObject_Set(idx) }
}

pub fn click_cell_set(cell: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_ClickCell_Set(cell) }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_Mouse_Set(x, y) }
}

pub fn find_or_make_set(is_null: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_FindOrMake_Set(is_null) }
}

pub fn trigger_set(idx: i32, attaches: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_Trigger_Set(idx, attaches) }
}

pub fn overpass_set(value: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_Overpass_Set(value) }
}

pub fn cur_trigger_set(idx: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_CurTrigger_Set(idx) }
}

pub fn scenplayer_set(value: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_ScenPlayer_Set(value) }
}

pub fn gadget_set(pos: i32, id: i32) {
    unsafe { generated::CNC_MAPEDPLC_TD_Gadget_Set(pos, id) }
}

/// Field pokes: 0 LastChoice, 1 LastHouse, 2 PendingHouse,
/// 3 BaseBuilding, 4 ZoneCell, 5 ZoneOffset, 6 TacPixelX,
/// 7 TacPixelY, 8 TacticalCoord, 9 TotalValue, 10 CurTriggerIdx,
/// 11 PendingObjectIdx (-1 = null), 12 PendingObjectPtrTemplate
/// (allocates a created-object copy of pooled script `value`),
/// 13 ObjCount (direct), 14 LastChoice alias kept for clarity.
pub fn set_field(m: *mut MapEditClass, field: i32, value: i64) {
    init();
    unsafe {
        match field {
            0 => (*m).LastChoice = value as i32,
            1 => (*m).LastHouse = value as i8,
            2 => (*m).PendingHouse = value as i8,
            3 => (*m).BaseBuilding = value as u32,
            4 => (*m).ZoneCell = value as i32,
            5 => (*m).ZoneOffset = value as i16,
            6 => (*m).TacPixelX = value as i32,
            7 => (*m).TacPixelY = value as i32,
            8 => (*m).TacticalCoord = value as i32,
            9 => (*m).TotalValue = value as i32,
            10 => {
                (*m).CurTrigger = if value < 0 {
                    std::ptr::null_mut()
                } else {
                    &raw mut generated::TriggerTable_19_get_mut()[value as usize]
                }
            }
            11 => {
                (*m).PendingObject = if value < 0 {
                    std::ptr::null()
                } else {
                    &raw const generated::ObjectTable_38_get_mut()[value as usize]
                        as *const ObjectTypeClass
                }
            }
            12 => {
                let objtype = &raw const generated::ObjectTable_38_get_mut()[value as usize]
                    as *const ObjectTypeClass;
                let house = generated::HouseClass::As_Pointer((*m).PendingHouse as i32);
                (*m).PendingObjectPtr = generated::ObjectTypeClass::Create_One_Of(objtype, house);
            }
            13 => (*m).ObjCount = value as i32,
            14 => (*m).BasePercent = value as i32,
            _ => {}
        }
    }
}

pub fn new_list() -> *mut ListClass {
    init();
    let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<ListClass>() }));
    unsafe {
        generated::ListClass::construct(
            raw,
            101,
            0,
            0,
            60,
            128,
            generated::TextPrintType_TPF_EFNT,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    raw
}

pub fn destroy_list(ptr: *mut ListClass) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

pub fn set_house_list(m: *mut MapEditClass, list: *mut ListClass) {
    unsafe { (*m).HouseList = list };
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mapedplc_td_snapshot`).
pub const SNAPSHOT_LEN: usize = 180;

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_buf(buf: &[c_char]) -> i64 {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    hash_bytes(&buf[..end].iter().map(|&c| c as u8).collect::<Vec<_>>())
}

fn object_table_index(ptr: *const ObjectTypeClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::ObjectTable_38_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TemplateTypeClass>();
        if off < 64 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

fn house_index(ptr: *mut HouseClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::HouseTable_41_get().as_ptr() as usize;
        ((ptr as usize - base) / std::mem::size_of::<HouseClass>()) as i64
    }
}

fn pooled_index(ptr: *mut ObjectClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::PooledObjects_40_get().as_ptr() as usize;
        let off = (ptr as usize).wrapping_sub(base);
        let sz = std::mem::size_of::<ObjectClass>();
        if off < 8 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

/// The numeric snapshot: MapEdit placement fields, then the
/// recorder counters.
pub fn snapshot_values(m: *const MapEditClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !m.is_null() {
            let this = &*m;
            out[0] = this.ObjCount as i64;
            out[1] = this.LastChoice as i64;
            out[2] = this.LastHouse as i64;
            out[3] = this.PendingHouse as i64;
            out[4] = this.BaseBuilding as i64;
            out[5] = object_table_index(this.PendingObject);
            out[6] = this.PendingObjectPtr.is_null() as i64;
            if !this.PendingObjectPtr.is_null() {
                out[7] = (*this.PendingObjectPtr).TemplateIdx as i64;
                out[8] = (*this.PendingObjectPtr).Coord as i64;
                out[9] = (*this.PendingObjectPtr).IsTechnoFlag as i64;
                out[10] = house_index((*(this.PendingObjectPtr as *mut TechnoClass)).House);
            } else {
                out[7] = -1;
                out[10] = -1;
            }
            out[11] = this.CurTrigger.is_null() as i64;
            out[12] = if this.CurTrigger.is_null() {
                -1
            } else {
                (*this.CurTrigger).Idx as i64
            };
            out[13] = this.ZoneCell as i64;
            out[14] = this.ZoneOffset as i64;
            out[15] = this.TacPixelX as i64;
            out[16] = this.TacPixelY as i64;
            out[17] = this.TacticalCoord as i64;
            out[18] = this.TotalValue as i64;
            out[19] = if this.HouseList.is_null() {
                -99
            } else {
                (*this.HouseList).SelectedIndex as i64
            };
            out[20] = this.HouseList.is_null() as i64;
            for i in 0..9 {
                out[21 + i] = this.NumType[i] as i64;
                out[30 + i] = this.TypeOffset[i] as i64;
            }
            for i in 0..4 {
                let o = this.Objects[i];
                out[39 + i] = if o.is_null() { -99 } else { (*o).RTTI_ as i64 };
            }
            if !this.Objects[0].is_null() {
                out[43] = (*this.Objects[0]).Type as i64;
                out[44] = (*this.Objects[0]).Width as i64;
                out[162] = hash_buf(&(*this.Objects[0]).FullNameBuf);
                out[163] = (*this.Objects[0]).Occupy[0] as i64;
                out[164] = (*this.Objects[0]).Occupy[1] as i64;
            }
            let base = &*generated::Base_22_get();
            out[45] =
                generated::DynamicVectorClass_BaseNodeClass_::Count(&raw const base.Nodes) as i64;
            out[46] = base.House as i64;
            out[47] = generated::Scen_23_get().Percent as i64;
            out[48] = *generated::ScenarioInit_32_get() as i64;
            let cell0 = &generated::CellTable_20_get()[0];
            out[151] = cell0.TType as i64;
            out[152] = cell0.TIcon as i64;
            out[153] = cell0.Overlay as i64;
            out[154] = cell0.OverlayData as i64;
            out[155] = cell0.Smudge as i64;
            out[156] = if cell0.Trigger.is_null() {
                -1
            } else {
                (*cell0.Trigger).Idx as i64
            };
            out[157] = pooled_index(cell0.Occupier);
            if out[45] > 0 {
                out[158] = (*generated::DynamicVectorClass_BaseNodeClass_::operator_index_5(
                    &raw mut (*generated::Base_22_get_mut()).Nodes,
                    0,
                ))
                .Type as i64;
                out[159] = (*generated::DynamicVectorClass_BaseNodeClass_::operator_index_5(
                    &raw mut (*generated::Base_22_get_mut()).Nodes,
                    0,
                ))
                .Coord as i64;
            }
            if out[45] > 1 {
                out[160] = (*generated::DynamicVectorClass_BaseNodeClass_::operator_index_5(
                    &raw mut (*generated::Base_22_get_mut()).Nodes,
                    1,
                ))
                .Type as i64;
                out[161] = (*generated::DynamicVectorClass_BaseNodeClass_::operator_index_5(
                    &raw mut (*generated::Base_22_get_mut()).Nodes,
                    1,
                ))
                .Coord as i64;
            }
            out[165] = -1;
            if !this.PendingObjectPtr.is_null() {
                out[165] = if (*this.PendingObjectPtr).Trigger.is_null() {
                    -1
                } else {
                    (*(*this.PendingObjectPtr).Trigger).Idx as i64
                };
            }
            out[166] = r.ListCurrentIndex as i64;
            out[167] = r.InputPos as i64;
            out[168] = this.TacLeptonWidth as i64;
            out[169] = this.TacLeptonHeight as i64;
        }
        out[49] = r.ClearListCalls as i64;
        for i in 0..9 {
            out[50 + i] = r.PrepForAddCalls[i] as i64;
        }
        out[59] = r.CreateOneOfCalls as i64;
        out[60] = r.LastCreateHouse as i64;
        out[61] = r.UnlimboCalls as i64;
        out[62] = r.LastUnlimboCoord as i64;
        out[63] = r.UnlimboScenarioInit as i64;
        out[64] = r.MarkCalls as i64;
        out[65] = r.LastMark as i64;
        out[66] = r.LastMarkIdx as i64;
        out[67] = r.CanEnterCalls as i64;
        out[68] = r.LastCanEnterCell as i64;
        out[69] = r.CellOccupierCalls as i64;
        out[70] = r.RecalcCalls as i64;
        out[71] = r.WallUpdateCalls as i64;
        out[72] = r.ConcreteCalcCalls as i64;
        out[73] = r.SetOccupyBitCalls as i64;
        out[74] = r.LastSetOccupyCoord;
        out[75] = r.SpotFreeCalls as i64;
        out[76] = r.ClosestCalls as i64;
        out[77] = r.SetCursorPosCalls as i64;
        out[78] = r.SetCursorShapeCalls as i64;
        out[79] = r.LastCursorShapeNull as i64;
        out[80] = r.LastCursorShapeFirst as i64;
        out[81] = r.DefaultMouseCalls as i64;
        out[82] = r.LastDefaultMouse as i64;
        out[83] = r.OverrideMouseCalls as i64;
        out[84] = r.LastOverrideMouse as i64;
        out[85] = r.HidClearCalls as i64;
        out[86] = r.FlagRedrawCalls as i64;
        out[87] = r.LastFlagRedraw as i64;
        out[88] = r.RenderCalls as i64;
        out[89] = r.OverpassCalls as i64;
        out[90] = r.OverpassValue as i64;
        out[91] = r.VerifyHouseCalls as i64;
        out[92] = r.LastVerifyHouse as i64;
        out[93] = r.CycleHouseCalls as i64;
        out[94] = r.LastCycleHouse as i64;
        out[95] = r.HouseAsPointerCalls as i64;
        out[96] = r.LastHouseArg as i64;
        out[97] = r.InputCalls as i64;
        out[98] = r.AddTailCalls as i64;
        out[99] = r.DrawAllCalls as i64;
        out[100] = r.TurnOnCalls as i64;
        out[101] = r.TurnOffCalls as i64;
        out[102] = r.ListAddItemCalls as i64;
        out[103] = r.ListCtorCalls as i64;
        out[104] = r.TextButtonCtorCalls as i64;
        out[105] = r.MFCDRetrieveCalls as i64;
        out[106] = r.DialogBoxCalls as i64;
        out[107] = r.LastDialogX as i64;
        out[108] = r.LastDialogY as i64;
        out[109] = r.LastDialogW as i64;
        out[110] = r.LastDialogH as i64;
        out[111] = r.DrawCaptionCalls as i64;
        out[112] = r.LastCaptionId as i64;
        out[113] = r.DrawBoxCalls as i64;
        out[114] = r.LastDrawBoxStyle as i64;
        out[115] = r.ChangeWindowCalls as i64;
        out[116] = r.LastWindow as i64;
        out[117] = r.SetLogicPageCalls as i64;
        out[118] = r.HideMouseCalls as i64;
        out[119] = r.ShowMouseCalls as i64;
        out[120] = r.CallBackCalls as i64;
        out[121] = r.FancyTextCalls as i64;
        out[122] = r.LastFancyFlags as i64;
        out[123] = r.FillRectCalls as i64;
        out[124] = r.DrawLineCalls as i64;
        out[125] = r.GetColorSchemeCalls as i64;
        out[126] = r.WWMessageBoxCalls as i64;
        out[127] = r.FindOrMakeCalls as i64;
        out[128] = r.ObjectDeleteCalls as i64;
        out[129] = r.LastDeletedTemplate as i64;
        out[130] = hash_buf(&r.LastFancyText);
        out[131] = hash_buf(&r.LastMessageBoxText);
        out[132] = hash_buf(&r.LastMFCDName);
        out[133] = r.DisplayCalls as i64;
        out[134] = r.LastDisplayX as i64;
        out[135] = r.LastDisplayY as i64;
        out[136] = r.LastDisplayWindow as i64;
        out[137] = r.LastDisplayHouse as i64;
        out[138] = r.OccupyListCalls as i64;
        out[139] = r.FullNameCalls as i64;
        out[140] = r.AttachCalls as i64;
        out[141] = r.ClickCellCalcCalls as i64;
        out[142] = r.CellObjectCalls as i64;
        out[143] = r.BaseIsBuiltCalls as i64;
        out[144] = r.BaseGetBuildingCalls as i64;
        out[145] = generated::WindowList_33_get()[0][0] as i64;
        out[146] = generated::WindowList_33_get()[0][1] as i64;
        out[147] = generated::WindowList_33_get()[0][2] as i64;
        out[148] = generated::WindowList_33_get()[0][3] as i64;
        out[149] = *generated::WinW_34_get() as i64;
        out[150] = *generated::WinH_35_get() as i64;
        for i in 0..10 {
            out[170 + i] = generated::GadgetTable_24_get()[i].OnOff as i64;
        }
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEdit::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEdit));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_placement_dialog(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).placement_dialog()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_start_placement(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).start_placement()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_place_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).place_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_cancel_placement(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).cancel_placement()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_place_next(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_next()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_place_prev(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_prev()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_place_next_category(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_next_category()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_place_prev_category(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_prev_category()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_place_home(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_home()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_toggle_house(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).toggle_house()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_set_house_buttons(
    ptr: *mut c_void,
    house: i32,
    base_id: i32,
) {
    (*(ptr as *mut MapEdit)).set_house_buttons(house as i8, base_id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_start_trigger_placement(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).start_trigger_placement()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_stop_trigger_placement(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).stop_trigger_placement()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_place_trigger(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).place_trigger()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_start_base_building(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).start_base_building()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_cancel_base_building(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).cancel_base_building()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_build_base_to(ptr: *mut c_void, percent: i32) {
    (*(ptr as *mut MapEdit)).build_base_to(percent)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_clear_list(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).clear_list()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_record_get() -> *mut MapedplcTdStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_type_count_set(category: i32, count: i32) {
    type_count_set(category, count)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_object_set(idx: i32, field: i32, value: i64) {
    object_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_object_occupy_set(idx: i32, pos: i32, value: i64) {
    object_occupy_set(idx, pos, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_object_name_set(idx: i32, name: *const c_char) {
    if name.is_null() {
        return;
    }
    let n = match std::ffi::CStr::from_ptr(name).to_str() {
        Ok(n) => n,
        Err(_) => return,
    };
    object_name_set(idx, n)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_input_set(pos: i32, key: i32) {
    input_set(pos, key)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_list_index_set(idx: i32) {
    list_index_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_cell_set(cell: i32, field: i32, value: i64) {
    cell_set(cell, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_pooled_set(idx: i32, field: i32, value: i64) {
    pooled_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_base_node_set(pos: i32, ty: i32, cell: i64) {
    base_node_set(pos, ty, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_base_house_set(house: i32) {
    base_house_set(house)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_base_built_set(pos: i32, built: i32) {
    base_built_set(pos, built)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_scen_percent_set(percent: i32) {
    scen_percent_set(percent)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_verify_house_set(result: i32) {
    verify_house_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_cycle_house_set(result: i32) {
    cycle_house_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_house_null_set(value: i32) {
    house_null_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_can_enter_set(result: i32) {
    can_enter_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_spot_free_set(result: i32) {
    spot_free_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_closest_spot_set(coord: i64) {
    closest_spot_set(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_pixel_coord_set(coord: i64) {
    pixel_coord_set(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_cell_object_set(idx: i32) {
    cell_object_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_click_cell_set(cell: i32) {
    click_cell_set(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_find_or_make_set(is_null: i32) {
    find_or_make_set(is_null)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_trigger_set(idx: i32, attaches: i32) {
    trigger_set(idx, attaches)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_cur_trigger_set(idx: i32) {
    cur_trigger_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_overpass_set(value: i32) {
    overpass_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_set_field(ptr: *mut c_void, field: i32, value: i64) {
    set_field((*(ptr as *mut MapEdit)).raw, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_new_list() -> *mut c_void {
    new_list() as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_destroy_list(ptr: *mut c_void) {
    destroy_list(ptr as *mut ListClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_set_house_list(ptr: *mut c_void, list: *mut c_void) {
    set_house_list((*(ptr as *mut MapEdit)).raw, list as *mut ListClass)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_scenplayer_set(value: i32) {
    scenplayer_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_gadget_set(pos: i32, id: i32) {
    gadget_set(pos, id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_snapshot(
    ptr: *mut c_void,
    out: *mut i64,
    len: i32,
) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut MapEdit)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedplc_td_unused(_p: *mut c_void) {}
