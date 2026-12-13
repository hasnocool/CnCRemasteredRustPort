//! Parity checks for the Red Alert `InfantryClass` translation.
//! Expectations read off shipped `INFANTRY.CPP`/`INFANTRY.H`/`DEFINES.H`; the C++
//! differential harness drives the same sequences through shipped bodies.
#![allow(static_mut_refs)]
use cnc_infantry::*;

fn set_type(index: i32, f: impl Fn(&mut InfantryTypeClass)) {
    unsafe {
        let types = std::cell::LazyCell::force_mut(&mut InfantryTypes_186);
        f(&mut *TFixedIHeapClass_InfantryTypeClass_::Ptr_10(
            types, index,
        ));
    }
}

fn new_infantry() -> Infantry {
    set_type(0, |t| {
        t.Type = InfantryType_INFANTRY_E1;
        t.MaxAmmo = 7;
        t.set_IsCloakable(1);
        t.MaxStrength = 100;
        t.set_IsTwoShooter(0);
        for dc in t.DoControls.iter_mut() {
            *dc = unsafe { std::mem::zeroed() };
        }
    });
    unsafe { Infantry::new(0, HousesType_HOUSE_GOOD) }
}

fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(StructType_STRUCT_COUNT, 87);
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(RTTIType_RTTI_INFANTRY, 13);
    assert_eq!(DoType_DO_NOTHING, -1);
    assert_eq!(DoType_DO_DOG_MAUL, 20);
    assert_eq!(DoType_DO_COUNT, 21);
    assert_eq!(FearType_FEAR_NONE, 0);
    assert_eq!(FearType_FEAR_ANXIOUS, 10);
    assert_eq!(FearType_FEAR_SCARED, 100);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
}

fn ctor_defaults() {
    let u = new_infantry();
    assert_eq!(u.raw.Ammo, 7);
    assert_eq!(u.raw.get_IsCloakable(), 1);
    assert_eq!(u.raw.Strength, 100);
    // Is_Two_Shooter recorder answers false, so the second shot is armed.
    assert_eq!(u.raw.get_IsSecondShot(), 1);
    assert_eq!(u.raw.Doing, DoType_DO_NOTHING);
    assert_eq!(u.raw.Fear, FearType_FEAR_NONE);
    assert_eq!(u.raw.StopDriverFrame, -1);
    assert_eq!(u.raw.LookCell, 0);
    assert_eq!(u.raw.get_IsProne(), 0);
    assert_eq!(u.raw.get_IsTechnician(), 0);
    assert_eq!(
        unsafe { InfantryClass::to_InfantryType(&u.raw) },
        InfantryType_INFANTRY_E1
    );
    assert_eq!(
        unsafe { AbstractClass::What_Am_I(&u.raw as *const InfantryClass as *const AbstractClass) },
        RTTIType_RTTI_INFANTRY
    );
}

fn shape_number_zeroed_controls() {
    let u = new_infantry();
    // DO_NOTHING falls back to DO_STAND_READY; zeroed DoControls give
    // Count 0 (-> modulus 1), Jump 0 and Frame 0, so the shape is 0.
    assert_eq!(
        unsafe { InfantryClass::Shape_Number(&u.raw, WindowNumberType_WINDOW_MAIN) },
        0
    );
}

fn full_name_and_mission_attack() {
    let mut u = new_infantry();
    // Not a technician and not a spy: falls through to the type
    // recorder Full_Name (0).
    assert_eq!(unsafe { u.raw.Full_Name() }, 0);
    u.raw.set_IsTechnician(1);
    assert_eq!(unsafe { u.raw.Full_Name() }, 306);
    u.raw.set_IsTechnician(0);
    // Neither bomber nor capture: defers to the Foot recorder (0).
    assert_eq!(unsafe { u.raw.Mission_Attack() }, 0);
}

fn do_action_and_limbo() {
    let mut u = new_infantry();
    // Zeroed DoControls: every choreographed action is refused.
    assert!(!unsafe { u.raw.Do_Action(DoType_DO_LIE_DOWN, false) });
    set_type(0, |t| t.DoControls[DoType_DO_LIE_DOWN as usize].Count = 3);
    assert!(unsafe { u.raw.Do_Action(DoType_DO_LIE_DOWN, false) });
    assert_eq!(u.raw.Doing, DoType_DO_LIE_DOWN);
    assert_eq!(u.raw.get_IsProne(), 1);

    // Limbo pulls in Stop_Driver -> Can_Enter_Cell, whose debug frame
    // exceeds the default test-thread stack; run it on a large stack.
    let raw_ptr = &mut u.raw as *mut InfantryClass as usize;
    let (limbo_result, in_limbo) = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let raw = raw_ptr as *mut InfantryClass;
            let result = unsafe { (*raw).Limbo() };
            (result, unsafe { (*raw).get_IsInLimbo() })
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(limbo_result);
    assert_eq!(in_limbo, 1);
}

fn can_fire_and_fire_coord() {
    let u = new_infantry();
    // Combat_Damage recorder (0) is not negative, not driving, no legal
    // NavCom and not a dog: defers to the Techno recorder FIRE_ILLEGAL.
    assert_eq!(unsafe { u.raw.Can_Fire(0, 0) }, FireErrorType_FIRE_ILLEGAL);
    assert_eq!(unsafe { u.raw.Fire_Coord(0) }, 0);
}

fn parity_all() {
    pinned_shipped_values();
    ctor_defaults();
    shape_number_zeroed_controls();
    full_name_and_mission_attack();
    do_action_and_limbo();
    can_fire_and_fire_coord();
}

#[test]
fn parity() {
    parity_all();
}
