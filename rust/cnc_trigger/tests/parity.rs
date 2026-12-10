// read off the shipped function, not guessed
//
// `REDALERT/TRIGGER.CPP:60-494`, `TRIGGER.H:42-115`, `TRIGTYPE.H:47-140`,
// `TEVENT.H:33-160`, `TACTION.H:33-123` and `DEFINES.H:421-456,557,587,605-617`.
// The event/action evaluators are the recorders declared in
// `cpp/extracted/trigger/triggerstub.h`; the module's own control flow is what
// these tests pin.

use cnc_trigger::{
    as_target, create, delete, detach, detach_record, detach_reset, find_or_make, frame,
    game_active, house_ptr, logic_trigger_id, logic_triggers_count, logic_triggers_set,
    map_cell_trigger, map_trigger_id, map_triggers_count, map_triggers_set, new_type, set_frame,
    set_game_active, set_logic_trigger_id, set_map_cell_trigger, set_map_trigger_id, spring,
    trigger_count, trigger_id, trigger_init, trigger_ptr, AttachType_ATTACH_GENERAL,
    AttachType_ATTACH_MAP, AttachType_ATTACH_NONE, HousesType_HOUSE_NONE, HousesType_HOUSE_USSR,
    MultiStyleType_MULTI_AND, MultiStyleType_MULTI_LINKED, MultiStyleType_MULTI_ONLY,
    MultiStyleType_MULTI_OR, ObjectClass, RTTIType_RTTI_TRIGGER, RTTIType_RTTI_TRIGGERTYPE,
    TActionType_TACTION_ALLOWWIN, TActionType_TACTION_NONE, TEventType_TEVENT_ANY,
    TEventType_TEVENT_ATTACKED, TEventType_TEVENT_NONE, TICKS_PER_SECOND,
};

/// The pools and the frame clock are process-global (the differential needs
/// that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset_world() {
    set_frame(0);
    trigger_init();
    detach_reset();
    set_game_active(false);
    set_logic_trigger_id(0);
    set_map_trigger_id(0);
    cnc_trigger::logic_triggers_clear();
    cnc_trigger::map_triggers_clear();
    cnc_trigger::map_clear();
}

fn type_ptr(value: &mut cnc_trigger::TriggerTypeClass) -> *mut cnc_trigger::TriggerTypeClass {
    value as *mut _
}

#[test]
fn the_shipped_enumerations_are_pinned() {
    assert_eq!(RTTIType_RTTI_TRIGGER, 26);
    assert_eq!(RTTIType_RTTI_TRIGGERTYPE, 27);
    assert_eq!(TEventType_TEVENT_NONE, 0);
    assert_eq!(TEventType_TEVENT_ANY, 8);
    assert_eq!(TEventType_TEVENT_ATTACKED, 6);
    assert_eq!(TActionType_TACTION_NONE, 0);
    assert_eq!(TActionType_TACTION_ALLOWWIN, 15);
    assert_eq!(AttachType_ATTACH_NONE, 0);
    assert_eq!(AttachType_ATTACH_MAP, 0x04);
    assert_eq!(AttachType_ATTACH_GENERAL, 0x10);
    assert_eq!(MultiStyleType_MULTI_ONLY, 0);
    assert_eq!(MultiStyleType_MULTI_AND, 1);
    assert_eq!(MultiStyleType_MULTI_OR, 2);
    assert_eq!(MultiStyleType_MULTI_LINKED, 3);
    assert_eq!(cnc_trigger::PERSISTANT_VOLATILE, 0);
    assert_eq!(cnc_trigger::PERSISTANT_SEMIPERSISTANT, 1);
    assert_eq!(cnc_trigger::PERSISTANT_PERSISTANT, 2);
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_USSR, 2);
    assert_eq!(TICKS_PER_SECOND, 15);
}

#[test]
fn a_fresh_type_is_at_the_shipped_defaults() {
    let type_ = new_type();
    assert_eq!(type_.House, HousesType_HOUSE_NONE);
    assert_eq!(type_.IsPersistant, cnc_trigger::PERSISTANT_VOLATILE);
    assert_eq!(type_.EventControl, MultiStyleType_MULTI_ONLY);
    assert_eq!(type_.ActionControl, MultiStyleType_MULTI_ONLY);
    assert_eq!(type_.Attach, AttachType_ATTACH_NONE);
    assert_eq!(type_.IsActive, 0);
    assert_eq!(type_.Event1.Event, TEventType_TEVENT_NONE);
    assert_eq!(type_.Event2.Event, TEventType_TEVENT_NONE);
    assert_eq!(type_.Action1.Action, TActionType_TACTION_NONE);
    assert_eq!(type_.Action2.Action, TActionType_TACTION_NONE);
}

#[test]
fn the_constructor_takes_the_pool_id_and_leaves_the_active_flag() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    let trigger = create(type_ptr(&mut type_));
    assert!(!trigger.is_null());

    unsafe {
        assert_eq!((*trigger).ID, 0);
        assert_eq!((*trigger).RTTI, RTTIType_RTTI_TRIGGER);
        assert_eq!(
            (*trigger).IsActive,
            1,
            "operator new set it before the ctor"
        );
        assert_eq!((*trigger).AttachCount, 0);
        assert_eq!((*trigger).Cell, 0);
        assert!(cnc_trigger::CCPtr_TriggerTypeClass_::Is_Valid(
            &raw const (*trigger).Class
        ));
        assert_eq!(trigger_id(trigger), 0);
        // The two per-trigger event states are reset, not left uninitialised.
        assert_eq!((*trigger).Event1.IsTripped, 0);
        assert_eq!((*trigger).Event1.Timer.DelayTime, 0);
        assert_eq!((*trigger).Event1.Timer.Started, 0);
        assert_eq!(as_target(trigger), (26 << 24) | 0);

        delete(trigger);
    }
    assert_eq!(trigger_count(), 0);
}

#[test]
fn spring_runs_the_first_event_then_the_actions() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    type_.House = HousesType_HOUSE_USSR;
    type_.Event1.Result = 1;
    type_.Action1.Result = 0;
    type_.Action2.Result = 0;
    let trigger = create(type_ptr(&mut type_));

    let mut object: ObjectClass = unsafe { std::mem::zeroed() };
    let answer = unsafe { spring(trigger, TEventType_TEVENT_ATTACKED, &mut object, 0, false) };
    assert!(!answer, "no action performed, so not sprung");

    // The recorder saw the shipped arguments.
    assert_eq!(type_.Event1.Calls, 1);
    assert_eq!(type_.Event1.LastEvent, TEventType_TEVENT_ATTACKED);
    assert_eq!(type_.Event1.LastHouse, HousesType_HOUSE_USSR);
    assert_eq!(type_.Event1.LastObject, 1);
    assert_eq!(type_.Event1.LastForced, 0);
    assert_eq!(type_.Action1.Calls, 1);
    assert_eq!(type_.Action1.LastId, 0);
    assert_eq!(type_.Action1.LastCell, 0);
    // `ok` false, so the events are not reset.
    assert_eq!(type_.Event1.Result, 1);

    unsafe {
        delete(trigger);
    }
}

#[test]
fn multi_only_ignores_the_second_event() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    type_.Event1.Result = 0;
    type_.Event2.Result = 1;
    type_.EventControl = MultiStyleType_MULTI_ONLY;
    let trigger = create(type_ptr(&mut type_));
    let mut object: ObjectClass = unsafe { std::mem::zeroed() };
    unsafe {
        spring(trigger, TEventType_TEVENT_ANY, &mut object, 0, false);
    }
    assert_eq!(type_.Event1.Calls, 1);
    assert_eq!(type_.Event2.Calls, 0, "MULTI_ONLY never evaluates Event2");
    unsafe {
        delete(trigger);
    }
}

#[test]
fn multi_and_requires_both_events() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    type_.Event1.Result = 1;
    type_.Event2.Result = 0;
    type_.EventControl = MultiStyleType_MULTI_AND;
    type_.Action1.Result = 1;
    let trigger = create(type_ptr(&mut type_));
    let mut object: ObjectClass = unsafe { std::mem::zeroed() };
    let answer = unsafe { spring(trigger, TEventType_TEVENT_ANY, &mut object, 0, false) };
    assert!(!answer);
    assert_eq!(type_.Event2.Calls, 1);
    assert_eq!(type_.Action1.Calls, 0, "not executed");

    // Both true: executed.
    type_.Event2.Result = 1;
    type_.Action1.Result = 0;
    let answer = unsafe { spring(trigger, TEventType_TEVENT_ANY, &mut object, 0, false) };
    assert!(!answer);
    assert_eq!(type_.Action1.Calls, 1);
    unsafe {
        delete(trigger);
    }
}

#[test]
fn multi_or_and_linked_evaluate_the_second_event() {
    let _serial = serial();
    reset_world();

    for control in [MultiStyleType_MULTI_OR, MultiStyleType_MULTI_LINKED] {
        trigger_init();
        let mut type_ = new_type();
        type_.Event1.Result = 0;
        type_.Event2.Result = 1;
        type_.EventControl = control;
        type_.Action1.Result = 0;
        type_.Action2.Result = 0;
        let trigger = create(type_ptr(&mut type_));
        let mut object: ObjectClass = unsafe { std::mem::zeroed() };
        unsafe {
            spring(trigger, TEventType_TEVENT_ANY, &mut object, 0, false);
        }
        assert_eq!(type_.Event2.Calls, 1, "control {}", control);
        if control == MultiStyleType_MULTI_LINKED {
            // Linked: only the matching event's action runs.
            assert_eq!(type_.Action1.Calls, 0);
            assert_eq!(type_.Action2.Calls, 1);
        } else {
            // `ActionControl` is `MULTI_ONLY`, so only the first action runs.
            assert_eq!(type_.Action1.Calls, 1);
            assert_eq!(type_.Action2.Calls, 0);
        }
        unsafe {
            delete(trigger);
        }
    }
}

#[test]
fn a_volatile_trigger_deletes_itself_after_a_successful_action() {
    let _serial = serial();
    reset_world();
    set_game_active(false);

    let mut type_ = new_type();
    type_.Event1.Result = 1;
    type_.Action1.Result = 1;
    type_.IsPersistant = cnc_trigger::PERSISTANT_VOLATILE;
    let trigger = create(type_ptr(&mut type_));
    let target = unsafe { as_target(trigger) };

    let mut object: ObjectClass = unsafe { std::mem::zeroed() };
    let answer = unsafe { spring(trigger, TEventType_TEVENT_ANY, &mut object, 0, false) };
    assert!(answer, "the trigger sprang");
    assert_eq!(detach_record().Calls, 1);
    assert_eq!(detach_record().LastTarget, target);
    assert_eq!(detach_record().LastAll, 1);
    assert_eq!(trigger_count(), 0, "the pool released the object");
}

#[test]
fn a_semipersistant_trigger_counts_its_attachments() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    type_.Event1.Result = 1;
    type_.Action1.Result = 1;
    type_.IsPersistant = cnc_trigger::PERSISTANT_SEMIPERSISTANT;
    let trigger = create(type_ptr(&mut type_));
    unsafe {
        (*trigger).AttachCount = 2;
        (*trigger).Cell = 77;
    }

    let mut object: ObjectClass = unsafe { std::mem::zeroed() };
    object.Trigger = trigger;
    set_map_cell_trigger(77, trigger);

    let answer = unsafe { spring(trigger, TEventType_TEVENT_ANY, &mut object, 77, false) };
    assert!(!answer, "one attachment left, so not sprung");
    assert_eq!(object.Trigger.is_null(), true, "the object is detached");
    assert_eq!(map_cell_trigger(77).is_null(), true, "the cell is detached");
    assert_eq!(unsafe { (*trigger).AttachCount }, 1);
    assert_eq!(detach_record().Calls, 0);

    unsafe {
        delete(trigger);
    }
}

#[test]
fn a_forced_trigger_uses_the_embedded_cell() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    type_.Event1.Result = 0;
    type_.Event2.Result = 0;
    type_.Action1.Result = 0;
    type_.Action2.Result = 0;
    type_.EventControl = MultiStyleType_MULTI_AND;
    type_.ActionControl = MultiStyleType_MULTI_AND;
    let trigger = create(type_ptr(&mut type_));
    unsafe {
        (*trigger).Cell = 1234;
    }

    let mut object: ObjectClass = unsafe { std::mem::zeroed() };
    let answer = unsafe { spring(trigger, TEventType_TEVENT_ANY, &mut object, 99, true) };
    assert!(!answer);
    assert_eq!(type_.Action1.LastCell, 1234, "the embedded cell wins");
    assert_eq!(type_.Action2.LastCell, 1234);
    assert_eq!(type_.Event1.LastForced, 1);
    assert_eq!(type_.Event1.Calls, 1, "the first event still runs");
    assert_eq!(
        type_.Event2.Calls, 0,
        "forced skips the event-control switch"
    );
    unsafe {
        delete(trigger);
    }
}

#[test]
fn an_inactive_trigger_answers_true_before_the_action_bookkeeping() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    type_.Event1.Result = 1;
    type_.Action1.Result = 1;
    let trigger = create(type_ptr(&mut type_));
    unsafe {
        (*trigger).IsActive = 0;
    }
    let mut object: ObjectClass = unsafe { std::mem::zeroed() };
    let answer = unsafe { spring(trigger, TEventType_TEVENT_ANY, &mut object, 0, false) };
    assert!(answer);
    assert_eq!(
        detach_record().Calls,
        0,
        "no detach for an inactive trigger"
    );
    assert_eq!(trigger_count(), 1, "not deleted");
    unsafe {
        delete(trigger);
    }
}

#[test]
fn find_or_make_reuses_the_same_type() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    let first = find_or_make(type_ptr(&mut type_));
    assert!(!first.is_null());
    let second = find_or_make(type_ptr(&mut type_));
    assert_eq!(first, second);
    assert_eq!(trigger_count(), 1);

    // A different type creates a second trigger.
    let mut other = new_type();
    let third = find_or_make(type_ptr(&mut other));
    assert_ne!(first, third);
    assert_eq!(trigger_count(), 2);

    unsafe {
        delete(first);
        delete(third);
    }
    assert_eq!(trigger_count(), 0);
}

#[test]
fn the_destructor_updates_the_id_counters_and_the_house_blockage() {
    let _serial = serial();
    reset_world();
    set_game_active(true);

    let mut type_ = new_type();
    type_.House = HousesType_HOUSE_USSR;
    type_.Action1.Action = TActionType_TACTION_ALLOWWIN;
    type_.Attach = AttachType_ATTACH_GENERAL;
    let trigger = create(type_ptr(&mut type_));

    // The trigger sits at index 0 of the logic vector; the counter is at 1.
    logic_triggers_set(0, trigger);
    set_logic_trigger_id(1);
    set_map_trigger_id(1);
    map_triggers_set(0, trigger);
    let house = house_ptr(HousesType_HOUSE_USSR as i32);
    unsafe {
        (*house).Blockage = 1;
    }

    unsafe {
        delete(trigger);
    }
    assert_eq!(logic_trigger_id(), 0, "the logic counter decremented");
    assert_eq!(map_trigger_id(), 1, "the map attach bit is not set");
    let house = house_ptr(HousesType_HOUSE_USSR as i32);
    unsafe {
        assert_eq!((*house).Blockage, 0, "the blockage decremented");
        assert_eq!((*house).BorrowedTime, (TICKS_PER_SECOND * 4) as u32);
    }
}

#[test]
fn detach_is_the_target_kind_test_only() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    let trigger = create(type_ptr(&mut type_));
    unsafe {
        detach(trigger, (27 << 24) | 5, true);
        detach(trigger, (26 << 24) | 5, true);
        detach(trigger, 0, true);
        assert_eq!(game_active(), false);
        delete(trigger);
    }
    assert_eq!(logic_triggers_count(), 0);
    assert_eq!(map_triggers_count(), 0);
}

#[test]
fn the_map_index_masks_into_the_shipped_128_by_128() {
    let _serial = serial();
    reset_world();

    let mut type_ = new_type();
    let trigger = create(type_ptr(&mut type_));
    set_map_cell_trigger(0, trigger);
    assert_eq!(map_cell_trigger(0), trigger);
    // The index masks to 14 bits, so 16384 aliases 0.
    assert_eq!(map_cell_trigger(16384), trigger);
    assert_eq!(frame(), 0);
    unsafe {
        delete(trigger);
    }
}
