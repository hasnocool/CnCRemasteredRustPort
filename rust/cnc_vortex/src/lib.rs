//! `ChronalVortexClass` from `REDALERT/VORTEX.CPP`, translated.
//!
//! The Chronal Vortex: appear/disappear lifecycle, AI state machine
//! (grow/rotate/shrink, hide/show), movement with map-edge bounce,
//! lightning attack and zap (`Zap_Target` via a scratch Tesla
//! building), the LUT-based `Coordinate_Remap`/`Render` pipeline,
//! remap-table setup with palette fading tables, and Straw/Pipe
//! save/load over the whole object image.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **514
//! own live lines**; classes `BufferClass`, `BuildingClass`,
//! `CCFileClass`, `CellClass`, `ChronalVortexClass`, `DisplayClass`,
//! `GraphicBufferClass`, `GraphicViewPortClass`, `HouseClass`,
//! `ObjectClass`, `OverlayTypeClass`, `PaletteClass`, `RGBClass`,
//! `SmudgeTypeClass`, `TechnoClass`, `TemplateTypeClass`.
//!
//! **The closure** (`cpp/extracted/vortex/vortexstub.h`) carries the
//! reached slice over scripted tables: coordinate helpers with the
//! shipped INLINE.H formulas, Map/Cell/Object tables, the
//! GraphicBuffer/ViewPort recorders, palette fading math, CCFile
//! remap staging and the MFCD/template/smudge/overlay recorders.
//! The stub TU is translated with the unit; this crate mirrors the
//! record accessors. `tools/patch_vortex_output.py` flattens
//! `GraphicBufferClass` over `GraphicViewPortClass` and
//! `BuildingClass` over `TechnoClass`/`ObjectClass`, widens the
//! vortex fields, and reroutes the one `snprintf` site.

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    BufferClass, BuildingClass, CCFileClass, CellClass, ChronalVortexClass,
    ChronalVortexClass_AnimStateType, DynamicVectorClass_ObjectClass_ptr_, GraphicBufferClass,
    GraphicViewPortClass, HouseClass, HousesType, MapClass, ObjectClass, PaletteClass, Pipe,
    RGBClass, Straw, StructType, TechnoClass, TheaterType, TheaterType_THEATER_NONE,
    VortexStubRecord,
};

use std::ffi::c_void;

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `ChronalVortexClass` (shipped default construction).
pub struct Vortex {
    raw: *mut ChronalVortexClass,
}

impl Vortex {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe {
            std::mem::zeroed::<ChronalVortexClass>()
        }));
        unsafe {
            // Shipped ctor body (cpp2rust drops it): flags=0,
            // Theater=THEATER_NONE, Speed=Range=10, Damage=200,
            (*raw).Theater = TheaterType_THEATER_NONE;
            (*raw).Speed = 10;
            (*raw).Range = 10;
            (*raw).Damage = 200;
        }
        Self { raw }
    }

    pub fn raw(&self) -> *mut ChronalVortexClass {
        self.raw
    }

    pub fn appear(&mut self, coord: i32) {
        unsafe { ChronalVortexClass::Appear(self.raw, coord) }
    }

    pub fn disappear(&mut self) {
        unsafe { ChronalVortexClass::Disappear(self.raw) }
    }

    pub fn hide(&mut self) {
        unsafe { ChronalVortexClass::Hide(self.raw) }
    }

    pub fn show(&mut self) {
        unsafe { ChronalVortexClass::Show(self.raw) }
    }

    pub fn stop(&mut self) {
        unsafe { ChronalVortexClass::Stop(self.raw) }
    }

    pub fn ai(&mut self) {
        unsafe { ChronalVortexClass::AI(self.raw) }
    }

    pub fn render(&mut self) {
        unsafe { ChronalVortexClass::Render(self.raw) }
    }

    pub fn set_redraw(&mut self) {
        unsafe { ChronalVortexClass::Set_Redraw(self.raw) }
    }

    pub fn setup_remap_tables(&mut self, theater: TheaterType) {
        unsafe { ChronalVortexClass::Setup_Remap_Tables(self.raw, theater) }
    }

    pub fn set_target(&mut self, target: *mut ObjectClass) {
        unsafe { ChronalVortexClass::Set_Target(self.raw, target) }
    }

    pub fn detach(&mut self, target: i32) {
        unsafe { ChronalVortexClass::Detach(self.raw, target) }
    }

    pub fn load(&mut self, file: *mut Straw) {
        unsafe { ChronalVortexClass::Load(self.raw, file) }
    }

    pub fn save(&mut self, file: *mut Pipe) {
        unsafe { ChronalVortexClass::Save(self.raw, file) }
    }
}

impl Drop for Vortex {
    fn drop(&mut self) {
        unsafe {
            if !(*self.raw).RenderBuffer.is_null() {
                drop(Box::from_raw((*self.raw).RenderBuffer));
            }
            drop(Box::from_raw(self.raw));
        }
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut VortexStubRecord {
    init();
    unsafe { generated::CNC_VORTEX_Record_Get_37() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_VORTEX_Record_Reset_38() }
}

pub fn random_set(value: i32) {
    unsafe { generated::CNC_VORTEX_Random_Set_39(value) }
}

pub fn frame_set(value: i32) {
    unsafe { generated::CNC_VORTEX_Frame_Set_40(value) }
}

pub fn mfcd_set(present: i32) {
    unsafe { generated::CNC_VORTEX_MFCD_Set_41(present) }
}

pub fn template_image_set(present: i32) {
    unsafe { generated::CNC_VORTEX_TemplateImage_Set_42(present) }
}

pub fn file_set(available: i32, fill: *const u8, fill_len: i32) {
    unsafe { generated::CNC_VORTEX_File_Set_43(available, fill, fill_len) }
}

pub fn clear_icon_set(value: i32) {
    unsafe { generated::CNC_VORTEX_ClearIcon_Set_44(value) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_vortex_snapshot`).
pub const SNAPSHOT_LEN: usize = 52;

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

/// The numeric snapshot: vortex fields, remap hashes, then the
/// recorder counters.
pub fn snapshot_values(v: *const ChronalVortexClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !v.is_null() {
            let this = &*v;
            out[0] = this.Position as i64;
            out[1] = this.AnimateDir as i64;
            out[2] = this.AnimateFrame as i64;
            out[3] = this.Animate as i64;
            out[4] = this.State as i64;
            out[5] = ((this.VortexFlags >> 0) & 1) as i64;
            out[6] = ((this.VortexFlags >> 1) & 1) as i64;
            out[7] = ((this.VortexFlags >> 2) & 1) as i64;
            out[8] = ((this.VortexFlags >> 3) & 1) as i64;
            out[9] = this.Theater as i64;
            out[10] = this.LastAttackFrame as i64;
            out[11] = this.ZapFrame as i64;
            out[12] = this.TargetObject as i64;
            out[13] = this.TargetDistance as i64;
            out[14] = this.HiddenFrame as i64;
            out[15] = this.XDir as i64;
            out[16] = this.YDir as i64;
            out[17] = this.DesiredXDir as i64;
            out[18] = this.DesiredYDir as i64;
            out[19] = this.Range as i64;
            out[20] = this.Speed as i64;
            out[21] = this.Damage as i64;
            out[22] = this.RenderBuffer.is_null() as i64;
            out[23] = hash_bytes(&this.VortexRemapTables[0]);
            out[24] = this.LightningRemap[192] as i64;
        }
        out[25] = r.RandomCalls as i64;
        out[26] = r.DrawStampCalls as i64;
        out[27] = r.BlitCalls as i64;
        out[28] = r.LastBlitSX as i64;
        out[29] = r.LastBlitSY as i64;
        out[30] = r.LastBlitDX as i64;
        out[31] = r.LastBlitDY as i64;
        out[32] = r.LastBlitW as i64;
        out[33] = r.LastBlitH as i64;
        out[34] = r.ToPageCalls as i64;
        out[35] = r.MFCDCalls as i64;
        out[36] = r.CCDrawShapeCalls as i64;
        out[37] = r.LastShapeFrame as i64;
        out[38] = r.SmudgeDrawCalls as i64;
        out[39] = r.RedrawObjectsCalls as i64;
        out[40] = r.TakeDamageCalls as i64;
        out[41] = r.LastDamage as i64;
        out[42] = r.LastDamageDist as i64;
        out[43] = r.ElectricZapCalls as i64;
        out[44] = r.SoundCalls as i64;
        out[45] = r.LastSound as i64;
        out[46] = r.FileReadCalls as i64;
        out[47] = r.FileWriteCalls as i64;
        out[48] = r.FlagRedrawCalls as i64;
        out[49] = r.LockCalls as i64;
        out[50] = *generated::Frame_17_get() as i64;
        out[51] = (*generated::LogicPage_11_get()).is_null() as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_new() -> *mut c_void {
    let wrapped = std::mem::ManuallyDrop::new(Vortex::new());
    wrapped.raw as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_destroy(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let raw = ptr as *mut ChronalVortexClass;
    if !(*raw).RenderBuffer.is_null() {
        drop(Box::from_raw((*raw).RenderBuffer));
    }
    drop(Box::from_raw(raw));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_appear(ptr: *mut c_void, coord: i32) {
    if !ptr.is_null() {
        ChronalVortexClass::Appear(ptr as *mut ChronalVortexClass, coord);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_disappear(ptr: *mut c_void) {
    if !ptr.is_null() {
        ChronalVortexClass::Disappear(ptr as *mut ChronalVortexClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_hide(ptr: *mut c_void) {
    if !ptr.is_null() {
        ChronalVortexClass::Hide(ptr as *mut ChronalVortexClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_show(ptr: *mut c_void) {
    if !ptr.is_null() {
        ChronalVortexClass::Show(ptr as *mut ChronalVortexClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_stop(ptr: *mut c_void) {
    if !ptr.is_null() {
        ChronalVortexClass::Stop(ptr as *mut ChronalVortexClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_ai(ptr: *mut c_void) {
    if !ptr.is_null() {
        ChronalVortexClass::AI(ptr as *mut ChronalVortexClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_render(ptr: *mut c_void) {
    if !ptr.is_null() {
        ChronalVortexClass::Render(ptr as *mut ChronalVortexClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_redraw(ptr: *mut c_void) {
    if !ptr.is_null() {
        ChronalVortexClass::Set_Redraw(ptr as *mut ChronalVortexClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_setup_remap_tables(ptr: *mut c_void, theater: i32) {
    if !ptr.is_null() {
        ChronalVortexClass::Setup_Remap_Tables(
            ptr as *mut ChronalVortexClass,
            theater as TheaterType,
        );
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_target(ptr: *mut c_void, target: *mut c_void) {
    if !ptr.is_null() {
        ChronalVortexClass::Set_Target(ptr as *mut ChronalVortexClass, target as *mut ObjectClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_detach(ptr: *mut c_void, target: i32) {
    if !ptr.is_null() {
        ChronalVortexClass::Detach(ptr as *mut ChronalVortexClass, target);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_load(ptr: *mut c_void, file: *mut Straw) {
    if !ptr.is_null() && !file.is_null() {
        ChronalVortexClass::Load(ptr as *mut ChronalVortexClass, file);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_save(ptr: *mut c_void, file: *mut Pipe) {
    if !ptr.is_null() && !file.is_null() {
        ChronalVortexClass::Save(ptr as *mut ChronalVortexClass, file);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_record_get() -> *mut VortexStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_random_set(value: i32) {
    random_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_frame_set(value: i32) {
    frame_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_mfcd_set(present: i32) {
    mfcd_set(present)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_template_image_set(present: i32) {
    template_image_set(present)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_file_set(available: i32, fill: *const u8, fill_len: i32) {
    file_set(available, fill, fill_len)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_clear_icon_set(value: i32) {
    clear_icon_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    let values = snapshot_values(ptr as *const ChronalVortexClass);
    if !out.is_null() && len > 0 {
        let n = (SNAPSHOT_LEN as i32).min(len) as usize;
        std::ptr::copy_nonoverlapping(values.as_ptr(), out, n);
    }
    SNAPSHOT_LEN as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_field(ptr: *mut c_void, field: i32, value: i64) {
    if ptr.is_null() {
        return;
    }
    let v = ptr as *mut ChronalVortexClass;
    match field {
        0 => (*v).Position = value as i32,
        1 => (*v).AnimateDir = value as i32,
        2 => (*v).AnimateFrame = value as i32,
        3 => (*v).Animate = value as i32,
        4 => (*v).State = value as ChronalVortexClass_AnimStateType,
        5 => (*v).VortexFlags = ((*v).VortexFlags & !1_i32) | (((value as i32) & 1) << 0),
        6 => (*v).VortexFlags = ((*v).VortexFlags & !2_i32) | (((value as i32) & 1) << 1),
        7 => (*v).VortexFlags = ((*v).VortexFlags & !4_i32) | (((value as i32) & 1) << 2),
        8 => (*v).VortexFlags = ((*v).VortexFlags & !8_i32) | (((value as i32) & 1) << 3),
        9 => (*v).Theater = value as TheaterType,
        10 => (*v).LastAttackFrame = value as i32,
        11 => (*v).ZapFrame = value as i32,
        12 => (*v).TargetObject = value as i32,
        13 => (*v).TargetDistance = value as i32,
        14 => (*v).HiddenFrame = value as i32,
        15 => (*v).XDir = value as i32,
        16 => (*v).YDir = value as i32,
        17 => (*v).DesiredXDir = value as i32,
        18 => (*v).DesiredYDir = value as i32,
        19 => (*v).Range = value as i32,
        20 => (*v).Speed = value as i32,
        21 => (*v).Damage = value as i32,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_new_straw() -> *mut Straw {
    Box::leak(Box::new(Straw {
        Buffer: [0; 65536],
        Length: 0,
        Pos: 0,
    }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_new_pipe() -> *mut Pipe {
    Box::leak(Box::new(Pipe {
        Buffer: [0; 65536],
        Length: 0,
    }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_straw_load(straw: *mut Straw, data: *const u8, len: i32) {
    if straw.is_null() {
        return;
    }
    let n = len.max(0).min(65536) as usize;
    if n > 0 && !data.is_null() {
        std::ptr::copy_nonoverlapping(data, (*straw).Buffer.as_mut_ptr(), n);
    }
    (*straw).Length = n as i32;
    (*straw).Pos = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_straw_pos(straw: *mut Straw) -> i32 {
    if straw.is_null() {
        return -1;
    }
    (*straw).Pos
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_pipe_len(pipe: *mut Pipe) -> i32 {
    if pipe.is_null() {
        return -1;
    }
    (*pipe).Length
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_pipe_bytes(pipe: *mut Pipe, out: *mut u8, len: i32) -> i32 {
    if pipe.is_null() {
        return -1;
    }
    let n = len.min((*pipe).Length).max(0) as usize;
    if n > 0 && !out.is_null() {
        std::ptr::copy_nonoverlapping((*pipe).Buffer.as_ptr(), out, n);
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_new_object() -> *mut ObjectClass {
    Box::leak(Box::new(ObjectClass {
        IsActive: true,
        IsTechnoFlag: false,
        Strength: 0,
        CenterCoord: 0,
        TargetValue: 0,
    }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_object_set(obj: *mut c_void, field: i32, value: i64) {
    if obj.is_null() {
        return;
    }
    let o = obj as *mut ObjectClass;
    match field {
        0 => (*o).IsActive = value != 0,
        1 => (*o).IsTechnoFlag = value != 0,
        2 => (*o).Strength = value as i32,
        3 => (*o).CenterCoord = value as i32,
        4 => (*o).TargetValue = value as i32,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_add_layer_object(obj: *mut c_void) {
    init();
    if obj.is_null() {
        return;
    }
    let map = generated::Map_15_get_mut();
    let layer = &mut (*map).Layer[2];
    if layer.Count_ >= 0 && layer.Count_ < 64 {
        layer.Items[layer.Count_ as usize] = obj as *mut ObjectClass;
        layer.Count_ += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_cell(cell: i32, field: i32, value: i64) {
    init();
    if cell < 0 || cell >= 16384 {
        return;
    }
    let map = generated::Map_15_get_mut();
    let c = &mut (*map).Cells[cell as usize];
    match field {
        0 => c.TType = value as i32,
        1 => c.TIcon = value as u8,
        2 => c.Smudge = value as i32,
        3 => c.SmudgeData = value as u8,
        4 => c.Overlay = value as i32,
        5 => c.OverlayData = value as u8,
        6 => c.IsFlagged = value != 0,
        7 => c.Owner = value as HousesType,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_map_field(field: i32, value: i32) {
    init();
    let map = generated::Map_15_get_mut();
    match field {
        0 => map.MapCellX = value,
        1 => map.MapCellY = value,
        2 => map.MapCellWidth = value,
        3 => map.MapCellHeight = value,
        4 => map.TacLeptonWidth = value,
        5 => map.TacLeptonHeight = value,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_windowlist(index: i32, value: i32) {
    init();
    let wl = generated::WindowList_16_get_mut();
    if index >= 0 && index < 64 {
        wl[(index / 4) as usize][(index % 4) as usize] = value;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_palette_color(index: i32, r: i32, g: i32, b: i32) {
    init();
    if index < 0 || index >= 256 {
        return;
    }
    let pal = generated::GamePalette_10_get_mut();
    pal.Colors[index as usize] = RGBClass {
        R: r as u8,
        G: g as u8,
        B: b as u8,
    };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_logic_page(page: *mut c_void) {
    init();
    *generated::LogicPage_11_get_mut() = page as *mut GraphicViewPortClass;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_new_viewport() -> *mut GraphicViewPortClass {
    Box::leak(Box::new(std::mem::zeroed::<GraphicViewPortClass>()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_new_graphic_buffer() -> *mut GraphicBufferClass {
    Box::leak(Box::new(std::mem::zeroed::<GraphicBufferClass>()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_set_player_house(house: i32) {
    init();
    *generated::PlayerPtr_14_get_mut() = HouseClass::As_Pointer(house as HousesType);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_vortex_sizeof() -> i32 {
    std::mem::size_of::<ChronalVortexClass>() as i32
}
