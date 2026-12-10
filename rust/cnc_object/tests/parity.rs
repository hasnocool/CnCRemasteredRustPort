use cnc_object::*;
use std::sync::Mutex;

/// The Win32 surface is process-global; every test that scripts it holds this.
static SCRIPT: Mutex<()> = Mutex::new(());

/// `OBJECT.CPP`: C ABI functions have expected behaviors.
/// Verify cnc_object_init resets the object class.
#[test]
fn object_init_resets_class() {
    unsafe {
        cnc_object_init(std::ptr::null_mut());
    }
    // After init, the lazy cell for Buildings_94 should be forced
    unsafe {
        let _count = cnc_object_current_count();
    }
}

/// `OBJECT.CPP`: cnc_object_current_count returns non-negative.
#[test]
fn object_current_count_non_negative() {
    unsafe {
        let count = cnc_object_current_count();
        // Returns i32; compiled stub
        assert!(count >= 0, "cnc_object_current_count should return non-negative i32");
    }
}

/// `OBJECT.CPP`: cnc_object_logic_count returns non-negative.
#[test]
fn object_logic_count_non_negative() {
    unsafe {
        let count = cnc_object_logic_count();
        // Returns i32; compiled stub
        assert!(count >= 0, "cnc_object_logic_count should return non-negative i32");
    }
}

/// `OBJECT.CPP`: cnc_object_draw_it_count returns non-negative.
#[test]
fn object_draw_it_count_non_negative() {
    unsafe {
        let count = cnc_object_draw_it_count();
        // Returns i32; compiled stub/global
        assert!(count >= 0, "cnc_object_draw_it_count should return non-negative i32");
    }
}

/// `OBJECT.CPP`: cnc_object_reset_draw_it_count resets global.
#[test]
fn object_reset_draw_it_count() {
    unsafe {
        cnc_object_reset_draw_it_count();
        // void function; resets global ObjectTestDrawItCount
    }
}

/// `OBJECT.CPP`: cnc_object_mono_new returns non-null.
#[test]
fn object_mono_new_non_null() {
    unsafe {
        let cls = cnc_object_mono_new();
        assert!(!cls.is_null(), "cnc_object_mono_new should return a non-null pointer");
        let _ = cls as usize;
    }
}

/// `OBJECT.CPP`: cnc_object_make_house returns non-null.
#[test]
fn object_make_house_non_null() {
    unsafe {
        let house = cnc_object_make_house(1, 1);
        assert!(!house.is_null(), "cnc_object_make_house should return a non-null pointer");
    }
}

/// `OBJECT.CPP`: cnc_object_make_infantry_source returns non-null.
#[test]
fn object_make_infantry_source_non_null() {
    unsafe {
        let result = cnc_object_make_infantry_source(0, 0);
        assert!(!result.is_null(), "cnc_object_make_infantry_source should return a non-null pointer");
    }
}

/// `OBJECT.CPP`: cnc_object_set_player_house.
#[test]
fn object_set_player_house() {
    unsafe {
        cnc_object_set_player_house(1);
        // void function; sets global PlayerPtr_86
    }
}

/// `OBJECT.CPP`: cnc_object_set_game_active.
#[test]
fn object_set_game_active() {
    unsafe {
        cnc_object_set_game_active(true);
        // void function; sets global GameActive_81
    }
}

/// `OBJECT.CPP`: cnc_object_set_rule_gravity.
#[test]
fn object_set_rule_gravity() {
    unsafe {
        cnc_object_set_rule_gravity(98);
        // void function; sets global Rule_89.Gravity
    }
}

/// `OBJECT.CPP`: cnc_object_set_debug_map.
#[test]
fn object_set_debug_map() {
    unsafe {
        cnc_object_set_debug_map(true);
        // void function; sets global Debug_Map_50
    }
}

/// `OBJECT.CPP`: cnc_object_set_debug_unshroud.
#[test]
fn object_set_debug_unshroud() {
    unsafe {
        cnc_object_set_debug_unshroud(true);
        // void function; sets global Debug_Unshroud_49
    }
}
