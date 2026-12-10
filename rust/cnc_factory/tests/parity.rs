//! `FactoryClass` from `REDALERT/FACTORY.CPP`, checked against the shipped
//! source.
//!
//! Every expectation was read off the shipped bodies: the differential
//! harness (`cpp/harness/factory_diff.cpp`) runs the shipped `FACTORY.CPP`
//! against the same closure stub and agrees with the translation. The
//! arithmetic pinned here is the production installment plan:
//!
//! ```text
//! Balance     = Cost_Of() * CostBias          (at Set)
//! Cost_Per_Tick = Balance / (54 - Stage)      (Balance at stage 54)
//! Rate        = Bound(Time_To_Build / 54, 1, 255)   (at Start)
//! refund      = Cost_Of() * CostBias - Balance      (at Abandon)
//! ```
//!
//! Frame, pool and GameActive are process-wide, and cargo runs tests in
//! parallel threads in one process, so every test holds the lock for its
//! whole body (the super/mission pattern).

use cnc_factory::{
    fixed_raw, free_house, free_techno, free_techno_type, init, make_house, make_techno,
    make_techno_type, pool_allocate_calls, pool_free_all_calls, pool_free_calls, pool_id,
    scenario_init, set_frame, set_game_active, Factory, HOUSE_NONE, RTTI_BUILDING, RTTI_UNIT,
    SPC_NONE, STEP_COUNT,
};

static CLOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn take_clock() -> std::sync::MutexGuard<'static, ()> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// One production scenario's fixtures. Cost 5400 over 54 steps is 100/step;
/// build time 540 at rate 10 frames/step.
struct Rig {
    house: *mut cnc_factory::HouseClass,
    created: *mut cnc_factory::TechnoClass,
    ty: *mut cnc_factory::TechnoTypeClass,
}

fn make_rig(is_human: bool, tiberium: i32, credits: i32, rtti: u8) -> Rig {
    let house = make_house(is_human, tiberium, credits, 1, HOUSE_NONE);
    // The type is built first so the created object's Type can point at it;
    // Create_One_Of re-points it at the type anyway.
    let ty = make_techno_type(5400, 540, std::ptr::null_mut());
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
        let next = cnc_factory::frame() + 1;
        set_frame(next);
        f.ai();
    }
}

#[test]
fn constants_are_the_shipped_values() {
    assert_eq!(STEP_COUNT, 54);
    assert_eq!(SPC_NONE, -1);
    assert_eq!(cnc_factory::RTTI_FACTORY, 10);
    assert_eq!(RTTI_BUILDING, 5);
    assert_eq!(RTTI_UNIT, 28);
    assert_eq!(HOUSE_NONE, -1);
}

#[test]
fn a_new_factory_is_suspended_idle_and_pool_stamped() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let allocs_before = pool_allocate_calls();
    let mut f = Factory::new();
    assert!(!f.is_null());
    assert_eq!(pool_allocate_calls(), allocs_before + 1);
    assert_eq!(f.rtti(), cnc_factory::RTTI_FACTORY);
    assert_eq!(f.id(), pool_id(f.as_ptr()));
    assert!(f.id() >= 1, "pool slot stamp is 1-based");
    assert!(f.is_active());
    assert!(
        !f.is_suspended(),
        "the shipped init list is IsSuspended(false)"
    );
    assert!(!f.is_different());
    assert!(!f.is_blocked());
    assert_eq!(f.balance(), 0);
    assert_eq!(f.original_balance(), 0);
    assert_eq!(f.get_special_item(), SPC_NONE);
    assert!(f.get_object().is_null());
    assert!(f.house_ptr().is_null());
    assert_eq!(f.fetch_stage(), 0);
    assert_eq!(f.fetch_rate(), 0);
    assert!(!f.is_building());
    assert_eq!(f.name(), "Factory");
    assert_eq!(f.completion(), 0);
    assert!(!f.has_completed());
    assert_eq!(f.cost_per_tick(), 0);
}

#[test]
fn set_charges_the_full_cost_and_creates_the_object() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();

    assert!(f.set_type(rig.ty, rig.house));
    assert_eq!(f.balance(), 5400, "5400 * CostBias(1)");
    assert_eq!(f.get_object(), rig.created);
    assert_eq!(
        unsafe { (*rig.created).PurchasePrice },
        5400,
        "the object's purchase price is the full balance"
    );
    assert_eq!(unsafe { (*rig.created).House }, rig.house);
    assert_eq!(f.house_ptr(), rig.house);
    assert!(
        f.is_suspended(),
        "Set leaves production suspended until Start"
    );
    assert!(f.is_different());
    assert_eq!(f.fetch_stage(), 0);
    assert_eq!(f.fetch_rate(), 0);
    assert_eq!(f.cost_per_tick(), 100, "5400 / 54 steps");
    assert!(f.has_changed(), "the Set step is reported once");
    assert!(!f.has_changed(), "and then the flag is cleared");

    assert_eq!(unsafe { (*rig.ty).CreateCalls }, 1);
    assert_eq!(unsafe { (*rig.ty).LastCreateHouse }, rig.house);
}

#[test]
fn set_with_no_object_to_create_fails_without_a_house() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let house = make_house(true, 0, 1000, 1, HOUSE_NONE);
    let ty = make_techno_type(5400, 540, std::ptr::null_mut());
    let mut f = Factory::new();
    assert!(!f.set_type(ty, house), "Create_One_Of returned null");
    assert!(f.get_object().is_null());
    assert!(
        f.house_ptr().is_null(),
        "House is only taken from a created object"
    );
    assert_eq!(f.balance(), 0);
    assert!(
        f.is_different(),
        "IsDifferent is set before creation is attempted"
    );
    assert_eq!(f.cost_per_tick(), 0);
    unsafe {
        free_techno_type(ty);
        free_house(house);
    }
}

#[test]
fn non_human_buildings_are_flagged_to_rebuild() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);

    let rig = make_rig(false, 0, 100_000, RTTI_BUILDING);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(
        unsafe { (*rig.created).IsToRebuild },
        "AI houses rebuild destroyed buildings"
    );

    let rig = make_rig(true, 0, 100_000, RTTI_BUILDING);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(
        !unsafe { (*rig.created).IsToRebuild },
        "the player's buildings do not"
    );

    let rig = make_rig(false, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(
        !unsafe { (*rig.created).IsToRebuild },
        "only buildings are flagged"
    );
}

#[test]
fn start_rates_and_gates() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);

    // Human: starts regardless of money; rate is Time_To_Build/54.
    let rig = make_rig(true, 0, 0, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());
    assert_eq!(f.fetch_rate(), 10, "540 / 54");
    assert!(!f.is_suspended());
    assert!(f.is_building());
    assert!(!f.start(), "already running");

    // Build-time bounds: 10/54 = 0 -> 1; 20000/54 = 370 -> 255.
    for (build_time, rate) in [(10, 1), (20000, 255)] {
        let house = make_house(true, 0, 0, 1, HOUSE_NONE);
        let ty = make_techno_type(5400, build_time, std::ptr::null_mut());
        let obj = make_techno(house, ty, RTTI_UNIT);
        unsafe {
            (*ty).CreatedObject = obj;
        }
        let mut f = Factory::new();
        assert!(f.set_type(ty, house));
        assert!(f.start());
        assert_eq!(f.fetch_rate(), rate);
        assert_eq!(unsafe { (*ty).TimeCalls }, 1);
        assert_eq!(unsafe { (*ty).LastBuildHouse }, HOUSE_NONE);
        unsafe {
            free_techno(obj);
            free_techno_type(ty);
            free_house(house);
        }
    }

    // Non-human without one tick's money: no start.
    let rig = make_rig(false, 0, 50, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(!f.start(), "50 credits cannot cover the 100-credit tick");
    assert!(f.is_suspended());
    assert_eq!(f.fetch_rate(), 0);
}

#[test]
fn ai_spends_one_installment_per_step_and_suspends_at_54() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());

    run_frames(&mut f, 9);
    assert_eq!(f.fetch_stage(), 0, "the rate-10 timer has not fired yet");
    assert_eq!(f.balance(), 5400);
    run_frames(&mut f, 1);
    assert_eq!(f.fetch_stage(), 1);
    // Graphic_Logic increments the stage before the cost is taken:
    // 5400 / (54 - 1) = 101.
    assert_eq!(f.balance(), 5299);
    assert_eq!(unsafe { (*rig.house).Credits }, 99_899);
    assert_eq!(unsafe { (*rig.house).CreditsSpent }, 101);
    assert!(f.is_different(), "a fired step reports a change");

    run_frames(&mut f, 530);
    assert_eq!(f.fetch_stage(), 54);
    assert!(f.has_completed());
    assert_eq!(f.completion(), 54);
    assert!(f.is_suspended(), "completion suspends the factory");
    assert_eq!(f.fetch_rate(), 0);
    assert_eq!(f.balance(), 0);
    assert_eq!(unsafe { (*rig.house).Credits }, 94_600);
    assert_eq!(unsafe { (*rig.house).CreditsSpent }, 5400);
    assert!(!f.start(), "a completed factory does not restart");

    assert!(f.completed(), "the finished object is released");
    assert!(f.get_object().is_null());
    assert_eq!(
        unsafe { (*rig.created).DeletedCount },
        0,
        "Completed does not delete"
    );
    assert_eq!(f.fetch_stage(), 0);
    assert_eq!(f.fetch_rate(), 0);
    assert!(!f.completed(), "nothing left to complete");
}

#[test]
fn ai_steps_back_when_the_house_cannot_pay() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let rig = make_rig(false, 0, 250, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start(), "250 credits cover the first ticks");

    run_frames(&mut f, 20);
    assert_eq!(f.fetch_stage(), 2);
    assert_eq!(f.balance(), 5198, "two 101-credit ticks (5400/53, 5299/52)");
    assert_eq!(unsafe { (*rig.house).Credits }, 48);

    run_frames(&mut f, 30);
    assert_eq!(f.fetch_stage(), 2, "each unaffordable step is handed back");
    assert_eq!(f.balance(), 5198, "and nothing is spent");
    assert_eq!(unsafe { (*rig.house).Credits }, 48);

    unsafe {
        (*rig.house).Credits += 10_000;
    }
    run_frames(&mut f, 10);
    assert_eq!(f.fetch_stage(), 3);
    assert_eq!(f.balance(), 5097, "5198 / 51 = 101 more");
}

#[test]
fn spend_draws_tiberium_before_credits() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    // 150 tiberium + 100_000 credits: the first 100 tick comes out of the
    // tiberium silo (HOUSE.CPP's Spend_Money order).
    let rig = make_rig(true, 150, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());
    run_frames(&mut f, 20);
    // Tick 1 (101) comes wholly from the silo; tick 2 (101) takes the last
    // 49 of tiberium and 52 from credits, and CreditsSpent records the
    // reduced money (HOUSE.CPP adds after the draw).
    assert_eq!(unsafe { (*rig.house).Tiberium }, 0, "150 - 101 - 49");
    assert_eq!(unsafe { (*rig.house).Credits }, 99_948);
    assert_eq!(unsafe { (*rig.house).CreditsSpent }, 153);
}

#[test]
fn suspend_and_has_changed_flags() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());
    assert!(f.suspend());
    assert_eq!(f.fetch_rate(), 0);
    assert!(f.is_suspended());
    assert!(!f.suspend(), "already suspended");
    assert!(f.start(), "suspension is resumable");
    assert_eq!(f.fetch_rate(), 10);
}

#[test]
fn abandon_refunds_the_spent_part_and_deletes_the_object() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    assert_eq!(scenario_init(), 0);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    assert!(f.start());
    run_frames(&mut f, 20);
    assert_eq!(f.balance(), 5198);

    assert!(f.abandon());
    assert_eq!(
        unsafe { (*rig.house).Credits },
        100_000,
        "5400 total - 5198 balance = 202 refunded"
    );
    assert_eq!(unsafe { (*rig.created).DeletedCount }, 1);
    assert_eq!(scenario_init(), 0, "the guard is restored after the delete");
    assert_eq!(f.balance(), 0);
    assert!(f.get_object().is_null());
    assert_eq!(f.fetch_stage(), 0);
    assert_eq!(f.fetch_rate(), 0);
    assert!(f.is_suspended());
    assert!(f.is_different());
    assert!(!f.abandon(), "nothing left to abandon");
}

#[test]
fn set_object_files_a_completed_object() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    f.set_object(rig.created);
    assert_eq!(f.fetch_stage(), STEP_COUNT);
    assert!(f.has_completed());
    assert_eq!(f.completion(), STEP_COUNT);
    assert!(f.is_suspended());
    assert!(f.is_different());
    assert_eq!(f.balance(), 0);
    assert_eq!(f.house_ptr(), rig.house);
    assert!(!f.start(), "already completed");
    assert!(f.completed());
    assert_eq!(unsafe { (*rig.created).DeletedCount }, 0);
}

#[test]
fn force_complete_jumps_to_the_last_step() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    f.force_complete();
    // A fresh factory is not suspended and its SpecialItem is SPC_NONE (-1),
    // which is truthy in the shipped `Object || SpecialItem` test -- so the
    // debug jump fires even with nothing in production.
    assert_eq!(f.fetch_stage(), STEP_COUNT);
    assert!(f.is_suspended());
    assert!(f.has_completed(), "the special-item branch at stage 54");
    assert!(f.completed(), "releases the phantom special item");
    assert_eq!(f.fetch_stage(), 0);
    assert!(f.set_type(rig.ty, rig.house));
    f.force_complete();
    assert_eq!(f.fetch_stage(), 0, "still suspended after Set: no-op");
    assert!(f.start());
    f.force_complete();
    assert_eq!(f.fetch_stage(), STEP_COUNT);
    assert!(f.is_suspended());
    assert_eq!(f.fetch_rate(), 0);
    assert_eq!(f.balance(), 0, "the debug path writes off the balance");
    assert!(f.is_different());
    assert!(f.has_completed());
}

#[test]
fn cost_per_tick_at_the_edges() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    let mut f = Factory::new();
    assert!(f.set_type(rig.ty, rig.house));
    // Poke the stage the way the harness pokes private fields.
    unsafe {
        (*f.as_ptr()).Stage = 27;
    }
    assert_eq!(f.cost_per_tick(), 200, "5400 / (54 - 27)");
    unsafe {
        (*f.as_ptr()).Stage = 54;
    }
    assert_eq!(
        f.cost_per_tick(),
        5400,
        "at the last step the balance itself"
    );
    assert_eq!(fixed_raw(&unsafe { (*rig.house).CostBias }), 1 << 16);
}

#[test]
fn special_item_branches() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let mut f = Factory::new();
    // SPC_NUCLEAR_BOMB (1): SPC_NONE is -1 and SPC_SONAR_PULSE is 0, both
    // falsy in the shipped `if (SpecialItem)` tests except -1.
    f.set_special_item(1);
    assert_eq!(f.get_special_item(), 1);
    assert_eq!(f.cost_per_tick(), 0, "Cost_Per_Tick only counts objects");
    assert!(!f.has_completed());
    unsafe {
        (*f.as_ptr()).Stage = 54;
    }
    assert!(f.has_completed(), "special item at the last step completes");
    assert!(f.completed());
    assert_eq!(f.get_special_item(), SPC_NONE);
    assert_eq!(f.fetch_stage(), 0);
    assert!(!f.abandon(), "a special-only factory abandons nothing");
}

#[test]
fn destructor_abandons_only_while_the_game_is_active() {
    let _clock = take_clock();
    set_frame(0);

    set_game_active(true);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    {
        let mut f = Factory::new();
        assert!(f.set_type(rig.ty, rig.house));
        assert!(f.start());
        run_frames(&mut f, 20);
    }
    assert_eq!(
        unsafe { (*rig.created).DeletedCount },
        1,
        "the dtor abandoned"
    );
    assert_eq!(unsafe { (*rig.house).Credits }, 100_000, "with the refund");

    set_game_active(false);
    let rig = make_rig(true, 0, 100_000, RTTI_UNIT);
    {
        let mut f = Factory::new();
        assert!(f.set_type(rig.ty, rig.house));
        assert!(f.start());
        run_frames(&mut f, 20);
    }
    assert_eq!(
        unsafe { (*rig.created).DeletedCount },
        0,
        "inactive: left alone"
    );
    assert_eq!(
        unsafe { (*rig.house).Credits },
        99_798,
        "two 101 ticks spent"
    );
}

#[test]
fn init_frees_the_pool_and_slots_are_reused() {
    let _clock = take_clock();
    set_frame(0);
    set_game_active(false);
    let free_before = pool_free_calls();
    let all_before = pool_free_all_calls();

    let f1 = Factory::new();
    let id1 = f1.id();
    assert!(id1 >= 1);
    init();
    assert_eq!(pool_free_all_calls(), all_before + 1);
    // f1's slot is free again; dropping it records a Free of an already-free
    // slot (the shipped Init contract: all factories are gone).
    drop(f1);
    assert!(pool_free_calls() > free_before);

    let f2 = Factory::new();
    assert_eq!(f2.id(), 1, "the first freed slot is reused");
    drop(f2);
}
