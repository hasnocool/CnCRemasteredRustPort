//! `BulletClass` — `REDALERT/BULLET.CPP`, translated.
//!
//! The projectile in flight: pool-backed allocation, occupy/mark lists,
//! AI flight (homing facing on odd frames, FlyClass Physics motion, fuse
//! checkup, forced-explosion tests, GPS-satellite radar reveal, the
//! dog-payback unlimbo in the destructor), Draw_It shape/shadow drawing,
//! Unlimbo launch setup (scatter, fuse arming, arcing/dropping), and
//! Bullet_Explodes damage + impact animation.
//!
//! The closure is carried by `cpp/extracted/bullet/bulletstub.h`: shipped
//! COORD/FLY/FUSE/FACING/TARGET/OBJECT bodies over recorder fixtures, the
//! Map/Display/Radar recorder hierarchy, the AnimClass pool recorder (the
//! real AnimClass is the `anim` module), and the 32-slot Bullets pool. The
//! unit itself is translated unchanged; the rewrites are the recorder seam
//! and the restorations in `tools/patch_bullet_output.py` (base prefixes
//! with nested Fly/Fuse subobjects, the ctor chain, destroy/delete-this,
//! derived-to-base casts).
//!
//! Recorder seams (observable behaviour dropped, both sides alike):
//! Explosion_Damage is recorded and deactivates only the fixture victim
//! the harness installs; ObjectClass Render/Limbo/Unlimbo are narrowed to
//! the shipped state transitions; virtual dispatch is de-virtualised to
//! the fixture classes' own methods.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    AbstractClass, AircraftClass, AnimClass, AnimPoolClass, AnimType, AnimTypeClass, BuildingClass,
    BuildingTypeClass, BulletClass, BulletPoolClass, BulletType, BulletTypeClass, BulletTypeHeap,
    CellClass, DisplayClass, FacingClass, FacingType, FlyClass, FuseClass, HouseClass,
    HouseTypeClass, HousesType, InfantryClass, InfantryTypeClass, LandType, LayerType, LogicStub,
    MPHType, MapClass, MarkType, MoveType, ObjectClass, ObjectTypeClass, OverlayType,
    OverlayTypeClass, RTTIType, RadarClass, ResultType, RulesStub, SessionStub, SpeedType,
    TechnoClass, TechnoTypeClass, UnitClass, VesselClass, WarheadType, WindowNumberType,
};

/// Shipped `TARGET`/`COORDINATE`/`CELL`/`DirType` spellings (the translator
/// drops the typedefs; the widths are pinned in the stub).
pub type TARGET = i32;
pub type COORDINATE = u32;
pub type CELL = i16;
pub type DirType = u8;

/// `ObjectClass::FLIGHT_LEVEL`.
pub const FLIGHT_LEVEL: i32 = 256;
/// `RTTIType::RTTI_BULLET`.
pub const RTTI_BULLET: RTTIType = generated::RTTIType_RTTI_BULLET;
/// `RTTIType::RTTI_NONE`.
pub const RTTI_NONE: RTTIType = generated::RTTIType_RTTI_NONE;
/// `BulletType::BULLET_GPS_SATELLITE`.
pub const BULLET_GPS_SATELLITE: BulletType = generated::BulletType_BULLET_GPS_SATELLITE;
/// `BulletType::BULLET_NUKE_UP`.
pub const BULLET_NUKE_UP: BulletType = generated::BulletType_BULLET_NUKE_UP;
/// `WarheadType::WARHEAD_AP`.
pub const WARHEAD_AP: WarheadType = generated::WarheadType_WARHEAD_AP;
/// `WarheadType::WARHEAD_NUKE`.
pub const WARHEAD_NUKE: WarheadType = generated::WarheadType_WARHEAD_NUKE;
/// `AnimType::ANIM_NONE`.
pub const ANIM_NONE: AnimType = generated::AnimType_ANIM_NONE;
/// `HousesType::HOUSE_NONE`.
pub const HOUSE_NONE: HousesType = generated::HousesType_HOUSE_NONE;

// ---------------------------------------------------------------------------
// Process-wide state.
// ---------------------------------------------------------------------------

pub fn frame() -> i32 {
    unsafe { *generated::Frame_68_get() }
}
pub fn set_frame(frame: i32) {
    unsafe { *generated::Frame_68_get_mut() = frame }
}
pub fn game_active() -> bool {
    unsafe { *generated::GameActive_69_get() }
}
pub fn set_game_active(active: bool) {
    unsafe { *generated::GameActive_69_get_mut() = active }
}
pub fn scenario_init() -> i32 {
    unsafe { *generated::ScenarioInit_70_get() }
}
pub fn set_scenario_init(value: i32) {
    unsafe { *generated::ScenarioInit_70_get_mut() = value }
}
pub fn random_pick_calls() -> i32 {
    unsafe { *generated::RandomPickCalls_49_get() }
}

pub fn bullets() -> &'static mut BulletPoolClass {
    unsafe { generated::Bullets_107_get_mut() }
}
pub fn anims() -> &'static mut AnimPoolClass {
    unsafe { generated::Anims_103_get_mut() }
}
pub fn map() -> &'static mut MapClass {
    unsafe { generated::Map_81_get_mut() }
}
pub fn logic() -> &'static mut LogicStub {
    unsafe { generated::Logic_82_get_mut() }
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

/// `BulletClass::Init` — free every bullet slot.
pub fn init() {
    unsafe { BulletClass::Init() }
}

pub fn set_rule(homing_scatter: i32, ballistic_scatter: i32, gravity: i32) {
    unsafe {
        let r = generated::Rule_71_get_mut();
        r.HomingScatter = homing_scatter;
        r.BallisticScatter = ballistic_scatter;
        r.Gravity = gravity;
    }
}

pub fn session_type() -> i32 {
    unsafe { *generated::Session_72_get() }.Type as i32
}
pub fn set_session_type(t: i32) {
    unsafe { (*generated::Session_72_get_mut()).Type = std::mem::transmute(t as u32) }
}

pub fn player_ptr() -> *mut HouseClass {
    unsafe { *generated::PlayerPtr_73_get() }
}
pub fn set_player_ptr(h: *mut HouseClass) {
    unsafe { *generated::PlayerPtr_73_get_mut() = h }
}

pub fn register_object(obj: *mut ObjectClass) {
    unsafe { generated::Stub_RegisterObject_139(obj) }
}
pub fn unregister_object(obj: *mut ObjectClass) {
    unsafe { generated::Stub_UnregisterObject_140(obj) }
}
pub fn reset_registry() {
    unsafe { generated::Stub_ResetRegistry_141() }
}

pub fn set_explosion_victim(victim: *mut std::ffi::c_void) {
    unsafe { generated::BulletStub_SetExplosionVictim_146(victim) }
}
pub fn set_combat_anim(anim: i32) {
    unsafe { generated::BulletStub_SetCombatAnim_147(anim) }
}

// ---------------------------------------------------------------------------
// Fixture recorders.
// ---------------------------------------------------------------------------

pub fn make_house(
    is_human: bool,
    is_gps: bool,
    is_visionary: bool,
    house_type: HousesType,
) -> *mut HouseClass {
    unsafe {
        let ty = Box::leak(Box::new(std::mem::zeroed::<HouseTypeClass>()));
        HouseTypeClass::construct_1(ty, house_type);
        let h = Box::leak(Box::new(HouseClass::default()));
        (*h).Class = ty;
        (*h).IsHuman = is_human as u32;
        (*h).IsGPSActive = is_gps as u32;
        (*h).IsVisionary = is_visionary as u32;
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

/// A techno type fixture (Class_Of target): image data + sentient/footprint.
pub fn make_techno_type(
    image_data: usize,
    is_sentient: bool,
    is_footprint: bool,
) -> *mut TechnoTypeClass {
    unsafe {
        let t = Box::leak(Box::new(std::mem::zeroed::<TechnoTypeClass>()));
        TechnoTypeClass::construct_1(t, std::ptr::null());
        (*t).ImageData = image_data as *const std::ffi::c_void;
        (*t).IsSentient = is_sentient as u32;
        (*t).IsFootprint = is_footprint as u32;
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

/// An infantry type fixture (IsDog/Speed).
pub fn make_infantry_type(is_dog: bool, speed: SpeedType) -> *mut InfantryTypeClass {
    unsafe {
        let t = Box::leak(Box::new(std::mem::zeroed::<InfantryTypeClass>()));
        (*t).IsDog = is_dog as u32;
        (*t).Speed = speed;
        t
    }
}

pub unsafe fn free_infantry_type(t: *mut InfantryTypeClass) {
    unsafe {
        if !t.is_null() {
            let _ = Box::from_raw(t);
        }
    }
}

/// A dog-fixture-capable infantry: construct_1 chain, then fixture fields.
pub fn make_infantry(
    id: i32,
    house: *mut HouseClass,
    ty: *mut TechnoTypeClass,
    inf_type: *mut InfantryTypeClass,
    coord: COORDINATE,
    height: i32,
    strength: i16,
    facing: DirType,
) -> *mut InfantryClass {
    unsafe {
        let o = Box::leak(Box::new(std::mem::zeroed::<InfantryClass>()));
        InfantryClass::construct_1(o, std::ptr::null());
        (*o).House = house;
        (*o).Type = ty;
        (*o).Class = inf_type;
        FacingClass::construct_1(&raw mut (*o).PrimaryFacing, facing);
        base_object_init(
            o as *mut InfantryClass as *mut ObjectClass,
            RTTIType_RTTI_INFANTRY_CONST,
            id,
            coord,
            height,
            strength,
            true,
        );
        o
    }
}

pub unsafe fn free_infantry(o: *mut InfantryClass) {
    unsafe {
        if !o.is_null() {
            let _ = Box::from_raw(o);
        }
    }
}

/// RTTI_INFANTRY value (generated const spelling helper).
pub const RTTIType_RTTI_INFANTRY_CONST: RTTIType = generated::RTTIType_RTTI_INFANTRY;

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

/// A vessel fixture.
pub fn make_vessel(
    id: i32,
    house: *mut HouseClass,
    ty: *mut TechnoTypeClass,
    coord: COORDINATE,
    height: i32,
    strength: i16,
) -> *mut VesselClass {
    unsafe {
        let o = Box::leak(Box::new(std::mem::zeroed::<VesselClass>()));
        VesselClass::construct_1(o, std::ptr::null());
        (*o).House = house;
        (*o).Type = ty;
        base_object_init(
            o as *mut VesselClass as *mut ObjectClass,
            generated::RTTIType_RTTI_VESSEL,
            id,
            coord,
            height,
            strength,
            true,
        );
        o
    }
}

pub unsafe fn free_vessel(o: *mut VesselClass) {
    unsafe {
        if !o.is_null() {
            let _ = Box::from_raw(o);
        }
    }
}

/// A building fixture (StructId + Width/Height type).
pub fn make_building(
    id: i32,
    house: *mut HouseClass,
    struct_id: i32,
    width: i32,
    height: i32,
    coord: COORDINATE,
    strength: i16,
) -> *mut BuildingClass {
    unsafe {
        let bty = Box::leak(Box::new(std::mem::zeroed::<BuildingTypeClass>()));
        (*bty).WidthVal = width;
        (*bty).HeightVal = height;
        let o = Box::leak(Box::new(std::mem::zeroed::<BuildingClass>()));
        BuildingClass::construct_1(o, std::ptr::null());
        (*o).House = house;
        (*o).Class = bty;
        (*o).StructId = struct_id;
        // Techno Type points at the building type's TechnoTypeClass prefix.
        (*o).Type = bty as *mut BuildingTypeClass as *mut TechnoTypeClass;
        base_object_init(
            o as *mut BuildingClass as *mut ObjectClass,
            generated::RTTIType_RTTI_BUILDING,
            id,
            coord,
            0,
            strength,
            true,
        );
        o
    }
}

pub unsafe fn free_building(o: *mut BuildingClass) {
    unsafe {
        if !o.is_null() {
            if !(*o).Class.is_null() {
                let _ = Box::from_raw((*o).Class);
            }
            let _ = Box::from_raw(o);
        }
    }
}

// ---------------------------------------------------------------------------
// Bullet-type / anim-type / overlay-type slot fixtures. Field indices are
// shared with the C++ harness (see bullet_diff.cpp).
// ---------------------------------------------------------------------------

pub fn bullet_type_slot(id: i32) -> *mut BulletTypeClass {
    unsafe { generated::BulletStub_TypeSlot_135(id) }
}
pub fn anim_type_slot(anim: i32) -> *mut AnimTypeClass {
    unsafe { generated::BulletStub_AnimTypeSlot_137(anim) }
}
pub fn overlay_type_slot(overlay: i32) -> *mut OverlayTypeClass {
    unsafe { generated::BulletStub_OverlaySlot_138(overlay) }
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
            3 => (*slot).Tumble = value as i32,
            4 => (*slot).IsHigh = v,
            5 => (*slot).IsShadow = v,
            6 => (*slot).IsArcing = v,
            7 => (*slot).IsDropping = v,
            8 => (*slot).IsInvisible = v,
            9 => (*slot).IsProximityArmed = v,
            10 => (*slot).IsFlameEquipped = v,
            11 => (*slot).IsFueled = v,
            12 => (*slot).IsFaceless = v,
            13 => (*slot).IsInaccurate = v,
            14 => (*slot).IsTranslucent = v,
            15 => (*slot).IsAntiAircraft = v,
            16 => (*slot).IsAntiGround = v,
            17 => (*slot).IsAntiSub = v,
            18 => (*slot).IsDegenerate = v,
            19 => (*slot).IsSubSurface = v,
            20 => (*slot).IsParachuted = v,
            21 => (*slot).IsGigundo = v,
            24 => (*slot).IsFootprint = v,
            25 => (*slot).IsSentient = v,
            26 => (*slot).FixupCoord = value as u32,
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
            3 => (*slot).Tumble as i64,
            4 => (*slot).IsHigh as i64,
            5 => (*slot).IsShadow as i64,
            6 => (*slot).IsArcing as i64,
            7 => (*slot).IsDropping as i64,
            8 => (*slot).IsInvisible as i64,
            9 => (*slot).IsProximityArmed as i64,
            10 => (*slot).IsFlameEquipped as i64,
            11 => (*slot).IsFueled as i64,
            12 => (*slot).IsFaceless as i64,
            13 => (*slot).IsInaccurate as i64,
            14 => (*slot).IsTranslucent as i64,
            15 => (*slot).IsAntiAircraft as i64,
            16 => (*slot).IsAntiGround as i64,
            17 => (*slot).IsAntiSub as i64,
            18 => (*slot).IsDegenerate as i64,
            19 => (*slot).IsSubSurface as i64,
            20 => (*slot).IsParachuted as i64,
            21 => (*slot).IsGigundo as i64,
            24 => (*slot).IsFootprint as i64,
            25 => (*slot).IsSentient as i64,
            26 => (*slot).FixupCoord as i64,
            _ => -777,
        }
    }
}

pub fn bullet_type_set_graphic(slot: *mut BulletTypeClass, name: *const std::ffi::c_char) {
    unsafe {
        if slot.is_null() || name.is_null() {
            return;
        }
        let mut i = 0;
        while i < 15 && *name.add(i) != 0 {
            (*slot).GraphicName[i] = *name.add(i);
            i += 1;
        }
        (*slot).GraphicName[i] = 0;
    }
}

pub fn bullet_type_set_image(slot: *mut BulletTypeClass, image: usize) {
    unsafe {
        if !slot.is_null() {
            (*slot).ImageData = image as *const std::ffi::c_void;
        }
    }
}

pub fn anim_type_set_image(slot: *mut AnimTypeClass, image: usize) {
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
        let c = &mut generated::StubMapCells_76_get_mut()[(cell as usize) & 0x3FFF];
        c.Overlay = std::mem::transmute(overlay as i8);
        c.Land = std::mem::transmute(land as i8);
        c.OverrideLand = std::mem::transmute(override_land as i8);
        c.IsVisible = visible;
        c.BridgeHere = bridge;
        c.BuildingHere = building;
        c.TechnoFixture = techno;
    }
}

pub fn cell_get(cell: i32, field: i32) -> i64 {
    unsafe {
        let c = &generated::StubMapCells_76_get()[(cell as usize) & 0x3FFF];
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
            9 => c.TiberiumLevel as i64,
            10 => c.ReduceTiberiumCalls as i64,
            _ => -777,
        }
    }
}

pub fn cell_techno_is(cell: i32, techno: *mut TechnoClass) -> i32 {
    unsafe {
        let c = &generated::StubMapCells_76_get()[(cell as usize) & 0x3FFF];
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
    pub fn new(
        id: BulletType,
        target: TARGET,
        payback: *mut TechnoClass,
        strength: i32,
        warhead: WarheadType,
        speed: i32,
    ) -> Bullet {
        unsafe {
            let p =
                BulletClass::operator_new_1(std::mem::size_of::<BulletClass>()) as *mut BulletClass;
            if !p.is_null() {
                BulletClass::construct_2(p, id, target, payback, strength, warhead, speed);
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
    pub fn occupy_list(&self, a0: bool) -> *const i16 {
        unsafe { BulletClass::Occupy_List(&*self.ptr, a0) }
    }
    pub fn shape_number(&self) -> i32 {
        unsafe { BulletClass::Shape_Number(self.ptr.cast_const()) }
    }
    pub fn draw_it(&self, x: i32, y: i32, window: WindowNumberType) {
        unsafe { BulletClass::Draw_It(&*self.ptr, x, y, window) }
    }
    pub fn unlimbo(&mut self, coord: COORDINATE, dir: DirType) -> bool {
        unsafe { BulletClass::Unlimbo(&mut *self.ptr, coord, dir) }
    }
    pub fn detach(&mut self, target: TARGET, all: bool) {
        unsafe { BulletClass::Detach(&mut *self.ptr, target, all) }
    }
    pub fn target_coord(&self) -> COORDINATE {
        unsafe { BulletClass::Target_Coord(&*self.ptr) }
    }
    pub fn sort_y(&self) -> COORDINATE {
        unsafe { BulletClass::Sort_Y(&*self.ptr) }
    }
    pub fn in_which_layer(&self) -> LayerType {
        unsafe { BulletClass::In_Which_Layer(&*self.ptr) }
    }
    pub fn is_forced_to_explode(&self, coord: &mut COORDINATE) -> bool {
        unsafe { BulletClass::Is_Forced_To_Explode(self.ptr.cast_const(), coord) }
    }
    pub fn bullet_explodes(&mut self, forced: bool) {
        unsafe { BulletClass::Bullet_Explodes(self.ptr, forced) }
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
    pub fn max_speed(&self) -> i32 {
        unsafe { (*self.ptr).MaxSpeed }
    }
    pub fn warhead(&self) -> WarheadType {
        unsafe { (*self.ptr).Warhead }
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
        unsafe { (*self.ptr).IsInaccurate != 0 }
    }
    pub fn is_to_animate(&self) -> bool {
        unsafe { (*self.ptr).IsToAnimate != 0 }
    }
    pub fn is_locked(&self) -> bool {
        unsafe { (*self.ptr).IsLocked != 0 }
    }
    pub fn set_is_inaccurate(&mut self, v: bool) {
        unsafe { (*self.ptr).IsInaccurate = v as u32 }
    }
    pub fn set_is_to_animate(&mut self, v: bool) {
        unsafe { (*self.ptr).IsToAnimate = v as u32 }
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
    pub fn riser(&self) -> i32 {
        unsafe { (*self.ptr).Riser }
    }
    pub fn set_riser(&mut self, v: i32) {
        unsafe { (*self.ptr).Riser = v }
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
        unsafe { ObjectClass::Get_Image_Data(self.ptr as *const ObjectClass) as usize }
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
        Bullet::new(
            BULLET_GPS_SATELLITE,
            0,
            std::ptr::null_mut(),
            0,
            WARHEAD_AP,
            0,
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI, the shape `cpp/harness/bullet_diff.cpp` drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_make(
    id: i32,
    target: i32,
    payback: *mut TechnoClass,
    strength: i32,
    warhead: i32,
    speed: i32,
) -> *mut BulletClass {
    let b = Bullet::new(
        std::mem::transmute(id as i8),
        target,
        payback,
        strength,
        std::mem::transmute(warhead as i8),
        speed,
    );
    let p = b.as_ptr();
    std::mem::forget(b);
    p
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_free(f: *mut BulletClass) {
    unsafe {
        if !f.is_null() && (*f).IsActive != 0 {
            BulletClass::destroy(f);
            BulletClass::operator_delete(f as *mut std::ffi::c_void);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_init() {
    init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_ai(f: *mut BulletClass) {
    unsafe { BulletClass::AI(&mut *f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_mark(f: *mut BulletClass, mark: i32) -> i32 {
    unsafe { BulletClass::Mark(&mut *f, std::mem::transmute(mark as u8)) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_occupy_list(f: *const BulletClass, a0: i32) -> *const i16 {
    unsafe { BulletClass::Occupy_List(&*f, a0 != 0) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_shape_number(f: *const BulletClass) -> i32 {
    unsafe { BulletClass::Shape_Number(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_draw_it(f: *const BulletClass, x: i32, y: i32, window: i32) {
    unsafe { BulletClass::Draw_It(&*f, x, y, std::mem::transmute(window as u8)) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_unlimbo(f: *mut BulletClass, coord: u32, dir: i32) -> i32 {
    unsafe { BulletClass::Unlimbo(&mut *f, coord, dir as u8) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_detach(f: *mut BulletClass, target: i32, all: i32) {
    unsafe { BulletClass::Detach(&mut *f, target, all != 0) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_target_coord(f: *const BulletClass) -> u32 {
    unsafe { BulletClass::Target_Coord(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_sort_y(f: *const BulletClass) -> u32 {
    unsafe { BulletClass::Sort_Y(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_in_which_layer(f: *const BulletClass) -> i32 {
    unsafe { BulletClass::In_Which_Layer(&*f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_is_forced_to_explode(
    f: *const BulletClass,
    coord: *mut u32,
) -> i32 {
    unsafe { BulletClass::Is_Forced_To_Explode(f, coord) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_bullet_explodes(f: *mut BulletClass, forced: i32) {
    unsafe { BulletClass::Bullet_Explodes(f, forced != 0) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_assign_target(f: *mut BulletClass, target: i32) {
    unsafe { BulletClass::Assign_Target(&mut *f, target) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_overlap_list(f: *const BulletClass) -> *const i16 {
    unsafe { BulletClass::Overlap_List(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_coord(f: *const BulletClass) -> u32 {
    unsafe { (*f).Coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_coord(f: *mut BulletClass, v: u32) {
    unsafe { (*f).Coord = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_height(f: *const BulletClass) -> i32 {
    unsafe { (*f).Height }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_height(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Height = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_strength(f: *const BulletClass) -> i32 {
    unsafe { (*f).Strength as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_strength(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Strength = v as i16 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_is_active(f: *const BulletClass) -> i32 {
    unsafe { ((*f).IsActive != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_active(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsActive = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_rtti(f: *const BulletClass) -> i32 {
    unsafe { (*f).RTTI as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_id(f: *const BulletClass) -> i32 {
    unsafe { (*f).ID }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_tarcom(f: *const BulletClass) -> i32 {
    unsafe { (*f).TarCom }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_max_speed(f: *const BulletClass) -> i32 {
    unsafe { (*f).MaxSpeed }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_warhead(f: *const BulletClass) -> i32 {
    unsafe { (*f).Warhead as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_payback_is(
    f: *const BulletClass,
    techno: *mut TechnoClass,
) -> i32 {
    unsafe { (((*f).Payback) == techno) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_payback(f: *mut BulletClass, techno: *mut TechnoClass) {
    unsafe { (*f).Payback = techno }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_primary_facing_current(f: *const BulletClass) -> i32 {
    unsafe { FacingClass::Current(&raw const (*f).PrimaryFacing) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_primary_facing_desired(f: *const BulletClass) -> i32 {
    unsafe { FacingClass::Desired(&raw const (*f).PrimaryFacing) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_primary_facing(f: *mut BulletClass, dir: i32) {
    unsafe { FacingClass::construct_1(&raw mut (*f).PrimaryFacing, dir as u8) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_is_inaccurate(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsInaccurate) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_is_inaccurate(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsInaccurate = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_is_to_animate(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsToAnimate) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_is_to_animate(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsToAnimate = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_is_locked(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsLocked) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_is_down(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsDown) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_is_down(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsDown = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_is_in_limbo(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsInLimbo) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_is_in_limbo(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsInLimbo = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_is_falling(f: *const BulletClass) -> i32 {
    unsafe { (((*f).IsFalling) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_is_falling(f: *mut BulletClass, v: i32) {
    unsafe { (*f).IsFalling = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_riser(f: *const BulletClass) -> i32 {
    unsafe { (*f).Riser }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_riser(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Riser = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_fuse_timer(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fuse.Timer as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_fuse_arming(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fuse.Arming as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_fuse_headto(f: *const BulletClass) -> u32 {
    unsafe { (*f).Fuse.HeadTo }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_fuse_proximity(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fuse.Proximity as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_fly_speed(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fly.SpeedAdd as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_fly_accum(f: *const BulletClass) -> i32 {
    unsafe { (*f).Fly.SpeedAccum as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_bullet_type(f: *const BulletClass) -> i32 {
    unsafe { BulletClass::to_BulletType(f) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_image_data(f: *const BulletClass) -> usize {
    unsafe { ObjectClass::Get_Image_Data(f as *const ObjectClass) as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_image_data(f: *mut BulletClass, image: usize) {
    unsafe { (*f).StubTypeObj.ImageData = image as *const std::ffi::c_void }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_frame() -> i32 {
    frame()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_frame(v: i32) {
    set_frame(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_game_active() -> i32 {
    game_active() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_game_active(v: i32) {
    set_game_active(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_scenario_init() -> i32 {
    scenario_init()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_pool_allocate_calls() -> i32 {
    pool_allocate_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_pool_free_calls() -> i32 {
    pool_free_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_pool_free_all_calls() -> i32 {
    pool_free_all_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_pool_id(f: *const BulletClass) -> i32 {
    pool_id(f)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_anim_allocate_calls() -> i32 {
    anim_allocate_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_anim_free_calls() -> i32 {
    anim_free_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_random_pick_calls() -> i32 {
    random_pick_calls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_make(
    is_human: i32,
    is_gps: i32,
    is_visionary: i32,
    house_type: i32,
) -> *mut HouseClass {
    make_house(
        is_human != 0,
        is_gps != 0,
        is_visionary != 0,
        std::mem::transmute(house_type as i8),
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_free(h: *mut HouseClass) {
    unsafe { free_house(h) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_is_human(h: *const HouseClass) -> i32 {
    unsafe { (((*h).IsHuman) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_is_gps(h: *const HouseClass) -> i32 {
    unsafe { (((*h).IsGPSActive) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_set_gps(h: *mut HouseClass, v: i32) {
    unsafe { (*h).IsGPSActive = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_is_visionary(h: *const HouseClass) -> i32 {
    unsafe { (((*h).IsVisionary) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_set_visionary(h: *mut HouseClass, v: i32) {
    unsafe { (*h).IsVisionary = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_type(h: *const HouseClass) -> i32 {
    unsafe { (*(*h).Class).House as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_type_make(
    image: usize,
    sentient: i32,
    footprint: i32,
) -> *mut TechnoTypeClass {
    make_techno_type(image, sentient != 0, footprint != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_type_free(t: *mut TechnoTypeClass) {
    unsafe { free_techno_type(t) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_make(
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
pub unsafe extern "C" fn cnc_bullet_techno_free(o: *mut TechnoClass) {
    unsafe { free_techno(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_set_damage_result(o: *mut TechnoClass, result: i32) {
    unsafe { (*(o as *mut ObjectClass)).DamageResult = std::mem::transmute(result as u8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_take_damage_calls(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).TakeDamageCalls }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_last_damage(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).LastDamage }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_strength(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).Strength as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_infantry_type_make(
    is_dog: i32,
    speed: i32,
) -> *mut InfantryTypeClass {
    make_infantry_type(is_dog != 0, std::mem::transmute(speed as i8))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_infantry_type_free(t: *mut InfantryTypeClass) {
    unsafe { free_infantry_type(t) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_infantry_make(
    id: i32,
    house: *mut HouseClass,
    ty: *mut TechnoTypeClass,
    inf_type: *mut InfantryTypeClass,
    coord: u32,
    height: i32,
    strength: i32,
    facing: i32,
) -> *mut InfantryClass {
    make_infantry(
        id,
        house,
        ty,
        inf_type,
        coord,
        height,
        strength as i16,
        facing as u8,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_infantry_free(o: *mut InfantryClass) {
    unsafe { free_infantry(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_infantry_set_unlimbo_result(o: *mut InfantryClass, v: i32) {
    unsafe { (*o).StubUnlimboResult = v != 0 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_infantry_set_mark_result(o: *mut InfantryClass, v: i32) {
    unsafe { (*o).MarkResult = v != 0 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_infantry_set_was_selected(o: *mut InfantryClass, v: i32) {
    unsafe { (*o).WasSelected = (v != 0) as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_infantry_get(o: *const InfantryClass, field: i32) -> i64 {
    unsafe {
        match field {
            0 => (*o).DogUnlimboCalls as i64,
            1 => (*o).LastUnlimboCoord as i64,
            2 => (*o).LastUnlimboDir as i64,
            3 => (*o).DogDoActionCalls as i64,
            4 => (*o).LastDoAction as i64,
            5 => (*o).DogSelectCalls as i64,
            6 => (*o).DogMarkCalls as i64,
            7 => (*o).DeletedCount as i64,
            8 => (*o).StubUnlimboResult as i64,
            _ => -777,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_aircraft_make(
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
pub unsafe extern "C" fn cnc_bullet_aircraft_free(o: *mut AircraftClass) {
    unsafe { free_aircraft(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_vessel_make(
    id: i32,
    house: *mut HouseClass,
    ty: *mut TechnoTypeClass,
    coord: u32,
    height: i32,
    strength: i32,
) -> *mut VesselClass {
    make_vessel(id, house, ty, coord, height, strength as i16)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_vessel_free(o: *mut VesselClass) {
    unsafe { free_vessel(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_building_make(
    id: i32,
    house: *mut HouseClass,
    struct_id: i32,
    width: i32,
    height: i32,
    coord: u32,
    strength: i32,
) -> *mut BuildingClass {
    make_building(id, house, struct_id, width, height, coord, strength as i16)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_building_free(o: *mut BuildingClass) {
    unsafe { free_building(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_type_slot(id: i32) -> *mut BulletTypeClass {
    bullet_type_slot(id)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_type_set_field(
    slot: *mut BulletTypeClass,
    field: i32,
    value: i64,
) {
    bullet_type_set_field(slot, field, value)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_type_get_field(
    slot: *const BulletTypeClass,
    field: i32,
) -> i64 {
    bullet_type_get_field(slot, field)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_type_set_graphic(
    slot: *mut BulletTypeClass,
    name: *const std::ffi::c_char,
) {
    bullet_type_set_graphic(slot, name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_type_set_image(slot: *mut BulletTypeClass, image: usize) {
    bullet_type_set_image(slot, image)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_anim_type_slot(anim: i32) -> *mut AnimTypeClass {
    anim_type_slot(anim)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_anim_type_set_image(slot: *mut AnimTypeClass, image: usize) {
    anim_type_set_image(slot, image)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_overlay_slot(overlay: i32) -> *mut OverlayTypeClass {
    overlay_type_slot(overlay)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_overlay_set(
    slot: *mut OverlayTypeClass,
    is_high: i32,
    overlay_type: i32,
) {
    overlay_type_set(slot, is_high != 0, overlay_type)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_cell_set(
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
pub unsafe extern "C" fn cnc_bullet_cell_get(cell: i32, field: i32) -> i64 {
    cell_get(cell, field)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_cell_techno_is(cell: i32, techno: *mut TechnoClass) -> i32 {
    cell_techno_is(cell, techno)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_cell_clear(cell: i32) {
    unsafe {
        let c = &mut generated::StubMapCells_76_get_mut()[(cell as usize) & 0x3FFF];
        *c = CellClass::default();
        c.OverrideLand = std::mem::transmute(-1i8);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_nearby_result(cell: i32) {
    unsafe { (*generated::Map_81_get_mut()).NearbyResult = cell as i16 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_radar_active(v: i32) {
    unsafe { (*generated::Map_81_get_mut()).RadarActive = v != 0 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_coord_to_pixel(result: i32, x: i32, y: i32) {
    unsafe {
        let m = generated::Map_81_get_mut();
        (*m).CoordToPixelResult = result != 0;
        (*m).PixelX = x;
        (*m).PixelY = y;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_closest_result(coord: u32) {
    unsafe { (*generated::Map_81_get_mut()).ClosestResult = coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_map_get(field: i32) -> i64 {
    unsafe {
        let m = generated::Map_81_get();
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
pub unsafe extern "C" fn cnc_bullet_map_remove_obj_is(expected: *const ObjectClass) -> i32 {
    (map().LastRemoveObj == expected) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_map_submit_obj_is(expected: *const ObjectClass) -> i32 {
    (map().LastSubmitObj == expected) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_rule(homing: i32, ballistic: i32, gravity: i32) {
    set_rule(homing, ballistic, gravity)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_session_type(t: i32) {
    set_session_type(t)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_session_type() -> i32 {
    session_type()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_player_ptr(h: *mut HouseClass) {
    set_player_ptr(h)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_register(obj: *mut ObjectClass) {
    register_object(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_unregister(obj: *mut ObjectClass) {
    unregister_object(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_reset_registry() {
    reset_registry()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_explosion_victim(v: *mut std::ffi::c_void) {
    set_explosion_victim(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_combat_anim(anim: i32) {
    set_combat_anim(anim)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_logic_clear() {
    unsafe {
        let l = generated::Logic_82_get_mut();
        (*l).CountVal = 0;
        for i in 0..64 {
            (*l).Items[i] = std::ptr::null_mut();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_logic_add(obj: *mut ObjectClass) {
    unsafe {
        let l = generated::Logic_82_get_mut();
        LogicStub::Submit(l, obj);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_logic_count() -> i32 {
    logic().CountVal
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_logic_submit_calls() -> i32 {
    logic().SubmitCalls
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_logic_delete_calls() -> i32 {
    logic().DeleteCalls
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_draw_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::DrawShapeCalls_87_get() as i64,
            1 => *generated::DrawShapeLastX_88_get() as i64,
            2 => *generated::DrawShapeLastY_89_get() as i64,
            3 => *generated::DrawShapeLastNum_90_get() as i64,
            4 => *generated::DrawShapeLastWindow_91_get() as i64,
            5 => *generated::DrawShapeLastFlags_92_get() as i64,
            6 => *generated::DrawShapeLastShape_93_get() as usize as i64,
            _ => -777,
        }
    }
}

fn ptr_kind(p: *const std::ffi::c_void) -> i64 {
    unsafe {
        if p.is_null() {
            0
        } else if p as usize == generated::UnitShadow_78_get().as_ptr() as usize {
            1
        } else if p as usize == generated::FadingShade_77_get().as_ptr() as usize {
            2
        } else {
            3
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_draw_fading_kind() -> i64 {
    unsafe { ptr_kind(*generated::DrawShapeLastFading_94_get()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_draw_ghost_kind() -> i64 {
    unsafe { ptr_kind(*generated::DrawShapeLastGhost_95_get()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_draw_obj_is(expected: *const ObjectClass) -> i32 {
    unsafe { ((*generated::DrawShapeLastObj_96_get()) == expected) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_explosion_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::ExplosionCalls_97_get() as i64,
            1 => *generated::ExplosionLastCoord_98_get() as i64,
            2 => *generated::ExplosionLastStrength_99_get() as i64,
            3 => *generated::ExplosionLastWarhead_100_get() as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_explosion_source_is(expected: *mut TechnoClass) -> i32 {
    unsafe { ((*generated::ExplosionLastSource_101_get()) == expected) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_glyphx_calls() -> i32 {
    unsafe { *generated::GlyphXPrintCalls_102_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_shorten_calls() -> i32 {
    unsafe { *generated::ShortenCalls_119_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_do_atom_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::DoAtomDamageCalls_104_get() as i64,
            1 => *generated::LastAtomHouse_105_get() as i64,
            2 => *generated::LastAtomCell_106_get() as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_anim_count() -> i32 {
    unsafe { AnimPoolClass::Count(&*anims()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_pool_count() -> i32 {
    unsafe { BulletPoolClass::Count(&*bullets()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_pool_ptr(index: i32) -> *mut BulletClass {
    unsafe { BulletPoolClass::Ptr(&*bullets(), index) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_anim_ptr(index: i32) -> *mut AnimClass {
    unsafe { AnimPoolClass::Ptr(&*anims(), index) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_anim_get(index: i32, field: i32) -> i64 {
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
pub unsafe extern "C" fn cnc_bullet_anim_attached_is(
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
pub unsafe extern "C" fn cnc_bullet_anim_last_sort_target(index: i32) -> i64 {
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
    assert_eq!(RTTI_BULLET, 5);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_obj_get(f: *const BulletClass, field: i32) -> i64 {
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
pub unsafe extern "C" fn cnc_bullet_set_enter_cell_result(f: *mut BulletClass, v: i32) {
    unsafe { (*(f as *mut ObjectClass)).EnterCellResult = std::mem::transmute(v as u8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_fly_speed(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Fly.SpeedAdd = std::mem::transmute(v as u8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_fly_accum(f: *mut BulletClass, v: i32) {
    unsafe { (*f).Fly.SpeedAccum = v as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_set_body_shape(index: i32, v: i32) {
    unsafe { generated::BodyShape_85_get_mut()[index as usize] = v as i16 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_anim_make(anim_type: i32, coord: u32) -> *mut AnimClass {
    unsafe {
        let p = AnimClass::operator_new(std::mem::size_of::<AnimClass>()) as *mut AnimClass;
        if !p.is_null() {
            AnimClass::construct_2(p, std::mem::transmute(anim_type as i8), coord, 0, 1);
        }
        p
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_build_target(kind: i32, value: i32) -> i32 {
    unsafe { generated::Build_Target_6(std::mem::transmute(kind as u8), value) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_as_target_coord(coord: u32) -> i32 {
    unsafe { generated::As_Target_145(coord) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_as_target_cell(cell: i32) -> i32 {
    unsafe { generated::As_Target_144(cell as i16) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_as_coord(target: i32) -> u32 {
    unsafe { generated::As_Coord_75(target) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_set_coord(o: *mut TechnoClass, coord: u32) {
    unsafe { (*(o as *mut ObjectClass)).Coord = coord }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_set_height(o: *mut TechnoClass, height: i32) {
    unsafe { (*(o as *mut ObjectClass)).Height = height }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_techno_set_strength(o: *mut TechnoClass, strength: i32) {
    unsafe { (*(o as *mut ObjectClass)).Strength = strength as i16 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_set_type(h: *mut HouseClass, house_type: i32) {
    unsafe { (*(*h).Class).House = std::mem::transmute(house_type as i8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_house_set_human(h: *mut HouseClass, v: i32) {
    unsafe { (*h).IsHuman = (v != 0) as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_map_set_last_layers(layer: i32) {
    unsafe {
        let m = generated::Map_81_get_mut();
        (*m).LastRemoveLayer = std::mem::transmute(layer as i8);
        (*m).LastSubmitLayer = std::mem::transmute(layer as i8);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_bullet_class_is_valid(f: *const BulletClass) -> i32 {
    unsafe { ((*f).Class.Ptr != std::ptr::null_mut()) as i32 }
}
