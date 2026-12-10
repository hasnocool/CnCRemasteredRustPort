//! `BulletClass` — `TIBERIANDAWN/BULLET.CPP`, translated.
//!
//! The projectile in flight: pool-backed allocation, occupy/mark lists,
//! AI flight (Altitude/Riser arcing and dropping physics, homing facing
//! on odd frames, FlyClass Physics motion, fuse checkup, overlay-high
//! and anti-aircraft forced-explosion tests, inline explosion damage
//! and impact animation), Draw_It shape/shadow drawing, Unlimbo launch
//! setup (scatter, fuse arming, arcing/dropping), Delete_This pool free,
//! and As_Target.
//!
//! The closure is carried by `cpp/extracted/bullet_td/bulletstub.h`:
//! shipped COORD/FLY/FUSE/FACING/TARGET bodies over recorder fixtures,
//! the Map/Display/Radar recorder hierarchy, the AnimClass pool recorder
//! (the real AnimClass is the `anim_td` module), and the Bullets pool.
//! The unit itself is translated unchanged; the rewrites are the recorder
//! seam and the restorations in `tools/patch_bullet_td_output.py` (base
//! prefixes with nested Fly/Fuse subobjects, the ctor chain including
//! the restored default constructors, destroy/Delete_This, derived-to-
//! base casts).
//!
//! Recorder seams (observable behaviour dropped, both sides alike):
//! Explosion_Damage is recorded and deactivates only the fixture victim
//! the harness installs; ObjectClass Render/Limbo/Unlimbo are narrowed to
//! the shipped state transitions; TechnoClass In_Range/Weapon_Range are
//! fixture fields; virtual dispatch is de-virtualised to the fixture
//! classes' own methods. AbstractClass::Delete_This's Watcom vptr
//! save/restore word and BulletClass::Init's VTable scrape have no Rust
//! analogue and are not compared by the harness.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[macro_export]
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
    include!("generated.rs");
}

pub use generated::{
    AbstractClass, AbstractTypeClass, AircraftClass, AnimClass, AnimPoolClass, AnimType, ArmorType,
    BuildingTypeClass, BulletClass, BulletPoolClass, BulletType, BulletTypeClass, CellClass,
    DisplayClass, FacingClass, FacingType, FlyClass, FuseClass, HouseClass, HouseTypeClass,
    HousesType, KindType, LandType, LayerType, LogicStub, MPHType, MapClass, MarkType, MoveType,
    ObjectClass, ObjectTypeClass, OverlayType, OverlayTypeClass, RTTIType, RadarClass, ResultType,
    RulesStub, SessionStub, SpeedType, TechnoClass, TechnoTypeClass, UnitClass, WarheadType,
    WindowNumberType,
};

/// Shipped `TARGET`/`COORDINATE`/`CELL`/`DirType` spellings (the translator
/// drops the typedefs; the widths are pinned in the stub).
pub type TARGET = i32;
pub type COORDINATE = u32;
pub type CELL = i16;
pub type DirType = u8;

/// `ObjectClass::FLIGHT_LEVEL` (stub enum value).
pub const FLIGHT_LEVEL: i32 = 256;
/// `RTTIType::RTTI_BULLET`.
pub const RTTI_BULLET: RTTIType = generated::RTTIType_RTTI_BULLET;
/// `RTTIType::RTTI_NONE`.
pub const RTTI_NONE: RTTIType = generated::RTTIType_RTTI_NONE;
/// `BulletType::BULLET_FLAME`.
pub const BULLET_FLAME: BulletType = generated::BulletType_BULLET_FLAME;
/// `BulletType::BULLET_NUKE_UP`.
pub const BULLET_NUKE_UP: BulletType = generated::BulletType_BULLET_NUKE_UP;
/// `BulletType::BULLET_NUKE_DOWN`.
pub const BULLET_NUKE_DOWN: BulletType = generated::BulletType_BULLET_NUKE_DOWN;
/// `BulletType::BULLET_SSM`.
pub const BULLET_SSM: BulletType = generated::BulletType_BULLET_SSM;
/// `BulletType::BULLET_TOW`.
pub const BULLET_TOW: BulletType = generated::BulletType_BULLET_TOW;
/// `BulletType::BULLET_BULLET`.
pub const BULLET_BULLET: BulletType = generated::BulletType_BULLET_BULLET;
/// `BulletType::BULLET_NAPALM`.
pub const BULLET_NAPALM: BulletType = generated::BulletType_BULLET_NAPALM;
/// `BulletType::BULLET_GRENADE`.
pub const BULLET_GRENADE: BulletType = generated::BulletType_BULLET_GRENADE;
/// `WarheadType::WARHEAD_AP`.
pub const WARHEAD_AP: WarheadType = generated::WarheadType_WARHEAD_AP;
/// `WarheadType::WARHEAD_HE`.
pub const WARHEAD_HE: WarheadType = generated::WarheadType_WARHEAD_HE;
/// `AnimType::ANIM_NONE`.
pub const ANIM_NONE: AnimType = generated::AnimType_ANIM_NONE;
/// `AnimType::ANIM_SMOKE_PUFF`.
pub const ANIM_SMOKE_PUFF: AnimType = generated::AnimType_ANIM_SMOKE_PUFF;
/// `AnimType::ANIM_ATOM_BLAST`.
pub const ANIM_ATOM_BLAST: AnimType = generated::AnimType_ANIM_ATOM_BLAST;
/// `HousesType::HOUSE_NONE`.
pub const HOUSE_NONE: HousesType = generated::HousesType_HOUSE_NONE;
/// `HousesType::HOUSE_GOOD`.
pub const HOUSE_GOOD: HousesType = generated::HousesType_HOUSE_GOOD;
/// `KindType::KIND_BULLET`.
pub const KIND_BULLET: KindType = generated::KindType_KIND_BULLET;
/// `KindType::KIND_AIRCRAFT`.
pub const KIND_AIRCRAFT: KindType = generated::KindType_KIND_AIRCRAFT;
/// `KindType::KIND_CELL`.
pub const KIND_CELL: KindType = generated::KindType_KIND_CELL;
/// `KindType::KIND_UNIT`.
pub const KIND_UNIT: KindType = generated::KindType_KIND_UNIT;

// ---------------------------------------------------------------------------
// Process-wide state.
// ---------------------------------------------------------------------------

pub fn frame() -> i32 {
    unsafe { *generated::Frame_74_get() }
}
pub fn set_frame(frame: i32) {
    unsafe { *generated::Frame_74_get_mut() = frame }
}
pub fn game_active() -> bool {
    unsafe { *generated::GameActive_75_get() }
}
pub fn set_game_active(active: bool) {
    unsafe { *generated::GameActive_75_get_mut() = active }
}
pub fn scenario_init() -> i32 {
    unsafe { *generated::ScenarioInit_76_get() }
}
pub fn set_scenario_init(value: i32) {
    unsafe { *generated::ScenarioInit_76_get_mut() = value }
}
pub fn random_pick_calls() -> i32 {
    unsafe { *generated::RandomPickCalls_55_get() }
}

pub fn bullets() -> &'static mut BulletPoolClass {
    unsafe { generated::Bullets_111_get_mut() }
}
pub fn anims() -> &'static mut AnimPoolClass {
    unsafe { generated::Anims_110_get_mut() }
}
pub fn map() -> &'static mut MapClass {
    unsafe { generated::Map_88_get_mut() }
}
pub fn logic() -> &'static mut LogicStub {
    unsafe { generated::Logic_89_get_mut() }
}

pub fn pool_id(ptr: *const BulletClass) -> i32 {
    unsafe { BulletPoolClass::ID(&*bullets(), ptr) }
}
pub fn pool_allocate_calls() -> i32 {
    bullets().AllocateCalls
}
pub fn pool_free_calls() -> i32 {
    bullets().FreeCalls
}
pub fn pool_free_all_calls() -> i32 {
    bullets().FreeAllCalls
}
pub fn anim_allocate_calls() -> i32 {
    anims().AllocateCalls
}
pub fn anim_free_calls() -> i32 {
    anims().FreeCalls
}

/// `BulletClass::Init` — free every bullet slot, then allocate+delete a
/// default bullet (the shipped VTable scrape is not reproduced).
pub fn init() {
    unsafe { BulletClass::Init() }
}

pub fn set_rule(homing_scatter: i32, ballistic_scatter: i32, gravity: i32) {
    unsafe {
        let r = generated::Rule_77_get_mut();
        r.HomingScatter = homing_scatter;
        r.BallisticScatter = ballistic_scatter;
        r.Gravity = gravity;
    }
}

pub fn session_type() -> i32 {
    unsafe { *generated::Session_78_get() }.Type as i32
}
pub fn set_session_type(t: i32) {
    unsafe { (*generated::Session_78_get_mut()).Type = std::mem::transmute(t as u8) }
}

pub fn player_ptr() -> *mut HouseClass {
    unsafe { *generated::PlayerPtr_79_get() }
}
pub fn set_player_ptr(h: *mut HouseClass) {
    unsafe { *generated::PlayerPtr_79_get_mut() = h }
}

pub fn register_object(obj: *mut ObjectClass) {
    unsafe { generated::Stub_RegisterObject_138(obj) }
}
pub fn unregister_object(obj: *mut ObjectClass) {
    unsafe { generated::Stub_UnregisterObject_139(obj) }
}
pub fn reset_registry() {
    unsafe { generated::Stub_ResetRegistry_140() }
}

pub fn set_explosion_victim(victim: *mut std::ffi::c_void) {
    unsafe { generated::BulletStub_SetExplosionVictim_143(victim) }
}

// ---------------------------------------------------------------------------
// Fixture recorders.
// ---------------------------------------------------------------------------

pub fn make_house(is_human: bool, house_type: HousesType) -> *mut HouseClass {
    unsafe {
        let ty = Box::leak(Box::new(std::mem::zeroed::<HouseTypeClass>()));
        HouseTypeClass::construct_1(ty, house_type);
        let h = Box::leak(Box::new(HouseClass::default()));
        (*h).Class = ty;
        (*h).IsHuman = is_human as u32;
        h
    }
}

pub unsafe fn free_house(h: *mut HouseClass) {
    unsafe {
        if !h.is_null() {
            if !(*h).Class.is_null() {
                let _ = Box::from_raw((*h).Class);
            }
            let _ = Box::from_raw(h);
        }
    }
}

/// A techno type fixture (Class_Of target): image data + sentient.
/// TD `ObjectTypeClass` has no IsFootprint bit (RA-only); the
/// `is_footprint` parameter is kept for harness ABI compatibility
/// and ignored. IsSentient is bit 7 of the packed ObjectTypeFlags.
pub fn make_techno_type(
    image_data: usize,
    is_sentient: bool,
    is_footprint: bool,
) -> *mut TechnoTypeClass {
    let _ = is_footprint;
    unsafe {
        let t = Box::leak(Box::new(std::mem::zeroed::<TechnoTypeClass>()));
        TechnoTypeClass::construct_1(t, std::ptr::null());
        (*t).ImageData = image_data as *const std::ffi::c_void;
        (*t).ObjectTypeFlags = if is_sentient { 128 } else { 0 };
        t
    }
}

pub unsafe fn free_techno_type(t: *mut TechnoTypeClass) {
    unsafe {
        if !t.is_null() {
            let _ = Box::from_raw(t);
        }
    }
}

fn base_object_init(
    obj: *mut ObjectClass,
    rtti: RTTIType,
    id: i32,
    coord: COORDINATE,
    height: i32,
    strength: i16,
    active: bool,
) {
    unsafe {
        (*obj).RTTI = rtti;
        (*obj).ID = id;
        (*obj).Coord = coord;
        (*obj).Height = height;
        (*obj).Strength = strength;
        (*obj).IsActive = active as u32;
        (*obj).IsRecentlyCreated = active as u32;
    }
}

/// A plain techno fixture of the given RTTI (UNIT by default fields).
pub fn make_techno(
    rtti: RTTIType,
    id: i32,
    house: *mut HouseClass,
    ty: *mut TechnoTypeClass,
    coord: COORDINATE,
    height: i32,
    strength: i16,
) -> *mut TechnoClass {
    unsafe {
        let o = Box::leak(Box::new(TechnoClass::default()));
        TechnoClass::construct_2(o, rtti, id);
        (*o).House = house;
        (*o).Type = ty;
        base_object_init(
            o as *mut TechnoClass as *mut ObjectClass,
            rtti,
            id,
            coord,
            height,
            strength,
            true,
        );
        o
    }
}

pub unsafe fn free_techno(o: *mut TechnoClass) {
    unsafe {
        if !o.is_null() {
            let _ = Box::from_raw(o);
        }
    }
}

/// An aircraft fixture with a fixture layer answer.
pub fn make_aircraft(
    id: i32,
    house: *mut HouseClass,
    ty: *mut TechnoTypeClass,
    coord: COORDINATE,
    height: i32,
    strength: i16,
    layer: LayerType,
) -> *mut AircraftClass {
    unsafe {
        let o = Box::leak(Box::new(std::mem::zeroed::<AircraftClass>()));
        AircraftClass::construct_1(o, std::ptr::null());
        (*o).House = house;
        (*o).Type = ty;
        (*o).LayerResult = layer;
        base_object_init(
            o as *mut AircraftClass as *mut ObjectClass,
            generated::RTTIType_RTTI_AIRCRAFT,
            id,
            coord,
            height,
            strength,
            true,
        );
        o
    }
}

pub unsafe fn free_aircraft(o: *mut AircraftClass) {
    unsafe {
        if !o.is_null() {
            let _ = Box::from_raw(o);
        }
    }
}

// ---------------------------------------------------------------------------
// Bullet-type / overlay-type slot fixtures. Field indices are shared with
// the C++ harness (see bullet_td_diff.cpp).
// ---------------------------------------------------------------------------

pub fn bullet_type_slot(id: i32) -> *mut BulletTypeClass {
    unsafe { generated::BulletStub_TypeSlot_134(id) }
}
pub fn overlay_type_slot(overlay: i32) -> *mut OverlayTypeClass {
    unsafe { generated::BulletStub_OverlaySlot_137(overlay) }
}

/// BulletTypeClass field setter by index (see harness header for the map).
pub fn bullet_type_set_field(slot: *mut BulletTypeClass, field: i32, value: i64) {
    unsafe {
        if slot.is_null() {
            return;
        }
        let v = value as u32;
        match field {
            0 => (*slot).Type = value as BulletType,
            1 => (*slot).ROT = value as u8,
            2 => (*slot).Arming = value as i32,
            3 => (*slot).Range = value as i32,
            4 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !1_u32) | ((v & 1) << 0),
            5 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !2_u32) | ((v & 1) << 1),
            6 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !4_u32) | ((v & 1) << 2),
            7 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !8_u32) | ((v & 1) << 3),
            8 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !16_u32) | ((v & 1) << 4),
            9 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !32_u32) | ((v & 1) << 5),
            10 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !64_u32) | ((v & 1) << 6),
            11 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !128_u32) | ((v & 1) << 7),
            12 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !256_u32) | ((v & 1) << 8),
            13 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !512_u32) | ((v & 1) << 9),
            14 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !1024_u32) | ((v & 1) << 10),
            15 => (*slot).BulletTypeFlags = ((*slot).BulletTypeFlags & !2048_u32) | ((v & 1) << 11),
            16 => (*slot).MaxSpeed = value as MPHType,
            17 => (*slot).Warhead = value as WarheadType,
            18 => (*slot).Explosion = value as AnimType,
            25 => (*slot).ObjectTypeFlags = ((*slot).ObjectTypeFlags & !128_u32) | ((v & 1) << 7),
            27 => (*slot).MaxStrength = value as u16,
            _ => {}
        }
    }
}

pub fn bullet_type_get_field(slot: *const BulletTypeClass, field: i32) -> i64 {
    unsafe {
        if slot.is_null() {
            return -777;
        }
        match field {
            0 => (*slot).Type as i64,
            1 => (*slot).ROT as i64,
            2 => (*slot).Arming as i64,
            3 => (*slot).Range as i64,
            4 => (((*slot).BulletTypeFlags >> 0) & 1) as i64,
            5 => (((*slot).BulletTypeFlags >> 1) & 1) as i64,
            6 => (((*slot).BulletTypeFlags >> 2) & 1) as i64,
            7 => (((*slot).BulletTypeFlags >> 3) & 1) as i64,
            8 => (((*slot).BulletTypeFlags >> 4) & 1) as i64,
            9 => (((*slot).BulletTypeFlags >> 5) & 1) as i64,
            10 => (((*slot).BulletTypeFlags >> 6) & 1) as i64,
            11 => (((*slot).BulletTypeFlags >> 7) & 1) as i64,
            12 => (((*slot).BulletTypeFlags >> 8) & 1) as i64,
            13 => (((*slot).BulletTypeFlags >> 9) & 1) as i64,
            14 => (((*slot).BulletTypeFlags >> 10) & 1) as i64,
            15 => (((*slot).BulletTypeFlags >> 11) & 1) as i64,
            16 => (*slot).MaxSpeed as i64,
            17 => (*slot).Warhead as i64,
            18 => (*slot).Explosion as i64,
            25 => (((*slot).ObjectTypeFlags >> 7) & 1) as i64,
            27 => (*slot).MaxStrength as i64,
            _ => -777,
        }
    }
}

pub fn bullet_type_set_image(slot: *mut BulletTypeClass, image: usize) {
    unsafe {
        if !slot.is_null() {
            (*slot).ImageData = image as *const std::ffi::c_void;
        }
    }
}

pub fn overlay_type_set(slot: *mut OverlayTypeClass, is_high: bool, overlay_type: i32) {
    unsafe {
        if !slot.is_null() {
            (*slot).IsHigh = is_high as u32;
            (*slot).Type = overlay_type as OverlayType;
        }
    }
}

/// Map cell fixture setter (both Land and OverrideLand, shipped spellings).
pub fn cell_set(
    cell: i32,
    overlay: i32,
    land: i32,
    override_land: i32,
    visible: bool,
    bridge: bool,
    building: bool,
    techno: *mut TechnoClass,
) {
    unsafe {
        let c = &mut generated::StubMapCells_83_get_mut()[(cell as usize) & 0x3FFF];
        c.Overlay = std::mem::transmute(overlay as i8);
        c.Land = std::mem::transmute(land as u8);
        c.OverrideLand = std::mem::transmute(override_land as u8);
        c.IsVisible = visible;
        c.BridgeHere = bridge;
        c.BuildingHere = building;
        c.TechnoFixture = techno;
    }
}

pub fn cell_get(cell: i32, field: i32) -> i64 {
    unsafe {
        let c = &generated::StubMapCells_83_get()[(cell as usize) & 0x3FFF];
        match field {
            0 => c.Overlay as i64,
            1 => c.Land as i64,
            2 => c.OverrideLand as i64,
            3 => c.IsVisible as i64,
            4 => c.BridgeHere as i64,
            5 => c.BuildingHere as i64,
            6 => c.ThreatAdjustCalls as i64,
            7 => c.LastThreat as i64,
            8 => c.LastThreatHouse as i64,
            _ => -777,
        }
    }
}

pub fn cell_techno_is(cell: i32, techno: *mut TechnoClass) -> i32 {
    unsafe {
        let c = &generated::StubMapCells_83_get()[(cell as usize) & 0x3FFF];
        (c.TechnoFixture == techno) as i32
    }
}

// ---------------------------------------------------------------------------
// The typed bullet. Allocation goes through the shipped pool operator new.
// ---------------------------------------------------------------------------

pub struct Bullet {
    ptr: *mut BulletClass,
}

impl Bullet {
    pub fn new(id: BulletType) -> Bullet {
        unsafe {
            let p =
                BulletClass::operator_new(std::mem::size_of::<BulletClass>()) as *mut BulletClass;
            if !p.is_null() {
                BulletClass::construct_1(p, id);
            }
            Bullet { ptr: p }
        }
    }

    pub fn new_default() -> Bullet {
        unsafe {
            let p =
                BulletClass::operator_new(std::mem::size_of::<BulletClass>()) as *mut BulletClass;
            if !p.is_null() {
                BulletClass::construct_default(p);
            }
            Bullet { ptr: p }
        }
    }

    pub fn as_ptr(&self) -> *mut BulletClass {
        self.ptr
    }
    pub fn is_null(&self) -> bool {
        self.ptr.is_null()
    }

    /// Guarded free mirroring the harness: destroy+free only while active
    /// (AI self-delete already freed the slot).
    pub fn free_if_active(&mut self) {
        unsafe {
            if !self.ptr.is_null() && (*self.ptr).IsActive != 0 {
                BulletClass::destroy(self.ptr);
                BulletClass::operator_delete(self.ptr as *mut std::ffi::c_void);
            }
            self.ptr = std::ptr::null_mut();
        }
    }

    pub fn ai(&mut self) {
        unsafe { BulletClass::AI(&mut *self.ptr) }
    }
    pub fn mark(&mut self, mark: MarkType) -> bool {
        unsafe { BulletClass::Mark(&mut *self.ptr, mark) }
    }
    pub fn occupy_list(&self) -> *const i16 {
        unsafe { BulletClass::Occupy_List(&*self.ptr) }
    }
    pub fn draw_it(&mut self, x: i32, y: i32, window: WindowNumberType) {
        unsafe { BulletClass::Draw_It(&mut *self.ptr, x, y, window) }
    }
    pub fn unlimbo(&mut self, coord: COORDINATE, dir: DirType) -> bool {
        unsafe { BulletClass::Unlimbo(&mut *self.ptr, coord, dir) }
    }
    pub fn detach(&mut self, target: TARGET, all: bool) {
        unsafe { BulletClass::Detach(&mut *self.ptr, target, all) }
    }
    pub fn as_target(&self) -> TARGET {
        unsafe { BulletClass::As_Target(&*self.ptr) }
    }
    pub fn in_which_layer(&self) -> LayerType {
        unsafe { BulletClass::In_Which_Layer(&*self.ptr) }
    }
    pub fn what_am_i(&self) -> RTTIType {
        unsafe { BulletClass::What_Am_I(&*self.ptr) }
    }
    pub fn assign_target(&mut self, target: TARGET) {
        unsafe { BulletClass::Assign_Target(&mut *self.ptr, target) }
    }
    pub fn overlap_list(&self) -> *const i16 {
        unsafe { BulletClass::Overlap_List(&*self.ptr) }
    }

    pub fn coord(&self) -> COORDINATE {
        unsafe { (*self.ptr).Coord }
    }
    pub fn set_coord(&mut self, coord: COORDINATE) {
        unsafe { (*self.ptr).Coord = coord }
    }
    pub fn height(&self) -> i32 {
        unsafe { (*self.ptr).Height }
    }
    pub fn set_height(&mut self, height: i32) {
        unsafe { (*self.ptr).Height = height }
    }
    pub fn strength(&self) -> i32 {
        unsafe { (*self.ptr).Strength as i32 }
    }
    pub fn set_strength(&mut self, strength: i32) {
        unsafe { (*self.ptr).Strength = strength as i16 }
    }
    pub fn is_active(&self) -> bool {
        unsafe { (*self.ptr).IsActive != 0 }
    }
    pub fn set_active(&mut self, active: bool) {
        unsafe { (*self.ptr).IsActive = active as u32 }
    }
    pub fn rtti(&self) -> RTTIType {
        unsafe { (*self.ptr).RTTI }
    }
    pub fn id(&self) -> i32 {
        unsafe { (*self.ptr).ID }
    }
    pub fn tarcom(&self) -> TARGET {
        unsafe { (*self.ptr).TarCom }
    }
    pub fn altitude(&self) -> i32 {
        unsafe { (*self.ptr).Altitude }
    }
    pub fn set_altitude(&mut self, v: i32) {
        unsafe { (*self.ptr).Altitude = v }
    }
    pub fn riser(&self) -> i32 {
        unsafe { (*self.ptr).Riser as i32 }
    }
    pub fn set_riser(&mut self, v: i32) {
        unsafe { (*self.ptr).Riser = v as i8 }
    }
    pub fn fall_riser(&self) -> i32 {
        unsafe { (*self.ptr).FallRiser }
    }
    pub fn set_fall_riser(&mut self, v: i32) {
        unsafe { (*self.ptr).FallRiser = v }
    }
    pub fn payback(&self) -> *mut TechnoClass {
        unsafe { (*self.ptr).Payback }
    }
    pub fn payback_is(&self, techno: *mut TechnoClass) -> bool {
        unsafe { (*self.ptr).Payback == techno }
    }
    pub fn primary_facing_current(&self) -> DirType {
        unsafe { FacingClass::Current(&raw const (*self.ptr).PrimaryFacing) }
    }
    pub fn primary_facing_desired(&self) -> DirType {
        unsafe { FacingClass::Desired(&raw const (*self.ptr).PrimaryFacing) }
    }
    pub fn set_primary_facing(&mut self, dir: DirType) {
        unsafe { FacingClass::construct_1(&raw mut (*self.ptr).PrimaryFacing, dir) }
    }
    pub fn is_inaccurate(&self) -> bool {
        unsafe { (((*self.ptr).BulletFlags >> 0) & 1) != 0 }
    }
    pub fn is_to_animate(&self) -> bool {
        unsafe { (((*self.ptr).BulletFlags >> 1) & 1) != 0 }
    }
    pub fn is_locked(&self) -> bool {
        unsafe { (((*self.ptr).BulletLockedFlags >> 0) & 1) != 0 }
    }
    pub fn set_is_inaccurate(&mut self, v: bool) {
        unsafe {
            (*self.ptr).BulletFlags = ((*self.ptr).BulletFlags & !1_u32) | (((v as u32) & 1) << 0)
        }
    }
    pub fn set_is_to_animate(&mut self, v: bool) {
        unsafe {
            (*self.ptr).BulletFlags = ((*self.ptr).BulletFlags & !2_u32) | (((v as u32) & 1) << 1)
        }
    }
    pub fn is_down(&self) -> bool {
        unsafe { (*self.ptr).IsDown != 0 }
    }
    pub fn set_is_down(&mut self, v: bool) {
        unsafe { (*self.ptr).IsDown = v as u32 }
    }
    pub fn is_in_limbo(&self) -> bool {
        unsafe { (*self.ptr).IsInLimbo != 0 }
    }
    pub fn set_is_in_limbo(&mut self, v: bool) {
        unsafe { (*self.ptr).IsInLimbo = v as u32 }
    }
    pub fn is_falling(&self) -> bool {
        unsafe { (*self.ptr).IsFalling != 0 }
    }
    pub fn set_is_falling(&mut self, v: bool) {
        unsafe { (*self.ptr).IsFalling = v as u32 }
    }
    pub fn fuse_timer(&self) -> i32 {
        unsafe { (*self.ptr).Fuse.Timer as i32 }
    }
    pub fn fuse_arming(&self) -> i32 {
        unsafe { (*self.ptr).Fuse.Arming as i32 }
    }
    pub fn fuse_headto(&self) -> COORDINATE {
        unsafe { (*self.ptr).Fuse.HeadTo }
    }
    pub fn fuse_proximity(&self) -> i32 {
        unsafe { (*self.ptr).Fuse.Proximity as i32 }
    }
    pub fn fly_speed_add(&self) -> i32 {
        unsafe { (*self.ptr).Fly.SpeedAdd as i32 }
    }
    pub fn fly_speed_accum(&self) -> i32 {
        unsafe { (*self.ptr).Fly.SpeedAccum as i32 }
    }
    pub fn bullet_type(&self) -> BulletType {
        unsafe { BulletClass::to_BulletType(self.ptr.cast_const()) }
    }
    pub fn image_data(&self) -> usize {
        unsafe {
            ObjectTypeClass::Get_Image_Data(
                &raw const (*((*self.ptr).Class as *const ObjectTypeClass)),
            ) as usize
        }
    }
    pub fn set_image_data(&mut self, image: usize) {
        unsafe {
            (*self.ptr).StubTypeObj.ImageData = image as *const std::ffi::c_void;
        }
    }
}

impl Drop for Bullet {
    fn drop(&mut self) {
        self.free_if_active();
    }
}

impl Default for Bullet {
    fn default() -> Self {
        Bullet::new_default()
    }
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_make(id: i32) -> *mut BulletClass {
    unsafe {
        let b = Bullet::new(std::mem::transmute(id as i8));
        let p = b.as_ptr();
        std::mem::forget(b);
        p
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_make_default() -> *mut BulletClass {
    let b = Bullet::new_default();
    let p = b.as_ptr();
    std::mem::forget(b);
    p
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_free(f: *mut BulletClass) {
    unsafe {
        if !f.is_null() && (*f).IsActive != 0 {
            BulletClass::destroy(f);
            BulletClass::operator_delete(f as *mut std::ffi::c_void);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_init() {
    init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_ai(f: *mut BulletClass) {
    unsafe { BulletClass::AI(&mut *f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_mark(f: *mut BulletClass, mark: i32) -> i32 {
    unsafe { BulletClass::Mark(&mut *f, std::mem::transmute(mark as u8)) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_occupy_list(f: *const BulletClass) -> *const i16 {
    unsafe { BulletClass::Occupy_List(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_draw_it(f: *mut BulletClass, x: i32, y: i32, window: i32) {
    unsafe { BulletClass::Draw_It(&mut *f, x, y, std::mem::transmute(window as u8)) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_unlimbo(f: *mut BulletClass, coord: u32, dir: i32) -> i32 {
    unsafe { BulletClass::Unlimbo(&mut *f, coord, dir as u8) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_detach(f: *mut BulletClass, target: i32, all: i32) {
    unsafe { BulletClass::Detach(&mut *f, target, all != 0) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_as_target(f: *const BulletClass) -> i32 {
    unsafe { BulletClass::As_Target(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_in_which_layer(f: *const BulletClass) -> i32 {
    unsafe { BulletClass::In_Which_Layer(&*f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_what_am_i(f: *const BulletClass) -> i32 {
    unsafe { BulletClass::What_Am_I(&*f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_assign_target(f: *mut BulletClass, target: i32) {
    unsafe { BulletClass::Assign_Target(&mut *f, target) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_overlap_list(f: *const BulletClass) -> *const i16 {
    unsafe { BulletClass::Overlap_List(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_coord(f: *const BulletClass) -> u32 {
    unsafe { (*f).Coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_coord(f: *mut BulletClass, v: u32) {
    unsafe { (*f).Coord = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_height(f: *const BulletClass) -> i32 {
    unsafe { (*f).Height }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_height(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Height = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_strength(f: *const BulletClass) -> i32 {
    unsafe { (*f).Strength as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_strength(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Strength = v as i16 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_is_active(f: *const BulletClass) -> i32 {
    unsafe { ((*f).IsActive != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_active(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsActive = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_rtti(f: *const BulletClass) -> i32 {
    unsafe { (*f).RTTI as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_id(f: *const BulletClass) -> i32 {
    unsafe { (*f).ID }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_tarcom(f: *const BulletClass) -> i32 {
    unsafe { (*f).TarCom }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_altitude(f: *const BulletClass) -> i32 {
    unsafe { (*f).Altitude }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_altitude(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Altitude = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_payback_is(
    f: *const BulletClass,
    techno: *mut TechnoClass,
) -> i32 {
    unsafe { (((*f).Payback) == techno) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_payback(f: *mut BulletClass, techno: *mut TechnoClass) {
    unsafe { (*f).Payback = techno }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_primary_facing_current(f: *const BulletClass) -> i32 {
    unsafe { FacingClass::Current(&raw const (*f).PrimaryFacing) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_primary_facing_desired(f: *const BulletClass) -> i32 {
    unsafe { FacingClass::Desired(&raw const (*f).PrimaryFacing) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_primary_facing(f: *mut BulletClass, dir: i32) {
    unsafe { FacingClass::construct_1(&raw mut (*f).PrimaryFacing, dir as u8) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_is_inaccurate(f: *const BulletClass) -> i32 {
    unsafe { ((((*f).BulletFlags >> 0) & 1) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_is_inaccurate(f: *mut BulletClass, v: i32) {
    unsafe { (*f).BulletFlags = ((*f).BulletFlags & !1_u32) | (((v != 0) as u32) << 0) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_is_to_animate(f: *const BulletClass) -> i32 {
    unsafe { ((((*f).BulletFlags >> 1) & 1) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_is_to_animate(f: *mut BulletClass, v: i32) {
    unsafe { (*f).BulletFlags = ((*f).BulletFlags & !2_u32) | (((v != 0) as u32) << 1) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_is_locked(f: *const BulletClass) -> i32 {
    unsafe { ((((*f).BulletLockedFlags >> 0) & 1) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_is_down(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsDown) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_is_down(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsDown = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_is_in_limbo(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsInLimbo) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_is_in_limbo(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsInLimbo = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_is_falling(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsFalling) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_is_falling(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsFalling = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_riser(f: *const BulletClass) -> i32 {
    unsafe { (*f).Riser as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_riser(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Riser = v as i8 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_fall_riser(f: *const BulletClass) -> i32 {
    unsafe { (*f).FallRiser }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_fall_riser(f: *mut BulletClass, v: i32) {
    unsafe { (*f).FallRiser = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_fuse_timer(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fuse.Timer as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_fuse_arming(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fuse.Arming as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_fuse_headto(f: *const BulletClass) -> u32 {
    unsafe { (*f).Fuse.HeadTo }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_fuse_proximity(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fuse.Proximity as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_fly_speed(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fly.SpeedAdd as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_fly_accum(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fly.SpeedAccum as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_bullet_type(f: *const BulletClass) -> i32 {
    unsafe { BulletClass::to_BulletType(f) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_class_is_valid(f: *const BulletClass) -> i32 {
    unsafe { ((*f).Class != std::ptr::null()) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_image_data(f: *const BulletClass) -> usize {
    unsafe {
        ObjectTypeClass::Get_Image_Data(&raw const (*((*f).Class as *const ObjectTypeClass)))
            as usize
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_image_data(f: *mut BulletClass, image: usize) {
    unsafe { (*f).StubTypeObj.ImageData = image as *const std::ffi::c_void }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_frame() -> i32 {
    frame()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_frame(v: i32) {
    set_frame(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_game_active() -> i32 {
    game_active() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_game_active(v: i32) {
    set_game_active(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_scenario_init() -> i32 {
    scenario_init()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_scenario_init(v: i32) {
    set_scenario_init(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_free_all() -> i32 {
    unsafe { AnimPoolClass::Free_All(&mut *anims()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_pool_allocate_calls() -> i32 {
    pool_allocate_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_pool_free_calls() -> i32 {
    pool_free_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_pool_free_all_calls() -> i32 {
    pool_free_all_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_pool_id(f: *const BulletClass) -> i32 {
    pool_id(f)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_allocate_calls() -> i32 {
    anim_allocate_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_free_calls() -> i32 {
    anim_free_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_random_pick_calls() -> i32 {
    random_pick_calls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_house_make(
    is_human: i32,
    house_type: i32,
) -> *mut HouseClass {
    make_house(is_human != 0, std::mem::transmute(house_type as i8))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_house_free(h: *mut HouseClass) {
    unsafe { free_house(h) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_house_is_human(h: *const HouseClass) -> i32 {
    unsafe { (((*h).IsHuman) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_house_type(h: *const HouseClass) -> i32 {
    unsafe { (*(*h).Class).House as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_house_set_type(h: *mut HouseClass, house_type: i32) {
    unsafe { (*(*h).Class).House = std::mem::transmute(house_type as i8) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_house_set_human(h: *mut HouseClass, v: i32) {
    unsafe { (*h).IsHuman = (v != 0) as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_type_make(
    image: usize,
    sentient: i32,
    footprint: i32,
) -> *mut TechnoTypeClass {
    make_techno_type(image, sentient != 0, footprint != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_type_free(t: *mut TechnoTypeClass) {
    unsafe { free_techno_type(t) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_make(
    rtti: i32,
    id: i32,
    house: *mut HouseClass,
    ty: *mut TechnoTypeClass,
    coord: u32,
    height: i32,
    strength: i32,
) -> *mut TechnoClass {
    make_techno(
        std::mem::transmute(rtti as u8),
        id,
        house,
        ty,
        coord,
        height,
        strength as i16,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_free(o: *mut TechnoClass) {
    unsafe { free_techno(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_set_damage_result(o: *mut TechnoClass, result: i32) {
    unsafe { (*(o as *mut ObjectClass)).DamageResult = std::mem::transmute(result as u8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_take_damage_calls(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).TakeDamageCalls }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_last_damage(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).LastDamage }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_strength(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).Strength as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_set_in_range_result(o: *mut TechnoClass, v: i32) {
    unsafe { (*o).InRangeResult = v != 0 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_set_weapon_range(
    o: *mut TechnoClass,
    which: i32,
    v: i32,
) {
    unsafe {
        if which != 0 {
            (*o).WeaponRange1 = v;
        } else {
            (*o).WeaponRange0 = v;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_get(o: *const TechnoClass, field: i32) -> i64 {
    unsafe {
        match field {
            0 => (*o).InRangeCalls as i64,
            1 => (*o).WeaponRangeCalls as i64,
            2 => (*o).InRangeResult as i64,
            3 => (*o).WeaponRange0 as i64,
            4 => (*o).WeaponRange1 as i64,
            _ => -777,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_aircraft_make(
    id: i32,
    house: *mut HouseClass,
    ty: *mut TechnoTypeClass,
    coord: u32,
    height: i32,
    strength: i32,
    layer: i32,
) -> *mut AircraftClass {
    make_aircraft(
        id,
        house,
        ty,
        coord,
        height,
        strength as i16,
        std::mem::transmute(layer as i8),
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_aircraft_free(o: *mut AircraftClass) {
    unsafe { free_aircraft(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_type_slot(id: i32) -> *mut BulletTypeClass {
    bullet_type_slot(id)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_type_set_field(
    slot: *mut BulletTypeClass,
    field: i32,
    value: i64,
) {
    bullet_type_set_field(slot, field, value)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_type_get_field(
    slot: *const BulletTypeClass,
    field: i32,
) -> i64 {
    bullet_type_get_field(slot, field)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_type_set_image(slot: *mut BulletTypeClass, image: usize) {
    bullet_type_set_image(slot, image)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_overlay_slot(overlay: i32) -> *mut OverlayTypeClass {
    overlay_type_slot(overlay)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_overlay_set(
    slot: *mut OverlayTypeClass,
    is_high: i32,
    overlay_type: i32,
) {
    overlay_type_set(slot, is_high != 0, overlay_type)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_cell_set(
    cell: i32,
    overlay: i32,
    land: i32,
    override_land: i32,
    visible: i32,
    bridge: i32,
    building: i32,
    techno: *mut TechnoClass,
) {
    cell_set(
        cell,
        overlay,
        land,
        override_land,
        visible != 0,
        bridge != 0,
        building != 0,
        techno,
    )
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_cell_get(cell: i32, field: i32) -> i64 {
    cell_get(cell, field)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_cell_techno_is(cell: i32, techno: *mut TechnoClass) -> i32 {
    cell_techno_is(cell, techno)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_cell_clear(cell: i32) {
    unsafe {
        let c = &mut generated::StubMapCells_83_get_mut()[(cell as usize) & 0x3FFF];
        *c = CellClass::default();
        c.Overlay = std::mem::transmute(-1i8);
        c.OverrideLand = std::mem::transmute(7u8);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_nearby_result(cell: i32) {
    unsafe { (*generated::Map_88_get_mut()).NearbyResult = cell as i16 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_radar_active(v: i32) {
    unsafe { (*generated::Map_88_get_mut()).RadarActive = v != 0 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_coord_to_pixel(result: i32, x: i32, y: i32) {
    unsafe {
        let m = generated::Map_88_get_mut();
        (*m).CoordToPixelResult = result != 0;
        (*m).PixelX = x;
        (*m).PixelY = y;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_closest_result(coord: u32) {
    unsafe { (*generated::Map_88_get_mut()).ClosestResult = coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_map_get(field: i32) -> i64 {
    unsafe {
        let m = generated::Map_88_get();
        match field {
            0 => m.NearbyCalls as i64,
            1 => m.LastNearbyCell as i64,
            2 => m.RefreshCalls as i64,
            3 => m.LastRefreshCell as i64,
            4 => m.RemoveCalls as i64,
            5 => m.SubmitCalls as i64,
            6 => m.RadarActivateCalls as i64,
            7 => m.FlagToRedrawCalls as i64,
            8 => m.MapCellCalls as i64,
            9 => m.LastMapCell as i64,
            10 => m.SightCalls as i64,
            11 => m.ClosestCalls as i64,
            12 => m.PlaceDownCalls as i64,
            13 => m.PickUpCalls as i64,
            14 => m.OverlapUpCalls as i64,
            15 => m.OverlapDownCalls as i64,
            16 => m.CoordToPixelCalls as i64,
            17 => m.RadarActive as i64,
            18 => m.LastRemoveLayer as i64,
            19 => m.LastSubmitLayer as i64,
            20 => m.LastFlagComplete as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_map_remove_obj_is(expected: *const ObjectClass) -> i32 {
    (map().LastRemoveObj == expected) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_map_submit_obj_is(expected: *const ObjectClass) -> i32 {
    (map().LastSubmitObj == expected) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_rule(homing: i32, ballistic: i32, gravity: i32) {
    set_rule(homing, ballistic, gravity)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_session_type(t: i32) {
    set_session_type(t)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_session_type() -> i32 {
    session_type()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_player_ptr(h: *mut HouseClass) {
    set_player_ptr(h)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_register(obj: *mut ObjectClass) {
    register_object(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_unregister(obj: *mut ObjectClass) {
    unregister_object(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_reset_registry() {
    reset_registry()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_explosion_victim(v: *mut std::ffi::c_void) {
    set_explosion_victim(v)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_logic_clear() {
    unsafe {
        let l = generated::Logic_89_get_mut();
        (*l).CountVal = 0;
        for i in 0..64 {
            (*l).Items[i] = std::ptr::null_mut();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_logic_add(obj: *mut ObjectClass) {
    unsafe {
        let l = generated::Logic_89_get_mut();
        LogicStub::Submit(l, obj);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_logic_count() -> i32 {
    logic().CountVal
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_logic_submit_calls() -> i32 {
    logic().SubmitCalls
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_logic_delete_calls() -> i32 {
    logic().DeleteCalls
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_draw_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::DrawShapeCalls_94_get() as i64,
            1 => *generated::DrawShapeLastX_95_get() as i64,
            2 => *generated::DrawShapeLastY_96_get() as i64,
            3 => *generated::DrawShapeLastNum_97_get() as i64,
            4 => *generated::DrawShapeLastWindow_98_get() as i64,
            5 => *generated::DrawShapeLastFlags_99_get() as i64,
            6 => *generated::DrawShapeLastShape_100_get() as i64,
            _ => -777,
        }
    }
}

fn ptr_kind(p: *const std::ffi::c_void) -> i64 {
    unsafe {
        if p.is_null() {
            0
        } else if p as usize == generated::UnitShadow_85_get().as_ptr() as usize {
            1
        } else if p as usize == generated::FadingShade_84_get().as_ptr() as usize {
            2
        } else {
            3
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_draw_fading_kind() -> i64 {
    unsafe { ptr_kind(*generated::DrawShapeLastFading_101_get()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_draw_ghost_kind() -> i64 {
    unsafe { ptr_kind(*generated::DrawShapeLastGhost_102_get()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_draw_obj_is(expected: *const ObjectClass) -> i32 {
    unsafe { ((*generated::DrawShapeLastObj_103_get()) == expected) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_explosion_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::ExplosionCalls_104_get() as i64,
            1 => *generated::ExplosionLastCoord_105_get() as i64,
            2 => *generated::ExplosionLastStrength_106_get() as i64,
            3 => *generated::ExplosionLastWarhead_107_get() as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_explosion_source_is(expected: *mut TechnoClass) -> i32 {
    unsafe { ((*generated::ExplosionLastSource_108_get()) == expected) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_glyphx_calls() -> i32 {
    unsafe { *generated::GlyphXPrintCalls_109_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_shorten_calls() -> i32 {
    unsafe { *generated::ShortenCalls_120_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_count() -> i32 {
    unsafe { AnimPoolClass::Count(&*anims()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_pool_count() -> i32 {
    unsafe { BulletPoolClass::Count(&*bullets()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_pool_ptr(index: i32) -> *mut BulletClass {
    unsafe { BulletPoolClass::Ptr(&*bullets(), index) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_ptr(index: i32) -> *mut AnimClass {
    unsafe { AnimPoolClass::Ptr(&*anims(), index) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_get(index: i32, field: i32) -> i64 {
    unsafe {
        let a = AnimPoolClass::Ptr(&*anims(), index);
        if a.is_null() {
            return -777;
        }
        match field {
            0 => (*a).Type as i64,
            1 => (*a).Coord as i64,
            2 => (*a).OwnerHouse as i64,
            3 => (*a).SortTarget as i64,
            4 => (*a).DeletedCount as i64,
            5 => (*a).SortAboveCalls as i64,
            6 => (*a).AttachCalls as i64,
            7 => (*a).SetOwnerCalls as i64,
            8 => (*a).LastSetOwner as i64,
            9 => (*a).Loops as i64,
            10 => (*a).IsActive as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_attached_is(
    index: i32,
    expected: *mut ObjectClass,
) -> i32 {
    unsafe {
        let a = AnimPoolClass::Ptr(&*anims(), index);
        if a.is_null() {
            return 0;
        }
        (((*a).AttachedObject) == expected) as i32
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_last_sort_target(index: i32) -> i64 {
    unsafe {
        let a = AnimPoolClass::Ptr(&*anims(), index);
        if a.is_null() {
            return -777;
        }
        (*a).LastSortTarget as i64
    }
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(FLIGHT_LEVEL, 256);
    assert_eq!(RTTI_BULLET, 13);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_obj_get(f: *const BulletClass, field: i32) -> i64 {
    unsafe {
        let o = f as *const ObjectClass;
        match field {
            0 => (*o).MarkCalls as i64,
            1 => (*o).LimboCalls as i64,
            2 => (*o).UnlimboCalls as i64,
            3 => (*o).DetachAllCalls as i64,
            4 => (*o).UnselectAllCalls as i64,
            5 => (*o).HiddenCalls as i64,
            6 => (*o).PerCellCalls as i64,
            7 => (*o).LastPerCell as i64,
            8 => (*o).FireOutCalls as i64,
            9 => (*o).SelectCalls as i64,
            10 => (*o).TakeDamageCalls as i64,
            11 => (*o).MarkForRedrawCalls as i64,
            12 => (*o).IsToDisplay as i64,
            13 => (*o).IsSelected as i64,
            14 => (*o).IsAnimAttached as i64,
            15 => (*o).EnterCellResult as i64,
            _ => -777,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_enter_cell_result(f: *mut BulletClass, v: i32) {
    unsafe { (*(f as *mut ObjectClass)).EnterCellResult = std::mem::transmute(v as u8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_fly_speed(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Fly.SpeedAdd = std::mem::transmute(v as u8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_fly_accum(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Fly.SpeedAccum = v as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_set_body_shape(index: i32, v: i32) {
    unsafe { generated::BodyShape_92_get_mut()[index as usize] = v as i16 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_anim_make(anim_type: i32, coord: u32) -> *mut AnimClass {
    unsafe {
        let p = AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass;
        if !p.is_null() {
            AnimClass::construct_2(p, std::mem::transmute(anim_type as i8), coord, 0, 1);
        }
        p
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_build_target(kind: i32, value: i32) -> i32 {
    unsafe { generated::Build_Target_5(std::mem::transmute(kind as u8), value) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_as_target_cell(cell: i32) -> i32 {
    unsafe { generated::As_Target_82(cell as i16) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_as_coord(target: i32) -> u32 {
    unsafe { generated::As_Coord_81(target) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_set_coord(o: *mut TechnoClass, coord: u32) {
    unsafe { (*(o as *mut ObjectClass)).Coord = coord }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_set_height(o: *mut TechnoClass, height: i32) {
    unsafe { (*(o as *mut ObjectClass)).Height = height }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_techno_set_strength(o: *mut TechnoClass, strength: i32) {
    unsafe { (*(o as *mut ObjectClass)).Strength = strength as i16 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_td_map_set_last_layers(layer: i32) {
    unsafe {
        let m = generated::Map_88_get_mut();
        (*m).LastRemoveLayer = std::mem::transmute(layer as i8);
        (*m).LastSubmitLayer = std::mem::transmute(layer as i8);
    }
}
