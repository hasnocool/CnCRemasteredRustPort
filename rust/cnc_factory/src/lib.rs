//! `FactoryClass` — `REDALERT/FACTORY.CPP`, translated.
//!
//! The production head: a pool-backed factory that breaks a unit's cost into
//! 54 installments, charges the owning house one installment per animation
//! step, and suspends when the step count is reached. The unit's jobs:
//!
//! * Construction stamps the pool ID and starts at stage 0, rate 0,
//!   balance 0, `IsSuspended(false)` and no special item (`SPC_NONE`); the
//!   destructor abandons in-progress
//!   production (with refund) only while the game is active.
//! * `Set(type, house)` abandons any current work, creates the object
//!   through the type, and charges `Cost_Of() * house.CostBias` split over
//!   the 54 steps; a non-human house's building starts flagged to rebuild.
//!   `Set(object)` instead files an already-built object as completed.
//! * `Start` resumes a suspended factory when the house is human or can
//!   cover one tick, at `Bound(Time_To_Build / 54, 1, 255)` frames per step.
//! * `AI`, once per frame, lets the stage timer fire steps: each step costs
//!   `min(Cost_Per_Tick, Balance)`; a house that cannot cover the tick steps
//!   the stage back down instead of spending. At stage 54 the factory
//!   suspends and spends whatever balance remains.
//! * `Abandon` refunds the spent part (`Cost*CostBias - Balance`) to the
//!   factory's house, deletes the object between `ScenarioInit` increments,
//!   and resets to idle. `Completed` merely releases a finished object.
//!
//! The closure is carried by `cpp/extracted/factory/factorystub.h`: the
//! shipped `StageClass` bodies over the flattened countdown timer, the
//! HouseClass money surface with the shipped Tiberium-first draw, the
//! TechnoTypeClass/TechnoClass recorders (the delete in `Abandon` is counted
//! by a class `operator delete` that does not free), and the 16-slot
//! `Factories` pool recorder. The unit itself is translated unchanged; the
//! rewrites are the recorder seam and the restorations in
//! `tools/patch_factory_output.py` (the Stage base prefix, the default
//! constructor and destructor, and the recorded delete).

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
    fixed, CDTimerClass_FrameTimerClass_, FactoryClass, FactoryPoolClass, HouseClass,
    HouseTypeClass, HousesType, RTTIType, SpecialWeaponType, StageClass, TechnoClass,
    TechnoTypeClass,
};

/// `FactoryClass::STEP_COUNT` — production steps per item.
pub const STEP_COUNT: i32 = 54;
/// `SpecialWeaponType::SPC_NONE`.
pub const SPC_NONE: i32 = -1;
/// `RTTIType::RTTI_FACTORY`.
pub const RTTI_FACTORY: RTTIType = generated::RTTIType_RTTI_FACTORY;
/// `RTTIType::RTTI_BUILDING`.
pub const RTTI_BUILDING: RTTIType = generated::RTTIType_RTTI_BUILDING;
/// `RTTIType::RTTI_NONE`.
pub const RTTI_NONE: RTTIType = generated::RTTIType_RTTI_NONE;
/// `RTTIType::RTTI_UNIT`.
pub const RTTI_UNIT: RTTIType = generated::RTTIType_RTTI_UNIT;
/// `HousesType::HOUSE_NONE`.
pub const HOUSE_NONE: HousesType = generated::HousesType_HOUSE_NONE;

// ---------------------------------------------------------------------------
// Process-wide state the unit reads: the frame clock, the game-active flag,
// the scenario-init guard, and the Factories pool.
// ---------------------------------------------------------------------------

/// The game's frame counter, which the stage timer is measured against.
pub fn frame() -> i32 {
    unsafe { *generated::Frame_0_get() }
}

/// Advance the game's frame counter, the way the game's own loop does.
pub fn set_frame(frame: i32) {
    unsafe { *generated::Frame_0_get_mut() = frame }
}

/// `GameActive` (`EXTERNS.H:313`): the destructor abandons only while true.
pub fn game_active() -> bool {
    unsafe { *generated::GameActive_1_get() }
}

pub fn set_game_active(active: bool) {
    unsafe { *generated::GameActive_1_get_mut() = active }
}

/// `ScenarioInit` (`EXTERNS.H:315`): Abandon brackets its delete with it.
pub fn scenario_init() -> i32 {
    unsafe { *generated::ScenarioInit_2_get() }
}

pub fn set_scenario_init(value: i32) {
    unsafe { *generated::ScenarioInit_2_get_mut() = value }
}

/// The `Factories` pool recorder.
pub fn factories() -> &'static mut FactoryPoolClass {
    unsafe { generated::Factories_7_get_mut() }
}

/// The pool's 1-based slot index for `ptr`, 0 off-pool.
pub fn pool_id(ptr: *const FactoryClass) -> i32 {
    unsafe { FactoryPoolClass::ID(&*factories(), ptr) }
}

pub fn pool_allocate_calls() -> i32 {
    factories().AllocateCalls
}

pub fn pool_free_calls() -> i32 {
    factories().FreeCalls
}

pub fn pool_free_all_calls() -> i32 {
    factories().FreeAllCalls
}

/// `FactoryClass::Init` — free every factory slot.
pub fn init() {
    unsafe { FactoryClass::Init() }
}

// ---------------------------------------------------------------------------
// Fixture recorders. The C++ harness builds the same fixtures through the
// stub classes; these constructors preset exactly the fields the shipped
// runtime would have produced.
// ---------------------------------------------------------------------------

/// A `fixed` whole number (fraction zero), the `CostBias` fixture spelling.
pub fn fixed_whole(value: i32) -> fixed {
    let mut f: fixed = unsafe { std::mem::zeroed() };
    unsafe { fixed::construct_1(&raw mut f, value) };
    f
}

/// The raw 16.16 word of a `fixed`.
pub fn fixed_raw(value: &fixed) -> u32 {
    value.Raw
}

/// A house with the given money, human flag, cost bias and house type.
pub fn make_house(
    is_human: bool,
    tiberium: i32,
    credits: i32,
    cost_bias_whole: i32,
    house: HousesType,
) -> *mut HouseClass {
    unsafe {
        let ty = Box::leak(Box::new(std::mem::zeroed::<HouseTypeClass>()));
        HouseTypeClass::construct_1(ty, house);
        let h = Box::new(HouseClass::default());
        let h = Box::leak(h);
        (*h).Class = ty;
        (*h).CostBias = fixed_whole(cost_bias_whole);
        (*h).IsHuman = is_human as u32;
        (*h).Tiberium = tiberium;
        (*h).Credits = credits;
        (*h).CreditsSpent = 0;
        h
    }
}

/// Release a house fixture (and its type).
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

/// A techno type with the given cost/build time and the object its
/// `Create_One_Of` recorder hands out (null for "creation fails").
pub fn make_techno_type(
    cost: i32,
    build_time: i32,
    created: *mut TechnoClass,
) -> *mut TechnoTypeClass {
    let t = Box::leak(Box::new(TechnoTypeClass::default()));
    (*t).Cost = cost;
    (*t).BuildTime = build_time;
    (*t).CreatedObject = created;
    (*t).CreateCalls = 0;
    (*t).LastCreateHouse = std::ptr::null_mut();
    (*t).TimeCalls = 0;
    (*t).LastBuildHouse = HOUSE_NONE;
    t
}

/// Release a techno type fixture.
pub unsafe fn free_techno_type(t: *mut TechnoTypeClass) {
    unsafe {
        if !t.is_null() {
            let _ = Box::from_raw(t);
        }
    }
}

/// A techno object belonging to `house` of type `ty` and rtti `rtti`.
pub fn make_techno(
    house: *mut HouseClass,
    ty: *const TechnoTypeClass,
    rtti: RTTIType,
) -> *mut TechnoClass {
    unsafe {
        let o = Box::leak(Box::new(std::mem::zeroed::<TechnoClass>()));
        (*o).House = house;
        (*o).PurchasePrice = 0;
        (*o).Type = ty;
        (*o).RTTI = rtti;
        (*o).IsToRebuild = false;
        (*o).DeletedCount = 0;
        o
    }
}

/// Release a techno fixture. (Abandon's recorded delete does not free; this
/// is only for fixture teardown outside the unit under test.)
pub unsafe fn free_techno(o: *mut TechnoClass) {
    unsafe {
        if !o.is_null() {
            let _ = Box::from_raw(o);
        }
    }
}

// ---------------------------------------------------------------------------
// The typed factory. Allocation goes through the shipped pool operator new,
// so the ID stamp and IsActive flag are the unit's own doing.
// ---------------------------------------------------------------------------

pub struct Factory {
    ptr: *mut FactoryClass,
}

impl Factory {
    /// `new FactoryClass()` through the pool: allocation, then the shipped
    /// default constructor. Null when the pool is exhausted.
    pub fn new() -> Factory {
        unsafe {
            let p = FactoryClass::operator_new_4(std::mem::size_of::<FactoryClass>())
                as *mut FactoryClass;
            if !p.is_null() {
                FactoryClass::construct_default(p);
            }
            Factory { ptr: p }
        }
    }

    /// The raw pointer, for the C ABI and fixture wiring.
    pub fn as_ptr(&self) -> *mut FactoryClass {
        self.ptr
    }

    pub fn is_null(&self) -> bool {
        self.ptr.is_null()
    }

    fn stage(&self) -> *mut StageClass {
        self.ptr as *mut StageClass
    }

    pub fn ai(&mut self) {
        unsafe { FactoryClass::AI(self.ptr) }
    }

    pub fn force_complete(&mut self) {
        unsafe { FactoryClass::Force_Complete(self.ptr) }
    }

    pub fn has_changed(&mut self) -> bool {
        unsafe { FactoryClass::Has_Changed(self.ptr) }
    }

    pub fn suspend(&mut self) -> bool {
        unsafe { FactoryClass::Suspend(self.ptr) }
    }

    pub fn start(&mut self) -> bool {
        unsafe { FactoryClass::Start(self.ptr) }
    }

    pub fn abandon(&mut self) -> bool {
        unsafe { FactoryClass::Abandon(self.ptr) }
    }

    pub fn completed(&mut self) -> bool {
        unsafe { FactoryClass::Completed(self.ptr) }
    }

    pub fn has_completed(&self) -> bool {
        unsafe { FactoryClass::Has_Completed(self.ptr) }
    }

    pub fn completion(&self) -> i32 {
        unsafe { FactoryClass::Completion(self.ptr) }
    }

    pub fn cost_per_tick(&self) -> i32 {
        unsafe { FactoryClass::Cost_Per_Tick(self.ptr) }
    }

    /// `Set(TechnoTypeClass const &, HouseClass &)`.
    pub fn set_type(&mut self, ty: *const TechnoTypeClass, house: *mut HouseClass) -> bool {
        unsafe { FactoryClass::Set_17(self.ptr, ty, house) }
    }

    /// `Set(TechnoClass &)` — file an already-built object as completed.
    pub fn set_object(&mut self, object: *mut TechnoClass) {
        unsafe { FactoryClass::Set_25(self.ptr, object) }
    }

    pub fn get_object(&self) -> *mut TechnoClass {
        unsafe { FactoryClass::Get_Object(self.ptr.cast_const()) }
    }

    pub fn get_special_item(&self) -> i32 {
        unsafe { FactoryClass::Get_Special_Item(self.ptr.cast_const()) }
    }

    /// Test-only poke of the special-item slot (the harness pokes the same
    /// field through `#define private public` on the C++ side).
    pub fn set_special_item(&mut self, item: i32) {
        unsafe { (*self.ptr).SpecialItem = item }
    }

    pub fn get_house(&mut self) -> *mut HouseClass {
        unsafe { FactoryClass::Get_House(self.ptr) }
    }

    pub fn is_building(&self) -> bool {
        unsafe { FactoryClass::Is_Building(self.ptr.cast_const()) }
    }

    pub fn is_blocked(&mut self) -> bool {
        unsafe { FactoryClass::Is_Blocked(self.ptr) }
    }

    pub fn set_is_blocked(&mut self, set: bool) {
        unsafe { FactoryClass::Set_Is_Blocked(self.ptr, set) }
    }

    pub fn name(&mut self) -> &'static str {
        "Factory"
    }

    pub fn fetch_stage(&self) -> i32 {
        unsafe { StageClass::Fetch_Stage(self.stage().cast_const()) }
    }

    pub fn fetch_rate(&self) -> i32 {
        unsafe { StageClass::Fetch_Rate(self.stage().cast_const()) }
    }

    pub fn timer_value(&self) -> u32 {
        unsafe { CDTimerClass_FrameTimerClass_::Value(&raw const (*self.ptr).Timer) }
    }

    pub fn about_to_change(&self) -> bool {
        unsafe { StageClass::About_To_Change(self.stage().cast_const()) }
    }

    pub fn balance(&self) -> i32 {
        unsafe { (*self.ptr).Balance }
    }

    pub fn original_balance(&self) -> i32 {
        unsafe { (*self.ptr).OriginalBalance }
    }

    pub fn is_suspended(&self) -> bool {
        unsafe { (*self.ptr).IsSuspended != 0 }
    }

    pub fn is_different(&self) -> bool {
        unsafe { (*self.ptr).IsDifferent != 0 }
    }

    pub fn is_active(&self) -> bool {
        unsafe { (*self.ptr).IsActive != 0 }
    }

    pub fn id(&self) -> i32 {
        unsafe { (*self.ptr).ID }
    }

    pub fn rtti(&self) -> RTTIType {
        unsafe { (*self.ptr).RTTI }
    }

    pub fn house_ptr(&self) -> *mut HouseClass {
        unsafe { (*self.ptr).House }
    }
}

impl Drop for Factory {
    fn drop(&mut self) {
        unsafe {
            if !self.ptr.is_null() {
                FactoryClass::destroy(self.ptr);
                FactoryClass::operator_delete(self.ptr as *mut std::ffi::c_void);
            }
        }
    }
}

impl Default for Factory {
    fn default() -> Self {
        Factory::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI, the shape `cpp/harness/factory_diff.cpp` drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_make() -> *mut FactoryClass {
    let f = Factory::new();
    let p = f.as_ptr();
    std::mem::forget(f);
    p
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_free(f: *mut FactoryClass) {
    let f = Factory { ptr: f };
    drop(f);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_init() {
    init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_ai(f: *mut FactoryClass) {
    unsafe { FactoryClass::AI(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_force_complete(f: *mut FactoryClass) {
    unsafe { FactoryClass::Force_Complete(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_has_changed(f: *mut FactoryClass) -> i32 {
    unsafe { FactoryClass::Has_Changed(f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_suspend(f: *mut FactoryClass) -> i32 {
    unsafe { FactoryClass::Suspend(f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_start(f: *mut FactoryClass) -> i32 {
    unsafe { FactoryClass::Start(f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_abandon(f: *mut FactoryClass) -> i32 {
    unsafe { FactoryClass::Abandon(f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_completed(f: *mut FactoryClass) -> i32 {
    unsafe { FactoryClass::Completed(f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_has_completed(f: *const FactoryClass) -> i32 {
    unsafe { FactoryClass::Has_Completed(f as *mut FactoryClass) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_completion(f: *const FactoryClass) -> i32 {
    unsafe { FactoryClass::Completion(f as *mut FactoryClass) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_cost_per_tick(f: *mut FactoryClass) -> i32 {
    unsafe { FactoryClass::Cost_Per_Tick(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_set_type(
    f: *mut FactoryClass,
    ty: *const TechnoTypeClass,
    house: *mut HouseClass,
) -> i32 {
    unsafe { FactoryClass::Set_17(f, ty, house) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_set_object(f: *mut FactoryClass, o: *mut TechnoClass) {
    unsafe { FactoryClass::Set_25(f, o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_get_object(f: *const FactoryClass) -> *mut TechnoClass {
    unsafe { FactoryClass::Get_Object(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_get_special_item(f: *const FactoryClass) -> i32 {
    unsafe { FactoryClass::Get_Special_Item(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_set_special_item(f: *mut FactoryClass, item: i32) {
    unsafe { (*f).SpecialItem = item }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_get_house(f: *mut FactoryClass) -> *mut HouseClass {
    unsafe { FactoryClass::Get_House(f) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_is_building(f: *const FactoryClass) -> i32 {
    unsafe { FactoryClass::Is_Building(f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_is_blocked(f: *mut FactoryClass) -> i32 {
    unsafe { FactoryClass::Is_Blocked(f) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_set_is_blocked(f: *mut FactoryClass, set: i32) {
    unsafe { FactoryClass::Set_Is_Blocked(f, set != 0) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_name(f: *mut FactoryClass) -> *const std::ffi::c_char {
    unsafe { FactoryClass::Name(f) }
}

/// Test-only poke of the stage slot (the harness pokes the same field
/// through `#define private public` on the C++ side).
#[no_mangle]
pub unsafe extern "C" fn cnc_factory_poke_stage(f: *mut FactoryClass, stage: i32) {
    unsafe { (*f).Stage = stage as u32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_fetch_stage(f: *const FactoryClass) -> i32 {
    unsafe { StageClass::Fetch_Stage(f as *const StageClass) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_fetch_rate(f: *const FactoryClass) -> i32 {
    unsafe { StageClass::Fetch_Rate(f as *const StageClass) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_timer_value(f: *const FactoryClass) -> u32 {
    unsafe { CDTimerClass_FrameTimerClass_::Value(&raw const (*f).Timer) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_about_to_change(f: *const FactoryClass) -> i32 {
    unsafe { StageClass::About_To_Change(f as *const StageClass) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_balance(f: *const FactoryClass) -> i32 {
    unsafe { (*f).Balance }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_original_balance(f: *const FactoryClass) -> i32 {
    unsafe { (*f).OriginalBalance }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_is_suspended(f: *const FactoryClass) -> i32 {
    unsafe { ((*f).IsSuspended != 0) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_is_different(f: *const FactoryClass) -> i32 {
    unsafe { ((*f).IsDifferent != 0) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_is_active(f: *const FactoryClass) -> i32 {
    unsafe { ((*f).IsActive != 0) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_id(f: *const FactoryClass) -> i32 {
    unsafe { (*f).ID }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_rtti(f: *const FactoryClass) -> i32 {
    unsafe { (*f).RTTI as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_frame() -> i32 {
    frame()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_set_frame(f: i32) {
    set_frame(f)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_game_active() -> i32 {
    game_active() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_set_game_active(a: i32) {
    set_game_active(a != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_scenario_init() -> i32 {
    scenario_init()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_pool_allocate_calls() -> i32 {
    pool_allocate_calls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_pool_free_calls() -> i32 {
    pool_free_calls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_pool_free_all_calls() -> i32 {
    pool_free_all_calls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_pool_id(f: *const FactoryClass) -> i32 {
    pool_id(f)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_make(
    is_human: i32,
    tiberium: i32,
    credits: i32,
    cost_bias_whole: i32,
    house_type: i32,
) -> *mut HouseClass {
    make_house(
        is_human != 0,
        tiberium,
        credits,
        cost_bias_whole,
        house_type as i8,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_free(h: *mut HouseClass) {
    unsafe { free_house(h) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_available_money(h: *const HouseClass) -> i32 {
    unsafe { HouseClass::Available_Money(h) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_tiberium(h: *const HouseClass) -> i32 {
    unsafe { (*h).Tiberium }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_credits(h: *const HouseClass) -> i32 {
    unsafe { (*h).Credits }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_credits_spent(h: *const HouseClass) -> i32 {
    unsafe { (*h).CreditsSpent }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_set_tiberium(h: *mut HouseClass, v: i32) {
    unsafe { (*h).Tiberium = v }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_set_credits(h: *mut HouseClass, v: i32) {
    unsafe { (*h).Credits = v }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_is_human(h: *const HouseClass) -> i32 {
    unsafe { ((*h).IsHuman != 0) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_cost_bias_raw(h: *const HouseClass) -> u32 {
    unsafe { (*h).CostBias.Raw }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_house_type(h: *const HouseClass) -> i32 {
    unsafe { (*(*h).Class).House as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_type_make(
    cost: i32,
    build_time: i32,
    created: *mut TechnoClass,
) -> *mut TechnoTypeClass {
    make_techno_type(cost, build_time, created)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_type_set_created(
    t: *mut TechnoTypeClass,
    created: *mut TechnoClass,
) {
    unsafe { (*t).CreatedObject = created }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_type_free(t: *mut TechnoTypeClass) {
    unsafe { free_techno_type(t) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_type_cost(t: *const TechnoTypeClass) -> i32 {
    unsafe { TechnoTypeClass::Cost_Of(t) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_type_create_calls(t: *const TechnoTypeClass) -> i32 {
    unsafe { (*t).CreateCalls }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_type_last_create_house(
    t: *const TechnoTypeClass,
) -> *mut HouseClass {
    unsafe { (*t).LastCreateHouse }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_type_time_calls(t: *const TechnoTypeClass) -> i32 {
    unsafe { (*t).TimeCalls }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_type_last_build_house(t: *const TechnoTypeClass) -> i32 {
    unsafe { (*t).LastBuildHouse as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_techno_make(
    house: *mut HouseClass,
    ty: *const TechnoTypeClass,
    rtti: i32,
) -> *mut TechnoClass {
    make_techno(house, ty, rtti as u8)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_techno_free(o: *mut TechnoClass) {
    unsafe { free_techno(o) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_techno_purchase_price(o: *const TechnoClass) -> i32 {
    unsafe { (*o).PurchasePrice }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_techno_deleted_count(o: *const TechnoClass) -> i32 {
    unsafe { (*o).DeletedCount }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_techno_is_to_rebuild(o: *const TechnoClass) -> i32 {
    unsafe { (*o).IsToRebuild as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_techno_house(o: *const TechnoClass) -> *mut HouseClass {
    unsafe { (*o).House }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_factory_techno_what_am_i(o: *const TechnoClass) -> i32 {
    unsafe { TechnoClass::What_Am_I(o) as i32 }
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(STEP_COUNT, 54);
    assert_eq!(SPC_NONE, -1);
}
