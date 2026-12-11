use std::ffi::c_char;
use std::sync::{Mutex, MutexGuard};

use cnc_display::*;

fn serial() -> MutexGuard<'static, ()> {
    static SERIAL: Mutex<()> = Mutex::new(());
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh_display() -> Box<DisplayClass> {
    cnc_display_stub_reset();
    cnc_display_reset_layer_counters();
    let d = new_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    unsafe {
        DisplayClass::One_Time(ptr);
        MapClass::Set_Map_Dimensions(ptr as *mut MapClass, 0, 0, 128, 128);
    }
    d
}

fn fresh_house(ty: i32) -> *mut HouseClass {
    let h = unsafe { HouseClass::Stub_Make_House(ty as HousesType) };
    unsafe {
        HouseClass::Stub_Set_House(h, ty as HousesType);
        house_set(h, 0, 0);
        house_set(h, 1, 0);
        house_set(h, 2, 0);
        house_set(h, 3, 0);
        house_set(h, 4, 0);
        house_set(h, 5, 0);
        house_set(h, 6, 0);
        house_set(h, 7, 0);
        house_set(h, 8, 0);
    }
    h
}

#[test]
fn ctor_state() {
    let _g = serial();
    cnc_display_setup_globals();
    let d = new_display();
    assert_eq!(d.TacLeptonWidth, 13 * 256);
    assert_eq!(d.TacLeptonHeight, 8 * 256);
    assert_eq!(d.IsToRedraw, 1);
    assert_eq!(d.PendingHouse, HousesType_HOUSE_NONE);
    assert_eq!(d.IsTargettingMode, SpecialWeaponType_SPC_NONE);
    assert_eq!(d.TacPixelX, 0);
    assert_eq!(d.TacPixelY, 8);
    assert!(d.CursorSize.is_null());
}

#[test]
fn coord_pixel_conversions() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    unsafe {
        DisplayClass::Set_View_Dimensions(ptr, 10, 10, 16, 12);
        let tac = XY_Coord_30(10 * 256, 8 * 256);
        (*ptr).TacticalCoord = tac;
        (*ptr).DesiredTacticalCoord = tac;
        assert_eq!(
            DisplayClass::Pixel_To_Coord(ptr, 34, 34),
            XY_Coord_30(11 * 256, 9 * 256)
        );
        assert_eq!(
            DisplayClass::Click_Cell_Calc(ptr, 34, 34),
            XY_Cell_29(11, 9)
        );
        assert_eq!(DisplayClass::Click_Cell_Calc(ptr, 0, 0), -1);
        let mut x = -1;
        let mut y = -1;
        assert!(DisplayClass::Coord_To_Pixel(
            ptr,
            XY_Coord_30(11 * 256, 9 * 256),
            &mut x,
            &mut y
        ));
        assert_eq!((x, y), (24, 24));
    }
}

#[test]
fn cursor_shape_pos_and_mark() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    let player = fresh_house(HousesType_HOUSE_SPAIN as i32);
    unsafe { *PlayerPtr_56_get_mut() = player };
    let shape: [i16; 5] = [0, 1, 128, 129, 32767];
    unsafe {
        DisplayClass::Set_View_Dimensions(ptr, 0, 0, 16, 12);
        DisplayClass::Set_Cursor_Shape(ptr, shape.as_ptr());
        // Shipped Get_Occupy_Dimensions leaves w/h at 0 for a non-null
        // list (the `if (!list)` guard), so ZoneOffset stays 0.
        assert_eq!((*ptr).ZoneOffset, 0);
        let prev = DisplayClass::Set_Cursor_Pos(ptr, 200);
        assert_eq!(prev, 0);
        // Set_Cursor_Pos clamps x to the 16-cell view: 200 -> cell 144.
        for cell in [144i32, 145, 272, 273] {
            let c = display_cell(ptr, cell);
            assert!((*c).IsCursorHere, "cell {cell} cursor");
        }
        let mut w = -1;
        let mut h = -1;
        DisplayClass::Get_Occupy_Dimensions(ptr, &mut w, &mut h, shape.as_ptr());
        assert_eq!((w, h), (0, 0));
    }
}

#[test]
fn scroll_edges() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    unsafe {
        DisplayClass::Set_View_Dimensions(ptr, 0, 0, 10, 8);
        *ScenarioInit_86_get_mut() = 1;
        DisplayClass::Set_Tactical_Position(ptr, XY_Coord_30(20 * 256, 20 * 256));
        *ScenarioInit_86_get_mut() = 0;
        let mut dist = 256;
        assert!(DisplayClass::Scroll_Map(
            ptr,
            DirType_DIR_E,
            &mut dist,
            true
        ));
        assert_eq!(dist, 256);
        // Shipped Set_Tactical_Position ignores its input coordinate
        // (xx/yy start at 0), so Desired becomes the map origin.
        assert_eq!((*ptr).DesiredTacticalCoord, 0);
        assert_eq!((*ptr).TacticalCoord, 0); // origin bug above: input ignored
        let mut zero = 0;
        assert!(!DisplayClass::Scroll_Map(
            ptr,
            DirType_DIR_N,
            &mut zero,
            true
        ));
    }
}

#[test]
fn shadow_and_map_cell() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    let player = fresh_house(HousesType_HOUSE_SPAIN as i32);
    unsafe {
        house_set(player, 0, 1);
        *PlayerPtr_56_get_mut() = player;
        DisplayClass::Set_View_Dimensions(ptr, 0, 0, 16, 12);
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let cell = XY_Cell_29(10 + dx, 10 + dy);
                let c = display_cell(ptr, cell as i32);
                CellClass::Set_Mapped(c, player, true);
            }
        }
        let centre = XY_Cell_29(10, 10);
        // Unmapped centre presumes solid black.
        assert_eq!(DisplayClass::Cell_Shadow(ptr, centre, player), -2);
        // Map edge guard.
        assert_eq!(DisplayClass::Cell_Shadow(ptr, XY_Cell_29(0, 0), player), -1);
        assert!(DisplayClass::Map_Cell(ptr, centre, player, true, true));
        let c = display_cell(ptr, centre as i32);
        assert!(CellClass::Is_Mapped(c, player));
    }
}

#[test]
fn proximity_check() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    let player = fresh_house(HousesType_HOUSE_SPAIN as i32);
    unsafe { *PlayerPtr_56_get_mut() = player };
    let bt = new_building_type();
    unsafe {
        type_set(bt as *mut TechnoTypeClass, 2, 1);
        type_set(bt as *mut TechnoTypeClass, 4, 1);
        DisplayClass::Set_View_Dimensions(ptr, 0, 0, 16, 12);
        let list: [i16; 2] = [0, 32767];
        let trycell = XY_Cell_29(10, 10);
        assert!(!DisplayClass::Passes_Proximity_Check(
            ptr,
            bt as *const ObjectTypeClass,
            HousesType_HOUSE_SPAIN,
            list.as_ptr(),
            trycell
        ));
        let base = new_object(5);
        (*(base as *mut TechnoClass)).House = player;
        (*(base as *mut TechnoClass)).Class = bt as *const TechnoTypeClass;
        let east = display_cell(ptr, XY_Cell_29(11, 10) as i32);
        (*east).BuildingPtr = base as *mut BuildingClass;
        assert!(DisplayClass::Passes_Proximity_Check(
            ptr,
            bt as *const ObjectTypeClass,
            HousesType_HOUSE_SPAIN,
            list.as_ptr(),
            trycell
        ));
    }
}

#[test]
fn mouse_up_shapes() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    let cell = unsafe { XY_Cell_29(10, 10) };
    unsafe {
        DisplayClass::Mouse_Left_Up(
            ptr,
            cell,
            true,
            std::ptr::null_mut(),
            ActionType_ACTION_REPAIR,
            false,
        );
        assert_eq!((*ptr).LastMouseShape, MouseType_MOUSE_NO_REPAIR as i32);
        DisplayClass::Mouse_Left_Up(
            ptr,
            cell,
            false,
            std::ptr::null_mut(),
            ActionType_ACTION_SELECT,
            false,
        );
        assert_eq!((*ptr).LastMouseShape, MouseType_MOUSE_CAN_SELECT as i32);
        DisplayClass::Mouse_Left_Up(
            ptr,
            cell,
            false,
            std::ptr::null_mut(),
            ActionType_ACTION_NUKE_BOMB,
            false,
        );
        assert_eq!((*ptr).LastMouseShape, MouseType_MOUSE_NUCLEAR_BOMB as i32);
    }
}

#[test]
fn ini_roundtrip() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    let ini = new_ini();
    let ini_ptr = &*ini as *const CCINIClass as *mut CCINIClass;
    unsafe {
        let set = |sec: &[u8], entry: &[u8], v: i32| {
            CCINIClass::Stub_Set_Int(
                ini_ptr,
                sec.as_ptr() as *const c_char,
                entry.as_ptr() as *const c_char,
                v,
            );
        };
        set(b"Map\0", b"X\0", 2);
        set(b"Map\0", b"Y\0", 3);
        set(b"Map\0", b"Width\0", 50);
        set(b"Map\0", b"Height\0", 40);
        set(b"Map\0", b"Theater\0", TheaterType_THEATER_SNOW as i32);
        set(b"Waypoints\0", b"98\0", 1234);
        DisplayClass::Read_INI(ptr, ini_ptr);
        assert_eq!((*ptr).MapCellWidth, 50);
        assert_eq!((*ptr).MapCellHeight, 40);
        let out = new_ini();
        let out_ptr = &*out as *const CCINIClass as *mut CCINIClass;
        DisplayClass::Write_INI(ptr, out_ptr);
        assert_eq!(
            CCINIClass::Get_Int(
                out_ptr,
                c"Map".as_ptr() as *const c_char,
                c"Width".as_ptr() as *const c_char,
                -1
            ),
            50
        );
        assert_eq!(
            CCINIClass::Get_Int(
                out_ptr,
                c"Waypoints".as_ptr() as *const c_char,
                c"98".as_ptr() as *const c_char,
                -1
            ),
            1234
        );
    }
}

#[test]
fn calculated_cell_north() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    let rv: [i32; 1] = [5];
    // Shipped Calculated_Cell probes one cell past the map edge
    // (incell = trycell + modifier); pad the array so that probe
    // stays inside the allocation in this test.
    cnc_display_array_resize(ptr, 16384 + 512);
    unsafe {
        Stub_Set_Random_Values_154(rv.as_ptr(), 1);
        let cell = DisplayClass::Calculated_Cell(
            ptr,
            SourceType_SOURCE_NORTH,
            -1,
            -1,
            SpeedType_SPEED_FOOT,
            false,
            MZoneType_MZONE_NORMAL,
        );
        assert_eq!(cell, XY_Cell_29(5, -1));
    }
}

#[test]
fn select_these_box() {
    let _g = serial();
    let d = fresh_display();
    let ptr = &*d as *const DisplayClass as *mut DisplayClass;
    let player = fresh_house(HousesType_HOUSE_SPAIN as i32);
    unsafe {
        house_set(player, 1, 1);
        house_set(player, 2, 1);
        *PlayerPtr_56_get_mut() = player;
        (*ptr).TacticalCoord = 0;
        (*ptr).DesiredTacticalCoord = 0;
        let tt = new_techno_type();
        type_set(tt, 0, 1);
        let unit = new_object(3);
        object_set(unit, 1, XY_Coord_30(300, 300) as i64);
        object_set(unit, 8, HousesType_HOUSE_SPAIN as i64);
        (*(unit as *mut TechnoClass)).House = player;
        (*(unit as *mut TechnoClass)).Class = tt;
        (*unit).TypePtr = tt as *const ObjectTypeClass;
        let far = new_object(3);
        object_set(far, 1, XY_Coord_30(5000, 5000) as i64);
        object_set(far, 8, HousesType_HOUSE_SPAIN as i64);
        (*(far as *mut TechnoClass)).House = player;
        (*(far as *mut TechnoClass)).Class = tt;
        (*far).TypePtr = tt as *const ObjectTypeClass;
        DisplayClass::Submit(ptr, unit, LayerType_LAYER_GROUND);
        DisplayClass::Submit(ptr, far, LayerType_LAYER_GROUND);
        DisplayClass::Select_These(ptr, XY_Coord_30(0, 0), XY_Coord_30(2560, 2560), false);
        let cur =
            CurrentObject_63_get_mut() as *mut DynamicVectorArrayClass_ObjectClass_ptr__20__0_;
        assert_eq!(
            DynamicVectorArrayClass_ObjectClass_ptr__20__0_::Count_3(cur),
            1
        );
        let first = *DynamicVectorArrayClass_ObjectClass_ptr__20__0_::operator_index_5(cur, 0);
        assert_eq!(first, unit);
    }
}

#[test]
fn closest_free_spot_null_high_coord() {
    let _g = serial();
    // HIGH_COORD mask 2147516416 (0x80008000); generated returns 0x00800080 without derefing this.
    assert_eq!(
        cnc_display_closest_free_spot(std::ptr::null(), 2147516416, 0),
        0x0080_0080
    );
}
