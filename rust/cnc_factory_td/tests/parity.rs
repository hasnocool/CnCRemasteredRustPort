//! `FactoryClass` from `TIBERIANDAWN/FACTORY.CPP`, checked against the
//! shipped source. Differential harness `cpp/harness/factory_td_diff.cpp`
//! runs shipped TD FACTORY.CPP vs translation (17582 checks).
//!
//! Installment plan (TD, STEP_COUNT=108):
//! Balance = Cost*CostBias at Set; Cost_Per_Tick = Balance/(108-Stage);
//! Rate = Bound(Time_To_Build/108, 1, 255) at Start (special: 4500/108=41);
//! refund = Cost*CostBias - Balance at Abandon.
use cnc_factory_td::{
    debug_instant_build, free_house, free_techno, free_techno_type, init, make_house, make_techno,
    make_techno_type, pool_allocate_calls, pool_free_all_calls, pool_free_calls, pool_id,
    scenario_init, set_debug_instant_build, set_frame, set_game_active, Factory, HOUSE_NONE,
    RTTI_BUILDING, RTTI_UNIT, SPC_NONE, STEP_COUNT,
};

static CLOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn take_clock() -> std::sync::MutexGuard<'static, ()> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

struct Rig {
    house: *mut cnc_factory_td::HouseClass,
    created: *mut cnc_factory_td::TechnoClass,
    ty: *mut cnc_factory_td::TechnoTypeClass,
}

fn make_rig(is_human: bool, tiberium: i32, credits: i32, rtti: u8) -> Rig {
    let house = make_house(is_human, tiberium, credits, 1, HOUSE_NONE);
    let ty = make_techno_type(10800, 1080, std::ptr::null_mut());
    let created = make_techno(house, ty, rtti);
    unsafe {
        (*ty).CreatedObject = created;
    }
    Rig { house, created, ty }
}

impl Drop for Rig {
    fn drop(&mut self) {
        unsafe {
            free_techno(self.created);
            free_techno_type(self.ty);
            free_house(self.house);
        }
    }
}

fn run_frames(f: &mut Factory, frames: i32) {
    for _ in 0..frames {
        let next = cnc_factory_td::frame() + 1;
        set_frame(next);
        f.ai();
    }
}

fn reset() {
    set_frame(0);
    set_game_active(false);
    set_debug_instant_build(false);
    init();
}

#[test]
fn constants_are_the_shipped_td_values() {
    assert_eq!(STEP_COUNT, 108);
    assert_eq!(SPC_NONE, 0);
    assert_eq!(RTTI_UNIT, 3);
    assert_eq!(RTTI_BUILDING, 7);
    assert_eq!(cnc_factory_td::RTTI_NONE, 0);
    assert_eq!(HOUSE_NONE, -1);
}

#[test]
fn a_new_factory_is_idle_pool_allocated() {
    let _clock = take_clock();
    reset();
    let allocs = pool_allocate_calls();
    let mut f = Factory::new();
    assert!(!f.is_null());
    assert_eq!(pool_allocate_calls(), allocs + 1);
    assert_eq!(pool_id(f.as_ptr()), 1);
    assert!(f.is_active());
    assert!(!f.is_suspended());
    assert!(!f.is_different());
    assert!(!f.is_blocked());
    assert_eq!(f.balance(), 0);
    assert_eq!(f.get_special_item(), SPC_NONE);
    assert!(f.get_object().is_null());
    assert!(f.house_ptr().is_null());
    assert_eq!(f.fetch_stage(), 0);
    assert_eq!(f.fetch_rate(), 0);
    assert!(!f.is_building());
    assert_eq!(f.cost_per_tick(), 0);
}

#[test]
fn set_charges_full_cost_and_start_rates_at_bound() {
    let _clock = take_clock();
    reset();
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert_eq!(f.balance(), 10800);
    assert_eq!(unsafe { (*rig.created).PurchasePrice }, 10800);
    assert_eq!(f.cost_per_tick(), 100, "10800/108");
    assert!(f.start());
    assert_eq!(f.fetch_rate(), 10, "1080/108");
    assert!(!f.is_suspended());
}

#[test]
fn start_rate_bounds_and_gates() {
    let _clock = take_clock();
    reset();
    // Fast build: 10/108=0 -> bound 1.
    {
        let house = make_house(true, 0, 0, 1, HOUSE_NONE);
        let ty = make_techno_type(10800, 10, std::ptr::null_mut());
        let created = make_techno(house, ty, RTTI_UNIT);
        unsafe {
            (*ty).CreatedObject = created;
        }
        let mut f = Factory::new();
        assert!(f.set_type(ty, house));
        assert!(f.start());
        assert_eq!(f.fetch_rate(), 1);
        drop(f);
        unsafe {
            free_techno(created);
            free_techno_type(ty);
            free_house(house);
        }
    }
    // Slow build: 30000/108=277 -> bound 255.
    {
        let house = make_house(true, 0, 0, 1, HOUSE_NONE);
        let ty = make_techno_type(10800, 30000, std::ptr::null_mut());
        let created = make_techno(house, ty, RTTI_UNIT);
        unsafe {
            (*ty).CreatedObject = created;
        }
        let mut f = Factory::new();
        assert!(f.set_type(ty, house));
        assert!(f.start());
        assert_eq!(f.fetch_rate(), 255);
        drop(f);
        unsafe {
            free_techno(created);
            free_techno_type(ty);
            free_house(house);
        }
    }
    // Poor non-human cannot start.
    {
        let rig = make_rig(false, 0, 50, RTTI_UNIT);
        let mut f = Factory::new();
        assert!(f.set_type(rig.ty, rig.house));
        assert!(!f.start());
    }
}

#[test]
fn ai_completes_at_108_and_spends_total() {
    let _clock = take_clock();
    reset();
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());
    run_frames(&mut f, 108 * 10 + 20);
    assert_eq!(f.fetch_stage(), 108);
    assert_eq!(f.completion(), 108);
    assert!(f.has_completed());
    assert!(f.is_suspended());
    assert_eq!(f.balance(), 0);
    assert_eq!(unsafe { (*rig.house).CreditsSpent }, 10800);
    assert!(f.completed());
    assert!(!f.completed());
}

#[test]
fn ai_steps_back_when_house_cannot_pay() {
    let _clock = take_clock();
    reset();
    let rig = make_rig(false, 0, 250, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());
    run_frames(&mut f, 20);
    let stage_after_paying = f.fetch_stage();
    let balance_after_paying = f.balance();
    assert!(stage_after_paying >= 1);
    run_frames(&mut f, 30);
    // Unaffordable steps hand the stage back; balance does not drop below
    // what the affordable steps left (no spend on failed ticks).
    assert_eq!(f.balance(), balance_after_paying);
    assert!(f.fetch_stage() <= stage_after_paying + 1);
}

#[test]
fn abandon_refunds_spent_part_and_deletes() {
    let _clock = take_clock();
    reset();
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());
    run_frames(&mut f, 20);
    let balance_before = f.balance();
    let credits_before = unsafe { (*rig.house).Credits };
    assert!(balance_before < 10800 && balance_before > 0);
    let si = scenario_init();
    assert!(f.abandon());
    assert_eq!(unsafe { (*rig.created).DeletedCount }, 1);
    assert_eq!(scenario_init(), si);
    assert_eq!(f.balance(), 0);
    assert!(f.get_object().is_null());
    assert_eq!(
        unsafe { (*rig.house).Credits },
        credits_before + (10800 - balance_before)
    );
    assert!(!f.abandon());
}

#[test]
fn debug_instant_build_jumps_to_completion() {
    let _clock = take_clock();
    reset();
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());
    set_debug_instant_build(true);
    assert!(debug_instant_build());
    run_frames(&mut f, 20);
    assert_eq!(f.fetch_stage(), 108);
    assert!(f.has_completed());
}

#[test]
fn special_start_rate_is_tda() {
    let _clock = take_clock();
    reset();
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_special_type(1, rig.house));
    assert_eq!(f.get_special_item(), 1);
    // Set(int) leaves the factory suspended; Start resumes it.
    assert!(f.is_suspended());
    assert!(f.start());
    assert_eq!(f.fetch_rate(), 41, "TICKS_PER_MINUTE*5=4500, 4500/108=41");
    assert!(
        !f.set_special_type(0, rig.house),
        "SPC_NONE==0 fails Set(int)"
    );
}

#[test]
fn fresh_force_complete_is_noop_in_td() {
    let _clock = take_clock();
    reset();
    let mut f = Factory::new();
    f.force_complete();
    assert_eq!(f.fetch_stage(), 0);
    assert!(!f.is_suspended());
    assert!(!f.has_completed());
}

#[test]
fn set_object_files_completed_and_completed_releases() {
    let _clock = take_clock();
    reset();
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    f.set_object(rig.created);
    assert_eq!(f.fetch_stage(), 108);
    assert!(f.has_completed());
    assert!(!f.start());
    assert!(f.completed());
    assert!(f.get_object().is_null());
    assert_eq!(unsafe { (*rig.created).DeletedCount }, 0);
}

#[test]
fn destructor_abandons_only_while_game_active() {
    let _clock = take_clock();
    reset();
    set_game_active(true);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    {
        let mut f = Factory::new();
        assert!(f.set_type(rig.ty, rig.house));
        assert!(f.start());
        run_frames(&mut f, 20);
        // Drop runs destroy (GameActive) then operator delete.
        drop(f);
    }
    assert_eq!(unsafe { (*rig.created).DeletedCount }, 1);
}

#[test]
fn init_frees_pool() {
    let _clock = take_clock();
    reset();
    let before = pool_free_all_calls();
    init();
    assert_eq!(pool_free_all_calls(), before + 1);
    let _frees = pool_free_calls();
    let f = Factory::new();
    assert_eq!(pool_id(f.as_ptr()), 1);
}
