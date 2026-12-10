// read off the shipped function, not guessed
//
// `TIBERIANDAWN/SUPER.CPP`, every member, with the closure read off `SUPER.H`,
// `FTIMER.H`, `DEFINES.H` and `JSHELL.H`. Each expected value below is the
// shipped arithmetic, and each was first checked against
// `cpp/harness/super_td_diff.cpp`, which drives the original C++ and this
// translation through the same sequences on the same frame clock.
//
// The rules that are not the natural reading:
//
// * `Suspend` only works while present, not ready and not one-time. A quiet
//   `Enable` of a one-time weapon therefore does *not* suspend it.
// * `Enable` fails while the weapon is present, so it is not idempotent.
// * `Discharged` returns true only for the one-time weapon; the normal weapon
//   recharges and answers false.
// * `AI` reports a state change, not readiness. The suspended case reports one
//   change when `OldStage` is reset to -1.
// * `Anim_Stage` is `Fixed_To_Cardinal(102, Cardinal_To_Fixed(RechargeTime,
//   RechargeTime-time))`, and both scalers are the shipped inline assembly:
//   `Fixed_To_Cardinal` rounds with `+ 0x80` and shifts by 8, while
//   `Cardinal_To_Fixed` returns the cardinal unchanged when the base is zero.

use std::sync::Mutex;

use cnc_super_td::*;

/// The frame clock and the voice recorder are process-global (the differential
/// harness needs that), so every test holds this for its whole body.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    unsafe { reset_fixture() }
}

fn voices() -> Vec<i32> {
    unsafe {
        let r = &*record();
        r.Speak[..r.SpeakCalls.max(0) as usize].to_vec()
    }
}

fn weapon(
    recharge: i32,
    recharge_voice: Vox,
    charging_voice: Vox,
    impatient_voice: Vox,
    suspend_voice: Vox,
) -> Super {
    Super::new(
        recharge,
        recharge_voice,
        charging_voice,
        impatient_voice,
        suspend_voice,
    )
}

/// The shipped enums, at their `DEFINES.H` values.
#[test]
fn the_shipped_vox_constants_are_pinned() {
    assert_eq!(VOX_NONE, -1);
    assert_eq!(VOX_FIRST, 0);
    assert_eq!(VOX_ION_CHARGING, 26);
    assert_eq!(VOX_ION_READY, 27);
    assert_eq!(VOX_NOT_READY, 35);
    assert_eq!(VOX_SUSPENDED, 40);
    assert_eq!(VOX_COUNT, 46);
    assert_eq!(ANIMATION_STAGES, 102);
}

/// The two fixed-point scalers are `JSHELL.H`'s inline assembly.
#[test]
fn the_fixed_scalers_are_the_shipped_assembly() {
    let _serial = serial();
    // `mul edx; add eax,080h; test eax,0FF000000h; jz ok; mov eax,0FFFFFFh;
    // ok: shr eax,8`.
    assert_eq!(fixed_to_cardinal(102, 0), 0);
    assert_eq!(fixed_to_cardinal(102, 64), 26);
    assert_eq!(fixed_to_cardinal(102, 128), 51);
    assert_eq!(fixed_to_cardinal(102, 256), 102);
    assert_eq!(
        fixed_to_cardinal(0x0FFFFFFF, 0xFF),
        0xFFFF,
        "the high-byte test answers 0xFFFF"
    );
    // `or ebx,ebx; jz fini; shl eax,8; xor edx,edx; div ebx; fini:`.
    assert_eq!(cardinal_to_fixed(100, 25), 64);
    assert_eq!(cardinal_to_fixed(100, 99), 253);
    assert_eq!(
        cardinal_to_fixed(0, 25),
        25,
        "a zero base returns the cardinal unchanged"
    );
}

/// A new weapon is absent, unready and at stage zero.
#[test]
fn a_new_weapon_is_absent() {
    let _serial = serial();
    reset();
    let s = weapon(
        100,
        VOX_ION_CHARGING,
        VOX_ION_READY,
        VOX_NOT_READY,
        VOX_SUSPENDED,
    );
    assert!(!s.is_present());
    assert!(!s.is_ready());
    assert!(!s.is_one_time());
    assert!(!s.is_suspended());
    assert_eq!(s.recharge_time(), 100, "the constructor stores the delay");
    assert_eq!(s.anim_stage(), 0, "an absent weapon has no animation");
    assert_eq!(s.control_time(), 0);
    assert_eq!(s.old_stage(), -1, "the constructor's sentinel");
    assert!(voices().is_empty());
}

/// `Enable` starts the charge, stores the one-time flag and is not idempotent.
#[test]
fn enable_starts_the_charge() {
    let _serial = serial();
    reset();
    let mut s = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(s.enable(false, false, false));
    assert!(s.is_present());
    assert!(!s.is_ready());
    assert!(!s.is_one_time());
    assert_eq!(s.control_time(), 100, "the countdown is the recharge time");
    assert_eq!(s.anim_stage(), 0, "no frames have passed");
    assert!(
        !s.enable(false, false, false),
        "a second Enable fails while present"
    );

    unsafe { set_frame(25) };
    assert_eq!(s.control_time(), 75);
    assert_eq!(s.anim_stage(), 26, "25 of 100 frames charged is stage 26");
    unsafe { set_frame(50) };
    assert_eq!(s.anim_stage(), 51);
    unsafe { set_frame(99) };
    assert_eq!(s.anim_stage(), 101);
    assert!(!s.is_ready());
}

/// `AI` reports stage changes, then expiry, and announces readiness to a player.
#[test]
fn ai_reports_stage_changes_and_expiry() {
    let _serial = serial();
    reset();
    let mut s = weapon(
        100,
        VOX_ION_READY,
        VOX_ION_CHARGING,
        VOX_NOT_READY,
        VOX_SUSPENDED,
    );
    assert!(s.enable(false, true, false));
    assert_eq!(
        voices(),
        vec![i32::from(VOX_ION_CHARGING)],
        "the player hears the charging voice"
    );

    unsafe { set_frame(20) };
    assert!(s.ai(true), "the stage moved off the -1 sentinel");
    assert_eq!(s.old_stage(), 20);
    assert!(!s.ai(true), "the same stage is not a second change");
    unsafe { set_frame(25) };
    assert!(s.ai(true), "stage 26 is a change");
    assert_eq!(s.old_stage(), 26);

    unsafe { set_frame(100) };
    assert!(s.ai(true), "the expiry is a change");
    assert!(s.is_ready());
    assert_eq!(s.control_time(), 0);
    assert_eq!(s.anim_stage(), ANIMATION_STAGES);
    assert_eq!(s.old_stage(), 26, "expiry does not move the stage");
    assert_eq!(
        voices(),
        vec![i32::from(VOX_ION_CHARGING), i32::from(VOX_ION_READY)],
        "the player hears the ready voice"
    );
    assert!(!s.ai(true), "a ready weapon reports nothing");
}

/// `Suspend` only works while present, unready and not one-time.
#[test]
fn suspend_resumes_where_it_stopped() {
    let _serial = serial();
    reset();
    let mut s = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(s.enable(false, false, false));
    unsafe { set_frame(20) };
    assert!(s.suspend(true));
    assert!(s.is_suspended());
    assert!(!s.suspend(true), "already suspended");
    assert_eq!(
        s.anim_stage(),
        20,
        "the shipped stage uses SuspendTime, 80 left is 20 charged"
    );
    unsafe { set_frame(70) };
    assert_eq!(s.control_time(), 30, "the countdown kept running");
    assert_eq!(s.anim_stage(), 20, "but the displayed stage did not");
    assert!(s.suspend(false));
    assert!(!s.is_suspended());
    assert_eq!(s.control_time(), 80, "the saved frames were restored");
    unsafe { set_frame(100) };
    assert_eq!(s.control_time(), 50);
    assert_eq!(s.anim_stage(), 51);
    unsafe { set_frame(150) };
    assert!(s.ai(false), "the restored countdown expires at frame 150");
    assert!(s.is_ready());

    // A ready weapon cannot be suspended, and a one-time weapon never can.
    assert!(!s.suspend(true), "a ready weapon cannot be suspended");
    let mut one = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(one.enable(true, false, false));
    assert!(!one.suspend(true), "a one-time weapon refuses suspension");
    assert!(!one.is_suspended());
}

/// A quiet `Enable` suspends an ordinary weapon but not a one-time one.
#[test]
fn quiet_enable_suspends_only_an_ordinary_weapon() {
    let _serial = serial();
    reset();
    let mut normal = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(normal.enable(false, true, true));
    assert!(normal.is_suspended(), "quiet starts suspended");
    assert_eq!(normal.control_time(), 100);
    assert_eq!(normal.anim_stage(), 0);
    assert!(
        voices().is_empty(),
        "quiet also suppresses the charging voice"
    );

    let mut one = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(one.enable(true, false, true));
    assert!(
        !one.is_suspended(),
        "the one-time flag refuses the quiet Suspend"
    );
}

/// `Remove` refuses a one-time weapon unless forced, and clears ready+present.
#[test]
fn remove_refuses_a_one_time_weapon_unless_forced() {
    let _serial = serial();
    reset();
    let mut s = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(!s.remove(false), "an absent weapon is not removed");
    assert!(s.enable(false, false, false));
    assert!(s.remove(false));
    assert!(!s.is_present());
    assert!(!s.is_ready());
    assert!(!s.remove(false), "already absent");

    let mut one = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(one.enable(true, false, false));
    assert!(!one.remove(false), "a one-time weapon refuses");
    assert!(one.is_present());
    assert!(one.remove(true), "unless forced");
    assert!(!one.is_present());
    assert!(!one.is_one_time(), "Is_One_Time is the flag and presence");
}

/// `Discharged` recharges an ordinary weapon and removes a one-time one.
#[test]
fn discharged_recharges_or_removes() {
    let _serial = serial();
    reset();
    let mut normal = weapon(50, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(normal.enable(false, false, false));
    unsafe { set_frame(10) };
    normal.forced_charge(false);
    assert!(normal.is_ready());
    assert!(
        !normal.discharged(false),
        "the ordinary weapon recharges and answers false"
    );
    assert!(!normal.is_ready());
    assert_eq!(normal.control_time(), 50, "the countdown restarted");
    assert_eq!(normal.old_stage(), -1);
    assert!(normal.is_present());

    let mut one = weapon(50, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(one.enable(true, false, false));
    one.forced_charge(false);
    assert!(one.discharged(true), "the one-time weapon is removed");
    assert!(!one.is_present());
    assert!(!one.is_ready());
    assert!(!one.is_one_time());
}

/// `Forced_Charge` fills the weapon, clears suspension and announces.
#[test]
fn forced_charge_fills_and_announces() {
    let _serial = serial();
    reset();
    let mut s = weapon(100, VOX_ION_READY, VOX_ION_CHARGING, VOX_NONE, VOX_NONE);
    s.forced_charge(true);
    assert!(!s.is_ready(), "an absent weapon refuses the charge");
    assert!(voices().is_empty());

    assert!(s.enable(false, false, false));
    assert!(s.suspend(true));
    assert!(s.is_suspended());
    s.forced_charge(true);
    assert!(s.is_ready());
    assert!(!s.is_suspended(), "the forced charge clears the suspension");
    assert_eq!(s.anim_stage(), ANIMATION_STAGES);
    assert_eq!(voices(), vec![i32::from(VOX_ION_READY)]);
}

/// `Impatient_Click` chooses the suspended voice when suspended, else the
/// impatient one, and stays silent on `VOX_NONE`.
#[test]
fn impatient_click_picks_the_shipped_voice() {
    let _serial = serial();
    reset();
    let mut s = weapon(100, VOX_NONE, VOX_NONE, VOX_NOT_READY, VOX_SUSPENDED);
    s.impatient_click();
    assert_eq!(voices(), vec![i32::from(VOX_NOT_READY)]);
    unsafe { reset_fixture() };
    assert!(
        s.enable(false, false, true),
        "quiet enable suspends the ordinary weapon"
    );
    assert!(s.is_suspended());
    s.impatient_click();
    assert_eq!(voices(), vec![i32::from(VOX_SUSPENDED)]);

    unsafe { reset_fixture() };
    let silent = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    silent.impatient_click();
    assert!(voices().is_empty(), "VOX_NONE is silent");
}

/// A suspended weapon reports one state change when `OldStage` is reset.
#[test]
fn ai_reports_the_suspension_once() {
    let _serial = serial();
    reset();
    let mut s = weapon(100, VOX_NONE, VOX_NONE, VOX_NONE, VOX_NONE);
    assert!(s.enable(false, false, false));
    unsafe { set_frame(20) };
    assert!(s.ai(false), "the first stage is a change");
    assert_eq!(s.old_stage(), 20);
    assert!(s.suspend(true));
    assert!(
        s.ai(false),
        "the suspension resets the stage and reports it"
    );
    assert_eq!(s.old_stage(), -1);
    assert!(!s.ai(false), "and only once");
}
