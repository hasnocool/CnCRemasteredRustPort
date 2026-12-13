use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub type FacingType = c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
pub type ActionType = u8;
pub const ActionType_ACTION_NONE: ActionType = 0;
pub const ActionType_ACTION_MOVE: ActionType = 1;
pub const ActionType_ACTION_NOMOVE: ActionType = 2;
pub const ActionType_ACTION_ENTER: ActionType = 3;
pub const ActionType_ACTION_SELF: ActionType = 4;
pub const ActionType_ACTION_ATTACK: ActionType = 5;
pub const ActionType_ACTION_HARVEST: ActionType = 6;
pub const ActionType_ACTION_SELECT: ActionType = 7;
pub const ActionType_ACTION_TOGGLE_SELECT: ActionType = 8;
pub const ActionType_ACTION_CAPTURE: ActionType = 9;
pub const ActionType_ACTION_REPAIR: ActionType = 10;
pub const ActionType_ACTION_SELL: ActionType = 11;
pub const ActionType_ACTION_SELL_UNIT: ActionType = 12;
pub const ActionType_ACTION_NO_SELL: ActionType = 13;
pub const ActionType_ACTION_NO_REPAIR: ActionType = 14;
pub const ActionType_ACTION_SABOTAGE: ActionType = 15;
pub const ActionType_ACTION_ION: ActionType = 16;
pub const ActionType_ACTION_NUKE_BOMB: ActionType = 17;
pub const ActionType_ACTION_AIR_STRIKE: ActionType = 18;
pub const ActionType_ACTION_GUARD_AREA: ActionType = 19;
pub const ActionType_ACTION_TOGGLE_PRIMARY: ActionType = 20;
pub const ActionType_ACTION_NO_DEPLOY: ActionType = 21;
pub const ActionType_ACTION_COUNT: ActionType = 22;
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_GROUND: LayerType = 0;
pub const LayerType_LAYER_AIR: LayerType = 1;
pub const LayerType_LAYER_TOP: LayerType = 2;
pub const LayerType_LAYER_COUNT: LayerType = 3;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type RadioMessageType = u8;
pub const RadioMessageType_RADIO_STATIC: RadioMessageType = 0;
pub const RadioMessageType_RADIO_ROGER: RadioMessageType = 1;
pub const RadioMessageType_RADIO_HELLO: RadioMessageType = 2;
pub const RadioMessageType_RADIO_OVER_OUT: RadioMessageType = 3;
pub const RadioMessageType_RADIO_PICK_UP: RadioMessageType = 4;
pub const RadioMessageType_RADIO_ATTACH: RadioMessageType = 5;
pub const RadioMessageType_RADIO_DELIVERY: RadioMessageType = 6;
pub const RadioMessageType_RADIO_HOLD_STILL: RadioMessageType = 7;
pub const RadioMessageType_RADIO_UNLOADED: RadioMessageType = 8;
pub const RadioMessageType_RADIO_UNLOAD: RadioMessageType = 9;
pub const RadioMessageType_RADIO_NEGATIVE: RadioMessageType = 10;
pub const RadioMessageType_RADIO_BUILDING: RadioMessageType = 11;
pub const RadioMessageType_RADIO_COMPLETE: RadioMessageType = 12;
pub const RadioMessageType_RADIO_REDRAW: RadioMessageType = 13;
pub const RadioMessageType_RADIO_DOCKING: RadioMessageType = 14;
pub const RadioMessageType_RADIO_CAN_LOAD: RadioMessageType = 15;
pub const RadioMessageType_RADIO_ARE_REFINERY: RadioMessageType = 16;
pub const RadioMessageType_RADIO_TRYING_TO_LOAD: RadioMessageType = 17;
pub const RadioMessageType_RADIO_MOVE_HERE: RadioMessageType = 18;
pub const RadioMessageType_RADIO_NEED_TO_MOVE: RadioMessageType = 19;
pub const RadioMessageType_RADIO_YEA_NOW_WHAT: RadioMessageType = 20;
pub const RadioMessageType_RADIO_IM_IN: RadioMessageType = 21;
pub const RadioMessageType_RADIO_BACKUP_NOW: RadioMessageType = 22;
pub const RadioMessageType_RADIO_RUN_AWAY: RadioMessageType = 23;
pub const RadioMessageType_RADIO_TETHER: RadioMessageType = 24;
pub const RadioMessageType_RADIO_UNTETHER: RadioMessageType = 25;
pub const RadioMessageType_RADIO_REPAIR: RadioMessageType = 26;
pub const RadioMessageType_RADIO_PREPARED: RadioMessageType = 27;
pub const RadioMessageType_RADIO_ATTACK_THIS: RadioMessageType = 28;
pub const RadioMessageType_RADIO_RELOAD: RadioMessageType = 29;
pub const RadioMessageType_RADIO_KICK: RadioMessageType = 30;
pub const RadioMessageType_RADIO_PUNCH: RadioMessageType = 31;
pub const RadioMessageType_RADIO_PREPARE_TO_BOX: RadioMessageType = 32;
pub const RadioMessageType_RADIO_NEED_REPAIR: RadioMessageType = 33;
pub const RadioMessageType_RADIO_ON_DEPOT: RadioMessageType = 34;
pub const RadioMessageType_RADIO_COUNT: RadioMessageType = 35;
pub type MissionType = i8;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_LASER: WarheadType = 4;
pub const WarheadType_WARHEAD_PB: WarheadType = 5;
pub const WarheadType_WARHEAD_FIST: WarheadType = 6;
pub const WarheadType_WARHEAD_FOOT: WarheadType = 7;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 8;
pub const WarheadType_WARHEAD_SPORE: WarheadType = 9;
pub const WarheadType_WARHEAD_HEADBUTT: WarheadType = 10;
pub const WarheadType_WARHEAD_FEEDME: WarheadType = 11;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type EventType = c_char;
pub const EventType_EVENT_NONE: EventType = -1;
pub const EventType_EVENT_PLAYER_ENTERED: EventType = 0;
pub const EventType_EVENT_CELLFIRST: EventType = 0;
pub const EventType_EVENT_DISCOVERED: EventType = 1;
pub const EventType_EVENT_OBJECTFIRST: EventType = 1;
pub const EventType_EVENT_ATTACKED: EventType = 2;
pub const EventType_EVENT_DESTROYED: EventType = 3;
pub const EventType_EVENT_ANY: EventType = 4;
pub const EventType_EVENT_COUNT: EventType = 5;
pub type ColorType = i32;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub const ColorType_COLOR_PADDING: ColorType = 4096;
pub unsafe fn Coord_X_0(mut coord: u32) -> i32 {
    return (((((((coord) as i32) as i64) & (65535_i64)) as u16) as i16) as i32);
}
pub unsafe fn Coord_Y_1(mut coord: u32) -> i32 {
    return (((((coord) as u32) >> (16)) as i16) as i32);
}
pub unsafe fn Cell_X_2(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_3(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn XY_Cell_4(mut x: i32, mut y: i32) -> i16 {
    return ((((y) << (6)) | (x)) as i16);
}
pub unsafe fn XY_Coord_5(mut x: i32, mut y: i32) -> u32 {
    return (((((y) as i32) << (16)) | ((((x) as i64) & (65535_i64)) as i32)) as u32);
}
pub unsafe fn Cell_Coord_6(mut cell: i16) -> u32 {
    return ((((((((cell as i32) & (4032)) << (2)) | (128)) as i32) << (16))
        | ((((((((cell as i32) & (63)) << (1)) + (1)) << (7)) as i64) & (65535_i64)) as i32))
        as u32);
}
pub unsafe fn Coord_Add_7(mut coord1: u32, mut coord2: u32) -> u32 {
    return (((((((*(((&mut coord1 as *mut u32) as *mut i16).offset((1) as isize))) as i32)
        + ((*(((&mut coord2 as *mut u32) as *mut i16).offset((1) as isize))) as i32))
        as i32)
        << (16))
        | ((((((*((&mut coord1 as *mut u32) as *mut i16)) as i32)
            + ((*((&mut coord2 as *mut u32) as *mut i16)) as i32)) as i64)
            & (65535_i64)) as i32)) as u32);
}
pub unsafe fn Coord_Snap_8(mut coord: u32) -> u32 {
    return ((((((((*(((&mut coord as *mut u32) as *mut u16).offset((1) as isize))) as i32)
        & (65280))
        | (128)) as i32)
        << (16))
        | (((((((*((&mut coord as *mut u32) as *mut u16)) as i32) & (65280)) | (128)) as i64)
            & (65535_i64)) as i32)) as u32);
}
pub unsafe fn Coord_Cell_9(mut coord: u32) -> i16 {
    return ((((((*(((&mut coord as *mut u32) as *mut u16).offset((1) as isize))) as i32)
        & (65280))
        >> (2))
        | ((*(((&mut coord as *mut u32) as *mut u8).offset((1) as isize))) as i32))
        as i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_10_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_10_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_10_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_10() -> AdjacentCell_10_SyncCell<[i16; 8]> {
    AdjacentCell_10_SyncCell(unsafe {
        [
            (-(64) as i16),
            (-((64) - (1)) as i16),
            1_i16,
            (((64) + (1)) as i16),
            64_i16,
            (((64) - (1)) as i16),
            (-1_i32 as i16),
            (-((64) + (1)) as i16),
        ]

    })
}

/// The static, initialised exactly once.
pub static AdjacentCell_10: std::sync::OnceLock<AdjacentCell_10_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_10_get() -> &'static [i16; 8] {
    &AdjacentCell_10.get_or_init(|| unsafe { __static_init_AdjacentCell_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_10_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_10.get_or_init(|| unsafe { __static_init_AdjacentCell_10() });
    &mut (*(cell as *const AdjacentCell_10_SyncCell<[i16; 8]> as *mut AdjacentCell_10_SyncCell<[i16; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCoord_11_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCoord_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCoord_11_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCoord_11_SyncCell<T> {}

unsafe fn __static_init_AdjacentCoord_11() -> AdjacentCoord_11_SyncCell<[u32; 8]> {
    AdjacentCoord_11_SyncCell(unsafe {
        [
            4278190080_u32,
            4278190336_u32,
            256_u32,
            16777472_u32,
            16777216_u32,
            16842496_u32,
            65280_u32,
            4278255360_u32,
        ]

    })
}

/// The static, initialised exactly once.
pub static AdjacentCoord_11: std::sync::OnceLock<AdjacentCoord_11_SyncCell<[u32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_11_get() -> &'static [u32; 8] {
    &AdjacentCoord_11.get_or_init(|| unsafe { __static_init_AdjacentCoord_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCoord_11_get_mut() -> &'static mut [u32; 8] {
    let cell = AdjacentCoord_11.get_or_init(|| unsafe { __static_init_AdjacentCoord_11() });
    &mut (*(cell as *const AdjacentCoord_11_SyncCell<[u32; 8]> as *mut AdjacentCoord_11_SyncCell<[u32; 8]>)).0
}
pub unsafe fn Adjacent_Cell_12(mut coord: u32, mut dir: FacingType) -> u32 {
    return (unsafe {
        Coord_Snap_8(
            (unsafe {
                Coord_Add_7(
                    (*AdjacentCoord_11_get_mut())
                        [((dir as i32) & (7)) as usize],
                    coord,
                )
            }),
        )
    });
}
pub unsafe fn Adjacent_Cell_13(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_10_get_mut())[(dir) as usize]
            as i32)) as i16);
}
pub unsafe fn Cardinal_To_Fixed_14(mut base: u32, mut cardinal: u32) -> u32 {
    if (base != 0) {
        return (((((cardinal as u32) << (8)).wrapping_div((base as u32))) as u32) & (65535_u32));
    }
    return (65535_u32);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return RTTIType_RTTI_ABSTRACTTYPE;
    }
pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return coord;
    }
pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = ((*this).IniName.as_ptr() as *mut c_char);
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as c_char);
    }
pub unsafe fn Get_Ownable(this: *const Self) -> u16 {
        return 65535_u16;
    }
pub unsafe fn construct_1(this: *mut Self, mut name: i32, mut ini: *const c_char) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct AbstractClass {
    pub Coord: u32,
    /// Packed bitfields: IsActive bits 0..1, IsRecentlyCreated bits 1..2.
    pub Bits_IsActive: u32,
    pub SaveLoadPadding: [u8; 8],
    pub OwnerHouse: HousesType,
    pub CanEnterResult: MoveType,
}
impl AbstractClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl AbstractClass {
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Can_Enter_Cell(this: *const Self, mut _a0: i16, mut _a1: FacingType) -> MoveType {
        return (*this).CanEnterResult;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).set_IsActive( (true as u32));
        (*this).set_IsRecentlyCreated( (true as u32));
    }
    pub unsafe fn Recorder_Owner(this: *const Self) -> HousesType {
        return (*this).OwnerHouse;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,

}
impl ObjectTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl ObjectTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut is_sentient: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut name: i32,
        mut ini: *const c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, name, ini);
        (*this).set_IsCrushable(0_u32);
        (*this).set_IsStealthy(0_u32);
        (*this).set_IsSelectable(0_u32);
        (*this).set_IsLegalTarget(0_u32);
        (*this).set_IsInsignificant(0_u32);
        (*this).set_IsImmune(0_u32);
        (*this).set_IsFlammable(0_u32);
        (*this).set_IsSentient(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).set_IsSentient( (is_sentient as u32));
        (*this).set_IsFlammable( (is_flammable as u32));
        (*this).set_IsCrushable( (is_crushable as u32));
        (*this).set_IsStealthy( (is_stealthy as u32));
        (*this).set_IsSelectable( (is_selectable as u32));
        (*this).set_IsLegalTarget( (is_legal_target as u32));
        (*this).set_IsInsignificant( (is_insignificant as u32));
        (*this).set_IsImmune( (is_immune as u32));
        (*this).Armor = armor;
        (*this).MaxStrength = strength;
        (*this).ImageData = std::ptr::null();
    }
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
pub unsafe fn Get_Radar_Data(this: *const Self) -> *const c_void {
        return (*this).RadarIcon;
    }
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        return (0);
    }
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = 10;
        (*height) = 10;
    }
pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return (0);
    }
pub unsafe fn Time_To_Build(this: *const Self, mut _a0: HousesType) -> i32 {
        return (0);
    }
pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut _a0: bool,
        mut _a1: bool,
        mut _a2: HousesType,
    ) -> *mut BuildingClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return std::ptr::null();
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return (*_list_38_get_mut()).as_ptr();
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        return (*_list_39_get_mut()).as_ptr();
    }
pub unsafe fn One_Time() {
        (*SelectShapes_16_get_mut()) =
            (unsafe { MixFileClass::Retrieve(c"SELECT.SHP".as_ptr()) });
        (*PipShapes_17_get_mut()) =
            (unsafe { Hires_Retrieve_40(c"PIPS.SHP".as_ptr()) });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub Bits_IsCrushable: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Bits_IsLeader: u32,

}
impl TechnoTypeClass {
    #[inline]
    pub fn get_IsCrushable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsCrushable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsStealthy(&self) -> u32 {
        (((self.Bits_IsCrushable >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsStealthy(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsSelectable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelectable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsLegalTarget(&self) -> u32 {
        (((self.Bits_IsCrushable >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLegalTarget(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsInsignificant(&self) -> u32 {
        (((self.Bits_IsCrushable >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInsignificant(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsImmune(&self) -> u32 {
        (((self.Bits_IsCrushable >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsImmune(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsFlammable(&self) -> u32 {
        (((self.Bits_IsCrushable >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFlammable(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsSentient(&self) -> u32 {
        (((self.Bits_IsCrushable >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSentient(&mut self, value: u32) {
        self.Bits_IsCrushable = (self.Bits_IsCrushable & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

}

impl TechnoTypeClass {
    #[inline]
    pub fn get_IsLeader(&self) -> u32 {
        (((self.Bits_IsLeader >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLeader(&mut self, value: u32) {
        self.Bits_IsLeader = (self.Bits_IsLeader & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub SpringCalls: i32,
    pub LastEvent: EventType,
    pub LastObject: *mut ObjectClass,
}
impl TriggerClass {
    pub unsafe fn Spring(
        this: *mut Self,
        mut event: EventType,
        mut object: *mut ObjectClass,
    ) -> bool {
        (*this).SpringCalls.postfix_inc();
        (*this).LastEvent = event;
        (*this).LastObject = object;
        return (true);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl HouseClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl TeamClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl UnitClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl InfantryClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl AircraftClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl BuildingClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl BulletClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimClass {
    pub DetachCalls: i32,
    pub DetachTarget: u16,
    pub DetachAll: i32,
}
impl AnimClass {
    pub unsafe fn Detach(this: *mut Self, mut target: u16, mut all: bool) {
        (*this).DetachCalls.postfix_inc();
        (*this).DetachTarget = target;
        (*this).DetachAll = if all { 1 } else { 0 };
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseVector {
    pub Items: [*mut HouseClass; 16],
    pub n: i32,
}
impl HouseVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut HouseClass {
        return (*this).Items[(i) as usize];
    }
}
impl Default for HouseVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseVector = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamVector {
    pub Items: [*mut TeamClass; 16],
    pub n: i32,
}
impl TeamVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut TeamClass {
        return (*this).Items[(i) as usize];
    }
}
impl Default for TeamVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamVector = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitVector {
    pub Items: [*mut UnitClass; 16],
    pub n: i32,
}
impl UnitVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut UnitClass {
        return (*this).Items[(i) as usize];
    }
}
impl Default for UnitVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitVector = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryVector {
    pub Items: [*mut InfantryClass; 16],
    pub n: i32,
}
impl InfantryVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut InfantryClass {
        return (*this).Items[(i) as usize];
    }
}
impl Default for InfantryVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryVector = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftVector {
    pub Items: [*mut AircraftClass; 16],
    pub n: i32,
}
impl AircraftVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AircraftClass {
        return (*this).Items[(i) as usize];
    }
}
impl Default for AircraftVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftVector = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingVector {
    pub Items: [*mut BuildingClass; 16],
    pub n: i32,
}
impl BuildingVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BuildingClass {
        return (*this).Items[(i) as usize];
    }
}
impl Default for BuildingVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingVector = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletVector {
    pub Items: [*mut BulletClass; 16],
    pub n: i32,
}
impl BulletVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut BulletClass {
        return (*this).Items[(i) as usize];
    }
}
impl Default for BulletVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletVector = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimVector {
    pub Items: [*mut AnimClass; 16],
    pub n: i32,
}
impl AnimVector {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut AnimClass {
        return (*this).Items[(i) as usize];
    }
}
impl Default for AnimVector {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimVector = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FireDataType {
    pub Center: u32,
    pub Distance: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub AbstractPadding: [u8; 8],
    pub OwnerHouse: HousesType,
    pub CanEnterResult: MoveType,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding: [u8; 16],
    pub ClassOf: *const ObjectTypeClass,
    pub TechnoOverride: i32,
    pub LayerOverride: i32,
    pub RTTIOverride: i32,

}
impl ObjectClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl ObjectClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl ObjectClass {
pub unsafe fn operator_lt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { ObjectClass::Sort_Y(this) })
            < (unsafe { ObjectClass::Sort_Y(&raw const (*object)) })) as i32);
    }
pub unsafe fn operator_gt(this: *const Self, object: *const ObjectClass) -> i32 {
        return (((unsafe { ObjectClass::Sort_Y(this) })
            > (unsafe { ObjectClass::Sort_Y(&raw const (*object)) })) as i32);
    }
pub unsafe fn Class_Of(this: *const Self) -> *const ObjectTypeClass {
        return &(*(*this).ClassOf);
    }
pub unsafe fn Detach(this: *mut Self, mut _a0: u16, mut _a1: bool) {}
pub unsafe fn Is_Infantry(this: *const Self) -> bool {
        return (false);
    }
pub unsafe fn What_Am_I(&self) -> RTTIType {
        if self.RTTIOverride != 0 {
            return self.RTTIOverride as RTTIType;
        }
        return (RTTIType_RTTI_OBJECT);
    }
pub unsafe fn What_Action_7(this: *const Self, mut _a0: *mut ObjectClass) -> ActionType {
        return (ActionType_ACTION_NONE);
    }
pub unsafe fn What_Action_8(this: *const Self, mut _a0: i16) -> ActionType {
        return (ActionType_ACTION_NONE);
    }
pub unsafe fn In_Which_Layer(&self) -> LayerType {
        return self.LayerOverride as LayerType;
    }
pub unsafe fn Is_Techno(&self) -> bool {
        return self.TechnoOverride != 0;
    }
pub unsafe fn Get_Ownable(this: *const Self) -> u8 {
        return ((255) as u8);
    }
pub unsafe fn Can_Repair(this: *const Self) -> bool {
        return (false);
    }
pub unsafe fn Can_Demolish(this: *const Self) -> bool {
        return (false);
    }
pub unsafe fn Can_Demolish_Unit(this: *const Self) -> bool {
        return (false);
    }
pub unsafe fn Can_Capture(this: *const Self) -> bool {
        return (false);
    }
pub unsafe fn Can_Player_Fire(this: *const Self) -> bool {
        return (false);
    }
pub unsafe fn Can_Player_Move(this: *const Self) -> bool {
        return (false);
    }
pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this) });
    }
pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
pub unsafe fn Render_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this) });
    }
pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        return (unsafe { ObjectClass::Center_Coord(this) });
    }
pub unsafe fn Sort_Y(this: *const Self) -> u32 {
        return (*this).Coord;
    }
pub unsafe fn Fire_Data(this: *const Self, mut which: i32) -> FireDataType {
        return FireDataType {
            Center: (unsafe { ObjectClass::Fire_Coord(this, which) }),
            Distance: 0,
        };
    }
pub unsafe fn Fire_Coord(this: *const Self, mut _a0: i32) -> u32 {
        return (*this).Coord;
    }
pub unsafe fn Record_The_Kill(this: *mut Self, mut _a0: *mut TechnoClass) {}
pub unsafe fn Do_Shimmer(this: *mut Self) {}
pub unsafe fn Exit_Object(this: *mut Self, mut _a0: *mut TechnoClass) -> i32 {
        return 0;
    }
pub unsafe fn Hidden(this: *mut Self) {}
pub unsafe fn Look(this: *mut Self, mut _a0: bool) {}
pub unsafe fn Active_Click_With_44(
        this: *mut Self,
        mut _a0: ActionType,
        mut _a1: *mut ObjectClass,
    ) {
    }
pub unsafe fn Active_Click_With_45(this: *mut Self, mut _a0: ActionType, mut _a1: i16) {}
pub unsafe fn Clicked_As_Target(this: *mut Self, mut house: HousesType, mut _a1: i32) {}
pub unsafe fn In_Range(this: *const Self, mut _a0: u32, mut _a1: i32) -> bool {
        return false;
    }
pub unsafe fn Weapon_Range(this: *const Self, mut _a0: i32) -> i32 {
        return 0;
    }
pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (0_u16);
    }
pub unsafe fn Scatter(this: *mut Self, mut _a0: u32, mut _a1: bool, mut _a2: bool) {}
pub unsafe fn Catch_Fire(this: *mut Self) -> bool {
        return false;
    }
pub unsafe fn Fire_Out(this: *mut Self) {}
pub unsafe fn Value(this: *const Self) -> i32 {
        return (0);
    }
pub unsafe fn Get_Mission(this: *const Self) -> MissionType {
        return (MissionType_MISSION_NONE);
    }
pub unsafe fn Repair(this: *mut Self, mut _a0: i32) {}
pub unsafe fn Sell_Back(this: *mut Self, mut _a0: i32) {}
pub unsafe fn Move(this: *mut Self, mut facing: FacingType) {
        let mut coord: u32 = 0_u32;
        (unsafe { ObjectClass::Mark(this, MarkType_MARK_UP) });
        coord = (unsafe { Adjacent_Cell_12((*this).Coord, facing) });
        if (((unsafe {
            AbstractClass::Can_Enter_Cell(this as *const AbstractClass,
                (unsafe { Coord_Cell_9(coord) }),
                FacingType_FACING_NONE,
            )
        }) as i32)
            == (MoveType_MOVE_OK as i32))
        {
            (*this).Coord = coord;
        }
        (unsafe { ObjectClass::Mark(this, MarkType_MARK_DOWN) });
    }
pub unsafe fn Unselect(this: *mut Self) {
        if (unsafe {
            ObjectClass::Is_Selected_By_Player((this).cast_const(), std::ptr::null_mut())
        }) {
            if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                == (LayerType_LAYER_GROUND as i32))
            {
                (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
            }
            (unsafe { ObjectClass::Set_Unselected_By_Player(this, std::ptr::null_mut()) });
            if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                == (LayerType_LAYER_GROUND as i32))
            {
                (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
            }
        }
    }
pub unsafe fn Unselect_All_Players(this: *mut Self) {
        (unsafe {
            SelectedObjectsType::Delete_All(
                &raw mut (*CurrentObject_20_get_mut()),
                this,
            )
        });
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
        }
        (*this).set_IsSelected( (false as u32));
        (*this).IsSelectedMask = 0_u16;
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
        }
    }
pub unsafe fn Unselect_All_Players_Except_Owner(this: *mut Self) {
        (unsafe {
            let _keep: *mut ObjectClass = this;
            let _arg1: HousesType = (unsafe { (*this).Owner() });
            SelectedObjectsType::Delete_All_Except(
                &raw mut (*CurrentObject_20_get_mut()),
                _keep,
                _arg1,
            )
        });
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
        }
        let mut owner_mask: i32 = ((1) << ((unsafe { (*this).Owner() }) as i32));
        if ((((*this).IsSelectedMask as i32) & (owner_mask)) != 0) {
            (*this).set_IsSelected( (true as u32));
            (*this).IsSelectedMask = (owner_mask as u16);
        } else {
            (*this).set_IsSelected( (false as u32));
            (*this).IsSelectedMask = 0_u16;
        }
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
        }
    }
pub unsafe fn Select(this: *mut Self, mut allow_mixed: bool) -> bool {
        if (!(*Debug_Map_35_get_mut()))
            && ((unsafe {
                ObjectClass::Is_Selected_By_Player((this).cast_const(), std::ptr::null_mut())
            }) || (!((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).get_IsSelectable()
                != 0)))
        {
            return (false);
        }
        if ((unsafe { ObjectClass::Can_Player_Move((this).cast_const()) })
            && (unsafe { (*(this).cast_const()).Is_Techno() }))
            && ((*(this as *mut TechnoClass)).get_IsALoaner() != 0)
        {
            return (false);
        }
        if !((*Map_18_get_mut()).PendingObject).is_null() {
            return (false);
        }
        if !(allow_mixed) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*CurrentObject_20_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((unsafe { (*this).Owner() }) as i32)
                            != ((unsafe {
                                (*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw const (*CurrentObject_20_get_mut()),
                                        i,
                                    )
                                }))
                                .Owner()
                            }) as i32))
                        {
                            (unsafe { Unselect_All_37() });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_UP) });
        }
        (unsafe { ObjectClass::Set_Selected_By_Player(this, std::ptr::null_mut()) });
        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
            == (LayerType_LAYER_GROUND as i32))
        {
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_OVERLAP_DOWN) });
        }
        return (true);
    }
pub unsafe fn Render(this: *mut Self, mut forced: bool) -> bool {
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut coord: u32 = (unsafe { ObjectClass::Render_Coord((this).cast_const()) });
        let mut cell: i16 = (unsafe { Coord_Cell_9(coord) });
        if ((*Debug_Map_35_get_mut())
            || (*Debug_Unshroud_36_get_mut()))
            || ((((forced) || ((*this).get_IsToDisplay() != 0)) && ((*this).get_IsDown() != 0))
                && (!((*this).get_IsInLimbo() != 0)))
        {
            (*this).set_IsToDisplay( (false as u32));
            if ((*Special_29_get_mut()).get_IsShowPath() != 0)
                && (unsafe {
                    ObjectClass::Is_Selected_By_Player((this).cast_const(), std::ptr::null_mut())
                })
            {
                'switch: {
                    match { ((unsafe { (*(this).cast_const()).What_Am_I() }) as i32) } {
                        __v if __v == (RTTIType_RTTI_INFANTRY as i32)
                            || __v == (RTTIType_RTTI_UNIT as i32) =>
                        {
                            let mut foot: *mut FootClass = (this as *mut FootClass);
                            let mut cell: i16 = 0_i16;
                            let mut oldx: i32 = 0_i32;
                            let mut oldy: i32 = 0_i32;
                            if ((unsafe {
                                FootClass::Head_To_Coord(&raw const (*(foot).cast_const()))
                            }) != 0)
                                && (((*foot).Path[(0) as usize] as i32)
                                    != (FacingType_FACING_NONE as i32))
                            {
                                cell = (unsafe {
                                    let _cell: i16 = (unsafe {
                                        Coord_Cell_9(
                                            (unsafe {
                                                FootClass::Head_To_Coord(
                                                    &raw const (*(foot).cast_const()),
                                                )
                                            }),
                                        )
                                    });
                                    let _dir: FacingType = (((((*foot).Path[(0) as usize] as i32)
                                        + (FacingType_FACING_S as i32))
                                        & (FacingType_FACING_NW as i32))
                                        as FacingType);
                                    Adjacent_Cell_13(_cell, _dir)
                                });
                                (unsafe {
                                    MapClass::Coord_To_Pixel(
                                        &raw const (*Map_18_get_mut()),
                                        (unsafe { Cell_Coord_6(cell) }),
                                        &mut oldx,
                                        &mut oldy,
                                    )
                                });
                                {
                                    let mut index: i32 = 0;
                                    'loop_: while ((index) < (260)) {
                                        'for_body: {
                                            if (((*foot).Path[(index) as usize] as i32)
                                                == (FacingType_FACING_NONE as i32))
                                            {
                                                break 'loop_;
                                            }
                                            cell = (unsafe {
                                                Adjacent_Cell_13(
                                                    cell,
                                                    (*foot).Path[(index) as usize],
                                                )
                                            });
                                            if (unsafe {
                                                MapClass::Coord_To_Pixel(
                                                    &raw const (*Map_18_get_mut()),
                                                    (unsafe { Cell_Coord_6(cell) }),
                                                    &mut x,
                                                    &mut y,
                                                )
                                            }) {
                                                (unsafe {
                                                    GraphicViewPortClass :: Draw_Line ( &raw mut ( * (*LogicPage_30_get_mut()) ) , oldx , ( ( 8 ) + ( oldy ) ) , x , ( ( 8 ) + ( y ) ) , ( ColorType_BLACK as i32 ) , )
                                                });
                                            }
                                            oldx = x;
                                            oldy = y;
                                        }
                                        index.postfix_inc();
                                    }
                                }
                            }
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
            if (unsafe {
                MapClass::Coord_To_Pixel(
                    &raw const (*Map_18_get_mut()),
                    coord,
                    &mut x,
                    &mut y,
                )
            }) {
                (unsafe { ObjectClass::Draw_It(this, x, y, WindowNumberType_WINDOW_TACTICAL) });
                return (true);
            }
        }
        return (false);
    }
pub unsafe fn Debug_Dump(this: *const Self, mut mono: *mut MonoClass) {
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).get_IsToDisplay() != 0) { 2 } else { 0 })),
                18,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).get_IsActive() != 0) { 2 } else { 0 })),
                3,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16) + (if ((*this).get_IsInLimbo() != 0) { 2 } else { 0 })),
                4,
            )
        });
        (unsafe {
            MonoClass::Text_Print(
                &raw mut (*mono),
                c"X".as_ptr(),
                ((16)
                    + (if (unsafe {
                        ObjectClass::Is_Selected_By_Player(this, std::ptr::null_mut())
                    }) {
                        2
                    } else {
                        0
                    })),
                7,
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 56, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%08lX".as_ptr(),
                Box::new([VaArg::from_u32((*this).Coord)]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 14, 1) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"[%04X]".as_ptr(),
                Box::new([VaArg::from_i32((unsafe { ObjectClass::As_Target(this) }) as i32)]),
            )
        });
        (unsafe { MonoClass::Set_Cursor(&raw mut (*mono), 20, 3) });
        (unsafe {
            MonoClass::Printf(
                &raw mut (*mono),
                c"%2d[%d]".as_ptr(),
                Box::new([
                    VaArg::from_i32((*this).Strength as i32),
                    VaArg::from_i32((*(unsafe { ObjectClass::Class_Of(this) })).MaxStrength as i32),
                ]),
            )
        });
    }
pub unsafe fn Mark_For_Redraw(this: *mut Self) {
        if !((*this).get_IsToDisplay() != 0) {
            (*this).set_IsToDisplay( (true as u32));
            (unsafe {
                MapClass::Flag_To_Redraw(
                    &raw mut (*Map_18_get_mut()),
                    false,
                )
            });
        }
    }
pub unsafe fn Limbo(this: *mut Self) -> bool {
        if (*GameActive_32_get_mut())
            && (!((*this).get_IsInLimbo() != 0))
        {
            (unsafe { ObjectClass::Unselect_All_Players(this) });
            (unsafe { ObjectClass::Detach_All(this, true) });
            (unsafe { ObjectClass::Mark(this, MarkType_MARK_UP) });
            (unsafe {
                let _arg0: *const ObjectClass = (this).cast_const();
                let _layer: LayerType = (unsafe { (*(this).cast_const()).In_Which_Layer() });
                MapClass::Remove(
                    &raw mut (*Map_18_get_mut()),
                    _arg0,
                    _layer,
                )
            });
            if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).get_IsSentient() != 0) {
                (unsafe {
                    LogicClass::Delete(
                        &raw mut (*Logic_19_get_mut()),
                        this,
                    )
                });
            }
            (unsafe { ObjectClass::Hidden(this) });
            (*this).set_IsInLimbo( (true as u32));
            (*this).set_IsToDisplay( (false as u32));
            return (true);
        }
        return (false);
    }
pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32, mut _a1: DirType) -> bool {
        if ((*GameActive_32_get_mut())
            && ((*this).get_IsInLimbo() != 0))
            && (!((*this).get_IsDown() != 0))
        {
            if ((*ScenarioInit_33_get_mut()) != 0)
                || (((unsafe {
                    AbstractClass::Can_Enter_Cell(this as *const AbstractClass,
                        (unsafe { Coord_Cell_9(coord) }),
                        FacingType_FACING_NONE,
                    )
                }) as i32)
                    == (MoveType_MOVE_OK as i32))
            {
                (*this).set_IsInLimbo( (false as u32));
                (*this).set_IsToDisplay( (false as u32));
                (*this).Coord = (unsafe {
                    AbstractTypeClass::Coord_Fixup(
                        &raw const (*(unsafe { ObjectClass::Class_Of((this).cast_const()) } as *const AbstractTypeClass)),
                        coord,
                    )
                });
                if (unsafe { ObjectClass::Mark(this, MarkType_MARK_DOWN) }) {
                    if ((*this).get_IsActive() != 0) {
                        if (((unsafe { (*(this).cast_const()).In_Which_Layer() }) as i32)
                            != (LayerType_LAYER_NONE as i32))
                        {
                            (unsafe {
                                let _arg0: *const ObjectClass = (this).cast_const();
                                let _layer: LayerType =
                                    (unsafe { (*(this).cast_const()).In_Which_Layer() });
                                MapClass::Submit(
                                    &raw mut (*Map_18_get_mut()),
                                    _arg0,
                                    _layer,
                                )
                            });
                        }
                        if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).get_IsSentient()
                            != 0)
                        {
                            (unsafe {
                                LogicClass::Submit(
                                    &raw mut (*Logic_19_get_mut()),
                                    this,
                                )
                            });
                        }
                    }
                    return (true);
                }
            }
        }
        return (false);
    }
pub unsafe fn Detach_All(this: *mut Self, mut all: bool) {
        if all {
            (unsafe { ObjectClass::Unselect_All_Players(this) });
        } else {
            (unsafe { ObjectClass::Unselect_All_Players_Except_Owner(this) });
        }
        (unsafe {
            MapClass::Detach(
                &raw mut (*Map_18_get_mut()),
                this,
            )
        });
        (unsafe {
            ObjectClass::Detach_This_From_All(
                (unsafe { ObjectClass::As_Target((this).cast_const()) }),
                all,
            )
        });
    }
pub unsafe fn Detach_This_From_All(mut target: u16, mut all: bool) {
        let mut index: i32 = 0_i32;
        if (unsafe { Target_Legal_41(target) }) {
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    HouseVector::Count(
                        &raw const (*Houses_21_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        HouseClass::Detach(
                            &raw mut (*(unsafe {
                                HouseVector::Ptr(
                                    &raw const (*Houses_21_get_mut()),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamVector::Count(
                        &raw const (*Teams_22_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        TeamClass::Detach(
                            &raw mut (*(unsafe {
                                TeamVector::Ptr(
                                    &raw const (*Teams_22_get_mut()),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    UnitVector::Count(
                        &raw const (*Units_23_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        UnitClass::Detach(
                            &raw mut (*(unsafe {
                                UnitVector::Ptr(
                                    &raw const (*Units_23_get_mut()),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    InfantryVector::Count(
                        &raw const (*Infantry_24_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        InfantryClass::Detach(
                            &raw mut (*(unsafe {
                                InfantryVector::Ptr(
                                    &raw const (*Infantry_24_get_mut()),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    AircraftVector::Count(
                        &raw const (*Aircraft_25_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        AircraftClass::Detach(
                            &raw mut (*(unsafe {
                                AircraftVector::Ptr(
                                    &raw const (*Aircraft_25_get_mut()),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    BuildingVector::Count(
                        &raw const (*Buildings_26_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        BuildingClass::Detach(
                            &raw mut (*(unsafe {
                                BuildingVector::Ptr(
                                    &raw const (*Buildings_26_get_mut()),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    BulletVector::Count(
                        &raw const (*Bullets_27_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        BulletClass::Detach(
                            &raw mut (*(unsafe {
                                BulletVector::Ptr(
                                    &raw const (*Bullets_27_get_mut()),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
            index = 0;
            'loop_: while ((index)
                < (unsafe {
                    AnimVector::Count(
                        &raw const (*Anims_28_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        AnimClass::Detach(
                            &raw mut (*(unsafe {
                                AnimVector::Ptr(
                                    &raw const (*Anims_28_get_mut()),
                                    index,
                                )
                            })),
                            target,
                            all,
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Receive_Message(
        this: *mut Self,
        mut _a0: *mut RadioClass,
        mut message: RadioMessageType,
        _a2: *mut i32,
    ) -> RadioMessageType {
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_REDRAW as i32) => {
                    (unsafe { ObjectClass::Mark(this, MarkType_MARK_CHANGE) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (RadioMessageType_RADIO_STATIC);
    }
pub unsafe fn Take_Damage(
        this: *mut Self,
        damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut TechnoClass,
    ) -> ResultType {
        let mut result: ResultType = ResultType_RESULT_NONE;
        let mut oldstrength: i32 = ((*this).Strength as i32);
        if ((oldstrength != 0) && ((*damage) != 0))
            && (!((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).get_IsImmune() != 0))
        {
            let mut maxstrength: i32 =
                ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).MaxStrength as i32);
            (*damage) = (unsafe {
                Modify_Damage_42(
                    (*damage),
                    warhead,
                    (*(unsafe { ObjectClass::Class_Of((this).cast_const()) })).Armor,
                    distance,
                )
            });
            if !((*damage) != 0) {
                return (ResultType_RESULT_NONE);
            }
            result = ResultType_RESULT_LIGHT;
            if ((oldstrength) > (*damage)) {
                if ((oldstrength) >= ((maxstrength) >> (1)))
                    && (((oldstrength) - (*damage)) < ((maxstrength) >> (1)))
                {
                    result = ResultType_RESULT_HALF;
                }
            } else {
                (*damage) = oldstrength;
            }
            (*this).Strength = (((oldstrength) - (*damage)) as i16);
            'switch: {
                match { ((*this).Strength as i32) } {
                    __v if __v == 0 => {
                        (unsafe { ObjectClass::Record_The_Kill(this, source) });
                        result = ResultType_RESULT_DESTROYED;
                        (unsafe { ObjectClass::Detach_All(this, true) });
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        result = ResultType_RESULT_MAJOR;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if ((!(source).is_null()) && (!((*this).Trigger).is_null()))
                && ((result as i32) != (ResultType_RESULT_DESTROYED as i32))
            {
                (unsafe {
                    let _object: *mut ObjectClass = this;
                    TriggerClass::Spring(
                        &raw mut (*(*this).Trigger),
                        EventType_EVENT_ATTACKED,
                        _object,
                    )
                });
            }
            if ((result as i32) != (ResultType_RESULT_NONE as i32))
                && (unsafe {
                    ObjectClass::Is_Selected_By_Player((this).cast_const(), std::ptr::null_mut())
                })
            {
                (unsafe { ObjectClass::Mark(this, MarkType_MARK_CHANGE) });
            }
        }
        return (result);
    }
pub unsafe fn Mark(this: *mut Self, mut mark: MarkType) -> bool {
        let mut tech: *mut TechnoClass = std::ptr::null_mut();
        let mut cell: i16 = 0_i16;
        let mut threat: i32 = 0_i32;
        let mut house: HousesType = (0 as c_char);
        if (!((*this).get_IsInLimbo() != 0)) && ((*this).get_IsActive() != 0) {
            if ((mark as i32) == (MarkType_MARK_CHANGE as i32)) {
                if ((*this).get_IsToDisplay() != 0) {
                    return (false);
                }
                if (((*this).get_IsDown() as i32) == (true as i32)) {
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
                    return (true);
                }
                return (false);
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_UP as i32)) {
                if (((*this).get_IsDown() as i32) == (true as i32)) {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_9((*this).Coord) });
                        let _arg1: *mut ObjectClass = this;
                        MapClass::Overlap_Up(
                            &raw mut (*Map_18_get_mut()),
                            _cell,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
                    return (true);
                }
            }
            if ((mark as i32) == (MarkType_MARK_OVERLAP_DOWN as i32)) {
                if (((*this).get_IsDown() as i32) == (true as i32)) {
                    (unsafe {
                        let _cell: i16 = (unsafe { Coord_Cell_9((*this).Coord) });
                        let _arg1: *mut ObjectClass = this;
                        MapClass::Overlap_Down(
                            &raw mut (*Map_18_get_mut()),
                            _cell,
                            _arg1,
                        )
                    });
                    (unsafe { ObjectClass::Mark_For_Redraw(this) });
                    return (true);
                }
            }
            if (unsafe { (*(this).cast_const()).Is_Techno() }) {
                tech = (this as *mut TechnoClass);
                threat = (unsafe { TechnoClass::Risk(&raw const (*(tech).cast_const())) });
                house = (unsafe { (*(tech).cast_const()).Owner() });
                cell = (unsafe { Coord_Cell_9((*this).Coord) });
            } else {
                tech = std::ptr::null_mut();
            }
            if ((mark as i32) == (MarkType_MARK_DOWN as i32)) && (!((*this).get_IsDown() != 0)) {
                if (!(tech).is_null())
                    && (((*GameToPlay_34_get_mut()) as i32)
                        == (GameType_GAME_NORMAL as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*Map_18_get_mut()),
                                    cell,
                                )
                            })),
                            house,
                            threat,
                        )
                    });
                }
                (*this).set_IsDown( (true as u32));
                (unsafe { ObjectClass::Mark_For_Redraw(this) });
                return (true);
            }
            if ((mark as i32) == (MarkType_MARK_UP as i32)) && ((*this).get_IsDown() != 0) {
                if (!(tech).is_null())
                    && (((*GameToPlay_34_get_mut()) as i32)
                        == (GameType_GAME_NORMAL as i32))
                {
                    (unsafe {
                        CellClass::Adjust_Threat(
                            &raw mut (*(unsafe {
                                MapClass::operator_index_2(
                                    &raw mut (*Map_18_get_mut()),
                                    cell,
                                )
                            })),
                            house,
                            -threat,
                        )
                    });
                }
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_9((*this).Coord) });
                    let _arg1: *mut ObjectClass = this;
                    MapClass::Overlap_Up(
                        &raw mut (*Map_18_get_mut()),
                        _cell,
                        _arg1,
                    )
                });
                (*this).set_IsDown( (false as u32));
                return (true);
            }
        }
        return (false);
    }
pub unsafe fn Init() {
        (unsafe {
            SelectedObjectsType::Clear_All(
                &raw mut (*CurrentObject_20_get_mut()),
            )
        });
    }
pub unsafe fn Revealed(this: *mut Self, mut house: *mut HouseClass) -> bool {
        return (!((house).is_null()));
    }
pub unsafe fn Set_Selected_By_Player(this: *mut Self, mut player: *mut HouseClass) {
        if (!(!(player).is_null())) || (!(!((*player).Class).is_null())) {
            player = (*PlayerPtr_31_get_mut());
        }
        let mut house: HousesType = (*(*player).Class).House;
        if ((*(unsafe { ObjectClass::Class_Of((this).cast_const()) } as *const TechnoTypeClass)).get_IsLeader() != 0) {
            (unsafe {
                SelectedObjectsType::Add_Head(
                    &raw mut (*CurrentObject_20_get_mut()),
                    house,
                    this,
                )
            });
        } else {
            (unsafe {
                SelectedObjectsType::Add(
                    &raw mut (*CurrentObject_20_get_mut()),
                    house,
                    this,
                )
            });
        }
        let mut shift: i32 = (house as i32);
        (*this).IsSelectedMask = (((*this).IsSelectedMask as i32) | ((1) << (shift))) as u16;
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameType_GAME_NORMAL as i32))
            && ((player) == (*PlayerPtr_31_get_mut()))
        {
            (*this).set_IsSelected( (true as u32));
        }
    }
pub unsafe fn Set_Unselected_By_Player(this: *mut Self, mut player: *mut HouseClass) {
        if (!(!(player).is_null())) || (!(!((*player).Class).is_null())) {
            player = (*PlayerPtr_31_get_mut());
        }
        let mut house: HousesType = (*(*player).Class).House;
        (unsafe {
            SelectedObjectsType::Delete(
                &raw mut (*CurrentObject_20_get_mut()),
                house,
                this,
            )
        });
        let mut shift: i32 = (house as i32);
        (*this).IsSelectedMask = (((*this).IsSelectedMask as i32) & !((1) << (shift))) as u16;
        if (((*GameToPlay_34_get_mut()) as i32)
            == (GameType_GAME_NORMAL as i32))
            && ((player) == (*PlayerPtr_31_get_mut()))
        {
            (*this).set_IsSelected( (false as u32));
        }
    }
pub unsafe fn Is_Selected_By_Player(this: *const Self, mut player: *mut HouseClass) -> bool {
        if (!(player).is_null()) && (!((*player).Class).is_null()) {
            let mut shift: i32 = ((*(*player).Class).House as i32);
            return if ((((*this).IsSelectedMask as i32) & ((1) << (shift))) != 0) {
                true
            } else {
                false
            };
        } else {
            let mut shift: i32 =
                ((*(*(*PlayerPtr_31_get_mut())).Class).House
                    as i32);
            return if ((((*this).IsSelectedMask as i32) & ((1) << (shift))) != 0) {
                true
            } else {
                false
            };
        }
        return false;
    }
pub unsafe fn Occupy_List(this: *const Self, mut placement: bool) -> *const i16 {
        return (unsafe {
            ObjectTypeClass::Occupy_List(
                &raw const (*(unsafe { ObjectClass::Class_Of(this) })),
                placement,
            )
        });
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        return (unsafe {
            ObjectTypeClass::Overlap_List(&raw const (*(unsafe { ObjectClass::Class_Of(this) })))
        });
    }
pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut intheory: bool,
        mut legal: bool,
    ) -> *mut BuildingClass {
        return (unsafe {
            let _arg2: HousesType = (unsafe { (*this).Owner() });
            ObjectTypeClass::Who_Can_Build_Me(
                &raw const (*(unsafe { ObjectClass::Class_Of(this) })),
                intheory,
                legal,
                _arg2,
            )
        });
    }
pub unsafe fn Health_Ratio(this: *const Self) -> u32 {
        return (unsafe {
            let _base: u32 = ((*(unsafe { ObjectClass::Class_Of(this) })).MaxStrength as u32);
            let _cardinal: u32 = ((*this).Strength as u32);
            Cardinal_To_Fixed_14(_base, _cardinal)
        });
    }
pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (unsafe {
            AbstractTypeClass::Full_Name(&raw const (*(unsafe { ObjectClass::Class_Of(this) } as *const AbstractTypeClass)))
        });
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn Draw_It(this: *mut Self, mut x: i32, mut y: i32, mut window: WindowNumberType) {
        (*DrawItCalls_43_get_mut()).postfix_inc();
        (*DrawItX_44_get_mut()) = x;
        (*DrawItY_45_get_mut()) = y;
        (*DrawItWindow_46_get_mut()) = (window as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub AbstractPadding: [u8; 8],
    pub OwnerHouse: HousesType,
    pub CanEnterResult: MoveType,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding: [u8; 16],
    pub ClassOf: *const ObjectTypeClass,
    pub TechnoOverride: i32,
    pub LayerOverride: i32,
    pub RTTIOverride: i32,
    pub Bits_IsALoaner: u32,
    pub RiskValue: i32,
    pub TechnoOwnerHouse: HousesType,

}
impl TechnoClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl TechnoClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl TechnoClass {
    #[inline]
    pub fn get_IsALoaner(&self) -> u32 {
        (((self.Bits_IsALoaner >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsALoaner(&mut self, value: u32) {
        self.Bits_IsALoaner = (self.Bits_IsALoaner & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl TechnoClass {
pub unsafe fn Risk(this: *const Self) -> i32 {
        return ((*this).RiskValue);
    }
pub unsafe fn Is_Techno(&self) -> bool {
        return (true);
    }
pub unsafe fn Owner(&self) -> HousesType {
        return (self.TechnoOwnerHouse);
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FootClass {
    pub Coord: u32,
    pub Bits_IsActive: u32,
    pub AbstractPadding: [u8; 8],
    pub OwnerHouse: HousesType,
    pub CanEnterResult: MoveType,
    pub Bits_IsDown: u32,
    pub IsSelectedMask: u16,
    pub Bits_IsAnimAttached: u32,
    pub Next: *mut ObjectClass,
    pub Trigger: *mut TriggerClass,
    pub Strength: i16,
    pub SaveLoadPadding: [u8; 16],
    pub ClassOf: *const ObjectTypeClass,
    pub TechnoOverride: i32,
    pub LayerOverride: i32,
    pub RTTIOverride: i32,
    pub HeadToCoord: u32,
    pub Path: [FacingType; 9],

}
impl FootClass {
    #[inline]
    pub fn get_IsActive(&self) -> u32 {
        (((self.Bits_IsActive >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsActive(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsRecentlyCreated(&self) -> u32 {
        (((self.Bits_IsActive >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsRecentlyCreated(&mut self, value: u32) {
        self.Bits_IsActive = (self.Bits_IsActive & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

}

impl FootClass {
    #[inline]
    pub fn get_IsDown(&self) -> u32 {
        (((self.Bits_IsDown >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsDown(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsToDamage(&self) -> u32 {
        (((self.Bits_IsDown >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDamage(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsToDisplay(&self) -> u32 {
        (((self.Bits_IsDown >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsToDisplay(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsInLimbo(&self) -> u32 {
        (((self.Bits_IsDown >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsInLimbo(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsSelected(&self) -> u32 {
        (((self.Bits_IsDown >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsSelected(&mut self, value: u32) {
        self.Bits_IsDown = (self.Bits_IsDown & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsAnimAttached(&self) -> u32 {
        (((self.Bits_IsAnimAttached >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAnimAttached(&mut self, value: u32) {
        self.Bits_IsAnimAttached = (self.Bits_IsAnimAttached & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl FootClass {
    pub unsafe fn Head_To_Coord(this: *const Self) -> u32 {
        return ((*this).HeadToCoord);
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MonoClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub ThreatGood: i32,
    pub ThreatBad: i32,
    pub ThreatNeutral: i32,
    pub AdjustCalls: i32,
    pub LastHouse: HousesType,
    pub LastThreat: i32,
}
impl CellClass {
    pub unsafe fn Adjust_Threat(this: *mut Self, mut house: HousesType, mut threat_value: i32) {
        (*this).AdjustCalls.postfix_inc();
        (*this).LastHouse = house;
        (*this).LastThreat = threat_value;
        if ((house as i32) == (HousesType_HOUSE_GOOD as i32)) {
            (*this).ThreatGood += threat_value;
        } else if ((house as i32) == (HousesType_HOUSE_BAD as i32)) {
            (*this).ThreatBad += threat_value;
        } else if ((house as i32) == (HousesType_HOUSE_NEUTRAL as i32)) {
            (*this).ThreatNeutral += threat_value;
        }
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub PendingObject: *const TechnoTypeClass,
    pub PixelOk: i32,
    pub PixelX: i32,
    pub PixelY: i32,
    pub RemoveCalls: i32,
    pub RemoveLayer: LayerType,
    pub SubmitCalls: i32,
    pub SubmitLayer: LayerType,
    pub DetachCalls: i32,
    pub FlagCalls: i32,
    pub FlagArg: i32,
    pub OverlapUpCalls: i32,
    pub OverlapDownCalls: i32,
    pub LastCell: i16,
    pub Cells: [CellClass; 4096],
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn Coord_To_Pixel(
        this: *const Self,
        mut coord: u32,
        x: *mut i32,
        y: *mut i32,
    ) -> bool {
        (*x) = (*this).PixelX;
        (*y) = (*this).PixelY;
        return (((*this).PixelOk) != (0));
    }
    pub unsafe fn Remove(this: *mut Self, mut _a0: *const ObjectClass, mut layer: LayerType) {
        (*this).RemoveCalls.postfix_inc();
        (*this).RemoveLayer = layer;
    }
    pub unsafe fn Submit(this: *mut Self, mut _a0: *const ObjectClass, mut layer: LayerType) {
        (*this).SubmitCalls.postfix_inc();
        (*this).SubmitLayer = layer;
    }
    pub unsafe fn Detach(this: *mut Self, mut _a0: *mut ObjectClass) {
        (*this).DetachCalls.postfix_inc();
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*this).FlagCalls.postfix_inc();
        (*this).FlagArg = if redraw { 1 } else { 0 };
    }
    pub unsafe fn Overlap_Up(this: *mut Self, mut cell: i16, mut _a1: *mut ObjectClass) {
        (*this).OverlapUpCalls.postfix_inc();
        (*this).LastCell = cell;
    }
    pub unsafe fn Overlap_Down(this: *mut Self, mut cell: i16, mut _a1: *mut ObjectClass) {
        (*this).OverlapDownCalls.postfix_inc();
        (*this).LastCell = cell;
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LogicClass {
    pub SubmitCalls: i32,
    pub DeleteCalls: i32,
    pub LastSubmit: *mut ObjectClass,
    pub LastDelete: *mut ObjectClass,
}
impl LogicClass {
    pub unsafe fn Submit(this: *mut Self, mut object: *mut ObjectClass) {
        (*this).SubmitCalls.postfix_inc();
        (*this).LastSubmit = object;
    }
    pub unsafe fn Delete(this: *mut Self, mut object: *mut ObjectClass) {
        (*this).DeleteCalls.postfix_inc();
        (*this).LastDelete = object;
    }
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SelectedObjectsType {
    pub Items: [*mut ObjectClass; 64],
    pub n: i32,
}
impl SelectedObjectsType {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).n;
    }
    pub unsafe fn operator_index(this: *const Self, mut i: i32) -> *mut ObjectClass {
        return (*this).Items[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, mut _a0: HousesType, mut object: *mut ObjectClass) {
        if (((*this).n) < (64)) {
            (*this).Items[((*this).n.postfix_inc()) as usize] = object;
        }
    }
    pub unsafe fn Add_Head(this: *mut Self, mut _a0: HousesType, mut object: *mut ObjectClass) {
        if (((*this).n) < (64)) {
            {
                let mut i: i32 = (*this).n;
                'loop_: while ((i) > (0)) {
                    'for_body: {
                        (*this).Items[(i) as usize] = (*this).Items[((i) - (1)) as usize];
                    }
                    i.postfix_dec();
                }
            }
            (*this).Items[(0) as usize] = object;
            (*this).n.postfix_inc();
        }
    }
    pub unsafe fn Delete(this: *mut Self, mut _a0: HousesType, mut object: *mut ObjectClass) {
        (unsafe { SelectedObjectsType::RemoveOne(this, object) });
    }
    pub unsafe fn Delete_All(this: *mut Self, mut object: *mut ObjectClass) {
        (unsafe { SelectedObjectsType::RemoveOne(this, object) });
    }
    pub unsafe fn Delete_All_Except(
        this: *mut Self,
        mut keep: *mut ObjectClass,
        mut _a1: HousesType,
    ) {
        let mut w: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).n)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (keep)) {
                        (*this).Items[(w.postfix_inc()) as usize] = (*this).Items[(i) as usize];
                    }
                }
                i.postfix_inc();
            }
        }
        (*this).n = w;
    }
    pub unsafe fn Clear_All(this: *mut Self) {
        (*this).n = 0;
    }
    pub unsafe fn RemoveOne(this: *mut Self, mut object: *mut ObjectClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).n)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (object)) {
                        {
                            let mut j: i32 = ((i) + (1));
                            'loop__2: while ((j) < ((*this).n)) {
                                'for_body_2: {
                                    (*this).Items[((j) - (1)) as usize] =
                                        (*this).Items[(j) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).n.postfix_dec();
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    /// Packed bitfields: IsShowPath bits 0..1.
    pub Bits_IsShowPath: u32,
}
impl SpecialClass {
    #[inline]
    pub fn get_IsShowPath(&self) -> u32 {
        (((self.Bits_IsShowPath >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsShowPath(&mut self, value: u32) {
        self.Bits_IsShowPath = (self.Bits_IsShowPath & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

}

impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub DrawLineCalls: i32,
    pub LastX1: i32,
    pub LastY1: i32,
    pub LastX2: i32,
    pub LastY2: i32,
    pub LastColor: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*this).DrawLineCalls.postfix_inc();
        (*this).LastX1 = x1;
        (*this).LastY1 = y1;
        (*this).LastX2 = x2;
        (*this).LastY2 = y2;
        (*this).LastColor = color;
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SelectShapes_16_SyncCell<T>(T);
impl<T> std::ops::Deref for SelectShapes_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SelectShapes_16_SyncCell<T> {}
unsafe impl<T> Send for SelectShapes_16_SyncCell<T> {}

unsafe fn __static_init_SelectShapes_16() -> SelectShapes_16_SyncCell<*const c_void> {
    SelectShapes_16_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static SelectShapes_16: std::sync::OnceLock<SelectShapes_16_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SelectShapes_16_get() -> &'static *const c_void {
    &SelectShapes_16.get_or_init(|| unsafe { __static_init_SelectShapes_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SelectShapes_16_get_mut() -> &'static mut *const c_void {
    let cell = SelectShapes_16.get_or_init(|| unsafe { __static_init_SelectShapes_16() });
    &mut (*(cell as *const SelectShapes_16_SyncCell<*const c_void> as *mut SelectShapes_16_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PipShapes_17_SyncCell<T>(T);
impl<T> std::ops::Deref for PipShapes_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PipShapes_17_SyncCell<T> {}
unsafe impl<T> Send for PipShapes_17_SyncCell<T> {}

unsafe fn __static_init_PipShapes_17() -> PipShapes_17_SyncCell<*const c_void> {
    PipShapes_17_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static PipShapes_17: std::sync::OnceLock<PipShapes_17_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PipShapes_17_get() -> &'static *const c_void {
    &PipShapes_17.get_or_init(|| unsafe { __static_init_PipShapes_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PipShapes_17_get_mut() -> &'static mut *const c_void {
    let cell = PipShapes_17.get_or_init(|| unsafe { __static_init_PipShapes_17() });
    &mut (*(cell as *const PipShapes_17_SyncCell<*const c_void> as *mut PipShapes_17_SyncCell<*const c_void>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_38_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_38_SyncCell<T> {}
unsafe impl<T> Send for _list_38_SyncCell<T> {}

unsafe fn __static_init__list_38() -> _list_38_SyncCell<[i16; 2]> {
    _list_38_SyncCell(unsafe {  [0_i16, 32767_i16]
    })
}

/// The static, initialised exactly once.
pub static _list_38: std::sync::OnceLock<_list_38_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_38_get() -> &'static [i16; 2] {
    &_list_38.get_or_init(|| unsafe { __static_init__list_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_38_get_mut() -> &'static mut [i16; 2] {
    let cell = _list_38.get_or_init(|| unsafe { __static_init__list_38() });
    &mut (*(cell as *const _list_38_SyncCell<[i16; 2]> as *mut _list_38_SyncCell<[i16; 2]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_39_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_39_SyncCell<T> {}
unsafe impl<T> Send for _list_39_SyncCell<T> {}

unsafe fn __static_init__list_39() -> _list_39_SyncCell<[i16; 1]> {
    _list_39_SyncCell(unsafe {  [32767_i16]
    })
}

/// The static, initialised exactly once.
pub static _list_39: std::sync::OnceLock<_list_39_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_39_get() -> &'static [i16; 1] {
    &_list_39.get_or_init(|| unsafe { __static_init__list_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_39_get_mut() -> &'static mut [i16; 1] {
    let cell = _list_39.get_or_init(|| unsafe { __static_init__list_39() });
    &mut (*(cell as *const _list_39_SyncCell<[i16; 1]> as *mut _list_39_SyncCell<[i16; 1]>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_18_SyncCell<T> {}
unsafe impl<T> Send for Map_18_SyncCell<T> {}

unsafe fn __static_init_Map_18() -> Map_18_SyncCell<MapClass> {
    Map_18_SyncCell(unsafe {
    {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_18: std::sync::OnceLock<Map_18_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_18_get() -> &'static MapClass {
    &Map_18.get_or_init(|| unsafe { __static_init_Map_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_18_get_mut() -> &'static mut MapClass {
    let cell = Map_18.get_or_init(|| unsafe { __static_init_Map_18() });
    &mut (*(cell as *const Map_18_SyncCell<MapClass> as *mut Map_18_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Logic_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Logic_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Logic_19_SyncCell<T> {}
unsafe impl<T> Send for Logic_19_SyncCell<T> {}

unsafe fn __static_init_Logic_19() -> Logic_19_SyncCell<LogicClass> {
    Logic_19_SyncCell(unsafe {
    {
        let mut __v: LogicClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Logic_19: std::sync::OnceLock<Logic_19_SyncCell<LogicClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Logic_19_get() -> &'static LogicClass {
    &Logic_19.get_or_init(|| unsafe { __static_init_Logic_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Logic_19_get_mut() -> &'static mut LogicClass {
    let cell = Logic_19.get_or_init(|| unsafe { __static_init_Logic_19() });
    &mut (*(cell as *const Logic_19_SyncCell<LogicClass> as *mut Logic_19_SyncCell<LogicClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_20_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_20_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_20_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_20() -> CurrentObject_20_SyncCell<SelectedObjectsType> {
    CurrentObject_20_SyncCell(unsafe {
        {
            let mut __v: SelectedObjectsType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CurrentObject_20: std::sync::OnceLock<CurrentObject_20_SyncCell<SelectedObjectsType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_20_get() -> &'static SelectedObjectsType {
    &CurrentObject_20.get_or_init(|| unsafe { __static_init_CurrentObject_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_20_get_mut() -> &'static mut SelectedObjectsType {
    let cell = CurrentObject_20.get_or_init(|| unsafe { __static_init_CurrentObject_20() });
    &mut (*(cell as *const CurrentObject_20_SyncCell<SelectedObjectsType> as *mut CurrentObject_20_SyncCell<SelectedObjectsType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Houses_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Houses_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Houses_21_SyncCell<T> {}
unsafe impl<T> Send for Houses_21_SyncCell<T> {}

unsafe fn __static_init_Houses_21() -> Houses_21_SyncCell<HouseVector> {
    Houses_21_SyncCell(unsafe {
    {
        let mut __v: HouseVector = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Houses_21: std::sync::OnceLock<Houses_21_SyncCell<HouseVector>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Houses_21_get() -> &'static HouseVector {
    &Houses_21.get_or_init(|| unsafe { __static_init_Houses_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Houses_21_get_mut() -> &'static mut HouseVector {
    let cell = Houses_21.get_or_init(|| unsafe { __static_init_Houses_21() });
    &mut (*(cell as *const Houses_21_SyncCell<HouseVector> as *mut Houses_21_SyncCell<HouseVector>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Teams_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Teams_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Teams_22_SyncCell<T> {}
unsafe impl<T> Send for Teams_22_SyncCell<T> {}

unsafe fn __static_init_Teams_22() -> Teams_22_SyncCell<TeamVector> {
    Teams_22_SyncCell(unsafe {
    {
        let mut __v: TeamVector = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Teams_22: std::sync::OnceLock<Teams_22_SyncCell<TeamVector>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Teams_22_get() -> &'static TeamVector {
    &Teams_22.get_or_init(|| unsafe { __static_init_Teams_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Teams_22_get_mut() -> &'static mut TeamVector {
    let cell = Teams_22.get_or_init(|| unsafe { __static_init_Teams_22() });
    &mut (*(cell as *const Teams_22_SyncCell<TeamVector> as *mut Teams_22_SyncCell<TeamVector>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_23_SyncCell<T> {}
unsafe impl<T> Send for Units_23_SyncCell<T> {}

unsafe fn __static_init_Units_23() -> Units_23_SyncCell<UnitVector> {
    Units_23_SyncCell(unsafe {
    {
        let mut __v: UnitVector = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Units_23: std::sync::OnceLock<Units_23_SyncCell<UnitVector>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_23_get() -> &'static UnitVector {
    &Units_23.get_or_init(|| unsafe { __static_init_Units_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_23_get_mut() -> &'static mut UnitVector {
    let cell = Units_23.get_or_init(|| unsafe { __static_init_Units_23() });
    &mut (*(cell as *const Units_23_SyncCell<UnitVector> as *mut Units_23_SyncCell<UnitVector>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_24_SyncCell<T> {}
unsafe impl<T> Send for Infantry_24_SyncCell<T> {}

unsafe fn __static_init_Infantry_24() -> Infantry_24_SyncCell<InfantryVector> {
    Infantry_24_SyncCell(unsafe {
        {
            let mut __v: InfantryVector = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Infantry_24: std::sync::OnceLock<Infantry_24_SyncCell<InfantryVector>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_24_get() -> &'static InfantryVector {
    &Infantry_24.get_or_init(|| unsafe { __static_init_Infantry_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_24_get_mut() -> &'static mut InfantryVector {
    let cell = Infantry_24.get_or_init(|| unsafe { __static_init_Infantry_24() });
    &mut (*(cell as *const Infantry_24_SyncCell<InfantryVector> as *mut Infantry_24_SyncCell<InfantryVector>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_25_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_25_SyncCell<T> {}

unsafe fn __static_init_Aircraft_25() -> Aircraft_25_SyncCell<AircraftVector> {
    Aircraft_25_SyncCell(unsafe {
        {
            let mut __v: AircraftVector = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Aircraft_25: std::sync::OnceLock<Aircraft_25_SyncCell<AircraftVector>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_25_get() -> &'static AircraftVector {
    &Aircraft_25.get_or_init(|| unsafe { __static_init_Aircraft_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_25_get_mut() -> &'static mut AircraftVector {
    let cell = Aircraft_25.get_or_init(|| unsafe { __static_init_Aircraft_25() });
    &mut (*(cell as *const Aircraft_25_SyncCell<AircraftVector> as *mut Aircraft_25_SyncCell<AircraftVector>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_26_SyncCell<T> {}
unsafe impl<T> Send for Buildings_26_SyncCell<T> {}

unsafe fn __static_init_Buildings_26() -> Buildings_26_SyncCell<BuildingVector> {
    Buildings_26_SyncCell(unsafe {
        {
            let mut __v: BuildingVector = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Buildings_26: std::sync::OnceLock<Buildings_26_SyncCell<BuildingVector>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_26_get() -> &'static BuildingVector {
    &Buildings_26.get_or_init(|| unsafe { __static_init_Buildings_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_26_get_mut() -> &'static mut BuildingVector {
    let cell = Buildings_26.get_or_init(|| unsafe { __static_init_Buildings_26() });
    &mut (*(cell as *const Buildings_26_SyncCell<BuildingVector> as *mut Buildings_26_SyncCell<BuildingVector>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bullets_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Bullets_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bullets_27_SyncCell<T> {}
unsafe impl<T> Send for Bullets_27_SyncCell<T> {}

unsafe fn __static_init_Bullets_27() -> Bullets_27_SyncCell<BulletVector> {
    Bullets_27_SyncCell(unsafe {
        {
            let mut __v: BulletVector = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Bullets_27: std::sync::OnceLock<Bullets_27_SyncCell<BulletVector>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bullets_27_get() -> &'static BulletVector {
    &Bullets_27.get_or_init(|| unsafe { __static_init_Bullets_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bullets_27_get_mut() -> &'static mut BulletVector {
    let cell = Bullets_27.get_or_init(|| unsafe { __static_init_Bullets_27() });
    &mut (*(cell as *const Bullets_27_SyncCell<BulletVector> as *mut Bullets_27_SyncCell<BulletVector>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Anims_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_28_SyncCell<T> {}
unsafe impl<T> Send for Anims_28_SyncCell<T> {}

unsafe fn __static_init_Anims_28() -> Anims_28_SyncCell<AnimVector> {
    Anims_28_SyncCell(unsafe {
    {
        let mut __v: AnimVector = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Anims_28: std::sync::OnceLock<Anims_28_SyncCell<AnimVector>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_28_get() -> &'static AnimVector {
    &Anims_28.get_or_init(|| unsafe { __static_init_Anims_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_28_get_mut() -> &'static mut AnimVector {
    let cell = Anims_28.get_or_init(|| unsafe { __static_init_Anims_28() });
    &mut (*(cell as *const Anims_28_SyncCell<AnimVector> as *mut Anims_28_SyncCell<AnimVector>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_29_SyncCell<T> {}
unsafe impl<T> Send for Special_29_SyncCell<T> {}

unsafe fn __static_init_Special_29() -> Special_29_SyncCell<SpecialClass> {
    Special_29_SyncCell(unsafe {
        {
            let mut __v: SpecialClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Special_29: std::sync::OnceLock<Special_29_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_29_get() -> &'static SpecialClass {
    &Special_29.get_or_init(|| unsafe { __static_init_Special_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_29_get_mut() -> &'static mut SpecialClass {
    let cell = Special_29.get_or_init(|| unsafe { __static_init_Special_29() });
    &mut (*(cell as *const Special_29_SyncCell<SpecialClass> as *mut Special_29_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_30_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_30_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_30_SyncCell<T> {}

unsafe fn __static_init_LogicPage_30() -> LogicPage_30_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_30_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LogicPage_30: std::sync::OnceLock<LogicPage_30_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_30_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_30.get_or_init(|| unsafe { __static_init_LogicPage_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_30_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_30.get_or_init(|| unsafe { __static_init_LogicPage_30() });
    &mut (*(cell as *const LogicPage_30_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_30_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_31_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_31_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_31_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_31() -> PlayerPtr_31_SyncCell<*mut HouseClass> {
    PlayerPtr_31_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_31: std::sync::OnceLock<PlayerPtr_31_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_31_get() -> &'static *mut HouseClass {
    &PlayerPtr_31.get_or_init(|| unsafe { __static_init_PlayerPtr_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_31_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_31.get_or_init(|| unsafe { __static_init_PlayerPtr_31() });
    &mut (*(cell as *const PlayerPtr_31_SyncCell<*mut HouseClass> as *mut PlayerPtr_31_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_32_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_32_SyncCell<T> {}
unsafe impl<T> Send for GameActive_32_SyncCell<T> {}

unsafe fn __static_init_GameActive_32() -> GameActive_32_SyncCell<bool> {
    GameActive_32_SyncCell(unsafe {  true
    })
}

/// The static, initialised exactly once.
pub static GameActive_32: std::sync::OnceLock<GameActive_32_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_32_get() -> &'static bool {
    &GameActive_32.get_or_init(|| unsafe { __static_init_GameActive_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_32_get_mut() -> &'static mut bool {
    let cell = GameActive_32.get_or_init(|| unsafe { __static_init_GameActive_32() });
    &mut (*(cell as *const GameActive_32_SyncCell<bool> as *mut GameActive_32_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_33_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_33_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_33_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_33() -> ScenarioInit_33_SyncCell<i32> {
    ScenarioInit_33_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_33: std::sync::OnceLock<ScenarioInit_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_33_get() -> &'static i32 {
    &ScenarioInit_33.get_or_init(|| unsafe { __static_init_ScenarioInit_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_33_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_33.get_or_init(|| unsafe { __static_init_ScenarioInit_33() });
    &mut (*(cell as *const ScenarioInit_33_SyncCell<i32> as *mut ScenarioInit_33_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_34_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_34_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_34_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_34() -> GameToPlay_34_SyncCell<GameType> {
    GameToPlay_34_SyncCell(unsafe {  GameType_GAME_NORMAL
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_34: std::sync::OnceLock<GameToPlay_34_SyncCell<GameType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_34_get() -> &'static GameType {
    &GameToPlay_34.get_or_init(|| unsafe { __static_init_GameToPlay_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_34_get_mut() -> &'static mut GameType {
    let cell = GameToPlay_34.get_or_init(|| unsafe { __static_init_GameToPlay_34() });
    &mut (*(cell as *const GameToPlay_34_SyncCell<GameType> as *mut GameToPlay_34_SyncCell<GameType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_35_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_35_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_35() -> Debug_Map_35_SyncCell<bool> {
    Debug_Map_35_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_35: std::sync::OnceLock<Debug_Map_35_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_35_get() -> &'static bool {
    &Debug_Map_35.get_or_init(|| unsafe { __static_init_Debug_Map_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_35_get_mut() -> &'static mut bool {
    let cell = Debug_Map_35.get_or_init(|| unsafe { __static_init_Debug_Map_35() });
    &mut (*(cell as *const Debug_Map_35_SyncCell<bool> as *mut Debug_Map_35_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Unshroud_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Unshroud_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Unshroud_36_SyncCell<T> {}
unsafe impl<T> Send for Debug_Unshroud_36_SyncCell<T> {}

unsafe fn __static_init_Debug_Unshroud_36() -> Debug_Unshroud_36_SyncCell<bool> {
    Debug_Unshroud_36_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Unshroud_36: std::sync::OnceLock<Debug_Unshroud_36_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_36_get() -> &'static bool {
    &Debug_Unshroud_36.get_or_init(|| unsafe { __static_init_Debug_Unshroud_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Unshroud_36_get_mut() -> &'static mut bool {
    let cell = Debug_Unshroud_36.get_or_init(|| unsafe { __static_init_Debug_Unshroud_36() });
    &mut (*(cell as *const Debug_Unshroud_36_SyncCell<bool> as *mut Debug_Unshroud_36_SyncCell<bool>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawItCalls_43_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawItCalls_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawItCalls_43_SyncCell<T> {}
unsafe impl<T> Send for DrawItCalls_43_SyncCell<T> {}

unsafe fn __static_init_DrawItCalls_43() -> DrawItCalls_43_SyncCell<i32> {
    DrawItCalls_43_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawItCalls_43: std::sync::OnceLock<DrawItCalls_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawItCalls_43_get() -> &'static i32 {
    &DrawItCalls_43.get_or_init(|| unsafe { __static_init_DrawItCalls_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawItCalls_43_get_mut() -> &'static mut i32 {
    let cell = DrawItCalls_43.get_or_init(|| unsafe { __static_init_DrawItCalls_43() });
    &mut (*(cell as *const DrawItCalls_43_SyncCell<i32> as *mut DrawItCalls_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawItX_44_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawItX_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawItX_44_SyncCell<T> {}
unsafe impl<T> Send for DrawItX_44_SyncCell<T> {}

unsafe fn __static_init_DrawItX_44() -> DrawItX_44_SyncCell<i32> {
    DrawItX_44_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawItX_44: std::sync::OnceLock<DrawItX_44_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawItX_44_get() -> &'static i32 {
    &DrawItX_44.get_or_init(|| unsafe { __static_init_DrawItX_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawItX_44_get_mut() -> &'static mut i32 {
    let cell = DrawItX_44.get_or_init(|| unsafe { __static_init_DrawItX_44() });
    &mut (*(cell as *const DrawItX_44_SyncCell<i32> as *mut DrawItX_44_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawItY_45_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawItY_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawItY_45_SyncCell<T> {}
unsafe impl<T> Send for DrawItY_45_SyncCell<T> {}

unsafe fn __static_init_DrawItY_45() -> DrawItY_45_SyncCell<i32> {
    DrawItY_45_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawItY_45: std::sync::OnceLock<DrawItY_45_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawItY_45_get() -> &'static i32 {
    &DrawItY_45.get_or_init(|| unsafe { __static_init_DrawItY_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawItY_45_get_mut() -> &'static mut i32 {
    let cell = DrawItY_45.get_or_init(|| unsafe { __static_init_DrawItY_45() });
    &mut (*(cell as *const DrawItY_45_SyncCell<i32> as *mut DrawItY_45_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrawItWindow_46_SyncCell<T>(T);
impl<T> std::ops::Deref for DrawItWindow_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrawItWindow_46_SyncCell<T> {}
unsafe impl<T> Send for DrawItWindow_46_SyncCell<T> {}

unsafe fn __static_init_DrawItWindow_46() -> DrawItWindow_46_SyncCell<i32> {
    DrawItWindow_46_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static DrawItWindow_46: std::sync::OnceLock<DrawItWindow_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrawItWindow_46_get() -> &'static i32 {
    &DrawItWindow_46.get_or_init(|| unsafe { __static_init_DrawItWindow_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrawItWindow_46_get_mut() -> &'static mut i32 {
    let cell = DrawItWindow_46.get_or_init(|| unsafe { __static_init_DrawItWindow_46() });
    &mut (*(cell as *const DrawItWindow_46_SyncCell<i32> as *mut DrawItWindow_46_SyncCell<i32>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModifyDamageReturn_47_SyncCell<T>(T);
impl<T> std::ops::Deref for ModifyDamageReturn_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModifyDamageReturn_47_SyncCell<T> {}
unsafe impl<T> Send for ModifyDamageReturn_47_SyncCell<T> {}

unsafe fn __static_init_ModifyDamageReturn_47() -> ModifyDamageReturn_47_SyncCell<i32> {
    ModifyDamageReturn_47_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static ModifyDamageReturn_47: std::sync::OnceLock<ModifyDamageReturn_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageReturn_47_get() -> &'static i32 {
    &ModifyDamageReturn_47.get_or_init(|| unsafe { __static_init_ModifyDamageReturn_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageReturn_47_get_mut() -> &'static mut i32 {
    let cell = ModifyDamageReturn_47.get_or_init(|| unsafe { __static_init_ModifyDamageReturn_47() });
    &mut (*(cell as *const ModifyDamageReturn_47_SyncCell<i32> as *mut ModifyDamageReturn_47_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModifyDamageCalls_48_SyncCell<T>(T);
impl<T> std::ops::Deref for ModifyDamageCalls_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModifyDamageCalls_48_SyncCell<T> {}
unsafe impl<T> Send for ModifyDamageCalls_48_SyncCell<T> {}

unsafe fn __static_init_ModifyDamageCalls_48() -> ModifyDamageCalls_48_SyncCell<i32> {
    ModifyDamageCalls_48_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ModifyDamageCalls_48: std::sync::OnceLock<ModifyDamageCalls_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageCalls_48_get() -> &'static i32 {
    &ModifyDamageCalls_48.get_or_init(|| unsafe { __static_init_ModifyDamageCalls_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageCalls_48_get_mut() -> &'static mut i32 {
    let cell = ModifyDamageCalls_48.get_or_init(|| unsafe { __static_init_ModifyDamageCalls_48() });
    &mut (*(cell as *const ModifyDamageCalls_48_SyncCell<i32> as *mut ModifyDamageCalls_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModifyDamageLastDamage_49_SyncCell<T>(T);
impl<T> std::ops::Deref for ModifyDamageLastDamage_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModifyDamageLastDamage_49_SyncCell<T> {}
unsafe impl<T> Send for ModifyDamageLastDamage_49_SyncCell<T> {}

unsafe fn __static_init_ModifyDamageLastDamage_49() -> ModifyDamageLastDamage_49_SyncCell<i32> {
    ModifyDamageLastDamage_49_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ModifyDamageLastDamage_49: std::sync::OnceLock<ModifyDamageLastDamage_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageLastDamage_49_get() -> &'static i32 {
    &ModifyDamageLastDamage_49.get_or_init(|| unsafe { __static_init_ModifyDamageLastDamage_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageLastDamage_49_get_mut() -> &'static mut i32 {
    let cell = ModifyDamageLastDamage_49.get_or_init(|| unsafe { __static_init_ModifyDamageLastDamage_49() });
    &mut (*(cell as *const ModifyDamageLastDamage_49_SyncCell<i32> as *mut ModifyDamageLastDamage_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModifyDamageLastDistance_50_SyncCell<T>(T);
impl<T> std::ops::Deref for ModifyDamageLastDistance_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModifyDamageLastDistance_50_SyncCell<T> {}
unsafe impl<T> Send for ModifyDamageLastDistance_50_SyncCell<T> {}

unsafe fn __static_init_ModifyDamageLastDistance_50() -> ModifyDamageLastDistance_50_SyncCell<i32> {
    ModifyDamageLastDistance_50_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ModifyDamageLastDistance_50: std::sync::OnceLock<ModifyDamageLastDistance_50_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageLastDistance_50_get() -> &'static i32 {
    &ModifyDamageLastDistance_50.get_or_init(|| unsafe { __static_init_ModifyDamageLastDistance_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageLastDistance_50_get_mut() -> &'static mut i32 {
    let cell = ModifyDamageLastDistance_50.get_or_init(|| unsafe { __static_init_ModifyDamageLastDistance_50() });
    &mut (*(cell as *const ModifyDamageLastDistance_50_SyncCell<i32> as *mut ModifyDamageLastDistance_50_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModifyDamageLastWarhead_51_SyncCell<T>(T);
impl<T> std::ops::Deref for ModifyDamageLastWarhead_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModifyDamageLastWarhead_51_SyncCell<T> {}
unsafe impl<T> Send for ModifyDamageLastWarhead_51_SyncCell<T> {}

unsafe fn __static_init_ModifyDamageLastWarhead_51() -> ModifyDamageLastWarhead_51_SyncCell<i32> {
    ModifyDamageLastWarhead_51_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ModifyDamageLastWarhead_51: std::sync::OnceLock<ModifyDamageLastWarhead_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageLastWarhead_51_get() -> &'static i32 {
    &ModifyDamageLastWarhead_51.get_or_init(|| unsafe { __static_init_ModifyDamageLastWarhead_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageLastWarhead_51_get_mut() -> &'static mut i32 {
    let cell = ModifyDamageLastWarhead_51.get_or_init(|| unsafe { __static_init_ModifyDamageLastWarhead_51() });
    &mut (*(cell as *const ModifyDamageLastWarhead_51_SyncCell<i32> as *mut ModifyDamageLastWarhead_51_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ModifyDamageLastArmor_52_SyncCell<T>(T);
impl<T> std::ops::Deref for ModifyDamageLastArmor_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ModifyDamageLastArmor_52_SyncCell<T> {}
unsafe impl<T> Send for ModifyDamageLastArmor_52_SyncCell<T> {}

unsafe fn __static_init_ModifyDamageLastArmor_52() -> ModifyDamageLastArmor_52_SyncCell<i32> {
    ModifyDamageLastArmor_52_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ModifyDamageLastArmor_52: std::sync::OnceLock<ModifyDamageLastArmor_52_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageLastArmor_52_get() -> &'static i32 {
    &ModifyDamageLastArmor_52.get_or_init(|| unsafe { __static_init_ModifyDamageLastArmor_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ModifyDamageLastArmor_52_get_mut() -> &'static mut i32 {
    let cell = ModifyDamageLastArmor_52.get_or_init(|| unsafe { __static_init_ModifyDamageLastArmor_52() });
    &mut (*(cell as *const ModifyDamageLastArmor_52_SyncCell<i32> as *mut ModifyDamageLastArmor_52_SyncCell<i32>)).0
}
pub unsafe fn Modify_Damage_42(
    mut damage: i32,
    mut warhead: WarheadType,
    mut armor: ArmorType,
    mut distance: i32,
) -> i32 {
    (*ModifyDamageCalls_48_get_mut()).postfix_inc();
    (*ModifyDamageLastDamage_49_get_mut()) = damage;
    (*ModifyDamageLastDistance_50_get_mut()) = distance;
    (*ModifyDamageLastWarhead_51_get_mut()) = (warhead as i32);
    (*ModifyDamageLastArmor_52_get_mut()) = (armor as i32);
    if ((*ModifyDamageReturn_47_get_mut()) >= (0)) {
        return (*ModifyDamageReturn_47_get_mut());
    }
    return damage;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TargetLegalReturn_53_SyncCell<T>(T);
impl<T> std::ops::Deref for TargetLegalReturn_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TargetLegalReturn_53_SyncCell<T> {}
unsafe impl<T> Send for TargetLegalReturn_53_SyncCell<T> {}

unsafe fn __static_init_TargetLegalReturn_53() -> TargetLegalReturn_53_SyncCell<i32> {
    TargetLegalReturn_53_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static TargetLegalReturn_53: std::sync::OnceLock<TargetLegalReturn_53_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TargetLegalReturn_53_get() -> &'static i32 {
    &TargetLegalReturn_53.get_or_init(|| unsafe { __static_init_TargetLegalReturn_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TargetLegalReturn_53_get_mut() -> &'static mut i32 {
    let cell = TargetLegalReturn_53.get_or_init(|| unsafe { __static_init_TargetLegalReturn_53() });
    &mut (*(cell as *const TargetLegalReturn_53_SyncCell<i32> as *mut TargetLegalReturn_53_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TargetLegalCalls_54_SyncCell<T>(T);
impl<T> std::ops::Deref for TargetLegalCalls_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TargetLegalCalls_54_SyncCell<T> {}
unsafe impl<T> Send for TargetLegalCalls_54_SyncCell<T> {}

unsafe fn __static_init_TargetLegalCalls_54() -> TargetLegalCalls_54_SyncCell<i32> {
    TargetLegalCalls_54_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static TargetLegalCalls_54: std::sync::OnceLock<TargetLegalCalls_54_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TargetLegalCalls_54_get() -> &'static i32 {
    &TargetLegalCalls_54.get_or_init(|| unsafe { __static_init_TargetLegalCalls_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TargetLegalCalls_54_get_mut() -> &'static mut i32 {
    let cell = TargetLegalCalls_54.get_or_init(|| unsafe { __static_init_TargetLegalCalls_54() });
    &mut (*(cell as *const TargetLegalCalls_54_SyncCell<i32> as *mut TargetLegalCalls_54_SyncCell<i32>)).0
}
pub unsafe fn Target_Legal_41(mut target: u16) -> bool {
    (*TargetLegalCalls_54_get_mut()).postfix_inc();
    if ((*TargetLegalReturn_53_get_mut()) >= (0)) {
        return ((*TargetLegalReturn_53_get_mut()) != (0));
    }
    return ((target as i32) != ((0_u16) as i32));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RetrieveCalls_55_SyncCell<T>(T);
impl<T> std::ops::Deref for RetrieveCalls_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RetrieveCalls_55_SyncCell<T> {}
unsafe impl<T> Send for RetrieveCalls_55_SyncCell<T> {}

unsafe fn __static_init_RetrieveCalls_55() -> RetrieveCalls_55_SyncCell<i32> {
    RetrieveCalls_55_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RetrieveCalls_55: std::sync::OnceLock<RetrieveCalls_55_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RetrieveCalls_55_get() -> &'static i32 {
    &RetrieveCalls_55.get_or_init(|| unsafe { __static_init_RetrieveCalls_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RetrieveCalls_55_get_mut() -> &'static mut i32 {
    let cell = RetrieveCalls_55.get_or_init(|| unsafe { __static_init_RetrieveCalls_55() });
    &mut (*(cell as *const RetrieveCalls_55_SyncCell<i32> as *mut RetrieveCalls_55_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RetrieveLastHash_56_SyncCell<T>(T);
impl<T> std::ops::Deref for RetrieveLastHash_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RetrieveLastHash_56_SyncCell<T> {}
unsafe impl<T> Send for RetrieveLastHash_56_SyncCell<T> {}

unsafe fn __static_init_RetrieveLastHash_56() -> RetrieveLastHash_56_SyncCell<i32> {
    RetrieveLastHash_56_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RetrieveLastHash_56: std::sync::OnceLock<RetrieveLastHash_56_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RetrieveLastHash_56_get() -> &'static i32 {
    &RetrieveLastHash_56.get_or_init(|| unsafe { __static_init_RetrieveLastHash_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RetrieveLastHash_56_get_mut() -> &'static mut i32 {
    let cell = RetrieveLastHash_56.get_or_init(|| unsafe { __static_init_RetrieveLastHash_56() });
    &mut (*(cell as *const RetrieveLastHash_56_SyncCell<i32> as *mut RetrieveLastHash_56_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiresCalls_57_SyncCell<T>(T);
impl<T> std::ops::Deref for HiresCalls_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiresCalls_57_SyncCell<T> {}
unsafe impl<T> Send for HiresCalls_57_SyncCell<T> {}

unsafe fn __static_init_HiresCalls_57() -> HiresCalls_57_SyncCell<i32> {
    HiresCalls_57_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HiresCalls_57: std::sync::OnceLock<HiresCalls_57_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiresCalls_57_get() -> &'static i32 {
    &HiresCalls_57.get_or_init(|| unsafe { __static_init_HiresCalls_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiresCalls_57_get_mut() -> &'static mut i32 {
    let cell = HiresCalls_57.get_or_init(|| unsafe { __static_init_HiresCalls_57() });
    &mut (*(cell as *const HiresCalls_57_SyncCell<i32> as *mut HiresCalls_57_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiresLastHash_58_SyncCell<T>(T);
impl<T> std::ops::Deref for HiresLastHash_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiresLastHash_58_SyncCell<T> {}
unsafe impl<T> Send for HiresLastHash_58_SyncCell<T> {}

unsafe fn __static_init_HiresLastHash_58() -> HiresLastHash_58_SyncCell<i32> {
    HiresLastHash_58_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static HiresLastHash_58: std::sync::OnceLock<HiresLastHash_58_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiresLastHash_58_get() -> &'static i32 {
    &HiresLastHash_58.get_or_init(|| unsafe { __static_init_HiresLastHash_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiresLastHash_58_get_mut() -> &'static mut i32 {
    let cell = HiresLastHash_58.get_or_init(|| unsafe { __static_init_HiresLastHash_58() });
    &mut (*(cell as *const HiresLastHash_58_SyncCell<i32> as *mut HiresLastHash_58_SyncCell<i32>)).0
}
pub unsafe fn NameHash_59(mut name: *const c_char) -> i32 {
    let mut h: u32 = 2166136261_u32;
    if !(name).is_null() {
        'loop_: while ((*name) != 0) {
            h ^= (((*name) as u8) as u32);
            h = (h).wrapping_mul((16777619_u32 as u32));
            name.postfix_inc();
        }
    }
    return (((h) & (65535_u32)) as i32);
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        (*RetrieveCalls_55_get_mut()).postfix_inc();
        (*RetrieveLastHash_56_get_mut()) =
            (unsafe { NameHash_59(name) });
        return ((((3237998080_u32 as u32).wrapping_add(
            ((*RetrieveLastHash_56_get_mut()) as u32),
        )) as usize) as *const c_void);
    }
}
pub unsafe fn Hires_Retrieve_40(mut name: *const c_char) -> *const c_void {
    (*HiresCalls_57_get_mut()).postfix_inc();
    (*HiresLastHash_58_get_mut()) =
        (unsafe { NameHash_59(name) });
    return ((((3237998080_u32 as u32)
        .wrapping_add(((*HiresLastHash_58_get_mut()) as u32)))
        as usize) as *const c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnselectAllCalls_60_SyncCell<T>(T);
impl<T> std::ops::Deref for UnselectAllCalls_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnselectAllCalls_60_SyncCell<T> {}
unsafe impl<T> Send for UnselectAllCalls_60_SyncCell<T> {}

unsafe fn __static_init_UnselectAllCalls_60() -> UnselectAllCalls_60_SyncCell<i32> {
    UnselectAllCalls_60_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnselectAllCalls_60: std::sync::OnceLock<UnselectAllCalls_60_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnselectAllCalls_60_get() -> &'static i32 {
    &UnselectAllCalls_60.get_or_init(|| unsafe { __static_init_UnselectAllCalls_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnselectAllCalls_60_get_mut() -> &'static mut i32 {
    let cell = UnselectAllCalls_60.get_or_init(|| unsafe { __static_init_UnselectAllCalls_60() });
    &mut (*(cell as *const UnselectAllCalls_60_SyncCell<i32> as *mut UnselectAllCalls_60_SyncCell<i32>)).0
}
pub unsafe fn Unselect_All_37() {
    (*UnselectAllCalls_60_get_mut()).postfix_inc();
    'loop_: while ((unsafe {
        SelectedObjectsType::Count(
            &raw const (*CurrentObject_20_get_mut()),
        )
    }) != 0)
    {
        let mut count_before: i32 = (unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_20_get_mut()),
            )
        });
        (unsafe {
            ObjectClass::Unselect(
                &raw mut (*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw const (*CurrentObject_20_get_mut()),
                        0,
                    )
                })),
            )
        });
        if ((count_before)
            <= (unsafe {
                SelectedObjectsType::Count(
                    &raw const (*CurrentObject_20_get_mut()),
                )
            }))
        {
            (unsafe {
                let _object: *mut ObjectClass = (unsafe {
                    SelectedObjectsType::operator_index(
                        &raw const (*CurrentObject_20_get_mut()),
                        0,
                    )
                });
                SelectedObjectsType::Delete(
                    &raw mut (*CurrentObject_20_get_mut()),
                    HousesType_HOUSE_NONE,
                    _object,
                )
            });
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoTextCalls_61_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoTextCalls_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoTextCalls_61_SyncCell<T> {}
unsafe impl<T> Send for MonoTextCalls_61_SyncCell<T> {}

unsafe fn __static_init_MonoTextCalls_61() -> MonoTextCalls_61_SyncCell<i32> {
    MonoTextCalls_61_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MonoTextCalls_61: std::sync::OnceLock<MonoTextCalls_61_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoTextCalls_61_get() -> &'static i32 {
    &MonoTextCalls_61.get_or_init(|| unsafe { __static_init_MonoTextCalls_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoTextCalls_61_get_mut() -> &'static mut i32 {
    let cell = MonoTextCalls_61.get_or_init(|| unsafe { __static_init_MonoTextCalls_61() });
    &mut (*(cell as *const MonoTextCalls_61_SyncCell<i32> as *mut MonoTextCalls_61_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoLastTextX_62_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoLastTextX_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoLastTextX_62_SyncCell<T> {}
unsafe impl<T> Send for MonoLastTextX_62_SyncCell<T> {}

unsafe fn __static_init_MonoLastTextX_62() -> MonoLastTextX_62_SyncCell<i32> {
    MonoLastTextX_62_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MonoLastTextX_62: std::sync::OnceLock<MonoLastTextX_62_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoLastTextX_62_get() -> &'static i32 {
    &MonoLastTextX_62.get_or_init(|| unsafe { __static_init_MonoLastTextX_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoLastTextX_62_get_mut() -> &'static mut i32 {
    let cell = MonoLastTextX_62.get_or_init(|| unsafe { __static_init_MonoLastTextX_62() });
    &mut (*(cell as *const MonoLastTextX_62_SyncCell<i32> as *mut MonoLastTextX_62_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoLastTextY_63_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoLastTextY_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoLastTextY_63_SyncCell<T> {}
unsafe impl<T> Send for MonoLastTextY_63_SyncCell<T> {}

unsafe fn __static_init_MonoLastTextY_63() -> MonoLastTextY_63_SyncCell<i32> {
    MonoLastTextY_63_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MonoLastTextY_63: std::sync::OnceLock<MonoLastTextY_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoLastTextY_63_get() -> &'static i32 {
    &MonoLastTextY_63.get_or_init(|| unsafe { __static_init_MonoLastTextY_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoLastTextY_63_get_mut() -> &'static mut i32 {
    let cell = MonoLastTextY_63.get_or_init(|| unsafe { __static_init_MonoLastTextY_63() });
    &mut (*(cell as *const MonoLastTextY_63_SyncCell<i32> as *mut MonoLastTextY_63_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoLastText_64_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoLastText_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoLastText_64_SyncCell<T> {}
unsafe impl<T> Send for MonoLastText_64_SyncCell<T> {}

unsafe fn __static_init_MonoLastText_64() -> MonoLastText_64_SyncCell<[c_char; 64]> {
    MonoLastText_64_SyncCell(unsafe {  [0 as c_char; 64]
    })
}

/// The static, initialised exactly once.
pub static MonoLastText_64: std::sync::OnceLock<MonoLastText_64_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoLastText_64_get() -> &'static [c_char; 64] {
    &MonoLastText_64.get_or_init(|| unsafe { __static_init_MonoLastText_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoLastText_64_get_mut() -> &'static mut [c_char; 64] {
    let cell = MonoLastText_64.get_or_init(|| unsafe { __static_init_MonoLastText_64() });
    &mut (*(cell as *const MonoLastText_64_SyncCell<[c_char; 64]> as *mut MonoLastText_64_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoCursorX_65_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoCursorX_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoCursorX_65_SyncCell<T> {}
unsafe impl<T> Send for MonoCursorX_65_SyncCell<T> {}

unsafe fn __static_init_MonoCursorX_65() -> MonoCursorX_65_SyncCell<i32> {
    MonoCursorX_65_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MonoCursorX_65: std::sync::OnceLock<MonoCursorX_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoCursorX_65_get() -> &'static i32 {
    &MonoCursorX_65.get_or_init(|| unsafe { __static_init_MonoCursorX_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoCursorX_65_get_mut() -> &'static mut i32 {
    let cell = MonoCursorX_65.get_or_init(|| unsafe { __static_init_MonoCursorX_65() });
    &mut (*(cell as *const MonoCursorX_65_SyncCell<i32> as *mut MonoCursorX_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoCursorY_66_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoCursorY_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoCursorY_66_SyncCell<T> {}
unsafe impl<T> Send for MonoCursorY_66_SyncCell<T> {}

unsafe fn __static_init_MonoCursorY_66() -> MonoCursorY_66_SyncCell<i32> {
    MonoCursorY_66_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MonoCursorY_66: std::sync::OnceLock<MonoCursorY_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoCursorY_66_get() -> &'static i32 {
    &MonoCursorY_66.get_or_init(|| unsafe { __static_init_MonoCursorY_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoCursorY_66_get_mut() -> &'static mut i32 {
    let cell = MonoCursorY_66.get_or_init(|| unsafe { __static_init_MonoCursorY_66() });
    &mut (*(cell as *const MonoCursorY_66_SyncCell<i32> as *mut MonoCursorY_66_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MonoPrintfBuf_67_SyncCell<T>(T);
impl<T> std::ops::Deref for MonoPrintfBuf_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MonoPrintfBuf_67_SyncCell<T> {}
unsafe impl<T> Send for MonoPrintfBuf_67_SyncCell<T> {}

unsafe fn __static_init_MonoPrintfBuf_67() -> MonoPrintfBuf_67_SyncCell<[c_char; 256]> {
    MonoPrintfBuf_67_SyncCell(unsafe {  [0 as c_char; 256]
    })
}

/// The static, initialised exactly once.
pub static MonoPrintfBuf_67: std::sync::OnceLock<MonoPrintfBuf_67_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MonoPrintfBuf_67_get() -> &'static [c_char; 256] {
    &MonoPrintfBuf_67.get_or_init(|| unsafe { __static_init_MonoPrintfBuf_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MonoPrintfBuf_67_get_mut() -> &'static mut [c_char; 256] {
    let cell = MonoPrintfBuf_67.get_or_init(|| unsafe { __static_init_MonoPrintfBuf_67() });
    &mut (*(cell as *const MonoPrintfBuf_67_SyncCell<[c_char; 256]> as *mut MonoPrintfBuf_67_SyncCell<[c_char; 256]>)).0
}
impl MonoClass {
pub unsafe fn Text_Print(
        this: *mut Self,
        mut text: *const c_char,
        mut x: i32,
        mut y: i32,
    ) {
        (*MonoTextCalls_61_get_mut()).postfix_inc();
        (*MonoLastTextX_62_get_mut()) = x;
        (*MonoLastTextY_63_get_mut()) = y;
        (unsafe {
            let ___dest: *mut c_char =
                (*MonoLastText_64_get_mut()).as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(text).is_null() {
                    text
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*MonoLastText_64_get_mut())
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as c_char);
    }
pub unsafe fn Set_Cursor(this: *mut Self, mut x: i32, mut y: i32) {
        (*MonoCursorX_65_get_mut()) = x;
        (*MonoCursorY_66_get_mut()) = y;
    }
pub unsafe fn Printf(this: *mut Self, mut fmt: *const c_char, __args: Box<[VaArg]>) {
        let mut args: *const VaArg = ::std::ptr::null();
        args = __args.as_ptr();
        (unsafe {
            let ___s: *mut c_char =
                (*MonoPrintfBuf_67_get_mut()).as_mut_ptr();
            let ___maxlen: usize = ::std::mem::size_of::<[c_char; 256]>();
            vsnprintf_68(___s, ___maxlen, fmt, args)
        });
    }
}

pub unsafe fn CNC_ObjectCpp_World_Reset_69() {
    (*Map_18_get_mut()) = {
        let mut __v: MapClass = std::mem::zeroed();

        __v
    };
    (*Logic_19_get_mut()) = {
        let mut __v: LogicClass = std::mem::zeroed();

        __v
    };
    (unsafe {
        SelectedObjectsType::Clear_All(
            &raw mut (*CurrentObject_20_get_mut()),
        )
    });
    (*Special_29_get_mut()) = {
        let mut __v: SpecialClass = std::mem::zeroed();

        __v
    };
    (*GameActive_32_get_mut()) = true;
    (*ScenarioInit_33_get_mut()) = 0;
    (*GameToPlay_34_get_mut()) = GameType_GAME_NORMAL;
    (*Debug_Map_35_get_mut()) = false;
    (*Debug_Unshroud_36_get_mut()) = false;
    (*PlayerPtr_31_get_mut()) = std::ptr::null_mut();
    if !(*LogicPage_30_get_mut()).is_null() {
        (*(*LogicPage_30_get_mut())) = {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();

            __v
        };
    }
    (*DrawItCalls_43_get_mut()) = 0;
    (*DrawItX_44_get_mut()) = 0;
    (*DrawItY_45_get_mut()) = 0;
    (*DrawItWindow_46_get_mut()) = 0;
    (*ModifyDamageReturn_47_get_mut()) = -1_i32;
    (*ModifyDamageCalls_48_get_mut()) = 0;
    (*ModifyDamageLastDamage_49_get_mut()) = 0;
    (*ModifyDamageLastDistance_50_get_mut()) = 0;
    (*ModifyDamageLastWarhead_51_get_mut()) = 0;
    (*ModifyDamageLastArmor_52_get_mut()) = 0;
    (*TargetLegalReturn_53_get_mut()) = -1_i32;
    (*TargetLegalCalls_54_get_mut()) = 0;
    (*RetrieveCalls_55_get_mut()) = 0;
    (*RetrieveLastHash_56_get_mut()) = 0;
    (*HiresCalls_57_get_mut()) = 0;
    (*HiresLastHash_58_get_mut()) = 0;
    (*UnselectAllCalls_60_get_mut()) = 0;
    (*MonoTextCalls_61_get_mut()) = 0;
    (*MonoLastTextX_62_get_mut()) = 0;
    (*MonoLastTextY_63_get_mut()) = 0;
    (*MonoLastText_64_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*MonoCursorX_65_get_mut()) = 0;
    (*MonoCursorY_66_get_mut()) = 0;
    (*MonoPrintfBuf_67_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*Houses_21_get_mut()).n = 0;
    (*Teams_22_get_mut()).n = 0;
    (*Units_23_get_mut()).n = 0;
    (*Infantry_24_get_mut()).n = 0;
    (*Aircraft_25_get_mut()).n = 0;
    (*Buildings_26_get_mut()).n = 0;
    (*Bullets_27_get_mut()).n = 0;
    (*Anims_28_get_mut()).n = 0;
}
pub unsafe fn CNC_ObjectCpp_DrawIt_Calls_70() -> i32 {
    return (*DrawItCalls_43_get_mut());
}
pub unsafe fn CNC_ObjectCpp_DrawIt_X_71() -> i32 {
    return (*DrawItX_44_get_mut());
}
pub unsafe fn CNC_ObjectCpp_DrawIt_Y_72() -> i32 {
    return (*DrawItY_45_get_mut());
}
pub unsafe fn CNC_ObjectCpp_DrawIt_Window_73() -> i32 {
    return (*DrawItWindow_46_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Set_ModifyDamage_74(mut value: i32) {
    (*ModifyDamageReturn_47_get_mut()) = value;
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_Calls_75() -> i32 {
    return (*ModifyDamageCalls_48_get_mut());
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_LastDamage_76() -> i32 {
    return (*ModifyDamageLastDamage_49_get_mut());
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_LastDistance_77() -> i32 {
    return (*ModifyDamageLastDistance_50_get_mut());
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_LastWarhead_78() -> i32 {
    return (*ModifyDamageLastWarhead_51_get_mut());
}
pub unsafe fn CNC_ObjectCpp_ModifyDamage_LastArmor_79() -> i32 {
    return (*ModifyDamageLastArmor_52_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Set_TargetLegal_80(mut value: i32) {
    (*TargetLegalReturn_53_get_mut()) = value;
}
pub unsafe fn CNC_ObjectCpp_TargetLegal_Calls_81() -> i32 {
    return (*TargetLegalCalls_54_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Retrieve_Calls_82() -> i32 {
    return (*RetrieveCalls_55_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Retrieve_LastHash_83() -> i32 {
    return (*RetrieveLastHash_56_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Hires_Calls_84() -> i32 {
    return (*HiresCalls_57_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Hires_LastHash_85() -> i32 {
    return (*HiresLastHash_58_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Mono_TextCalls_86() -> i32 {
    return (*MonoTextCalls_61_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Mono_LastTextX_87() -> i32 {
    return (*MonoLastTextX_62_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Mono_LastTextY_88() -> i32 {
    return (*MonoLastTextY_63_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Mono_LastText_89() -> *const c_char {
    return ((*MonoLastText_64_get_mut()).as_mut_ptr())
        .cast_const();
}
pub unsafe fn CNC_ObjectCpp_Mono_CursorX_90() -> i32 {
    return (*MonoCursorX_65_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Mono_CursorY_91() -> i32 {
    return (*MonoCursorY_66_get_mut());
}
pub unsafe fn CNC_ObjectCpp_Mono_PrintfBuf_92() -> *const c_char {
    return ((*MonoPrintfBuf_67_get_mut()).as_mut_ptr())
        .cast_const();
}
pub unsafe fn CNC_ObjectCpp_Mono_Reset_93() {
    (*MonoTextCalls_61_get_mut()) = 0;
    (*MonoLastTextX_62_get_mut()) = 0;
    (*MonoLastTextY_63_get_mut()) = 0;
    (*MonoLastText_64_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*MonoCursorX_65_get_mut()) = 0;
    (*MonoCursorY_66_get_mut()) = 0;
    (*MonoPrintfBuf_67_get_mut())[(0) as usize] =
        ('\0' as c_char);
}
pub unsafe fn CNC_ObjectCpp_UnselectAll_Calls_94() -> i32 {
    return (*UnselectAllCalls_60_get_mut());
}

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define, the
// restored constructors, the dispatch-override bodies' support, and the
// stable names for the lowered globals and recorder hooks.
// ---------------------------------------------------------------------------

impl AbstractClass {
    pub unsafe fn Owner(&self) -> HousesType {
        self.OwnerHouse
    }
}

impl ObjectClass {
    pub unsafe fn Owner(&self) -> HousesType {
        self.OwnerHouse
    }

    /// `OBJECT.CPP:292-305`: the default constructor the normaliser
    /// dropped. The abstract prefix zeroes, then the shipped values.
    pub unsafe fn construct(this: *mut Self) {
        (*this).Coord = 0;
        (*this).set_IsActive( 0);
        (*this).set_IsRecentlyCreated( 0);
        (*this).AbstractPadding = [0; 8];
        (*this).OwnerHouse = HousesType_HOUSE_NONE;
        (*this).CanEnterResult = MoveType_MOVE_OK;
        (*this).Coord = 0xFFFF_FFFF_u32;
        (*this).Next = std::ptr::null_mut();
        (*this).Trigger = std::ptr::null_mut();
        (*this).set_IsToDamage( 0);
        (*this).set_IsToDisplay( 0);
        (*this).set_IsInLimbo( 1);
        (*this).set_IsSelected( 0);
        (*this).set_IsDown( 0);
        (*this).set_IsAnimAttached( 0);
        (*this).Strength = 255;
        (*this).IsSelectedMask = 0;
        (*this).ClassOf = std::ptr::null();
        (*this).TechnoOverride = 0;
        (*this).LayerOverride = 0;
        (*this).RTTIOverride = 0;
    }
}

impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            let mut value: ObjectClass = std::mem::zeroed();
            ObjectClass::construct(&raw mut value);
            value
        }
    }
}

/// The `SelectShapes`/`PipShapes` statics `One_Time` fills.
pub unsafe fn object_td_select_shapes() -> *const c_void {
    *SelectShapes_16_get()
}
pub unsafe fn object_td_pip_shapes() -> *const c_void {
    *PipShapes_17_get()
}

/// Stable name for the lowered `Coord_Cell_9` (`FUNCTION.H:199`).
pub unsafe fn Coord_Cell(coord: u32) -> i16 {
    Coord_Cell_9(coord)
}

/// C varargs as lowered by cpp2rust for `MonoClass::Printf` (the
/// `cnc_monoc` precedent, narrowed to the conversions `Debug_Dump`
/// uses). `vsnprintf_68` is the lowered `vsnprintf` the shipped
/// `Printf` body calls.
#[derive(Copy, Clone)]
pub enum VaArg {
    Int(i64),
    UInt(u64),
    Str(*const c_char),
    Ptr(*const c_void),
    Float(f64),
}
impl VaArg {
    pub fn from_i32(v: i32) -> Self { VaArg::Int(v as i64) }
    pub fn from_u32(v: u32) -> Self { VaArg::UInt(v as u64) }
    pub fn from_i64(v: i64) -> Self { VaArg::Int(v) }
    pub fn from_u64(v: u64) -> Self { VaArg::UInt(v) }
    pub fn from_str_ptr(v: *const c_char) -> Self { VaArg::Str(v) }
}
pub unsafe fn vsnprintf_68(dest: *mut c_char, maxlen: usize, fmt: *const c_char, args: *const VaArg) -> i32 {
    let mut out: [u8; 256] = [0; 256];
    let mut out_len: usize = 0;
    let mut argi: usize = 0;
    let mut i: usize = 0;
    macro_rules! emit {
        ($b:expr) => {{
            let __b: u8 = $b;
            if out_len.lt(&out.len()) {
                out[out_len] = __b;
                out_len += 1;
            }
        }};
    }
    if fmt.is_null() {
        if !dest.is_null() && maxlen != 0 {
            *dest = 0;
        }
        return 0;
    }
    loop {
        let byte = *fmt.add(i) as u8;
        if byte == 0 {
            break;
        }
        if byte != b'%' {
            emit!(byte);
            i += 1;
            continue;
        }
        i += 1;
        if *fmt.add(i) as u8 == b'%' {
            emit!(b'%');
            i += 1;
            continue;
        }
        let mut minus = false;
        let mut zero = false;
        let mut plus = false;
        let mut space = false;
        let mut hash = false;
        loop {
            match *fmt.add(i) as u8 {
                b'-' => minus = true,
                b'0' => zero = true,
                b'+' => plus = true,
                b' ' => space = true,
                b'#' => hash = true,
                _ => break,
            }
            i += 1;
        }
        let mut width: usize = 0;
        while (*fmt.add(i) as u8).is_ascii_digit() {
            width = width * 10 + (*fmt.add(i) as u8 - b'0') as usize;
            i += 1;
        }
        let mut prec: i32 = -1;
        if *fmt.add(i) as u8 == b'.' {
            i += 1;
            prec = 0;
            while (*fmt.add(i) as u8).is_ascii_digit() {
                prec = prec * 10 + (*fmt.add(i) as u8 - b'0') as i32;
                i += 1;
            }
        }
        let mut shorts: usize = 0;
        loop {
            match *fmt.add(i) as u8 {
                b'h' => shorts += 1,
                b'l' => {}
                _ => break,
            }
            i += 1;
        }
        let conv = *fmt.add(i) as u8;
        i += 1;
        let arg: VaArg = if args.is_null() { VaArg::Int(0) } else { *args.add(argi) };
        argi += 1;
        let mut sign: [u8; 2] = [0; 2];
        let mut sign_len: usize = 0;
        let mut rev: [u8; 24] = [0; 24];
        let mut rlen: usize = 0;
        let mut is_num = true;
        match conv {
            b'd' | b'i' => {
                let mut v: i64 = match arg {
                    VaArg::Int(x) => x,
                    VaArg::UInt(x) => x as i64,
                    VaArg::Str(p) => p as i64,
                    VaArg::Ptr(p) => p as i64,
                    VaArg::Float(f) => f as i64,
                };
                if shorts == 1 {
                    v = v as i16 as i64;
                } else if shorts >= 2 {
                    v = v as i8 as i64;
                }
                let neg = v.is_negative();
                let mut mag: u64 = if neg { (v as i128).unsigned_abs() as u64 } else { v as u64 };
                if !(prec == 0 && v == 0) {
                    if mag == 0 {
                        rev[rlen] = b'0';
                        rlen += 1;
                    }
                    while mag != 0 {
                        rev[rlen] = b'0' + (mag % 10) as u8;
                        rlen += 1;
                        mag /= 10;
                    }
                }
                if neg {
                    sign[sign_len] = b'-';
                    sign_len += 1;
                } else if plus {
                    sign[sign_len] = b'+';
                    sign_len += 1;
                } else if space {
                    sign[sign_len] = b' ';
                    sign_len += 1;
                }
            }
            b'u' => {
                let mut v: u64 = match arg {
                    VaArg::Int(x) => x as u64,
                    VaArg::UInt(x) => x,
                    VaArg::Str(p) => p as u64,
                    VaArg::Ptr(p) => p as u64,
                    VaArg::Float(f) => f as u64,
                };
                if shorts == 1 {
                    v = v as u16 as u64;
                } else if shorts >= 2 {
                    v = v as u8 as u64;
                }
                if !(prec == 0 && v == 0) {
                    if v == 0 {
                        rev[rlen] = b'0';
                        rlen += 1;
                    }
                    while v != 0 {
                        rev[rlen] = b'0' + (v % 10) as u8;
                        rlen += 1;
                        v /= 10;
                    }
                }
            }
            b'x' | b'X' | b'o' => {
                let radix: u64 = if conv == b'o' { 8 } else { 16 };
                let upper = conv == b'X';
                let mut v: u64 = match arg {
                    VaArg::Int(x) => x as u64,
                    VaArg::UInt(x) => x,
                    VaArg::Str(p) => p as u64,
                    VaArg::Ptr(p) => p as u64,
                    VaArg::Float(f) => f as u64,
                };
                if shorts == 1 {
                    v = v as u16 as u64;
                } else if shorts >= 2 {
                    v = v as u8 as u64;
                }
                let nonzero = v != 0;
                if !(prec == 0 && v == 0) {
                    if v == 0 {
                        rev[rlen] = b'0';
                        rlen += 1;
                    }
                    while v != 0 {
                        let d = (v % radix) as u8;
                        rev[rlen] = if d.lt(&10) { b'0' + d } else if upper { b'A' + (d - 10) } else { b'a' + (d - 10) };
                        rlen += 1;
                        v /= radix;
                    }
                }
                if hash && nonzero && conv != b'o' {
                    sign[0] = b'0';
                    sign[1] = if upper { b'X' } else { b'x' };
                    sign_len = 2;
                }
            }
            b'c' => {
                is_num = false;
                let ch = (match arg {
                    VaArg::Int(x) => x,
                    VaArg::UInt(x) => x as i64,
                    VaArg::Str(p) => p as i64,
                    VaArg::Ptr(p) => p as i64,
                    VaArg::Float(f) => f as i64,
                }) as u8;
                let pad = width.checked_sub(1).unwrap_or(0);
                if !minus {
                    for _ in 0..pad {
                        emit!(b' ');
                    }
                }
                emit!(ch);
                if minus {
                    for _ in 0..pad {
                        emit!(b' ');
                    }
                }
            }
            b's' => {
                is_num = false;
                let p: *const c_char = match arg {
                    VaArg::Str(x) => x,
                    VaArg::Ptr(x) => x as *const c_char,
                    VaArg::Int(x) => x as usize as *const c_char,
                    VaArg::UInt(x) => x as usize as *const c_char,
                    VaArg::Float(_) => std::ptr::null(),
                };
                let mut bytes: [u8; 256] = [0; 256];
                let mut blen: usize = 0;
                if !p.is_null() {
                    let mut k: usize = 0;
                    while !blen.ge(&bytes.len()) {
                        let c = *p.add(k) as u8;
                        if c == 0 {
                            break;
                        }
                        if prec >= 0 && blen.ge(&(prec as usize)) {
                            break;
                        }
                        bytes[blen] = c;
                        blen += 1;
                        k += 1;
                    }
                }
                let pad = width.checked_sub(blen).unwrap_or(0);
                if !minus {
                    for _ in 0..pad {
                        emit!(b' ');
                    }
                }
                for k in 0..blen {
                    emit!(bytes[k]);
                }
                if minus {
                    for _ in 0..pad {
                        emit!(b' ');
                    }
                }
            }
            b'p' => {
                let mut v: u64 = match arg {
                    VaArg::Ptr(x) => x as u64,
                    VaArg::UInt(x) => x,
                    VaArg::Int(x) => x as u64,
                    VaArg::Str(x) => x as u64,
                    VaArg::Float(f) => f as u64,
                };
                if v == 0 {
                    rev[rlen] = b'0';
                    rlen += 1;
                }
                while v != 0 {
                    let d = (v % 16) as u8;
                    rev[rlen] = if d.lt(&10) { b'0' + d } else { b'a' + (d - 10) };
                    rlen += 1;
                    v /= 16;
                }
                sign[0] = b'0';
                sign[1] = b'x';
                sign_len = 2;
            }
            _ => {
                is_num = false;
                emit!(b'%');
                emit!(conv);
            }
        }
        if is_num {
            let mut prec_zeros: usize = 0;
            if prec >= 0 && (prec as usize).gt(&rlen) {
                prec_zeros = prec as usize - rlen;
            }
            let body: usize = sign_len + prec_zeros + rlen;
            let pad: usize = width.checked_sub(body).unwrap_or(0);
            if minus {
                for k in 0..sign_len {
                    emit!(sign[k]);
                }
                for _ in 0..prec_zeros {
                    emit!(b'0');
                }
                for k in (0..rlen).rev() {
                    emit!(rev[k]);
                }
                for _ in 0..pad {
                    emit!(b' ');
                }
            } else if zero && prec == -1 {
                for k in 0..sign_len {
                    emit!(sign[k]);
                }
                for _ in 0..pad {
                    emit!(b'0');
                }
                for k in (0..rlen).rev() {
                    emit!(rev[k]);
                }
            } else {
                for _ in 0..pad {
                    emit!(b' ');
                }
                for k in 0..sign_len {
                    emit!(sign[k]);
                }
                for _ in 0..prec_zeros {
                    emit!(b'0');
                }
                for k in (0..rlen).rev() {
                    emit!(rev[k]);
                }
            }
        }
    }
    if maxlen == 0 {
        return out_len as i32;
    }
    let mut n: usize = out_len;
    let cap: usize = maxlen - 1;
    if n.gt(&cap) {
        n = cap;
    }
    if !dest.is_null() {
        for k in 0..n {
            *dest.add(k) = out[k] as c_char;
        }
        *dest.add(n) = 0;
    }
    out_len as i32
}

// Stable names for the lowered globals.
pub unsafe fn object_td_map_mut() -> &'static mut MapClass { Map_18_get_mut() }
pub unsafe fn object_td_logic_mut() -> &'static mut LogicClass { Logic_19_get_mut() }
pub unsafe fn object_td_current_object_mut() -> &'static mut SelectedObjectsType { CurrentObject_20_get_mut() }
pub unsafe fn object_td_houses_mut() -> &'static mut HouseVector { Houses_21_get_mut() }
pub unsafe fn object_td_teams_mut() -> &'static mut TeamVector { Teams_22_get_mut() }
pub unsafe fn object_td_units_mut() -> &'static mut UnitVector { Units_23_get_mut() }
pub unsafe fn object_td_infantry_mut() -> &'static mut InfantryVector { Infantry_24_get_mut() }
pub unsafe fn object_td_aircraft_mut() -> &'static mut AircraftVector { Aircraft_25_get_mut() }
pub unsafe fn object_td_buildings_mut() -> &'static mut BuildingVector { Buildings_26_get_mut() }
pub unsafe fn object_td_bullets_mut() -> &'static mut BulletVector { Bullets_27_get_mut() }
pub unsafe fn object_td_anims_mut() -> &'static mut AnimVector { Anims_28_get_mut() }
pub unsafe fn object_td_special_mut() -> &'static mut SpecialClass { Special_29_get_mut() }
pub unsafe fn object_td_logic_page_mut() -> &'static mut *mut GraphicViewPortClass { LogicPage_30_get_mut() }
pub unsafe fn object_td_player_ptr_mut() -> &'static mut *mut HouseClass { PlayerPtr_31_get_mut() }
pub unsafe fn object_td_game_active_mut() -> &'static mut bool { GameActive_32_get_mut() }
pub unsafe fn object_td_scenario_init_mut() -> &'static mut i32 { ScenarioInit_33_get_mut() }
pub unsafe fn object_td_game_to_play_mut() -> &'static mut GameType { GameToPlay_34_get_mut() }
pub unsafe fn object_td_debug_map_mut() -> &'static mut bool { Debug_Map_35_get_mut() }
pub unsafe fn object_td_debug_unshroud_mut() -> &'static mut bool { Debug_Unshroud_36_get_mut() }

// Stable names for the recorder hooks.
pub unsafe fn object_td_world_reset() { CNC_ObjectCpp_World_Reset_69() }
pub unsafe fn object_td_drawit_calls() -> i32 { CNC_ObjectCpp_DrawIt_Calls_70() }
pub unsafe fn object_td_drawit_x() -> i32 { CNC_ObjectCpp_DrawIt_X_71() }
pub unsafe fn object_td_drawit_y() -> i32 { CNC_ObjectCpp_DrawIt_Y_72() }
pub unsafe fn object_td_drawit_window() -> i32 { CNC_ObjectCpp_DrawIt_Window_73() }
pub unsafe fn object_td_set_modify_damage(value: i32) { CNC_ObjectCpp_Set_ModifyDamage_74(value) }
pub unsafe fn object_td_modify_damage_calls() -> i32 { CNC_ObjectCpp_ModifyDamage_Calls_75() }
pub unsafe fn object_td_modify_damage_last_damage() -> i32 { CNC_ObjectCpp_ModifyDamage_LastDamage_76() }
pub unsafe fn object_td_modify_damage_last_distance() -> i32 { CNC_ObjectCpp_ModifyDamage_LastDistance_77() }
pub unsafe fn object_td_modify_damage_last_warhead() -> i32 { CNC_ObjectCpp_ModifyDamage_LastWarhead_78() }
pub unsafe fn object_td_modify_damage_last_armor() -> i32 { CNC_ObjectCpp_ModifyDamage_LastArmor_79() }
pub unsafe fn object_td_set_target_legal(value: i32) { CNC_ObjectCpp_Set_TargetLegal_80(value) }
pub unsafe fn object_td_target_legal_calls() -> i32 { CNC_ObjectCpp_TargetLegal_Calls_81() }
pub unsafe fn object_td_retrieve_calls() -> i32 { CNC_ObjectCpp_Retrieve_Calls_82() }
pub unsafe fn object_td_retrieve_last_hash() -> i32 { CNC_ObjectCpp_Retrieve_LastHash_83() }
pub unsafe fn object_td_hires_calls() -> i32 { CNC_ObjectCpp_Hires_Calls_84() }
pub unsafe fn object_td_hires_last_hash() -> i32 { CNC_ObjectCpp_Hires_LastHash_85() }
pub unsafe fn object_td_mono_text_calls() -> i32 { CNC_ObjectCpp_Mono_TextCalls_86() }
pub unsafe fn object_td_mono_last_text_x() -> i32 { CNC_ObjectCpp_Mono_LastTextX_87() }
pub unsafe fn object_td_mono_last_text_y() -> i32 { CNC_ObjectCpp_Mono_LastTextY_88() }
pub unsafe fn object_td_mono_last_text() -> *const c_char { CNC_ObjectCpp_Mono_LastText_89() }
pub unsafe fn object_td_mono_cursor_x() -> i32 { CNC_ObjectCpp_Mono_CursorX_90() }
pub unsafe fn object_td_mono_cursor_y() -> i32 { CNC_ObjectCpp_Mono_CursorY_91() }
pub unsafe fn object_td_mono_printf_buf() -> *const c_char { CNC_ObjectCpp_Mono_PrintfBuf_92() }
pub unsafe fn object_td_mono_reset() { CNC_ObjectCpp_Mono_Reset_93() }
pub unsafe fn object_td_unselect_all_calls() -> i32 { CNC_ObjectCpp_UnselectAll_Calls_94() }

#[derive(Clone, Copy, Default)]
pub struct RadioClass;

pub unsafe fn __cpp2rust_init_globals() {
    *AdjacentCell_10_get();
    *AdjacentCoord_11_get();
    *SelectShapes_16_get();
    *PipShapes_17_get();
    *Map_18_get();
    *Logic_19_get();
    *CurrentObject_20_get();
    *Houses_21_get();
    *Teams_22_get();
    *Units_23_get();
    *Infantry_24_get();
    *Aircraft_25_get();
    *Buildings_26_get();
    *Bullets_27_get();
    *Anims_28_get();
    *Special_29_get();
    *LogicPage_30_get();
    *PlayerPtr_31_get();
    *GameActive_32_get();
    *ScenarioInit_33_get();
    *GameToPlay_34_get();
    *Debug_Map_35_get();
    *Debug_Unshroud_36_get();
    *DrawItCalls_43_get();
    *DrawItX_44_get();
    *DrawItY_45_get();
    *DrawItWindow_46_get();
    *ModifyDamageReturn_47_get();
    *ModifyDamageCalls_48_get();
    *ModifyDamageLastDamage_49_get();
    *ModifyDamageLastDistance_50_get();
    *ModifyDamageLastWarhead_51_get();
    *ModifyDamageLastArmor_52_get();
    *TargetLegalReturn_53_get();
    *TargetLegalCalls_54_get();
    *RetrieveCalls_55_get();
    *RetrieveLastHash_56_get();
    *HiresCalls_57_get();
    *HiresLastHash_58_get();
    *UnselectAllCalls_60_get();
    *MonoTextCalls_61_get();
    *MonoLastTextX_62_get();
    *MonoLastTextY_63_get();
    *MonoLastText_64_get();
    *MonoCursorX_65_get();
    *MonoCursorY_66_get();
    *MonoPrintfBuf_67_get();
}
