//! `DisplayClass` from `TIBERIANDAWN/DISPLAY.CPP` / `DISPLAY.H`.
//!
//! The Tiberian Dawn tactical display: view dimensions, cursor shape/pos,
//! proximity check, scrolling, cell shadow/mapping, coord/pixel
//! conversion, tactical drawing, rubber-band selection, mouse routing
//! and INI persistence. Measured with
//! `tools/measure_units.py --defines shipped`: 1910 own live lines.
//!
//! The closure those lines reach (MapClass base, cell/object/house
//! model, layers, gadget, palette/MFCD/INI recorders) is carried by
//! `cpp/extracted/display/displaystub.h`, `displaymapstub.h` and
//! `displaystub.cpp`, translated with the unit, so both halves of the
//! differential harness run the same closure. The shipped one-bit
//! fields are flattened to full-width `u32` (every use is boolean).
//! cpp2rust drops the `DefaultConstructibleUnsafe` ctor bodies, so
//! the shipped constructor states are restored here in the `new_*`
//! makers (sidebar pattern): DisplayClass fields + Set_View_Dimensions
//! (0, 8, 320/24, 200/24), ObjectClass occupy/overlap EOL lists,
//! CellClass shipped defaults.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

extern "C" {
    fn malloc(size: usize) -> *mut std::ffi::c_void;
    fn free(ptr: *mut std::ffi::c_void);
}

pub unsafe fn malloc_unsafe(size: usize) -> *mut std::ffi::c_void {
    unsafe { malloc(size) }
}
pub unsafe fn free_unsafe(ptr: *mut std::ffi::c_void) {
    unsafe { free(ptr) }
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
    use crate::{free_unsafe, malloc_unsafe};

    /// `strstr` (`cnc_support` has no substring search).
    ///
    /// # Safety
    /// Both pointers must be NUL-terminated.
    pub unsafe fn cnc_strstr(
        s: *const std::ffi::c_char,
        needle: *const std::ffi::c_char,
    ) -> *mut std::ffi::c_char {
        unsafe {
            if s.is_null() || needle.is_null() {
                return std::ptr::null_mut();
            }
            let hay = std::ffi::CStr::from_ptr(s).to_bytes();
            let pat = std::ffi::CStr::from_ptr(needle).to_bytes();
            if pat.is_empty() {
                return s as *mut std::ffi::c_char;
            }
            if pat.len() > hay.len() {
                return std::ptr::null_mut();
            }
            for i in 0..=(hay.len() - pat.len()) {
                if &hay[i..i + pat.len()] == pat {
                    return s.add(i) as *mut std::ffi::c_char;
                }
            }
            std::ptr::null_mut()
        }
    }

    /// `snprintf(dst, size, "%s%s", a, b)`, the form the closure uses.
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
            let mut out = dst as *mut u8;
            let mut left = size - 1;
            for src in [a, b] {
                if src.is_null() {
                    continue;
                }
                let bytes = std::ffi::CStr::from_ptr(src).to_bytes();
                let n = bytes.len().min(left);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, n);
                out = out.add(n);
                left -= n;
                if left == 0 {
                    break;
                }
            }
            *out = 0;
        }
    }

    /// `snprintf(dst, size, "TRIG%d", id)` (TriggerClass::Get_Name).
    ///
    /// # Safety
    /// `dst` must be writable for `size` bytes.
    pub unsafe fn cnc_snprintf_trig(dst: *mut std::ffi::c_char, size: usize, id: i32) {
        unsafe {
            if dst.is_null() || size == 0 {
                return;
            }
            let text = format!("TRIG{}", id);
            let bytes = text.as_bytes();
            let n = bytes.len().min(size - 1);
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, n);
            *dst.add(n) = 0;
        }
    }

    include!("generated.rs");
}

pub use generated::*;

use std::ffi::{c_char, c_void};
use std::sync::Once;

static SETUP: Once = Once::new();

/// One-time global state cpp2rust's zero-initialised statics miss:
/// the C++ ctors of SeenBuff/HidPage (320x200), the LogicPage and
/// Keyboard pointers, palette identity tables, the global `Map`
/// (shipped DisplayClass ctor) and `TacButton` (TacticalClass ctor).
pub fn setup_globals() {
    SETUP.call_once(|| unsafe {
        for p in [
            SeenBuff_69_get_mut(),
            HidPage_70_get_mut(),
            SeenPage_71_get_mut(),
            LogicPageStorage_205_get_mut(),
        ] {
            (*p).W = 320;
            (*p).H = 200;
        }
        *LogicPage_72_get_mut() = LogicPageStorage_205_get_mut();
        *Keyboard_97_get_mut() = KeyboardObj_230_get_mut();
        for i in 0..256usize {
            (*GamePalette_73_get_mut()).Data[i] = i as u8;
            (*OriginalPalette_74_get_mut()).Data[i] = i as u8;
        }
        for r in ColorRemaps_75_get_mut().iter_mut() {
            for i in 0..256usize {
                r.RemapTable[i] = i as u8;
            }
        }
        let tac = TacButton_131_get_mut();
        (*tac).X = 0;
        (*tac).Y = 0;
        (*tac).Width = 0;
        (*tac).Height = 0;
        (*tac).Flags = 0x1F; /* LEFTPRESS|LEFTHELD|LEFTRELEASE|LEFTUP|RIGHTPRESS */
        (*tac).IsSticky = true;
        let map = Map_136_get_mut() as *mut DisplayClass;
        display_ctor_fields(map);
    });
}

/// Shipped `DisplayClass::DisplayClass()` state (DISPLAY.CPP:162-192)
/// on an already-zeroed object, including its Set_View_Dimensions call.
pub unsafe fn display_ctor_fields(d: *mut DisplayClass) {
    // TIBERIANDAWN/DISPLAY.CPP:159-176 verbatim (no Set_View_Dimensions
    // call, unlike the RA ctor).
    (*d).TacticalCoord = 0;
    *ShadowShapes_132_get_mut() = std::ptr::null();
    *TransIconset_128_get_mut() = std::ptr::null();
    (*d).ZoneCell = 0;
    (*d).ZoneOffset = 0;
    (*d).CursorSize = std::ptr::null_mut();
    (*d).ProximityCheck = false;
    (*d).PendingObjectPtr = std::ptr::null_mut();
    (*d).PendingObject = std::ptr::null_mut();
    (*d).PendingHouse = HousesType_HOUSE_NONE;
    (*d).IsRepairMode = 0;
    (*d).IsTargettingMode = 0;
    (*d).IsToRedraw = 1;
    (*d).IsRubberBand = 0;
    (*d).IsTentative = 0;
    (*d).IsSellMode = 0;
}

/// Shipped `ObjectClass::ObjectClass()` defaults on a zeroed object.
pub unsafe fn object_ctor_fields(o: *mut ObjectClass) {
    (*o).Layer = LayerType_LAYER_GROUND;
    (*o).OwnerValue = HousesType_HOUSE_NONE;
    (*o).SelectResult = true;
    for i in 0..32 {
        (*o).OccupyListArr[i] = 32767;
        (*o).OverlapListArr[i] = 32767;
    }
}

/// Shipped `CellClass::CellClass()` defaults on a zeroed cell.
pub unsafe fn cell_ctor_fields(c: *mut CellClass) {
    (*c).TType = TemplateType_TEMPLATE_CLEAR1;
    (*c).Overlay = OverlayType_OVERLAY_NONE;
    (*c).Smudge = SmudgeType_SMUDGE_NONE;
    (*c).Owner = HousesType_HOUSE_NONE;
    (*c).InfType = HousesType_HOUSE_NONE;
    (*c).ClearToMoveResult = true;
    (*c).SpotFree = [true; 5];
}

pub fn new_display() -> Box<DisplayClass> {
    setup_globals();
    let mut boxed: Box<DisplayClass> = Box::new(zeroed::<DisplayClass>());
    let ptr = &mut *boxed as *mut DisplayClass;
    unsafe { display_ctor_fields(ptr) };
    boxed
}

pub fn new_cell() -> Box<CellClass> {
    let mut boxed: Box<CellClass> = Box::new(unsafe { std::mem::zeroed() });
    unsafe { cell_ctor_fields(&mut *boxed) };
    boxed
}

/// Object kinds for `new_object`: 0 Object, 1 Techno, 2 Foot, 3 Unit,
/// 4 Infantry, 5 Building, 6 Aircraft, 7 Vessel, 8 Terrain, 9 Anim.
pub fn new_object(kind: i32) -> *mut ObjectClass {
    let ptr: *mut ObjectClass = match kind {
        1 => Box::leak(Box::new(zeroed::<TechnoClass>())) as *mut TechnoClass as *mut ObjectClass,
        2 => Box::leak(Box::new(zeroed::<FootClass>())) as *mut FootClass as *mut ObjectClass,
        3 => Box::leak(Box::new(zeroed::<UnitClass>())) as *mut UnitClass as *mut ObjectClass,
        4 => {
            Box::leak(Box::new(zeroed::<InfantryClass>())) as *mut InfantryClass as *mut ObjectClass
        }
        5 => {
            Box::leak(Box::new(zeroed::<BuildingClass>())) as *mut BuildingClass as *mut ObjectClass
        }
        6 => {
            Box::leak(Box::new(zeroed::<AircraftClass>())) as *mut AircraftClass as *mut ObjectClass
        }
        7 => Box::leak(Box::new(zeroed::<VesselClass>())) as *mut VesselClass as *mut ObjectClass,
        8 => Box::leak(Box::new(zeroed::<TerrainClass>())) as *mut TerrainClass as *mut ObjectClass,
        9 => Box::leak(Box::new(zeroed::<AnimClass>())) as *mut AnimClass as *mut ObjectClass,
        _ => Box::leak(Box::new(zeroed::<ObjectClass>())),
    };
    unsafe {
        object_ctor_fields(ptr);
        match kind {
            1 => {
                (*ptr).TechnoFlag = true;
                (*ptr).RttiKind = RTTIType_RTTI_NONE;
            }
            2 => {
                (*ptr).TechnoFlag = true;
                (*ptr).FootFlag = true;
            }
            3 => {
                (*ptr).TechnoFlag = true;
                (*ptr).FootFlag = true;
                (*ptr).RttiKind = RTTIType_RTTI_UNIT;
            }
            4 => {
                (*ptr).TechnoFlag = true;
                (*ptr).FootFlag = true;
                (*ptr).RttiKind = RTTIType_RTTI_INFANTRY;
            }
            5 => {
                (*ptr).TechnoFlag = true;
                (*ptr).RttiKind = RTTIType_RTTI_BUILDING;
            }
            6 => {
                (*ptr).TechnoFlag = true;
                (*ptr).RttiKind = RTTIType_RTTI_AIRCRAFT;
            }
            7 => {
                (*ptr).TechnoFlag = true;
                (*ptr).RttiKind = RTTIType_RTTI_UNIT;
            }
            8 => {
                (*ptr).RttiKind = RTTIType_RTTI_TERRAIN;
            }
            9 => {
                (*ptr).RttiKind = RTTIType_RTTI_ANIM;
            }
            _ => {}
        }
    }
    ptr
}

fn zeroed<T>() -> T {
    unsafe { std::mem::zeroed() }
}

// Type-object registry (snapshot tags; reset per harness case).
static mut TYPE_REGISTRY: Vec<*const c_void> = Vec::new();

pub fn type_registry_reset() {
    unsafe { TYPE_REGISTRY.clear() };
}
pub fn type_register(ptr: *const c_void) -> i32 {
    unsafe {
        TYPE_REGISTRY.push(ptr);
        (TYPE_REGISTRY.len() - 1) as i32
    }
}
pub fn type_tag(ptr: *const c_void) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        for (i, p) in TYPE_REGISTRY.iter().enumerate() {
            if *p == ptr {
                return i as i64;
            }
        }
    }
    -2
}

pub fn object_tag(ptr: *const ObjectClass) -> i64 {
    if ptr.is_null() {
        -1
    } else {
        unsafe { (*ptr).Id as i64 }
    }
}

pub fn new_techno_type() -> *mut TechnoTypeClass {
    let p = Box::leak(Box::new(zeroed::<TechnoTypeClass>()));
    p.Speed = SpeedType_SPEED_FOOT;
    type_register(p as *const TechnoTypeClass as *const c_void);
    p
}
pub fn new_building_type() -> *mut BuildingTypeClass {
    let p = Box::leak(Box::new(zeroed::<BuildingTypeClass>()));
    p.Speed = SpeedType_SPEED_FOOT;
    p.TypeRtti = RTTIType_RTTI_BUILDINGTYPE;
    type_register(p as *const BuildingTypeClass as *const c_void);
    p
}
pub fn new_unit_type() -> *mut UnitTypeClass {
    let p = Box::leak(Box::new(zeroed::<UnitTypeClass>()));
    p.Speed = SpeedType_SPEED_FOOT;
    p.TypeRtti = RTTIType_RTTI_UNITTYPE;
    type_register(p as *const UnitTypeClass as *const c_void);
    p
}
pub fn new_infantry_type() -> *mut InfantryTypeClass {
    let p = Box::leak(Box::new(zeroed::<InfantryTypeClass>()));
    p.Speed = SpeedType_SPEED_FOOT;
    p.TypeRtti = RTTIType_RTTI_INFANTRYTYPE;
    type_register(p as *const InfantryTypeClass as *const c_void);
    p
}
pub fn new_aircraft_type() -> *mut AircraftTypeClass {
    let p = Box::leak(Box::new(zeroed::<AircraftTypeClass>()));
    p.Speed = SpeedType_SPEED_FOOT;
    p.TypeRtti = RTTIType_RTTI_AIRCRAFTTYPE;
    type_register(p as *const AircraftTypeClass as *const c_void);
    p
}
pub fn new_vessel_type() -> *mut VesselTypeClass {
    let p = Box::leak(Box::new(zeroed::<VesselTypeClass>()));
    p.Speed = SpeedType_SPEED_FOOT;
    p.TypeRtti = RTTIType_RTTI_UNITTYPE;
    type_register(p as *const VesselTypeClass as *const c_void);
    p
}
pub fn new_object_type() -> *mut ObjectTypeClass {
    let p = Box::leak(Box::new(zeroed::<ObjectTypeClass>()));
    type_register(p as *const ObjectTypeClass as *const c_void);
    p
}
pub fn new_trigger_type() -> *mut TriggerTypeClass {
    let p = Box::leak(Box::new(zeroed::<TriggerTypeClass>()));
    type_register(p as *const TriggerTypeClass as *const c_void);
    p
}

pub fn new_ini() -> Box<CCINIClass> {
    Box::new(zeroed())
}

// ---------------------------------------------------------------------------
// Snapshots (harness mirrors this encoding exactly in C++).
// ---------------------------------------------------------------------------

fn cell_is_default(c: &CellClass) -> bool {
    c.MappedMask == 0
        && c.VisibleMask == 0
        && !c.IsCursorHere
        && !c.IsToShroud
        && !c.IsWaypoint
        && c.RedrawCount == 0
        && c.DrawCount == 0
        && c.Owner == HousesType_HOUSE_NONE
        && c.Overlay == OverlayType_OVERLAY_NONE
        && c.Smudge == SmudgeType_SMUDGE_NONE
        && c.Land == LandType_LAND_CLEAR
        && c.ClearToMoveResult
        && !c.JammingFlag
        && c.Trigger.Ptr.is_null()
        && c.TechnoPtr.is_null()
        && c.BuildingPtr.is_null()
        && c.ObjectPtr.is_null()
        && c.Zones == [0; 4]
}

pub fn snapshot(d: *const DisplayClass) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    unsafe {
        let d = &*d;
        // MapClass prefix.
        out.push(d.MapCellX as i64);
        out.push(d.MapCellY as i64);
        out.push(d.MapCellWidth as i64);
        out.push(d.MapCellHeight as i64);
        out.push(d.TotalValue as i64);
        out.push(d.IsSmall as i64);
        let array_data = d.Array.Data;
        let array_count = d.Array.Count_;
        out.push((!array_data.is_null()) as i64);
        out.push(array_count as i64);
        out.push(d.XSize as i64);
        out.push(d.YSize as i64);
        out.push(d.Size as i64);
        out.push(d.GIsToRedraw as i64);
        out.push(d.GIsToUpdate as i64);
        out.push(d.OneTimeCount as i64);
        out.push(d.InitClearCount as i64);
        out.push(d.InitIOCount as i64);
        out.push(d.InitTheaterCount as i64);
        out.push(d.LastTheaterArg as i64);
        out.push(d.AICount as i64);
        out.push(d.DrawItCount as i64);
        out.push(d.FlagRedrawCount as i64);
        out.push(d.FlagRedrawLast as i64);
        out.push(d.AddButtonCount as i64);
        out.push(d.SetDefaultMouseCount as i64);
        out.push(d.LastMouseShape as i64);
        out.push(d.LastMouseSmall as i64);
        out.push(d.RevertMouseCount as i64);
        out.push(d.InitCount as i64);
        out.push(d.LastInitTheater as i64);
        out.push(d.CloseObjectCount as i64);
        out.push((!d.CloseObjectValue.is_null()) as i64);
        out.push(d.ReadBinaryCount as i64);
        out.push(d.WriteBinaryCount as i64);
        out.push(d.WriteBinaryValue as i64);
        out.push(d.SetMapDimsCount as i64);
        // DisplayClass fields.
        out.push(d.TacticalCoord as i64);
        out.push(d.TacLeptonWidth as i64);
        out.push(d.TacLeptonHeight as i64);
        out.push(d.ZoneCell as i64);
        out.push(d.ZoneOffset as i64);
        out.push((!d.CursorSize.is_null()) as i64);
        for i in 0..50 {
            out.push(if d.CursorSize.is_null() {
                0
            } else {
                (*d.CursorSize.add(i)) as i64
            });
        }
        out.push(d.ProximityCheck as i64);
        out.push(object_tag(d.PendingObjectPtr));
        out.push(type_tag(d.PendingObject as *const c_void));
        out.push(d.PendingHouse as i64);
        out.push(d.TacPixelX as i64);
        out.push(d.TacPixelY as i64);
        out.push(d.DesiredTacticalCoord as i64);
        out.push(d.IsToRedraw as i64);
        out.push(d.IsRepairMode as i64);
        out.push(d.IsSellMode as i64);
        out.push(d.IsTargettingMode as i64);
        out.push(d.IsRubberBand as i64);
        out.push(d.IsTentative as i64);
        out.push(d.IsShadowPresent as i64);
        out.push(d.BandX as i64);
        out.push(d.BandY as i64);
        out.push(d.NewX as i64);
        out.push(d.NewY as i64);
        // Globals.
        out.push((*PassedProximity_86_get()) as i64);
        out.push((*AllowVoice_65_get()) as i64);
        out.push((*FormMove_66_get()) as i64);
        out.push((*FormSpeed_67_get()) as i64);
        out.push((*FormMaxSpeed_68_get()) as i64);
        // TacButton.
        let tac = &*TacButton_131_get();
        out.push(tac.X as i64);
        out.push(tac.Y as i64);
        out.push(tac.Width as i64);
        out.push(tac.Height as i64);
        out.push(tac.Flags as i64);
        out.push(tac.IsSticky as i64);
        out.push(tac.ZapCount as i64);
        out.push(tac.ActionCount as i64);
        out.push(tac.LastActionFlags as i64);
        // Layers.
        for layer in Layer_117_get().iter() {
            out.push(layer.ActiveCount as i64);
            out.push(layer.OneTimeCount as i64);
            out.push(layer.InitCount as i64);
            out.push(layer.SubmitCount as i64);
            out.push(layer.SortedAddCount as i64);
            for i in 0..layer.ActiveCount {
                out.push(object_tag(layer.Items[i as usize]));
            }
        }
        // CurrentObject.
        let cur =
            CurrentObject_64_get_mut() as *mut DynamicVectorArrayClass_ObjectClass_ptr__10__0_;
        let cur_count = DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(cur);
        out.push(cur_count as i64);
        for i in 0..cur_count {
            let p =
                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::operator_index_5(cur, i as u32);
            out.push(object_tag(*p));
        }
        // Logic.
        let logic = &*Logic_63_get();
        out.push(logic.ActiveCount as i64);
        for i in 0..logic.ActiveCount {
            out.push(object_tag(logic.Items[i as usize]));
        }
        // Typed lists.
        macro_rules! list_ids {
            ($get:ident) => {{
                let l = &*$get();
                out.push(l.ActiveCount as i64);
                for i in 0..l.ActiveCount {
                    out.push(object_tag(l.Items[i as usize] as *const ObjectClass));
                }
            }};
        }
        list_ids!(Infantry_58_get);
        list_ids!(Units_59_get);
        list_ids!(Buildings_60_get);
        list_ids!(Vessels_61_get);
        list_ids!(Aircraft_62_get);
        // CellRedraw.
        let cr = CellRedraw_134_get_mut() as *mut BooleanVectorClass;
        out.push(BooleanVectorClass::Length(cr) as i64);
        let mut true_count: i64 = 0;
        let mut checksum: i64 = 0;
        let n = BooleanVectorClass::Length(cr);
        for i in 0..n {
            if BooleanVectorClass::Is_True(cr, i) {
                true_count += 1;
                checksum += (i as i64) + 1;
            }
        }
        out.push(true_count);
        out.push(checksum);
        // Non-default cells.
        let start = out.len();
        out.push(0); // patched below
        let mut count: i64 = 0;
        if !array_data.is_null() {
            for idx in 0..array_count {
                let c = &*array_data.add(idx as usize);
                if cell_is_default(c) {
                    continue;
                }
                count += 1;
                out.push(idx as i64);
                out.push(c.MappedMask as i64);
                out.push(c.VisibleMask as i64);
                out.push(c.IsCursorHere as i64);
                out.push(c.IsToShroud as i64);
                out.push(c.IsWaypoint as i64);
                out.push(c.RedrawCount as i64);
                out.push(c.DrawCount as i64);
                out.push(c.Owner as i64);
                out.push(c.Overlay as i64);
                out.push(c.Smudge as i64);
                out.push(c.Land as i64);
                out.push(c.ClearToMoveResult as i64);
                out.push(c.JammingFlag as i64);
                out.push((!c.Trigger.Ptr.is_null()) as i64);
                out.push(object_tag(c.TechnoPtr as *const ObjectClass));
                out.push(object_tag(c.BuildingPtr as *const ObjectClass));
                out.push(object_tag(c.ObjectPtr));
                for z in c.Zones.iter() {
                    out.push(*z as i64);
                }
            }
        }
        out[start] = count;
    }
    out
}

fn table_checksum(data: &[u8]) -> i64 {
    let mut s: i64 = 0;
    for (i, v) in data.iter().enumerate() {
        s += (*v as i64) * ((i as i64) + 1);
    }
    s
}

pub fn statics_snapshot() -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    unsafe {
        setup_globals();
        let wl = &*WindowList_90_get();
        for i in 0..9 {
            out.push(wl[WindowNumberType_WINDOW_TACTICAL as usize][i] as i64);
        }
        out.push((*Window_91_get()) as i64);
        out.push((*LastTheater_79_get()) as i64);
        out.push((*Scen_83_get()).Theater as i64);
        out.push((*Scen_83_get()).Waypoint[26usize] as i64);
        out.push((*Scen_83_get()).Views[0] as i64);
        out.push((*Session_92_get()).Type as i64);
        out.push((*Debug_Map_84_get()) as i64);
        out.push((*Debug_Unshroud_85_get()) as i64);
        out.push((*ShareAllyVisibility_88_get()) as i64);
        out.push((*ScenarioInit_87_get()) as i64);
        out.push((*GlyphXClientSidebarWidthInLeptons_89_get()) as i64);
        out.push((!(*TransIconset_128_get()).is_null()) as i64);
        out.push((!(*ShadowShapes_132_get()).is_null()) as i64);
        // Palette tables (full contents).
        macro_rules! table {
            ($get:ident) => {{
                for v in (*$get()).iter() {
                    out.push(*v as i64);
                }
            }};
        }
        table!(FadingBrighten_118_get);
        table!(FadingShade_119_get);
        table!(FadingLight_120_get);
        table!(FadingGreen_122_get);
        table!(FadingYellow_123_get);
        table!(FadingRed_124_get);
        table!(TranslucentTable_125_get);
        table!(WhiteTranslucentTable_126_get);
        table!(MouseTranslucentTable_127_get);
        table!(UnitShadow_129_get);
        table!(SpecialGhost_130_get);
        table!(ShadowTrans_133_get);
        out.push(table_checksum(&(*GamePalette_73_get()).Data));
        out.push(table_checksum(&(*OriginalPalette_74_get()).Data));
        out.push(table_checksum(&(*ColorRemaps_75_get())[0usize].RemapTable));
        let td = *TheaterData_81_get();
        out.push((!td.is_null()) as i64);
        if !td.is_null() {
            let mut h: i64 = 0;
            for &b in (*td).Name.iter() {
                if b == 0 {
                    break;
                }
                h = h * 31 + b as i64;
            }
            out.push(h);
            out.push((*td).CacheCount as i64);
        } else {
            out.push(0);
            out.push(0);
        }
        out.push((*SeenBuff_69_get()).W as i64);
        out.push((*SeenBuff_69_get()).H as i64);
        out.push((*HidPage_70_get()).W as i64);
        out.push((*HidPage_70_get()).H as i64);
        out.push((*HidPage_70_get()).DirectDraw as i64);
        // Recorder + INI snapshots.
        let mut rec = vec![0i64; 64];
        let rec_n = Stub_Recorder_Snapshot_232(rec.as_mut_ptr(), 64) as usize;
        out.push(rec_n as i64);
        out.extend_from_slice(&rec[..rec_n.min(64)]);
        let mut ini = vec![0i64; 2048];
        let ini_n = Stub_INI_Snapshot_233(ini.as_mut_ptr(), 2048) as usize;
        out.push(ini_n as i64);
        out.extend_from_slice(&ini[..ini_n.min(2048)]);
    }
    out
}

// ---------------------------------------------------------------------------
// Setters used by the harness (field-id based, mirrored in C++).
// ---------------------------------------------------------------------------

pub unsafe fn display_cell(d: *mut DisplayClass, cell: i32) -> *mut CellClass {
    let mc = d as *mut MapClass;
    MapClass::operator_index_26(mc, cell as i16)
}

pub unsafe fn cell_set_int(c: *mut CellClass, field: i32, value: i64) {
    match field {
        0 => (*c).Owner = value as HousesType,
        1 => (*c).InfType = value as HousesType,
        2 => (*c).Overlay = value as OverlayType,
        3 => (*c).OverlayData = value as u8,
        4 => (*c).Smudge = value as SmudgeType,
        5 => (*c).SmudgeData = value as u8,
        6 => (*c).Land = value as LandType,
        7 => (*c).ClearToMoveResult = value != 0,
        8 => (*c).JammingFlag = value != 0,
        9 => (*c).IsCursorHere = value != 0,
        10 => (*c).IsToShroud = value != 0,
        11 => (*c).IsWaypoint = value != 0,
        12 => (*c).IsMapped = value != 0,
        13 => (*c).IsVisible = value != 0,
        14 => (*c).TType = value as TemplateType,
        15 => (*c).TIcon = value as u8,
        16 => (*c).Jammed = value as u16,
        17 => (*c).ID = value as i16,
        18 => (*c).IsFlagged = value != 0,
        19 => (*c).OverrideLand = value as LandType,
        _ => {}
    }
}

pub unsafe fn house_set(h: *mut HouseClass, field: i32, value: i64) {
    match field {
        0 => (*h).IsHuman = value != 0,
        1 => (*h).IsPlayerControl = value != 0,
        2 => (*h).IsActive = value != 0,
        3 => (*h).IsDefeated = value != 0,
        4 => (*h).BScan = value != 0,
        5 => (*h).IsGPSActive = value != 0,
        6 => (*h).RadarSpied = value as u32,
        7 => (*h).AllyMask = value as u32,
        8 => (*h).UnitToTeleport = value as i32,
        _ => {}
    }
}

pub unsafe fn object_set(o: *mut ObjectClass, field: i32, value: i64) {
    match field {
        0 => (*o).Coord = value as u32,
        1 => (*o).CenterCoordValue = value as u32,
        2 => (*o).RttiKind = value as RTTIType,
        3 => (*o).TechnoFlag = value != 0,
        4 => (*o).FootFlag = value != 0,
        5 => (*o).IsActive = value != 0,
        6 => (*o).IsInLimbo = value != 0,
        7 => (*o).Strength = value as i32,
        8 => (*o).OwnerValue = value as HousesType,
        9 => (*o).TargetValue = value as i32,
        10 => (*o).ActionVsObject = value as ActionType,
        11 => (*o).ActionVsCell = value as ActionType,
        12 => (*o).SelectResult = value != 0,
        13 => (*o).SelectedByPlayer = value != 0,
        14 => (*o).OwnedByPlayer = value != 0,
        15 => (*o).PlayersArmy = value != 0,
        16 => (*o).CanRepairFlag = value != 0,
        17 => (*o).CanDemolishFlag = value != 0,
        18 => (*o).Id = value as i32,
        19 => (*o).Layer = value as LayerType,
        20 => (*o).Height = value as i32,
        _ => {}
    }
}

pub unsafe fn techno_set(o: *mut ObjectClass, field: i32, value: i64) {
    let t = o as *mut TechnoClass;
    match field {
        0 => (*t).CloakedFlag = value != 0,
        1 => (*t).CloakedFlag2 = value != 0,
        2 => (*t).DiscoveredFlag = value != 0,
        3 => (*t).IsDiscoveredByPlayer = value != 0,
        4 => (*t).CanTeleportFlag = value != 0,
        5 => (*t).InRangeFlag = value != 0,
        _ => {}
    }
}

pub unsafe fn foot_set(o: *mut ObjectClass, field: i32, value: i64) {
    let f = o as *mut FootClass;
    match field {
        0 => (*f).Group = value as i32,
        1 => (*f).XFormOffset = value as i32,
        2 => (*f).IsFormationMove = value != 0,
        3 => {
            (*f).AdjustDestValue = value as i16;
            (*f).HasAdjustDest = true;
        }
        _ => {}
    }
}

pub unsafe fn unit_set(o: *mut ObjectClass, field: i32, value: i64) {
    let u = o as *mut UnitClass;
    match field {
        0 => (*u).TypeId = value as i32,
        1 => (*u).IsToHarvestFlag = value != 0,
        _ => {}
    }
}

pub unsafe fn type_set(t: *mut TechnoTypeClass, field: i32, value: i64) {
    match field {
        0 => (*t).IsSelectable = value != 0,
        1 => (*t).TypeRtti = value as RTTIType,
        2 => (*t).Adjacent = value as i32,
        3 => (*t).IsWall = value != 0,
        4 => (*t).IsBase = value != 0,
        5 => (*t).WidthValue = value as i32,
        6 => (*t).HeightValue = value as i32,
        7 => (*t).IsToHarvest = value != 0,
        8 => (*t).MaxSpeed = value as MPHType,
        9 => (*t).Speed = value as SpeedType,
        10 => (*t).SightRange = value as i32,
        11 => (*t).IsFootprint = value != 0,
        _ => {}
    }
}

pub unsafe fn object_set_list(o: *mut ObjectClass, which: i32, values: *const i16, len: i32) {
    for i in 0..32usize {
        let v: i16 = if (i as i32) < len {
            *values.add(i)
        } else {
            32767
        };
        if which == 0 {
            (*o).OccupyListArr[i] = v;
        } else {
            (*o).OverlapListArr[i] = v;
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_display_td_setup_globals() {
    setup_globals();
}

#[no_mangle]
pub extern "C" fn cnc_display_td_new() -> *mut DisplayClass {
    Box::into_raw(new_display())
}

#[no_mangle]
pub extern "C" fn cnc_display_td_free(d: *mut DisplayClass) {
    if !d.is_null() {
        unsafe { drop(Box::from_raw(d)) };
    }
}

#[no_mangle]
pub extern "C" fn cnc_display_td_map_ptr() -> *mut DisplayClass {
    setup_globals();
    unsafe { Map_136_get_mut() as *mut DisplayClass }
}

#[no_mangle]
pub extern "C" fn cnc_display_td_tacbutton_ptr() -> *mut DisplayClass_TacticalClass {
    unsafe { TacButton_131_get_mut() as *mut DisplayClass_TacticalClass }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_display_td_snapshot(
    d: *const DisplayClass,
    out: *mut i64,
    len: i32,
) -> i32 {
    if d.is_null() || out.is_null() {
        return 0;
    }
    let snap = snapshot(d);
    let n = snap.len().min(len.max(0) as usize);
    unsafe {
        for i in 0..n {
            *out.add(i) = snap[i];
        }
    }
    snap.len() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_display_td_statics_snapshot(out: *mut i64, len: i32) -> i32 {
    if out.is_null() {
        return 0;
    }
    let snap = statics_snapshot();
    let n = snap.len().min(len.max(0) as usize);
    unsafe {
        for i in 0..n {
            *out.add(i) = snap[i];
        }
    }
    snap.len() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_display_td_one_time(d: *mut DisplayClass) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::One_Time(d) };
}
#[no_mangle]
pub unsafe extern "C" fn cnc_display_td_init_clear(d: *mut DisplayClass) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Init_Clear(d) };
}
#[no_mangle]
pub unsafe extern "C" fn cnc_display_td_init_io(d: *mut DisplayClass) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Init_IO(d) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_init_theater(d: *mut DisplayClass, theater: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Init_Theater(d, theater as TheaterType) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_view_dimensions(
    d: *mut DisplayClass,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Set_View_Dimensions(d, x, y, w, h) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_cursor_shape(d: *mut DisplayClass, list: *const i16) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Set_Cursor_Shape(d, list) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_cursor_pos(d: *mut DisplayClass, pos: i32) -> i32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Set_Cursor_Pos(d, pos as i16) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_get_occupy_dimensions(
    d: *const DisplayClass,
    list: *const i16,
    w: *mut i32,
    h: *mut i32,
) {
    if w.is_null() {
        return;
    }
    if h.is_null() {
        return;
    }
    unsafe { DisplayClass::Get_Occupy_Dimensions(d as *mut DisplayClass, w, h, list) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cursor_mark(d: *mut DisplayClass, pos: i32, on: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Cursor_Mark(d, pos as i16, on != 0) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_passes_proximity_check(
    d: *mut DisplayClass,
    obj_type: *const ObjectTypeClass,
) -> i32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Passes_Proximity_Check(d, obj_type) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_click_cell_calc(d: *const DisplayClass, x: i32, y: i32) -> i32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Click_Cell_Calc(d as *mut DisplayClass, x, y) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_pixel_to_coord(d: *const DisplayClass, x: i32, y: i32) -> u32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Pixel_To_Coord(d as *mut DisplayClass, x, y) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_coord_to_pixel(
    d: *const DisplayClass,
    coord: u32,
    x: *mut i32,
    y: *mut i32,
) -> i32 {
    if d.is_null() {
        return 0;
    }
    if x.is_null() {
        return 0;
    }
    if y.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Coord_To_Pixel(d as *mut DisplayClass, coord, x, y) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_push_onto_tacmap(
    d: *mut DisplayClass,
    source: *mut u32,
    dest: *mut u32,
) -> i32 {
    if d.is_null() {
        return 0;
    }
    if source.is_null() {
        return 0;
    }
    if dest.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Push_Onto_TacMap(d, source, dest) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_scroll_map(
    d: *mut DisplayClass,
    facing: i32,
    distance: *mut i32,
    really: i32,
) -> i32 {
    if d.is_null() {
        return 0;
    }
    if distance.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Scroll_Map(d, facing as DirType, distance, really != 0) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_refresh_cells(d: *mut DisplayClass, cell: i32, list: *const i16) {
    if d.is_null() {
        return;
    }
    if list.is_null() {
        return;
    }
    unsafe { DisplayClass::Refresh_Cells(d, cell as i16, list) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_shadow(
    d: *const DisplayClass,
    cell: i32,
    house: *mut HouseClass,
) -> i32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Cell_Shadow(d as *mut DisplayClass, cell as i16, house) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_map_cell(
    d: *mut DisplayClass,
    cell: i32,
    house: *mut HouseClass,
    _check_radar_spied: i32,
    and_for_allies: i32,
) -> i32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Map_Cell(d, cell as i16, house, and_for_allies != 0) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_in_view(d: *const DisplayClass, cell: i32) -> i32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::In_View(d as *mut DisplayClass, cell as i16) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_is_spot_free(d: *const DisplayClass, coord: u32) -> i32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Is_Spot_Free(d, coord) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_closest_free_spot(
    d: *const DisplayClass,
    coord: u32,
    any: i32,
) -> u32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Closest_Free_Spot(d, coord, any != 0) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_center_map(d: *mut DisplayClass, _center: u32) -> u32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Center_Map(d) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_tactical_position(d: *mut DisplayClass, coord: u32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Set_Tactical_Position(d, coord) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_compute_start_pos(d: *mut DisplayClass, x: *mut i64, y: *mut i64) {
    if x.is_null() {
        return;
    }
    if y.is_null() {
        return;
    }
    // Pinned: Compute_Start_Pos takes cnc_long (i32) refs; the harness
    // ABI stays i64 pointers, bridged through i32 temporaries.
    unsafe {
        let mut cx = *x as i32;
        let mut cy = *y as i32;
        DisplayClass::Compute_Start_Pos(d, &mut cx, &mut cy);
        *x = cx as i64;
        *y = cy as i64;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_sell_mode_control(d: *mut DisplayClass, control: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Sell_Mode_Control(d, control) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_repair_mode_control(d: *mut DisplayClass, control: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Repair_Mode_Control(d, control) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_flag_cell(d: *mut DisplayClass, cell: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Flag_Cell(d, cell as i16) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_is_cell_flagged(d: *const DisplayClass, cell: i32) -> i32 {
    unsafe { DisplayClass::Is_Cell_Flagged(d, cell as i16) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_text_overlap_list(
    d: *const DisplayClass,
    text: *const c_char,
    x: i32,
    y: i32,
    out: *mut i16,
    len: i32,
) -> i32 {
    if d.is_null() {
        return 0;
    }
    if out.is_null() && len > 0 {
        return 0;
    }
    unsafe {
        let p = DisplayClass::Text_Overlap_List(d as *mut DisplayClass, text, x, y, 1);
        if p.is_null() {
            return 0;
        }
        let mut n: i32 = 0;
        while n < len {
            let v = *p.add(n as usize);
            *out.add(n as usize) = v;
            n += 1;
            if v == 32767 {
                break;
            }
        }
        n
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_object(
    d: *const DisplayClass,
    cell: i32,
    x: i32,
    y: i32,
) -> *mut ObjectClass {
    if d.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { DisplayClass::Cell_Object(d as *mut DisplayClass, cell as i16, x, y) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_next_object(
    d: *const DisplayClass,
    obj: *mut ObjectClass,
) -> *mut ObjectClass {
    if d.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { DisplayClass::Next_Object(d as *mut DisplayClass, obj) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_prev_object(
    d: *const DisplayClass,
    obj: *mut ObjectClass,
) -> *mut ObjectClass {
    if d.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { DisplayClass::Prev_Object(d as *mut DisplayClass, obj) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_calculated_cell(
    d: *mut DisplayClass,
    dir: i32,
    house: i32,
) -> i32 {
    if d.is_null() {
        return 0;
    }
    unsafe { DisplayClass::Calculated_Cell(d, dir as SourceType, house as HousesType) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_select_these(
    d: *mut DisplayClass,
    c1: u32,
    c2: u32,
    additive: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Select_These(d, c1, c2, additive != 0) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_refresh_band(d: *mut DisplayClass) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Refresh_Band(d) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_submit(d: *mut DisplayClass, obj: *const ObjectClass, layer: i32) {
    unsafe { DisplayClass::Submit(d, obj, layer as LayerType) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_remove(d: *mut DisplayClass, obj: *const ObjectClass, layer: i32) {
    unsafe { DisplayClass::Remove(d, obj, layer as LayerType) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_ai(d: *mut DisplayClass, input: *mut i32, x: i32, y: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::AI(d, input as *mut KeyNumType, x, y) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_draw_it(d: *mut DisplayClass, forced: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Draw_It(d, forced != 0) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_redraw_icons(d: *mut DisplayClass) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Redraw_Icons(d, 0) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_redraw_shadow(d: *mut DisplayClass) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Redraw_Shadow(d) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_read_ini(d: *mut DisplayClass, buffer: *const c_char) {
    if d.is_null() {
        return;
    }
    if buffer.is_null() {
        return;
    }
    unsafe { DisplayClass::Read_INI(d, buffer as *mut c_char) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_write_ini(d: *mut DisplayClass, buffer: *const c_char) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Write_INI(d, buffer as *mut c_char) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_mouse_right_press(d: *mut DisplayClass) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Mouse_Right_Press(d) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_mouse_left_up(
    d: *mut DisplayClass,
    _cell: i32,
    shadow: i32,
    obj: *mut ObjectClass,
    action: i32,
    wsmall: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Mouse_Left_Up(d, shadow != 0, obj, action as ActionType, wsmall != 0) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_mouse_left_release(
    d: *mut DisplayClass,
    cell: i32,
    x: i32,
    y: i32,
    obj: *mut ObjectClass,
    action: i32,
    wsmall: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        DisplayClass::Mouse_Left_Release(
            d,
            cell as i16,
            x,
            y,
            obj,
            action as ActionType,
            wsmall != 0,
        )
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_mouse_left_press(d: *mut DisplayClass, x: i32, y: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Mouse_Left_Press(d, x, y) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_mouse_left_held(d: *mut DisplayClass, x: i32, y: i32) {
    if d.is_null() {
        return;
    }
    unsafe { DisplayClass::Mouse_Left_Held(d, x, y) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_tactical_action(flags: u32, key: *mut i32) -> i32 {
    unsafe {
        let tac = TacButton_131_get_mut() as *mut DisplayClass_TacticalClass;
        DisplayClass_TacticalClass::Action(tac, flags, key as *mut KeyNumType)
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_tactical_selection(flags: u32, key: *mut i32) -> i32 {
    unsafe {
        let tac = TacButton_131_get_mut() as *mut DisplayClass_TacticalClass;
        DisplayClass_TacticalClass::Selection_At_Mouse(tac, flags, key as *mut KeyNumType)
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_tactical_command(flags: u32, key: *mut i32) -> i32 {
    unsafe {
        let tac = TacButton_131_get_mut() as *mut DisplayClass_TacticalClass;
        DisplayClass_TacticalClass::Command_Object(tac, flags, key as *mut KeyNumType)
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_map_dimensions(
    d: *mut DisplayClass,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe { MapClass::Set_Map_Dimensions(d as *mut MapClass, x, y, w, h) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_pending(
    d: *mut DisplayClass,
    obj_ptr: *mut ObjectClass,
    obj_type: *const ObjectTypeClass,
    house: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*d).PendingObjectPtr = obj_ptr;
        (*d).PendingObject = obj_type;
        (*d).PendingHouse = house as HousesType;
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_band(
    d: *mut DisplayClass,
    bx: i32,
    by: i32,
    nx: i32,
    ny: i32,
    rubber: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*d).BandX = bx;
        (*d).BandY = by;
        (*d).NewX = nx;
        (*d).NewY = ny;
        (*d).IsRubberBand = rubber as u32;
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_tactical_coord(d: *mut DisplayClass, coord: u32) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*d).TacticalCoord = coord;
        (*d).DesiredTacticalCoord = coord;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_is_small(d: *mut DisplayClass, v: i32) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*d).IsSmall = v != 0;
    };
}

// ---------------------------------------------------------------------------
// Maker / setter C ABI.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_display_td_registry_reset() {
    type_registry_reset();
}
#[no_mangle]
pub extern "C" fn cnc_display_td_register_type(ptr: *const c_void) -> i32 {
    type_register(ptr)
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_object(kind: i32) -> *mut ObjectClass {
    setup_globals();
    new_object(kind)
}
#[no_mangle]
pub extern "C" fn cnc_display_td_free_object(ptr: *mut ObjectClass) {
    // Objects are leaked by the makers (harness lifetime = process);
    // intentionally not freed to keep identities stable.
    let _ = ptr;
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_techno_type() -> *mut TechnoTypeClass {
    new_techno_type()
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_building_type() -> *mut BuildingTypeClass {
    new_building_type()
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_unit_type() -> *mut UnitTypeClass {
    new_unit_type()
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_infantry_type() -> *mut InfantryTypeClass {
    new_infantry_type()
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_aircraft_type() -> *mut AircraftTypeClass {
    new_aircraft_type()
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_vessel_type() -> *mut VesselTypeClass {
    new_vessel_type()
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_object_type() -> *mut ObjectTypeClass {
    new_object_type()
}
#[no_mangle]
pub extern "C" fn cnc_display_td_new_trigger_type() -> *mut TriggerTypeClass {
    new_trigger_type()
}
#[no_mangle]
pub extern "C" fn cnc_display_td_make_house(house: i32) -> *mut HouseClass {
    setup_globals();
    unsafe { HouseClass::Stub_Make_House(house as HousesType) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_house_set_house(h: *mut HouseClass, house: i32) {
    if h.is_null() {
        return;
    }
    unsafe { HouseClass::Stub_Set_House(h, house as HousesType) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_player(h: *mut HouseClass) {
    unsafe {
        *PlayerPtr_57_get_mut() = h;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_player_ptr() -> *mut HouseClass {
    unsafe { *PlayerPtr_57_get() }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_house_set(h: *mut HouseClass, field: i32, value: i64) {
    if h.is_null() {
        return;
    }
    unsafe { house_set(h, field, value) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_object_set(o: *mut ObjectClass, field: i32, value: i64) {
    if o.is_null() {
        return;
    }
    unsafe { object_set(o, field, value) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_techno_set(o: *mut ObjectClass, field: i32, value: i64) {
    if o.is_null() {
        return;
    }
    unsafe { techno_set(o, field, value) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_foot_set(o: *mut ObjectClass, field: i32, value: i64) {
    if o.is_null() {
        return;
    }
    unsafe { foot_set(o, field, value) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_unit_set(o: *mut ObjectClass, field: i32, value: i64) {
    if o.is_null() {
        return;
    }
    unsafe { unit_set(o, field, value) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_type_set(t: *mut TechnoTypeClass, field: i32, value: i64) {
    if t.is_null() {
        return;
    }
    unsafe { type_set(t, field, value) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_object_set_house(o: *mut ObjectClass, h: *mut HouseClass) {
    if o.is_null() {
        return;
    }
    unsafe {
        (*(o as *mut TechnoClass)).House = h;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_object_set_class(o: *mut ObjectClass, t: *mut TechnoTypeClass) {
    if o.is_null() {
        return;
    }
    unsafe {
        (*(o as *mut TechnoClass)).Class = t;
        (*o).TypePtr = t as *const ObjectTypeClass;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_object_set_list(
    o: *mut ObjectClass,
    which: i32,
    values: *const i16,
    len: i32,
) {
    if o.is_null() {
        return;
    }
    if values.is_null() && len > 0 {
        return;
    }
    unsafe { object_set_list(o, which, values, len) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set(d: *mut DisplayClass, cell: i32, field: i32, value: i64) {
    if d.is_null() {
        return;
    }
    unsafe {
        let c = display_cell(d, cell);
        cell_set_int(c, field, value);
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_mapped(
    d: *mut DisplayClass,
    cell: i32,
    house: *mut HouseClass,
    set: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        let c = display_cell(d, cell);
        CellClass::Set_Mapped(c, house, set != 0);
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_visible(
    d: *mut DisplayClass,
    cell: i32,
    house: *mut HouseClass,
    set: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        let c = display_cell(d, cell);
        CellClass::Set_Visible(c, house, set != 0);
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_zone(
    d: *mut DisplayClass,
    cell: i32,
    mzone: i32,
    value: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        let c = display_cell(d, cell);
        (*c).Zones[mzone as usize] = value as u8;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_spotfree(
    d: *mut DisplayClass,
    cell: i32,
    spot: i32,
    value: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        let c = display_cell(d, cell);
        (*c).SpotFree[spot as usize] = value != 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_closest(
    d: *mut DisplayClass,
    cell: i32,
    coord: u32,
    has: i32,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        let c = display_cell(d, cell);
        (*c).ClosestFreeValue = coord;
        (*c).HasClosestFree = has != 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_techno(
    d: *mut DisplayClass,
    cell: i32,
    obj: *mut TechnoClass,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*display_cell(d, cell)).TechnoPtr = obj;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_building(
    d: *mut DisplayClass,
    cell: i32,
    obj: *mut BuildingClass,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*display_cell(d, cell)).BuildingPtr = obj;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_object(
    d: *mut DisplayClass,
    cell: i32,
    obj: *mut ObjectClass,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*display_cell(d, cell)).ObjectPtr = obj;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_set_trigger(
    d: *mut DisplayClass,
    cell: i32,
    trig: *mut TriggerClass,
) {
    if d.is_null() {
        return;
    }
    unsafe {
        let c = display_cell(d, cell);
        (*c).Trigger.Ptr = trig;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_cell_reset_counts(d: *mut DisplayClass, cell: i32) {
    if d.is_null() {
        return;
    }
    unsafe {
        let c = display_cell(d, cell);
        (*c).RedrawCount = 0;
        (*c).DrawCount = 0;
        (*c).LastRedrawArg = 0;
        (*c).LastDrawX = 0;
        (*c).LastDrawY = 0;
        (*c).LastDrawFlag = 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_smudge_bib(ty: i32, bib: i32) {
    unsafe { Stub_Set_Smudge_Bib_194(ty, bib) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_overlay_wall(ty: i32, wall: i32) {
    unsafe { Stub_Set_Overlay_Wall_195(ty, wall) };
}

// Lists: kind 0 Infantry, 1 Units, 2 Buildings, 3 Vessels, 4 Aircraft,
// 5 Logic, 6 CurrentObject.
#[no_mangle]
pub extern "C" fn cnc_display_td_list_add(kind: i32, obj: *mut ObjectClass) {
    unsafe {
        match kind {
            0 => {
                let l = Infantry_58_get_mut();
                (*l).Items[(*l).ActiveCount as usize] = obj as *mut InfantryClass;
                (*l).ActiveCount += 1;
            }
            1 => {
                let l = Units_59_get_mut();
                (*l).Items[(*l).ActiveCount as usize] = obj as *mut UnitClass;
                (*l).ActiveCount += 1;
            }
            2 => {
                let l = Buildings_60_get_mut();
                (*l).Items[(*l).ActiveCount as usize] = obj as *mut BuildingClass;
                (*l).ActiveCount += 1;
            }
            3 => {
                let l = Vessels_61_get_mut();
                (*l).Items[(*l).ActiveCount as usize] = obj as *mut VesselClass;
                (*l).ActiveCount += 1;
            }
            4 => {
                let l = Aircraft_62_get_mut();
                (*l).Items[(*l).ActiveCount as usize] = obj as *mut AircraftClass;
                (*l).ActiveCount += 1;
            }
            5 => {
                let l = Logic_63_get_mut();
                (*l).Items[(*l).ActiveCount as usize] = obj;
                (*l).ActiveCount += 1;
            }
            6 => {
                let cur = CurrentObject_64_get_mut()
                    as *mut DynamicVectorArrayClass_ObjectClass_ptr__10__0_;
                DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Add_7(cur, &obj);
            }
            _ => {}
        }
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_list_clear(kind: i32) {
    unsafe {
        match kind {
            0 => (*Infantry_58_get_mut()).ActiveCount = 0,
            1 => (*Units_59_get_mut()).ActiveCount = 0,
            2 => (*Buildings_60_get_mut()).ActiveCount = 0,
            3 => (*Vessels_61_get_mut()).ActiveCount = 0,
            4 => (*Aircraft_62_get_mut()).ActiveCount = 0,
            5 => (*Logic_63_get_mut()).ActiveCount = 0,
            6 => {
                let cur = CurrentObject_64_get_mut()
                    as *mut DynamicVectorArrayClass_ObjectClass_ptr__10__0_;
                while DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Count_3(cur) > 0 {
                    let first =
                        *DynamicVectorArrayClass_ObjectClass_ptr__10__0_::operator_index_5(cur, 0);
                    DynamicVectorArrayClass_ObjectClass_ptr__10__0_::Delete_9(cur, &first);
                }
            }
            _ => {}
        }
    }
}

// Globals.
#[no_mangle]
pub extern "C" fn cnc_display_td_set_debug_map(v: i32) {
    unsafe {
        *Debug_Map_84_get_mut() = v != 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_debug_unshroud(v: i32) {
    unsafe {
        *Debug_Unshroud_85_get_mut() = v != 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_share_ally(v: i32) {
    unsafe {
        *ShareAllyVisibility_88_get_mut() = v != 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_scenario_init(v: i32) {
    unsafe {
        *ScenarioInit_87_get_mut() = v;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_glyphx_width(v: i32) {
    unsafe {
        *GlyphXClientSidebarWidthInLeptons_89_get_mut() = v;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_window(v: i32) {
    unsafe {
        *Window_91_get_mut() = v as WindowNumberType;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_windowlist_tactical(x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let wl = &mut *WindowList_90_get_mut();
        wl[WindowNumberType_WINDOW_TACTICAL as usize][0] = x;
        wl[WindowNumberType_WINDOW_TACTICAL as usize][1] = y;
        wl[WindowNumberType_WINDOW_TACTICAL as usize][2] = w;
        wl[WindowNumberType_WINDOW_TACTICAL as usize][3] = h;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_seenbuff(w: i32, h: i32) {
    unsafe {
        (*SeenBuff_69_get_mut()).W = w;
        (*SeenBuff_69_get_mut()).H = h;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_hidpage(w: i32, h: i32, directdraw: i32) {
    unsafe {
        (*HidPage_70_get_mut()).W = w;
        (*HidPage_70_get_mut()).H = h;
        (*HidPage_70_get_mut()).DirectDraw = directdraw != 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_session_type(v: i32) {
    unsafe {
        (*Session_92_get_mut()).Type = v as GameType;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_session_player(index: i32, house: i32, count: i32) {
    unsafe {
        let s = &mut *Session_92_get_mut();
        s.Players.ActiveCount = count;
        if index >= 0 && index < 16 {
            s.Players.Storage[index as usize].Player.ID = house as HousesType;
        }
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_messages_num(v: i32) {
    unsafe {
        (*Session_92_get_mut()).Messages.NumMessagesValue = v;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_scen_theater(v: i32) {
    unsafe {
        (*Scen_83_get_mut()).Theater = v as TheaterType;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_scen_waypoint(index: i32, cell: i32) {
    unsafe {
        (*Scen_83_get_mut()).Waypoint[index as usize] = cell as i16;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_last_theater(v: i32) {
    unsafe {
        *LastTheater_79_get_mut() = v as TheaterType;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_mouse(x: i32, y: i32) {
    unsafe {
        *Stub_MouseX_99_get_mut() = x;
        *Stub_MouseY_100_get_mut() = y;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_keyboard_q(x: i32, y: i32) {
    unsafe {
        (*KeyboardObj_230_get_mut()).MouseQX = x;
        (*KeyboardObj_230_get_mut()).MouseQY = y;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_shift(v: i32) {
    unsafe {
        *Stub_ShiftDown_101_get_mut() = v;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_target_legal(v: i32) {
    unsafe {
        *Stub_TargetLegalFlag_102_get_mut() = v;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_as_object(obj: *mut ObjectClass) {
    unsafe {
        *Stub_AsObjectPtr_103_get_mut() = obj;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_random(values: *const i32, count: i32) {
    if values.is_null() && count > 0 {
        return;
    }
    unsafe { Stub_Set_Random_Values_166(values, count) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_allowvoice(v: i32) {
    unsafe {
        *AllowVoice_65_get_mut() = v != 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_stub_reset() {
    unsafe { Stub_Reset_Recorders_231() };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_recorder_snapshot(out: *mut i64, len: i32) -> i32 {
    if out.is_null() && len > 0 {
        return 0;
    }
    unsafe { Stub_Recorder_Snapshot_232(out, len) }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_ini_snapshot(out: *mut i64, len: i32) -> i32 {
    if out.is_null() {
        return 0;
    }
    unsafe { Stub_INI_Snapshot_233(out, len) }
}

// INI.
#[no_mangle]
pub extern "C" fn cnc_display_td_ini_new() -> *mut CCINIClass {
    Box::into_raw(new_ini())
}
#[no_mangle]
pub extern "C" fn cnc_display_td_ini_free(ini: *mut CCINIClass) {
    if !ini.is_null() {
        unsafe { drop(Box::from_raw(ini)) };
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_ini_set_int(
    ini: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    value: i32,
) {
    unsafe { CCINIClass::Stub_Set_Int(ini, section, entry, value) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_ini_set_entry(
    ini: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    trig: *mut TriggerTypeClass,
) {
    unsafe { CCINIClass::Stub_Set_Entry(ini, section, entry, trig) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_ini_set_uu(
    ini: *mut CCINIClass,
    section: *const c_char,
    data: *const u8,
    len: i32,
) {
    unsafe { CCINIClass::Stub_Set_UUBlock(ini, section, data, len) };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_ini_get_int(
    ini: *const CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    defvalue: i32,
) -> i32 {
    unsafe { CCINIClass::Get_Int(ini, section, entry, defvalue) }
}

#[no_mangle]
pub extern "C" fn cnc_display_td_reset_theaterdata() {
    unsafe {
        let td = TheaterData_81_get_mut();
        if !(*td).is_null() {
            drop(Box::from_raw(*td));
            *td = std::ptr::null_mut();
        }
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_array_resize(d: *mut DisplayClass, n: i32) {
    if d.is_null() {
        return;
    }
    unsafe {
        VectorClass_CellClass_::Resize(&raw mut (*(d as *mut MapClass)).Array, n);
    };
}

#[no_mangle]
pub extern "C" fn cnc_display_td_set_proximity(d: *mut DisplayClass, v: i32) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*d).ProximityCheck = v != 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_object_get(o: *mut ObjectClass, field: i32) -> i64 {
    if o.is_null() {
        return 0;
    }
    unsafe {
        match field {
            0 => (*o).ClickCount as i64,
            1 => (*o).SelectCount as i64,
            2 => (*o).UnselectCount as i64,
            3 => (*o).LookCount as i64,
            4 => (*o).MarkCount as i64,
            5 => (*o).RenderCount as i64,
            6 => (*o).LastClickAction as i64,
            7 => (*(o as *mut TechnoClass)).RevealedCount as i64,
            8 => (*o).SelectedByPlayer as i64,
            _ => 0,
        }
    }
}
#[no_mangle]
pub extern "C" fn cnc_display_td_map_set_close_object(d: *mut DisplayClass, obj: *mut ObjectClass) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*(d as *mut MapClass)).CloseObjectValue = obj;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_write_binary_value(d: *mut DisplayClass, v: i32) {
    if d.is_null() {
        return;
    }
    unsafe {
        (*(d as *mut MapClass)).WriteBinaryValue = v;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_form_speed(speed: i32, maxspeed: i32) {
    unsafe {
        *FormSpeed_67_get_mut() = speed as SpeedType;
        *FormMaxSpeed_68_get_mut() = maxspeed as MPHType;
    };
}

#[no_mangle]
pub extern "C" fn cnc_display_td_reset_tacbutton_counters() {
    unsafe {
        let t = TacButton_131_get_mut();
        (*t).ZapCount = 0;
        (*t).ActionCount = 0;
        (*t).LastActionFlags = 0;
    };
}
#[no_mangle]
pub extern "C" fn cnc_display_td_set_scen_view0(v: i32) {
    unsafe {
        (*Scen_83_get_mut()).Views[0] = v as i16;
    };
}

#[no_mangle]
pub extern "C" fn cnc_display_td_reset_layer_counters() {
    unsafe {
        for layer in Layer_117_get_mut().iter_mut() {
            layer.ActiveCount = 0;
            layer.OneTimeCount = 0;
            layer.InitCount = 0;
            layer.SubmitCount = 0;
            layer.SortedAddCount = 0;
        }
    };
}

#[no_mangle]
pub extern "C" fn cnc_display_td_set_rule_ally_reveal(v: i32) {
    unsafe {
        (*Rule_93_get_mut()).IsAllyReveal = v != 0;
    };
}
