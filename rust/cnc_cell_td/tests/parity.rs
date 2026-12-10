//! Parity checks for the Tiberian Dawn `CellClass` translation.
//!
//! Every expectation below is read off the shipped `CELL.CPP` bodies and
//! `DEFINES.H` values; the C++ differential harness
//! (`cpp/harness/cell_td_diff.cpp`) drives the same sequences through
//! the shipped bodies and compares. One sequential test: the recorder
//! globals (map, ground, type tables) are shared mutable state.
use cnc_cell_td::*;
use std::os::raw::c_char;

unsafe fn map_cell(index: i32) -> *mut CellClass {
    let map = std::cell::LazyCell::force_mut(&mut *&raw mut Map_47);
    MapClass::operator_index_2(map, index as i16)
}

unsafe fn reset_cell(cell: *mut CellClass) {
    CellClass::construct(cell);
}

unsafe fn set_ground(index: usize, color: i32, build: bool) {
    let ground = std::cell::LazyCell::force_mut(&mut *&raw mut Ground_92);
    ground.Entries[index].Color = color;
    ground.Entries[index].Build = build;
}

unsafe fn set_overlay(
    index: usize,
    is_wall: u32,
    is_crate: u32,
    land: LandType,
    levels: i32,
    points: i32,
) {
    let types = std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_113);
    types[index].IsWall = is_wall;
    types[index].IsCrate = is_crate;
    types[index].Land = land;
    types[index].DamageLevels = levels;
    types[index].DamagePoints = points;
}

unsafe fn new_object(rtti: RTTIType, active: u32) -> *mut ObjectClass {
    let mut object: Box<ObjectClass> = Box::new(std::mem::zeroed());
    object.RTTI = rtti;
    object.IsActive = active;
    Box::into_raw(object)
}

fn pinned_shipped_values() {
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_COUNT, 10);
    assert_eq!(OverlayType_OVERLAY_NONE, -1);
    assert_eq!(OverlayType_OVERLAY_CONCRETE, 0);
    assert_eq!(OverlayType_OVERLAY_TIBERIUM1, 6);
    assert_eq!(OverlayType_OVERLAY_FLAG_SPOT, 27);
    assert_eq!(OverlayType_OVERLAY_STEEL_CRATE, 29);
    assert_eq!(TemplateType_TEMPLATE_CLEAR1, 0);
    assert_eq!(TemplateType_TEMPLATE_NONE, 255);
    assert_eq!(SmudgeType_SMUDGE_NONE, -1);
    assert_eq!(SmudgeType_SMUDGE_BIB1, 12);
    assert_eq!(LandType_LAND_CLEAR, 0);
    assert_eq!(LandType_LAND_TIBERIUM, 5);
    assert_eq!(LandType_LAND_COUNT, 7);
    assert_eq!(RTTIType_RTTI_UNIT, 3);
    assert_eq!(RTTIType_RTTI_BUILDING, 7);
    assert_eq!(RTTIType_RTTI_TERRAIN, 9);
    assert_eq!(RTTIType_RTTI_INFANTRY, 1);
    assert_eq!(FacingType_FACING_N, 0);
    assert_eq!(FacingType_FACING_E, 2);
    assert_eq!(FacingType_FACING_COUNT, 8);
    assert_eq!(std::mem::size_of::<u32>(), 4);
    assert_eq!(std::mem::size_of::<i16>(), 2);
}

fn ctor_and_standalone_number() {
    unsafe {
        let cell = Cell::new();
        let raw = &cell.raw;
        assert_eq!(raw.Overlay, OverlayType_OVERLAY_NONE);
        assert_eq!(raw.Smudge, SmudgeType_SMUDGE_NONE);
        assert_eq!(raw.TType, TemplateType_TEMPLATE_NONE);
        assert_eq!(raw.Owner, HousesType_HOUSE_NONE);
        assert_eq!(raw.InfType, HousesType_HOUSE_NONE);
        assert_eq!(raw.OverrideLand, LandType_LAND_COUNT);
        assert_eq!(raw.Land, LandType_LAND_CLEAR);
        assert_eq!(raw.IsMappedByPlayerMask, 0);
        assert_eq!(raw.IsVisibleByPlayerMask, 0);
        assert!(raw.OccupierPtr.is_null());
        assert!(raw.Overlapper.iter().all(|p| p.is_null()));
        // No map storage allocated yet: Map.ID answers -1, Validate 0.
        let ptr = &cell.raw as *const CellClass;
        assert_eq!(CellClass::Cell_Number(ptr), -1);
        assert_eq!(CellClass::Validate(ptr), 0);
    }
}

fn map_number_coord_clear_icon() {
    unsafe {
        let c100 = map_cell(100);
        assert_eq!(CellClass::Cell_Number(c100), 100);
        assert_eq!(CellClass::Validate(c100), 1);
        // Cell_Coord over the stub pair: XY_Coord(Cell_X, Cell_Y).
        assert_eq!(CellClass::Cell_Coord(c100), XY_Coord_129(36, 1));
        assert_eq!(CellClass::Clear_Icon(c100), (100 & 3) | ((100 >> 4) & 0xC));
        let c65 = map_cell(65);
        assert_eq!(CellClass::Clear_Icon(c65), 5);
        // Adjacent_Cell: E is +1, NONE is self, COUNT is null.
        assert_eq!(
            CellClass::Adjacent_Cell_12(c100, FacingType_FACING_E),
            map_cell(101)
        );
        assert_eq!(
            CellClass::Adjacent_Cell_12(c100, FacingType_FACING_NONE),
            c100
        );
        assert!(CellClass::Adjacent_Cell_12(c100, FacingType_FACING_COUNT).is_null());
        assert_eq!(CellClass::As_Target(c100), ((1u16) << 12) | 100);
    }
}

fn spot_math() {
    unsafe {
        let center = XY_Coord_129(0x80, 0x80);
        assert_eq!(CellClass::Spot_Index(center), 0);
        assert_eq!(CellClass::Spot_Index(XY_Coord_129(0x40, 0x40)), 1);
        assert_eq!(CellClass::Spot_Index(XY_Coord_129(0xC0, 0x40)), 2);
        assert_eq!(CellClass::Spot_Index(XY_Coord_129(0x40, 0xC0)), 3);
        assert_eq!(CellClass::Spot_Index(XY_Coord_129(0xC0, 0xC0)), 4);

        let cell = map_cell(200);
        reset_cell(cell);
        assert!(CellClass::Is_Spot_Free(cell, 0));
        assert_eq!(
            CellClass::Closest_Free_Spot(cell, center, false),
            0x00800080
        );
        // Vehicle bit blocks every spot unless `any` is set.
        (*cell).Flag.Composite = 0x20;
        assert!(!CellClass::Is_Spot_Free(cell, 5));
        assert_eq!(CellClass::Closest_Free_Spot(cell, center, false), 0);
        assert_eq!(CellClass::Closest_Free_Spot(cell, center, true), 0x00800080);
        // Center taken: the alternate sequence picks a free corner.
        (*cell).Flag.Composite = 0x01;
        let picked = CellClass::Closest_Free_Spot(cell, center, false);
        assert!([0x00400040u32, 0x004000C0, 0x00C00040, 0x00C000C0].contains(&picked));
        // Everything taken: null coordinate.
        (*cell).Flag.Composite = 0x1F;
        assert_eq!(CellClass::Closest_Free_Spot(cell, center, false), 0);
    }
}

fn land_and_recalc() {
    unsafe {
        let cell = map_cell(210);
        reset_cell(cell);
        (*cell).Land = LandType_LAND_WATER;
        assert_eq!(CellClass::Land_Type(cell), LandType_LAND_WATER);
        CellClass::Override_Land_Type(cell, LandType_LAND_ROCK);
        assert_eq!(CellClass::Land_Type(cell), LandType_LAND_ROCK);

        // Overlay land wins while it is not LAND_CLEAR.
        reset_cell(cell);
        set_overlay(6, 0, 0, LandType_LAND_TIBERIUM, 0, 0);
        (*cell).Overlay = OverlayType_OVERLAY_TIBERIUM1;
        CellClass::Recalc_Attributes(cell);
        assert_eq!((*cell).Land, LandType_LAND_TIBERIUM);

        // Template default land.
        reset_cell(cell);
        {
            let types = std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_114);
            types[0].Land = LandType_LAND_ROAD;
            types[0].AltLand = LandType_LAND_BEACH;
            types[0].AltIcons = std::ptr::null();
        }
        (*cell).TType = TemplateType_TEMPLATE_CLEAR1;
        CellClass::Recalc_Attributes(cell);
        assert_eq!((*cell).Land, LandType_LAND_ROAD);

        // AltIcons exception list.
        static ALT: [c_char; 3] = [5, -1, 0];
        {
            let types = std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_114);
            types[0].AltIcons = ALT.as_ptr();
        }
        (*cell).TIcon = 5;
        CellClass::Recalc_Attributes(cell);
        assert_eq!((*cell).Land, LandType_LAND_BEACH);
        (*cell).TIcon = 9;
        CellClass::Recalc_Attributes(cell);
        assert_eq!((*cell).Land, LandType_LAND_ROAD);
    }
}

fn tiberium_and_wall_reduction() {
    unsafe {
        let cell = map_cell(220);
        reset_cell(cell);
        (*cell).Land = LandType_LAND_TIBERIUM;
        (*cell).Overlay = OverlayType_OVERLAY_TIBERIUM1;
        (*cell).OverlayData = 3;
        assert_eq!(CellClass::Reduce_Tiberium(cell, 1), 1);
        assert_eq!((*cell).OverlayData, 2);
        assert_eq!(CellClass::Reduce_Tiberium(cell, 5), 2);
        assert_eq!((*cell).Overlay, OverlayType_OVERLAY_NONE);
        assert_eq!((*cell).OverlayData, 0);
        assert_eq!(CellClass::Reduce_Tiberium(cell, 1), 0);

        // Wall: damage below DamagePoints rolls Random_Pick low (0).
        reset_cell(cell);
        set_overlay(3, 1, 0, LandType_LAND_WALL, 2, 100);
        (*cell).Overlay = OverlayType_OVERLAY_BRICK_WALL;
        (*cell).OverlayData = 0;
        assert_eq!(CellClass::Reduce_Wall(cell, 0), 0);
        assert_eq!((*cell).OverlayData, 0);
        // Lethal damage steps one level (0 -> 16), not yet destroyed.
        assert_eq!(CellClass::Reduce_Wall(cell, 100), 0);
        assert_eq!((*cell).OverlayData, 16);
        // Next lethal step reaches DamageLevels and destroys the wall.
        assert_eq!(CellClass::Reduce_Wall(cell, 100), 1);
        assert_eq!((*cell).Overlay, OverlayType_OVERLAY_NONE);
        assert_eq!((*cell).OverlayData, 0);
        assert_eq!((*cell).Owner, HousesType_HOUSE_NONE);
    }
}

fn generally_clear_and_color() {
    unsafe {
        let cell = map_cell(230);
        reset_cell(cell);
        set_ground(LandType_LAND_CLEAR as usize, 42, true);
        set_ground(LandType_LAND_WATER as usize, 7, false);
        assert!(CellClass::Is_Generally_Clear(cell, false));
        assert_eq!(CellClass::Cell_Color(cell, true), 0);
        assert_eq!(CellClass::Cell_Color(cell, false), 42);
        (*cell).Land = LandType_LAND_WATER;
        assert!(!CellClass::Is_Generally_Clear(cell, false));
        assert_eq!(CellClass::Cell_Color(cell, false), 7);
        // ScenarioInit short-circuits the whole question.
        reset_cell(cell);
        (*cell).Flag.Composite = 0xFF;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_51) = 1;
        assert!(CellClass::Is_Generally_Clear(cell, false));
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_51) = 0;
        assert!(!CellClass::Is_Generally_Clear(cell, false));
        // Flag-spot overlay and bib smudge block building.
        reset_cell(cell);
        (*cell).Overlay = OverlayType_OVERLAY_FLAG_SPOT;
        assert!(!CellClass::Is_Generally_Clear(cell, false));
        reset_cell(cell);
        (*cell).Smudge = SmudgeType_SMUDGE_BIB1;
        (*cell).Owner = HousesType_HOUSE_GOOD;
        {
            let types = std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_115);
            types[SmudgeType_SMUDGE_BIB1 as usize].IsBib = 1;
        }
        assert!(!CellClass::Is_Generally_Clear(cell, false));
    }
}

fn occupy_and_overlap() {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62) = GameEnum_GAME_NORMAL;
        let cell = map_cell(240);
        reset_cell(cell);
        let unit = new_object(RTTIType_RTTI_UNIT, 1);
        let building = new_object(RTTIType_RTTI_BUILDING, 1);
        CellClass::Occupy_Down(cell, unit);
        assert_eq!((*cell).OccupierPtr, unit);
        assert_eq!((*cell).Flag.Composite & 0x20, 0x20);
        // Duplicate occupation is refused.
        CellClass::Occupy_Down(cell, unit);
        assert_eq!((*cell).OccupierPtr, unit);
        assert!(CellClass::Cell_Occupier(cell) == unit);
        assert_eq!(CellClass::Cell_Find_Object(cell, RTTIType_RTTI_UNIT), unit);
        assert_eq!(CellClass::Cell_Unit(cell), unit as *mut UnitClass);
        assert!(CellClass::Cell_Building(cell).is_null());
        CellClass::Occupy_Up(cell, unit);
        assert!((*cell).OccupierPtr.is_null());
        assert_eq!((*cell).Flag.Composite & 0x20, 0);
        assert!((*unit).Next.is_null());

        // Building occupation sets the Building bit.
        CellClass::Occupy_Down(cell, building);
        assert_eq!((*cell).Flag.Composite & 0x80, 0x80);
        CellClass::Occupy_Up(cell, building);
        assert_eq!((*cell).Flag.Composite & 0x80, 0);

        // Overlapper slots fill in order; duplicates refused.
        reset_cell(cell);
        let a = new_object(RTTIType_RTTI_UNIT, 1);
        let b = new_object(RTTIType_RTTI_UNIT, 1);
        let c = new_object(RTTIType_RTTI_UNIT, 1);
        CellClass::Overlap_Down(cell, a);
        CellClass::Overlap_Down(cell, b);
        CellClass::Overlap_Down(cell, c);
        // The shipped scan keeps the last empty slot, so the slots
        // fill from the end: [c, b, a].
        assert_eq!((*cell).Overlapper, [c, b, a]);
        CellClass::Overlap_Down(cell, a);
        assert_eq!((*cell).Overlapper, [c, b, a]);
        // A building bumps the first non-building/terrain slot out.
        CellClass::Overlap_Down(cell, building);
        assert_eq!((*cell).Overlapper, [building, b, a]);
        CellClass::Overlap_Up(cell, b);
        assert_eq!((*cell).Overlapper, [building, std::ptr::null_mut(), a]);
        CellClass::Overlap_Down(cell, std::ptr::null_mut());
        assert_eq!((*cell).Overlapper, [building, std::ptr::null_mut(), a]);
    }
}

fn occupier_chain_and_inactive_head() {
    unsafe {
        let cell = map_cell(250);
        reset_cell(cell);
        let first = new_object(RTTIType_RTTI_UNIT, 0);
        let second = new_object(RTTIType_RTTI_BUILDING, 1);
        (*first).Next = second;
        (*cell).OccupierPtr = first;
        // Cell_Occupier skips the inactive head and zeroes OccupierPtr
        // (the shipped quirk), answering the live object.
        assert_eq!(CellClass::Cell_Occupier(cell), second);
        assert!((*cell).OccupierPtr.is_null());
        // Re-link for the find-object walks.
        (*cell).OccupierPtr = first;
        (*first).IsActive = 1;
        assert_eq!(CellClass::Cell_Building(cell), second as *mut BuildingClass);
        // No aircraft, no techno (recorder), no terrain: null.
        assert!(CellClass::Cell_Object(cell, 0, 0).is_null());
        assert!(CellClass::Cell_Terrain(cell).is_null());
        assert!(CellClass::Cell_Infantry(cell).is_null());
        // Cell_Techno: the stub ObjectClass::Is_Techno answers false for
        // every object, so the closest-techno scan finds nothing.
        assert!(CellClass::Cell_Techno(cell, 0, 0).is_null());
    }
}

fn flags_and_masks() {
    unsafe {
        let cell = map_cell(260);
        reset_cell(cell);
        set_ground(LandType_LAND_CLEAR as usize, 42, true);
        assert!(CellClass::Flag_Place(cell, HousesType_HOUSE_GOOD));
        assert_eq!((*cell).IsFlagged, 1);
        assert_eq!((*cell).Owner, HousesType_HOUSE_GOOD);
        assert!(!(*cell).CTFFlag.is_null());
        assert!(!CellClass::Flag_Place(cell, HousesType_HOUSE_BAD));
        assert!(CellClass::Flag_Remove(cell));
        assert_eq!((*cell).IsFlagged, 0);
        assert_eq!((*cell).Owner, HousesType_HOUSE_NONE);
        assert!((*cell).CTFFlag.is_null());
        assert!(!CellClass::Flag_Remove(cell));

        // Per-player masks are plain bit operations.
        CellClass::Set_Mapped_56(cell, HousesType_HOUSE_GOOD, true);
        assert_eq!((*cell).IsMappedByPlayerMask, 1);
        assert!(CellClass::Is_Mapped_58(cell, HousesType_HOUSE_GOOD));
        assert!(!CellClass::Is_Mapped_58(cell, 1));
        CellClass::Set_Mapped_56(cell, HousesType_HOUSE_GOOD, false);
        assert_eq!((*cell).IsMappedByPlayerMask, 0);
        CellClass::Set_Visible_60(cell, 3, true);
        assert_eq!((*cell).IsVisibleByPlayerMask, 1 << 3);
        assert!(CellClass::Is_Visible_62(cell, 3));
        assert!(!CellClass::Is_Visible_62(cell, 2));

        // House-pointer overloads go through Class->House; the human
        // single-player shortcut also sets the plain flags.
        let player = HouseClass::As_Pointer(2);
        {
            let types = std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_107);
            types[2].House = 2;
        }
        (*player).Class = &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_107))[2])
            as *const HouseTypeClass;
        (*player).IsHuman = 1;
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62) = GameEnum_GAME_NORMAL;
        CellClass::Set_Mapped_57(cell, player, true);
        assert!(CellClass::Is_Mapped_58(cell, 2));
        assert_eq!((*cell).IsMapped, 1);
        CellClass::Set_Visible_61(cell, player, true);
        assert!(CellClass::Is_Visible_62(cell, 2));
        assert_eq!((*cell).IsVisible, 1);
        assert!(!CellClass::Is_Mapped_59(cell, std::ptr::null_mut()));
        assert!(!CellClass::Is_Visible_63(cell, std::ptr::null_mut()));
    }
}

fn concrete_and_wall_imagery() {
    unsafe {
        // Non-concrete cell, no concrete neighbours: nothing changes.
        let cell = map_cell(270);
        reset_cell(cell);
        (*cell).OverlayData = 9;
        CellClass::Concrete_Calc(cell);
        assert_eq!((*cell).OverlayData, 9);
        // Concrete cell 271 (odd column), no concrete neighbours:
        // odd default icon is C_RIGHT (1).
        let odd = map_cell(271);
        reset_cell(odd);
        (*odd).Overlay = OverlayType_OVERLAY_CONCRETE;
        (*odd).OverlayData = 9;
        CellClass::Concrete_Calc(odd);
        assert_eq!((*odd).OverlayData, 1);
        // Concrete cell 272 (even column): C_LEFT (0).
        let even = map_cell(272);
        reset_cell(even);
        (*even).Overlay = OverlayType_OVERLAY_CONCRETE;
        (*even).OverlayData = 9;
        CellClass::Concrete_Calc(even);
        assert_eq!((*even).OverlayData, 0);

        // Wall_Update writes the neighbour-facing icon bits into the
        // neighbouring wall cell (west neighbour set -> bit 3).
        let a = map_cell(280);
        let b = map_cell(281);
        reset_cell(a);
        reset_cell(b);
        set_overlay(3, 1, 0, LandType_LAND_WALL, 2, 100);
        (*a).Overlay = OverlayType_OVERLAY_BRICK_WALL;
        (*b).Overlay = OverlayType_OVERLAY_BRICK_WALL;
        (*b).OverlayData = 0x20;
        CellClass::Wall_Update(a);
        assert_eq!((*b).OverlayData, 0x28);
        // A non-wall cell returns immediately.
        let plain = map_cell(282);
        reset_cell(plain);
        CellClass::Wall_Update(plain);
        assert_eq!((*plain).OverlayData, 0);
    }
}

fn tiberium_adjust_and_clear_to_move() {
    unsafe {
        let cell = map_cell(290);
        reset_cell(cell);
        set_overlay(6, 0, 0, LandType_LAND_TIBERIUM, 0, 0);
        (*cell).Overlay = OverlayType_OVERLAY_TIBERIUM1;
        assert_eq!(CellClass::Tiberium_Adjust(cell, false), 25);
        assert_eq!((*cell).OverlayData, 0);
        // One tiberium neighbour (east) steps the smoothing table.
        let east = map_cell(291);
        reset_cell(east);
        (*east).Overlay = OverlayType_OVERLAY_TIBERIUM1;
        assert_eq!(CellClass::Tiberium_Adjust(cell, false), 50);
        assert_eq!((*cell).OverlayData, 1);
        reset_cell(east);
        // Non-tiberium overlay: no adjustment.
        reset_cell(cell);
        assert_eq!(CellClass::Tiberium_Adjust(cell, false), 0);

        // Is_Clear_To_Move masks.
        reset_cell(cell);
        assert!(CellClass::Is_Clear_To_Move(cell, false, false));
        (*cell).Flag.Composite = 0x01;
        assert!(!CellClass::Is_Clear_To_Move(cell, false, false));
        assert!(CellClass::Is_Clear_To_Move(cell, true, false));
        (*cell).Flag.Composite = 0x20;
        assert!(!CellClass::Is_Clear_To_Move(cell, true, false));
        assert!(CellClass::Is_Clear_To_Move(cell, true, true));
        reset_cell(cell);
        set_overlay(3, 1, 0, LandType_LAND_WALL, 2, 100);
        (*cell).Overlay = OverlayType_OVERLAY_BRICK_WALL;
        assert!(!CellClass::Is_Clear_To_Move(cell, false, false));
    }
}

fn goodie_checks() {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_62) = GameEnum_GAME_NORMAL;
        let cell = map_cell(300);
        reset_cell(cell);
        let foot: Box<FootClass> = Box::new(std::mem::zeroed());
        let foot = Box::into_raw(foot);
        (*foot).House = HouseClass::As_Pointer(HousesType_HOUSE_GOOD);
        {
            let types = std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_107);
            types[0].House = HousesType_HOUSE_GOOD;
        }
        (*(*foot).House).Class = &((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_107))
            [0]) as *const HouseTypeClass;
        // No crate: the foot walks on.
        assert!(CellClass::Goodie_Check(cell, foot, false));
        // Steel crate, steel check, bad house: destroyed, nuke piece.
        set_overlay(29, 0, 1, LandType_LAND_CLEAR, 0, 0);
        (*cell).Overlay = OverlayType_OVERLAY_STEEL_CRATE;
        (*cell).OverlayData = 4;
        assert!(CellClass::Goodie_Check(cell, foot, true));
        assert_eq!((*cell).Overlay, OverlayType_OVERLAY_NONE);
        assert_eq!((*cell).OverlayData, 0);
        // Wooden crate in GAME_NORMAL: the MONEY case pays 2000.
        (*(*foot).House).Credits = 500;
        set_overlay(28, 0, 1, LandType_LAND_CLEAR, 0, 0);
        (*cell).Overlay = OverlayType_OVERLAY_WOOD_CRATE;
        (*cell).OverlayData = 2;
        assert!(CellClass::Goodie_Check(cell, foot, false));
        assert_eq!((*cell).Overlay, OverlayType_OVERLAY_NONE);
        assert_eq!((*(*foot).House).Credits, 2500);
        // Null object never triggers.
        assert!(CellClass::Goodie_Check(cell, std::ptr::null_mut(), false));
        drop(Box::from_raw(foot));
    }
}

fn template_info() {
    unsafe {
        let cell = map_cell(310);
        reset_cell(cell);
        {
            let types = std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTypes_114);
            types[0].Land = LandType_LAND_CLEAR;
            types[0].AltIcons = std::ptr::null();
            let entry = &mut types[5];
            entry.IniName = [0; 9];
            entry.IniName[..4].copy_from_slice(&[84, 69, 83, 84]);
            entry.ImageData = 0x1234usize as *const std::ffi::c_void;
        }
        (*cell).TType = 5 as TemplateType;
        (*cell).TIcon = 7;
        let mut name = [0 as c_char; 32];
        let mut icon: i32 = -1;
        let mut image: *mut std::ffi::c_void = std::ptr::null_mut();
        assert!(CellClass::Get_Template_Info(
            cell,
            name.as_mut_ptr(),
            &mut icon,
            &mut image,
        ));
        assert_eq!(icon, 7);
        assert_eq!(image, 0x1234usize as *mut std::ffi::c_void);
        assert_eq!(&name[..4], &[84, 69, 83, 84]);
        assert_eq!(name[4], 0);
        // No template: the clear template answers with Clear_Icon.
        reset_cell(cell);
        assert!(CellClass::Get_Template_Info(
            cell,
            name.as_mut_ptr(),
            &mut icon,
            &mut image,
        ));
        assert_eq!(icon, CellClass::Clear_Icon(cell));
    }
}

#[test]
fn parity_all() {
    let handle = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            pinned_shipped_values();
            ctor_and_standalone_number();
            map_number_coord_clear_icon();
            spot_math();
            land_and_recalc();
            tiberium_and_wall_reduction();
            generally_clear_and_color();
            occupy_and_overlap();
            occupier_chain_and_inactive_head();
            flags_and_masks();
            concrete_and_wall_imagery();
            tiberium_adjust_and_clear_to_move();
            goodie_checks();
            template_info();
        })
        .unwrap();
    handle.join().unwrap();
}
