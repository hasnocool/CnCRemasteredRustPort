//! `AnimClass` — `REDALERT/ANIM.CPP`, translated.
//!
//! The shape-animation object: pool-backed allocation, StageClass frame
//! timing over the Frame tick (CDTimer countdown), AI frame advance /
//! loop / chain / self-delete, attach/detach to objects, atom damage,
//! LZ-smoke sight reveal, scorcher/crater smudge spawning, napalm and
//! fire side-effect animations, and Draw_It legacy+virtual shape drawing.
//!
//! The closure is carried by `cpp/extracted/anim/animstub.h`: shipped
//! STAGE.H/CDTimer, coord/target/object bodies over recorder fixtures,
//! the Map/Display/Radar recorder hierarchy, the widened AnimTypeClass
//! fixture, the SmudgeClass pool recorder and the 32-slot Anims pool.
//! The unit itself is translated unchanged; the rewrites are the
//! recorder seam and the restorations in `tools/patch_anim_output.py`
//! (base prefixes with the nested StageClass subobject, the ctor chain,
//! destroy/delete-this/new-site pool restorations, derived-to-base
//! casts, and the ObjectClass::Render Draw_It dispatch).
//!
//! Recorder seams (observable behaviour dropped, both sides alike):
//! Sound_Effect, Shake_The_Screen, Wide_Area_Damage and
//! Get_Build_Frame_* are recorded against fixtures; Percent_Chance and
//! GetSystemTimeAsFileTime return harness fixtures; ObjectClass
//! Render/Limbo/Unlimbo are narrowed to the shipped state transitions;
//! virtual dispatch is de-virtualised to the fixture classes' own
//! methods (ObjectClass::Render re-dispatches Draw_It for RTTI_ANIM).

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
    AbstractClass, AircraftClass, AnimClass, AnimPoolClass, AnimType, AnimTypeClass, AnimTypeHeap,
    BuildingClass, BuildingTypeClass, CDTimerClass_FrameTimerClass_, CellClass, DisplayClass,
    FacingClass, FacingType, FrameTimerClass, GameEnum, HouseClass, HouseTypeClass, HousesType,
    InfantryClass, InfantryTypeClass, LandType, LayerType, LogicStub, MPHType, MapClass, MarkType,
    MoveType, ObjectClass, ObjectTypeClass, OverlayTypeClass, RTTIType, RadarClass, ResultType,
    RulesStub, SessionStub, SmudgeClass, SmudgeType, SpeedType, StageClass, TechnoClass,
    TechnoTypeClass, UnitClass, VesselClass, VocType, WarheadType, WindowNumberType,
};

/// Shipped `TARGET`/`COORDINATE`/`CELL`/`DirType` spellings (the translator
/// drops the typedefs; the widths are pinned in the stub).
pub type TARGET = i32;
pub type COORDINATE = u32;
pub type CELL = i16;
pub type DirType = u8;

/// `ObjectClass::FLIGHT_LEVEL`.
pub const FLIGHT_LEVEL: i32 = 256;
/// `RTTIType::RTTI_ANIM`.
pub const RTTI_ANIM: RTTIType = generated::RTTIType_RTTI_ANIM;
/// `RTTIType::RTTI_NONE`.
pub const RTTI_NONE: RTTIType = generated::RTTIType_RTTI_NONE;
/// `AnimType::ANIM_NONE`.
pub const ANIM_NONE: AnimType = generated::AnimType_ANIM_NONE;
/// `HousesType::HOUSE_NONE`.
pub const HOUSE_NONE: HousesType = generated::HousesType_HOUSE_NONE;

// ---------------------------------------------------------------------------
// Process-wide state.
// ---------------------------------------------------------------------------

pub fn frame() -> i32 {
    unsafe { *generated::Frame_71_get() }
}
pub fn set_frame(frame: i32) {
    unsafe { *generated::Frame_71_get_mut() = frame }
}
pub fn game_active() -> bool {
    unsafe { *generated::GameActive_72_get() }
}
pub fn set_game_active(active: bool) {
    unsafe { *generated::GameActive_72_get_mut() = active }
}
pub fn scenario_init() -> i32 {
    unsafe { *generated::ScenarioInit_73_get() }
}
pub fn set_scenario_init(value: i32) {
    unsafe { *generated::ScenarioInit_73_get_mut() = value }
}
pub fn random_pick_calls() -> i32 {
    unsafe { *generated::RandomPickCalls_51_get() }
}

pub fn anims() -> &'static mut AnimPoolClass {
    unsafe { generated::Anims_106_get_mut() }
}
pub fn map() -> &'static mut MapClass {
    unsafe { generated::Map_84_get_mut() }
}
pub fn logic() -> &'static mut LogicStub {
    unsafe { generated::Logic_85_get_mut() }
}

pub fn pool_id(ptr: *const AnimClass) -> i32 {
    unsafe { AnimPoolClass::ID(&*anims(), ptr) }
}
pub fn pool_allocate_calls() -> i32 {
    anims().AllocateCalls
}
pub fn pool_free_calls() -> i32 {
    anims().FreeCalls
}
pub fn pool_free_all_calls() -> i32 {
    anims().FreeAllCalls
}
pub fn anim_allocate_calls() -> i32 {
    anims().AllocateCalls
}
pub fn anim_free_calls() -> i32 {
    anims().FreeCalls
}
pub fn game_speed() -> i32 {
    unsafe { *generated::GameSpeed_113_get() }
}
pub fn set_game_speed(v: i32) {
    unsafe { *generated::GameSpeed_113_get_mut() = v }
}
pub fn is_theater_shape() -> bool {
    unsafe { *generated::IsTheaterShape_112_get() }
}

/// `AnimClass::Init` — free every anim slot.
pub fn init() {
    unsafe { AnimClass::Init() }
}

pub fn set_rule(atom_damage: i32, drop_zone_radius: i32) {
    unsafe {
        let r = generated::Rule_74_get_mut();
        r.AtomDamage = atom_damage;
        r.DropZoneRadius = drop_zone_radius;
    }
}

pub fn session_type() -> i32 {
    unsafe { *generated::Session_75_get() }.Type as i32
}
pub fn set_session_type(t: i32) {
    unsafe { (*generated::Session_75_get_mut()).Type = std::mem::transmute(t as u32) }
}

pub fn player_ptr() -> *mut HouseClass {
    unsafe { *generated::PlayerPtr_76_get() }
}
pub fn set_player_ptr(h: *mut HouseClass) {
    unsafe { *generated::PlayerPtr_76_get_mut() = h }
}

pub fn register_object(obj: *mut ObjectClass) {
    unsafe { generated::Stub_RegisterObject_151(obj) }
}
pub fn unregister_object(obj: *mut ObjectClass) {
    unsafe { generated::Stub_UnregisterObject_152(obj) }
}
pub fn reset_registry() {
    unsafe { generated::Stub_ResetRegistry_153() }
}

pub fn set_explosion_victim(victim: *mut std::ffi::c_void) {
    unsafe { generated::BulletStub_SetExplosionVictim_161(victim) }
}
pub fn set_combat_anim(anim: i32) {
    unsafe { generated::BulletStub_SetCombatAnim_162(anim) }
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
// Anim-type slot fixtures. Field indices are shared with the C++ harness
// (see anim_diff.cpp).
// ---------------------------------------------------------------------------

pub fn anim_type_slot(anim: i32) -> *mut AnimTypeClass {
    unsafe { generated::AnimStub_TypeSlot_149(anim) }
}

/// AnimTypeClass field setter by index (see harness header for the map).
/// Field 3 writes the fixed-point Damage raw bits.
pub fn anim_type_set_field(slot: *mut AnimTypeClass, field: i32, value: i64) {
    unsafe {
        if slot.is_null() {
            return;
        }
        let v = value as u32;
        match field {
            0 => (*slot).Type = std::mem::transmute(value as i8),
            1 => (*slot).Size = value as i32,
            2 => (*slot).Biggest = value as i32,
            3 => (*slot).Damage.Raw = v,
            4 => (*slot).Delay = value as i32,
            5 => (*slot).Start = value as i32,
            6 => (*slot).LoopStart = value as i32,
            7 => (*slot).LoopEnd = value as i32,
            8 => (*slot).Stages = value as i32,
            9 => (*slot).Loops = value as i32,
            10 => (*slot).Sound = std::mem::transmute(value as i32),
            11 => (*slot).ChainTo = std::mem::transmute(value as i8),
            12 => (*slot).VirtualStages = value as i32,
            13 => (*slot).VirtualScale = value as i32,
            14 => (*slot).VirtualAnim = std::mem::transmute(value as i8),
            15 => (*slot).IsNormalized = v,
            16 => (*slot).IsGroundLayer = v,
            17 => (*slot).IsTranslucent = v,
            18 => (*slot).IsWhiteTrans = v,
            19 => (*slot).IsFlameThrower = v,
            20 => (*slot).IsScorcher = v,
            21 => (*slot).IsCraterForming = v,
            22 => (*slot).IsSticky = v,
            23 => (*slot).IsTheater = v,
            24 => (*slot).IsFootprint = v,
            25 => (*slot).IsSentient = v,
            26 => (*slot).FixupCoord = value as u32,
            _ => {}
        }
    }
}

pub fn anim_type_get_field(slot: *const AnimTypeClass, field: i32) -> i64 {
    unsafe {
        if slot.is_null() {
            return -777;
        }
        match field {
            0 => (*slot).Type as i64,
            1 => (*slot).Size as i64,
            2 => (*slot).Biggest as i64,
            3 => (*slot).Damage.Raw as i64,
            4 => (*slot).Delay as i64,
            5 => (*slot).Start as i64,
            6 => (*slot).LoopStart as i64,
            7 => (*slot).LoopEnd as i64,
            8 => (*slot).Stages as i64,
            9 => (*slot).Loops as i64,
            10 => (*slot).Sound as i64,
            11 => (*slot).ChainTo as i64,
            12 => (*slot).VirtualStages as i64,
            13 => (*slot).VirtualScale as i64,
            14 => (*slot).VirtualAnim as i64,
            15 => (*slot).IsNormalized as i64,
            16 => (*slot).IsGroundLayer as i64,
            17 => (*slot).IsTranslucent as i64,
            18 => (*slot).IsWhiteTrans as i64,
            19 => (*slot).IsFlameThrower as i64,
            20 => (*slot).IsScorcher as i64,
            21 => (*slot).IsCraterForming as i64,
            22 => (*slot).IsSticky as i64,
            23 => (*slot).IsTheater as i64,
            24 => (*slot).IsFootprint as i64,
            25 => (*slot).IsSentient as i64,
            26 => (*slot).FixupCoord as i64,
            _ => -777,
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

pub fn anim_type_set_ininame(slot: *mut AnimTypeClass, name: *const std::ffi::c_char) {
    unsafe {
        if !slot.is_null() {
            (*slot).IniName = name;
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
        let c = &mut generated::StubMapCells_79_get_mut()[(cell as usize) & 0x3FFF];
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
        let c = &generated::StubMapCells_79_get()[(cell as usize) & 0x3FFF];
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
        let c = &generated::StubMapCells_79_get()[(cell as usize) & 0x3FFF];
        (c.TechnoFixture == techno) as i32
    }
}

// ---------------------------------------------------------------------------
// The typed anim. Allocation goes through the shipped pool operator new.
// ---------------------------------------------------------------------------

pub struct Anim {
    ptr: *mut AnimClass,
}

impl Anim {
    pub fn new(animnum: AnimType, coord: COORDINATE, timedelay: u8, loop_: i8) -> Anim {
        unsafe {
            let p = AnimClass::operator_new_5(std::mem::size_of::<AnimClass>()) as *mut AnimClass;
            if !p.is_null() {
                AnimClass::construct_2(p, animnum, coord, timedelay, loop_);
            }
            Anim { ptr: p }
        }
    }

    pub fn as_ptr(&self) -> *mut AnimClass {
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
                AnimClass::destroy(self.ptr);
                AnimClass::operator_delete(self.ptr as *mut std::ffi::c_void);
            }
            self.ptr = std::ptr::null_mut();
        }
    }

    pub fn ai(&mut self) {
        unsafe { AnimClass::AI(&mut *self.ptr) }
    }
    pub fn mark(&mut self, mark: MarkType) -> bool {
        unsafe { AnimClass::Mark(&mut *self.ptr, mark) }
    }
    pub fn draw_it(&self, x: i32, y: i32, window: WindowNumberType) {
        unsafe { AnimClass::Draw_It(&*self.ptr, x, y, window) }
    }
    pub fn render(&self, forced: bool) -> bool {
        unsafe { AnimClass::Render(self.ptr, forced) }
    }
    pub fn detach(&mut self, target: TARGET, all: bool) {
        unsafe { AnimClass::Detach(&mut *self.ptr, target, all) }
    }
    pub fn attach_to(&mut self, obj: *mut ObjectClass) {
        unsafe { AnimClass::Attach_To(self.ptr, obj) }
    }
    pub fn sort_above(&mut self, target: TARGET) {
        unsafe { AnimClass::Sort_Above(self.ptr, target) }
    }
    pub fn set_owner(&mut self, owner: HousesType) {
        unsafe { AnimClass::Set_Owner(&mut *self.ptr, owner) }
    }
    pub fn set_visible_flags(&mut self, flags: u32) {
        unsafe { AnimClass::Set_Visible_Flags(self.ptr, flags) }
    }
    pub fn get_visible_flags(&self) -> u32 {
        unsafe { AnimClass::Get_Visible_Flags(self.ptr.cast_const()) }
    }
    pub fn make_invisible(&mut self) {
        unsafe { AnimClass::Make_Invisible(self.ptr) }
    }
    pub fn make_visible(&mut self) {
        unsafe { AnimClass::Make_Visible(self.ptr) }
    }
    pub fn kill_at(&mut self, kill_time: u64) {
        unsafe { AnimClass::Kill_At(self.ptr, kill_time) }
    }
    pub fn sort_y(&self) -> COORDINATE {
        unsafe { AnimClass::Sort_Y(&*self.ptr) }
    }
    pub fn center_coord(&self) -> COORDINATE {
        unsafe { AnimClass::Center_Coord(&*self.ptr) }
    }
    pub fn in_which_layer(&self) -> LayerType {
        unsafe { AnimClass::In_Which_Layer(&*self.ptr) }
    }
    pub fn occupy_list(&self, a0: bool) -> *const i16 {
        unsafe { AnimClass::Occupy_List(&*self.ptr, a0) }
    }
    pub fn overlap_list(&self) -> *const i16 {
        unsafe { AnimClass::Overlap_List(&*self.ptr) }
    }
    pub fn start(&mut self) {
        unsafe { AnimClass::Start(self.ptr) }
    }
    pub fn middle(&mut self) {
        unsafe { AnimClass::Middle(self.ptr) }
    }
    pub fn chain(&mut self) {
        unsafe { AnimClass::Chain(self.ptr) }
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
    pub fn xobject(&self) -> TARGET {
        unsafe { (*self.ptr).xObject }
    }
    pub fn set_xobject(&mut self, v: TARGET) {
        unsafe { (*self.ptr).xObject = v }
    }
    pub fn sort_target(&self) -> TARGET {
        unsafe { (*self.ptr).SortTarget }
    }
    pub fn owner_house(&self) -> HousesType {
        unsafe { (*self.ptr).OwnerHouse }
    }
    pub fn set_owner_house(&mut self, v: HousesType) {
        unsafe { (*self.ptr).OwnerHouse = v }
    }
    pub fn loops(&self) -> i8 {
        unsafe { (*self.ptr).Loops }
    }
    pub fn set_loops(&mut self, v: i8) {
        unsafe { (*self.ptr).Loops = v }
    }
    pub fn is_to_delete(&self) -> bool {
        unsafe { (*self.ptr).IsToDelete != 0 }
    }
    pub fn is_brand_new(&self) -> bool {
        unsafe { (*self.ptr).IsBrandNew != 0 }
    }
    pub fn is_invisible(&self) -> bool {
        unsafe { (*self.ptr).IsInvisible != 0 }
    }
    pub fn visible_flags(&self) -> u32 {
        unsafe { (*self.ptr).VisibleFlags }
    }
    pub fn set_visible_flags_raw(&mut self, v: u32) {
        unsafe { (*self.ptr).VisibleFlags = v }
    }
    pub fn delay(&self) -> i32 {
        unsafe { (*self.ptr).Delay }
    }
    pub fn set_delay(&mut self, v: i32) {
        unsafe { (*self.ptr).Delay = v }
    }
    pub fn accum_raw(&self) -> u32 {
        unsafe { (*self.ptr).Accum.Raw }
    }
    pub fn set_accum_raw(&mut self, v: u32) {
        unsafe { (*self.ptr).Accum.Raw = v }
    }
    pub fn attach_layer(&self) -> LayerType {
        unsafe { (*self.ptr).AttachLayer }
    }
    pub fn virtual_anim_target(&self) -> TARGET {
        unsafe { (*self.ptr).VirtualAnimTarget }
    }
    pub fn set_virtual_anim_target(&mut self, v: TARGET) {
        unsafe { (*self.ptr).VirtualAnimTarget = v }
    }
    pub fn kill_time(&self) -> u64 {
        unsafe { (*self.ptr).KillTime }
    }
    pub fn stage(&self) -> i32 {
        unsafe { (*self.ptr).Stage.Stage as i32 }
    }
    pub fn rate(&self) -> i32 {
        unsafe { (*self.ptr).Stage.Rate }
    }
    pub fn stage_timer(&self) -> u64 {
        unsafe { CDTimerClass_FrameTimerClass_::Value(&raw const (*self.ptr).Stage.Timer) }
    }
    pub fn set_stage(&mut self, v: i32) {
        unsafe { (*self.ptr).Stage.Stage = v as u32 }
    }
    pub fn set_rate(&mut self, v: i32) {
        unsafe { StageClass::Set_Rate(&raw mut (*self.ptr).Stage, v) }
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
    pub fn is_to_display(&self) -> bool {
        unsafe { (*self.ptr).IsToDisplay != 0 }
    }
    pub fn anim_type(&self) -> AnimType {
        unsafe { AnimClass::to_AnimType(self.ptr.cast_const()) }
    }
    pub fn class_is_valid(&self) -> bool {
        unsafe { (*self.ptr).Class.Ptr != std::ptr::null_mut() }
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

impl Drop for Anim {
    fn drop(&mut self) {
        self.free_if_active();
    }
}

impl Default for Anim {
    fn default() -> Self {
        Anim::new(ANIM_NONE, 0, 0, 1)
    }
}

// ---------------------------------------------------------------------------
// C ABI, the shape `cpp/harness/bullet_diff.cpp` drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_make(
    animnum: i32,
    coord: u32,
    timedelay: i32,
    loop_: i32,
) -> *mut AnimClass {
    let a = Anim::new(
        std::mem::transmute(animnum as i8),
        coord,
        timedelay as u8,
        loop_ as i8,
    );
    let p = a.as_ptr();
    std::mem::forget(a);
    p
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_free(f: *mut AnimClass) {
    unsafe {
        if !f.is_null() && (*f).IsActive != 0 {
            AnimClass::destroy(f);
            AnimClass::operator_delete(f as *mut std::ffi::c_void);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_init() {
    init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_ai(f: *mut AnimClass) {
    unsafe { AnimClass::AI(&mut *f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_mark(f: *mut AnimClass, mark: i32) -> i32 {
    unsafe { AnimClass::Mark(&mut *f, std::mem::transmute(mark as u8)) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_occupy_list(f: *const AnimClass, a0: i32) -> *const i16 {
    unsafe { AnimClass::Occupy_List(&*f, a0 != 0) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_draw_it(f: *const AnimClass, x: i32, y: i32, window: i32) {
    unsafe { AnimClass::Draw_It(&*f, x, y, std::mem::transmute(window as u8)) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_detach(f: *mut AnimClass, target: i32, all: i32) {
    unsafe { AnimClass::Detach(&mut *f, target, all != 0) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_render(f: *const AnimClass, forced: i32) -> i32 {
    unsafe { AnimClass::Render(f as *mut AnimClass, forced != 0) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_attach_to(f: *mut AnimClass, obj: *mut ObjectClass) {
    unsafe { AnimClass::Attach_To(f, obj) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_sort_above(f: *mut AnimClass, target: i32) {
    unsafe { AnimClass::Sort_Above(f, target) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_owner(f: *mut AnimClass, owner: i32) {
    unsafe { AnimClass::Set_Owner(&mut *f, std::mem::transmute(owner as i8)) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_visible_flags(f: *mut AnimClass, flags: u32) {
    unsafe { AnimClass::Set_Visible_Flags(f, flags) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_get_visible_flags(f: *const AnimClass) -> u32 {
    unsafe { AnimClass::Get_Visible_Flags(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_make_invisible(f: *mut AnimClass) {
    unsafe { AnimClass::Make_Invisible(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_make_visible(f: *mut AnimClass) {
    unsafe { AnimClass::Make_Visible(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_kill_at(f: *mut AnimClass, kill_time: u64) {
    unsafe { AnimClass::Kill_At(f, kill_time) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_center_coord(f: *const AnimClass) -> u32 {
    unsafe { AnimClass::Center_Coord(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_sort_y(f: *const AnimClass) -> u32 {
    unsafe { AnimClass::Sort_Y(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_in_which_layer(f: *const AnimClass) -> i32 {
    unsafe { AnimClass::In_Which_Layer(&*f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_overlap_list(f: *const AnimClass) -> *const i16 {
    unsafe { AnimClass::Overlap_List(&*f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_start(f: *mut AnimClass) {
    unsafe { AnimClass::Start(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_middle(f: *mut AnimClass) {
    unsafe { AnimClass::Middle(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_chain(f: *mut AnimClass) {
    unsafe { AnimClass::Chain(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_coord(f: *const AnimClass) -> u32 {
    unsafe { (*f).Coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_coord(f: *mut AnimClass, v: u32) {
    unsafe { (*f).Coord = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_height(f: *const AnimClass) -> i32 {
    unsafe { (*f).Height }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_height(f: *mut AnimClass, v: i32) {
    unsafe { (*f).Height = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_is_active(f: *const AnimClass) -> i32 {
    unsafe { ((*f).IsActive != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_active(f: *mut AnimClass, v: i32) {
    unsafe { (*f).IsActive = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_rtti(f: *const AnimClass) -> i32 {
    unsafe { (*f).RTTI as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_id(f: *const AnimClass) -> i32 {
    unsafe { (*f).ID }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_xobject(f: *const AnimClass) -> i32 {
    unsafe { (*f).xObject }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_xobject(f: *mut AnimClass, v: i32) {
    unsafe { (*f).xObject = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_sort_target(f: *const AnimClass) -> i32 {
    unsafe { (*f).SortTarget }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_owner_house(f: *const AnimClass) -> i32 {
    unsafe { (*f).OwnerHouse as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_owner_house(f: *mut AnimClass, v: i32) {
    unsafe { (*f).OwnerHouse = std::mem::transmute(v as i8) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_loops(f: *const AnimClass) -> i32 {
    unsafe { (*f).Loops as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_loops(f: *mut AnimClass, v: i32) {
    unsafe { (*f).Loops = v as i8 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_is_to_delete(f: *const AnimClass) -> i32 {
    unsafe { (((*f).IsToDelete) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_is_to_delete(f: *mut AnimClass, v: i32) {
    unsafe { (*f).IsToDelete = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_is_brand_new(f: *const AnimClass) -> i32 {
    unsafe { (((*f).IsBrandNew) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_is_invisible(f: *const AnimClass) -> i32 {
    unsafe { (((*f).IsInvisible) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_visible_flags(f: *const AnimClass) -> u32 {
    unsafe { (*f).VisibleFlags }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_visible_flags_raw(f: *mut AnimClass, v: u32) {
    unsafe { (*f).VisibleFlags = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_delay(f: *const AnimClass) -> i32 {
    unsafe { (*f).Delay }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_delay(f: *mut AnimClass, v: i32) {
    unsafe { (*f).Delay = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_accum_raw(f: *const AnimClass) -> u32 {
    unsafe { (*f).Accum.Raw }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_accum_raw(f: *mut AnimClass, v: u32) {
    unsafe { (*f).Accum.Raw = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_attach_layer(f: *const AnimClass) -> i32 {
    unsafe { (*f).AttachLayer as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_virtual_anim_target(f: *const AnimClass) -> i32 {
    unsafe { (*f).VirtualAnimTarget }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_virtual_anim_target(f: *mut AnimClass, v: i32) {
    unsafe { (*f).VirtualAnimTarget = v }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_kill_time(f: *const AnimClass) -> u64 {
    unsafe { (*f).KillTime }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_stage(f: *const AnimClass) -> i32 {
    unsafe { (*f).Stage.Stage as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_stage(f: *mut AnimClass, v: i32) {
    unsafe { (*f).Stage.Stage = v as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_rate(f: *const AnimClass) -> i32 {
    unsafe { (*f).Stage.Rate }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_rate(f: *mut AnimClass, v: i32) {
    unsafe { StageClass::Set_Rate(&raw mut (*f).Stage, v) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_stage_timer(f: *const AnimClass) -> u64 {
    unsafe { CDTimerClass_FrameTimerClass_::Value(&raw const (*f).Stage.Timer) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_is_down(f: *const AnimClass) -> i32 {
    unsafe { (((*f).IsDown) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_is_down(f: *mut AnimClass, v: i32) {
    unsafe { (*f).IsDown = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_is_in_limbo(f: *const AnimClass) -> i32 {
    unsafe { (((*f).IsInLimbo) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_is_in_limbo(f: *mut AnimClass, v: i32) {
    unsafe { (*f).IsInLimbo = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_is_to_display(f: *const AnimClass) -> i32 {
    unsafe { (((*f).IsToDisplay) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_anim_type(f: *const AnimClass) -> i32 {
    unsafe { AnimClass::to_AnimType(f) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_class_is_valid(f: *const AnimClass) -> i32 {
    unsafe { ((*f).Class.Ptr != std::ptr::null_mut()) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_image_data(f: *const AnimClass) -> usize {
    unsafe { ObjectClass::Get_Image_Data(f as *const ObjectClass) as usize }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_image_data(f: *mut AnimClass, image: usize) {
    unsafe { (*f).StubTypeObj.ImageData = image as *const std::ffi::c_void }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_frame() -> i32 {
    frame()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_frame(v: i32) {
    set_frame(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_game_active() -> i32 {
    game_active() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_game_active(v: i32) {
    set_game_active(v != 0)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_scenario_init() -> i32 {
    scenario_init()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_pool_allocate_calls() -> i32 {
    pool_allocate_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_pool_free_calls() -> i32 {
    pool_free_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_pool_free_all_calls() -> i32 {
    pool_free_all_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_pool_id(f: *const AnimClass) -> i32 {
    pool_id(f)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_anim_allocate_calls() -> i32 {
    anim_allocate_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_anim_free_calls() -> i32 {
    anim_free_calls()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_random_pick_calls() -> i32 {
    random_pick_calls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_make(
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
pub unsafe extern "C" fn cnc_anim_house_free(h: *mut HouseClass) {
    unsafe { free_house(h) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_is_human(h: *const HouseClass) -> i32 {
    unsafe { (((*h).IsHuman) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_is_gps(h: *const HouseClass) -> i32 {
    unsafe { (((*h).IsGPSActive) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_set_gps(h: *mut HouseClass, v: i32) {
    unsafe { (*h).IsGPSActive = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_is_visionary(h: *const HouseClass) -> i32 {
    unsafe { (((*h).IsVisionary) != 0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_set_visionary(h: *mut HouseClass, v: i32) {
    unsafe { (*h).IsVisionary = (v != 0) as u32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_type(h: *const HouseClass) -> i32 {
    unsafe { (*(*h).Class).House as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_type_make(
    image: usize,
    sentient: i32,
    footprint: i32,
) -> *mut TechnoTypeClass {
    make_techno_type(image, sentient != 0, footprint != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_type_free(t: *mut TechnoTypeClass) {
    unsafe { free_techno_type(t) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_make(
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
pub unsafe extern "C" fn cnc_anim_techno_free(o: *mut TechnoClass) {
    unsafe { free_techno(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_set_damage_result(o: *mut TechnoClass, result: i32) {
    unsafe { (*(o as *mut ObjectClass)).DamageResult = std::mem::transmute(result as u8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_take_damage_calls(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).TakeDamageCalls }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_last_damage(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).LastDamage }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_strength(o: *const TechnoClass) -> i32 {
    unsafe { (*(o as *const ObjectClass)).Strength as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_infantry_type_make(
    is_dog: i32,
    speed: i32,
) -> *mut InfantryTypeClass {
    make_infantry_type(is_dog != 0, std::mem::transmute(speed as i8))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_infantry_type_free(t: *mut InfantryTypeClass) {
    unsafe { free_infantry_type(t) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_infantry_make(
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
pub unsafe extern "C" fn cnc_anim_infantry_free(o: *mut InfantryClass) {
    unsafe { free_infantry(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_infantry_set_unlimbo_result(o: *mut InfantryClass, v: i32) {
    unsafe { (*o).StubUnlimboResult = v != 0 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_infantry_set_mark_result(o: *mut InfantryClass, v: i32) {
    unsafe { (*o).MarkResult = v != 0 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_infantry_set_was_selected(o: *mut InfantryClass, v: i32) {
    unsafe { (*o).WasSelected = (v != 0) as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_infantry_get(o: *const InfantryClass, field: i32) -> i64 {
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
pub unsafe extern "C" fn cnc_anim_aircraft_make(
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
pub unsafe extern "C" fn cnc_anim_aircraft_free(o: *mut AircraftClass) {
    unsafe { free_aircraft(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_vessel_make(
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
pub unsafe extern "C" fn cnc_anim_vessel_free(o: *mut VesselClass) {
    unsafe { free_vessel(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_building_make(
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
pub unsafe extern "C" fn cnc_anim_building_free(o: *mut BuildingClass) {
    unsafe { free_building(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_type_slot(id: i32) -> *mut AnimTypeClass {
    anim_type_slot(id)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_type_set_field(slot: *mut AnimTypeClass, field: i32, value: i64) {
    anim_type_set_field(slot, field, value)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_type_get_field(slot: *const AnimTypeClass, field: i32) -> i64 {
    anim_type_get_field(slot, field)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_type_set_image(slot: *mut AnimTypeClass, image: usize) {
    anim_type_set_image(slot, image)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_type_set_ininame(
    slot: *mut AnimTypeClass,
    name: *const std::ffi::c_char,
) {
    anim_type_set_ininame(slot, name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_cell_set(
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
pub unsafe extern "C" fn cnc_anim_cell_get(cell: i32, field: i32) -> i64 {
    cell_get(cell, field)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_cell_techno_is(cell: i32, techno: *mut TechnoClass) -> i32 {
    cell_techno_is(cell, techno)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_cell_clear(cell: i32) {
    unsafe {
        let c = &mut generated::StubMapCells_79_get_mut()[(cell as usize) & 0x3FFF];
        *c = CellClass::default();
        c.OverrideLand = std::mem::transmute(-1i8);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_nearby_result(cell: i32) {
    unsafe { (*generated::Map_84_get_mut()).NearbyResult = cell as i16 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_radar_active(v: i32) {
    unsafe { (*generated::Map_84_get_mut()).RadarActive = v != 0 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_coord_to_pixel(result: i32, x: i32, y: i32) {
    unsafe {
        let m = generated::Map_84_get_mut();
        (*m).CoordToPixelResult = result != 0;
        (*m).PixelX = x;
        (*m).PixelY = y;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_closest_result(coord: u32) {
    unsafe { (*generated::Map_84_get_mut()).ClosestResult = coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_map_get(field: i32) -> i64 {
    unsafe {
        let m = generated::Map_84_get();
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
            21 => m.LastSightCell as i64,
            22 => m.LastSightRange as i64,
            23 => m.LastSightIncremental as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_map_remove_obj_is(expected: *const ObjectClass) -> i32 {
    (map().LastRemoveObj == expected) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_map_submit_obj_is(expected: *const ObjectClass) -> i32 {
    (map().LastSubmitObj == expected) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_rule(atom_damage: i32, drop_zone_radius: i32) {
    set_rule(atom_damage, drop_zone_radius)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_session_type(t: i32) {
    set_session_type(t)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_session_type() -> i32 {
    session_type()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_player_ptr(h: *mut HouseClass) {
    set_player_ptr(h)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_register(obj: *mut ObjectClass) {
    register_object(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_unregister(obj: *mut ObjectClass) {
    unregister_object(obj)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_reset_registry() {
    reset_registry()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_explosion_victim(v: *mut std::ffi::c_void) {
    set_explosion_victim(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_combat_anim(anim: i32) {
    set_combat_anim(anim)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_logic_clear() {
    unsafe {
        let l = generated::Logic_85_get_mut();
        (*l).CountVal = 0;
        for i in 0..64 {
            (*l).Items[i] = std::ptr::null_mut();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_logic_add(obj: *mut ObjectClass) {
    unsafe {
        let l = generated::Logic_85_get_mut();
        LogicStub::Submit(l, obj);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_logic_count() -> i32 {
    logic().CountVal
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_logic_submit_calls() -> i32 {
    logic().SubmitCalls
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_logic_delete_calls() -> i32 {
    logic().DeleteCalls
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_draw_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::DrawShapeCalls_90_get() as i64,
            1 => *generated::DrawShapeLastX_91_get() as i64,
            2 => *generated::DrawShapeLastY_92_get() as i64,
            3 => *generated::DrawShapeLastNum_93_get() as i64,
            4 => *generated::DrawShapeLastWindow_94_get() as i64,
            5 => *generated::DrawShapeLastFlags_95_get() as i64,
            6 => *generated::DrawShapeLastShape_96_get() as usize as i64,
            _ => -777,
        }
    }
}

fn ptr_kind(p: *const std::ffi::c_void) -> i64 {
    unsafe {
        if p.is_null() {
            0
        } else if p as usize == generated::UnitShadow_81_get().as_ptr() as usize {
            1
        } else if p as usize == generated::FadingShade_80_get().as_ptr() as usize {
            2
        } else {
            3
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_draw_fading_kind() -> i64 {
    unsafe { ptr_kind(*generated::DrawShapeLastFading_97_get()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_draw_ghost_kind() -> i64 {
    unsafe { ptr_kind(*generated::DrawShapeLastGhost_98_get()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_draw_obj_is(expected: *const ObjectClass) -> i32 {
    unsafe { ((*generated::DrawShapeLastObj_99_get()) == expected) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_explosion_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::ExplosionCalls_100_get() as i64,
            1 => *generated::ExplosionLastCoord_101_get() as i64,
            2 => *generated::ExplosionLastStrength_102_get() as i64,
            3 => *generated::ExplosionLastWarhead_103_get() as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_explosion_source_is(expected: *mut TechnoClass) -> i32 {
    unsafe { ((*generated::ExplosionLastSource_104_get()) == expected) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_glyphx_calls() -> i32 {
    unsafe { *generated::GlyphXPrintCalls_105_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_shorten_calls() -> i32 {
    unsafe { *generated::ShortenCalls_137_get() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_anim_count() -> i32 {
    unsafe { AnimPoolClass::Count(&*anims()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_pool_count() -> i32 {
    unsafe { AnimPoolClass::Count(&*anims()) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_pool_ptr(index: i32) -> *mut AnimClass {
    unsafe { AnimPoolClass::Ptr(&*anims(), index) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_anim_ptr(index: i32) -> *mut AnimClass {
    unsafe { AnimPoolClass::Ptr(&*anims(), index) }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_anim_get(index: i32, field: i32) -> i64 {
    unsafe {
        let a = AnimPoolClass::Ptr(&*anims(), index);
        if a.is_null() {
            return -777;
        }
        match field {
            0 => AnimClass::to_AnimType(a.cast_const()) as i64,
            1 => (*a).Coord as i64,
            2 => (*a).OwnerHouse as i64,
            3 => (*a).SortTarget as i64,
            4 => (*a).xObject as i64,
            5 => (*a).Loops as i64,
            6 => (*a).IsToDelete as i64,
            7 => (*a).IsBrandNew as i64,
            8 => (*a).IsInvisible as i64,
            9 => (*a).Delay as i64,
            10 => (*a).Stage.Stage as i64,
            11 => (*a).Stage.Rate as i64,
            12 => (*a).VirtualAnimTarget as i64,
            13 => (*a).AttachLayer as i64,
            14 => (*a).IsActive as i64,
            15 => (*a).Height as i64,
            16 => (*a).VisibleFlags as i64,
            17 => (*a).KillTime as i64,
            18 => (*a).Accum.Raw as i64,
            19 => (*a).ID as i64,
            _ => -777,
        }
    }
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(FLIGHT_LEVEL, 256);
    assert_eq!(RTTI_ANIM, 3);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_obj_get(f: *const AnimClass, field: i32) -> i64 {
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
pub unsafe extern "C" fn cnc_anim_set_enter_cell_result(f: *mut AnimClass, v: i32) {
    unsafe { (*(f as *mut ObjectClass)).EnterCellResult = std::mem::transmute(v as u8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_body_shape(index: i32, v: i32) {
    unsafe { generated::BodyShape_88_get_mut()[index as usize] = v as i16 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_anim_make(anim_type: i32, coord: u32) -> *mut AnimClass {
    unsafe {
        let p = AnimClass::operator_new_5(std::mem::size_of::<AnimClass>()) as *mut AnimClass;
        if !p.is_null() {
            AnimClass::construct_2(p, std::mem::transmute(anim_type as i8), coord, 0, 1);
        }
        p
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_build_target(kind: i32, value: i32) -> i32 {
    unsafe { generated::Build_Target_6(std::mem::transmute(kind as u8), value) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_as_target_coord(coord: u32) -> i32 {
    unsafe { generated::As_Target_158(coord) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_as_target_cell(cell: i32) -> i32 {
    unsafe { generated::As_Target_157(cell as i16) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_as_coord(target: i32) -> u32 {
    unsafe { generated::As_Coord_78(target) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_set_coord(o: *mut TechnoClass, coord: u32) {
    unsafe { (*(o as *mut ObjectClass)).Coord = coord }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_set_height(o: *mut TechnoClass, height: i32) {
    unsafe { (*(o as *mut ObjectClass)).Height = height }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_techno_set_strength(o: *mut TechnoClass, strength: i32) {
    unsafe { (*(o as *mut ObjectClass)).Strength = strength as i16 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_set_type(h: *mut HouseClass, house_type: i32) {
    unsafe { (*(*h).Class).House = std::mem::transmute(house_type as i8) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_set_human(h: *mut HouseClass, v: i32) {
    unsafe { (*h).IsHuman = (v != 0) as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_map_set_last_layers(layer: i32) {
    unsafe {
        let m = generated::Map_84_get_mut();
        (*m).LastRemoveLayer = std::mem::transmute(layer as i8);
        (*m).LastSubmitLayer = std::mem::transmute(layer as i8);
    }
}

// ---------------------------------------------------------------------------
// Anim-unit free functions + recorder fixtures.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_anim_from_name(name: *const std::ffi::c_char) -> i32 {
    unsafe { generated::Anim_From_Name_131(name) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_shorten_attached(obj: *mut ObjectClass) {
    unsafe { generated::Shorten_Attached_Anims_87(obj) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_do_atom_damage(ownerhouse: i32, cell: i32) {
    unsafe { AnimClass::Do_Atom_Damage(std::mem::transmute(ownerhouse as i8), cell as i16) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_sound_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::SoundEffectCalls_164_get() as i64,
            1 => *generated::SoundLastSound_165_get() as i64,
            2 => *generated::SoundLastCoord_166_get() as i64,
            _ => -777,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_percent_set(v: i32) {
    unsafe { *generated::PercentChanceFixture_169_get_mut() = v != 0 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_percent_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::PercentChanceCalls_167_get() as i64,
            1 => *generated::PercentChanceLast_168_get() as i64,
            2 => *generated::PercentChanceFixture_169_get() as i64,
            _ => -777,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_shake_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::ShakeScreenCalls_170_get() as i64,
            1 => *generated::ShakeScreenLast_171_get() as i64,
            _ => -777,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_widearea_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::WideAreaCalls_172_get() as i64,
            1 => *generated::WideAreaLastCoord_173_get() as i64,
            2 => *generated::WideAreaLastRadius_174_get() as i64,
            3 => *generated::WideAreaLastDamage_175_get() as i64,
            4 => *generated::WideAreaLastWarhead_177_get() as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_widearea_source_is(expected: *mut TechnoClass) -> i32 {
    unsafe { ((*generated::WideAreaLastSource_176_get()) == expected) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_filetime_set(lo: u32, hi: u32) {
    unsafe {
        *generated::FileTimeLowFixture_183_get_mut() = lo as u64;
        *generated::FileTimeHighFixture_184_get_mut() = hi as u64;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_filetime_calls() -> i32 {
    unsafe { *generated::FileTimeCalls_182_get() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_buildframe_set(count: i32, height: i32) {
    unsafe {
        *generated::BuildFrameCountFixture_179_get_mut() = count;
        *generated::BuildFrameHeightFixture_181_get_mut() = height;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_buildframe_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::BuildFrameCountCalls_178_get() as i64,
            1 => *generated::BuildFrameHeightCalls_180_get() as i64,
            _ => -777,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_smudge_get(field: i32) -> i64 {
    unsafe {
        match field {
            0 => *generated::AllocateCalls_107_get() as i64,
            1 => *generated::FreeCalls_108_get() as i64,
            2 => *generated::CtorCalls_109_get() as i64,
            3 => *generated::LastType_110_get() as i64,
            4 => *generated::LastCoord_111_get() as i64,
            _ => -777,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_smudge_reset() {
    unsafe { SmudgeClass::Reset() }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_smudge_live_count() -> i32 {
    unsafe { SmudgeClass::LiveCount() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_normalize_delay_calls() -> i32 {
    unsafe { (*generated::Options_117_get()).Normalize_Delay_Calls }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_game_speed(v: i32) {
    set_game_speed(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_game_speed() -> i32 {
    game_speed()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_is_theater_shape() -> i32 {
    is_theater_shape() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_house_pointer(h: *mut HouseClass) {
    unsafe { *generated::HousePointerFixture_163_get_mut() = h }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_pointer_is(expected: *mut HouseClass) -> i32 {
    unsafe { ((*generated::HousePointerFixture_163_get()) == expected) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_set_gold_remap(ptr: usize) {
    unsafe {
        (*generated::ColorRemaps_118_get_mut())[0].RemapTable = ptr as *const std::ffi::c_void
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_gold_remap_is(expected: usize) -> i32 {
    unsafe { ((*generated::ColorRemaps_118_get())[0].RemapTable as usize == expected) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_map_sight_house_is(expected: *mut HouseClass) -> i32 {
    (map().LastSightHouse == expected) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_house_set_remap(h: *mut HouseClass, ptr: usize) {
    unsafe { (*h).RemapTableValue = ptr as *const std::ffi::c_void }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_map_reset_sight() {
    let m = map();
    m.LastSightCell = 0;
    m.LastSightRange = 0;
    m.LastSightHouse = std::ptr::null_mut();
    m.LastSightIncremental = false;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_cell_set_tiberium(cell: i32, level: i32) {
    unsafe {
        generated::StubMapCells_79_get_mut()[(cell as usize) & 0x3FFF].TiberiumLevel = level;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_obj_coord(f: *const ObjectClass) -> u32 {
    unsafe { (*f).Coord }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_obj_height(f: *const ObjectClass) -> i32 {
    unsafe { (*f).Height }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_obj_layer(f: *const ObjectClass) -> i32 {
    unsafe { ObjectClass::In_Which_Layer(f) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_anim_obj_is_active(f: *const ObjectClass) -> i32 {
    unsafe { ((*f).IsActive != 0) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_anim_operator_new(size: usize) -> *mut std::ffi::c_void {
    unsafe { AnimClass::operator_new_5(size) }
}
