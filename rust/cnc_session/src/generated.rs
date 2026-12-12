use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_SKIRMISH: GameEnum = 5;
pub const GameEnum_GAME_TEN: GameEnum = 6;
pub const GameEnum_GAME_MPATH: GameEnum = 7;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 8;
pub type CommProtocolEnum = u32;
pub const CommProtocolEnum_COMM_PROTOCOL_SINGLE_E_COMP: CommProtocolEnum = 0;
pub const CommProtocolEnum_COMM_PROTOCOL_MULTI_E_COMP: CommProtocolEnum = 1;
pub const CommProtocolEnum_DEFAULT_COMM_PROTOCOL: CommProtocolEnum = 1;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type PlayerColorType = c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
pub type DialMethodType = u32;
pub const DialMethodType_DIAL_TOUCH_TONE: DialMethodType = 0;
pub const DialMethodType_DIAL_PULSE: DialMethodType = 1;
pub const DialMethodType_DIAL_METHODS: DialMethodType = 2;
pub type CallWaitStringType = u32;
pub const CallWaitStringType_CALL_WAIT_TONE_1: CallWaitStringType = 0;
pub const CallWaitStringType_CALL_WAIT_TONE_2: CallWaitStringType = 1;
pub const CallWaitStringType_CALL_WAIT_PULSE: CallWaitStringType = 2;
pub const CallWaitStringType_CALL_WAIT_CUSTOM: CallWaitStringType = 3;
pub const CallWaitStringType_CALL_WAIT_STRINGS_NUM: CallWaitStringType = 4;
pub type ModemGameType = u32;
pub const ModemGameType_MODEM_NULL_HOST: ModemGameType = 0;
pub const ModemGameType_MODEM_NULL_JOIN: ModemGameType = 1;
pub const ModemGameType_MODEM_DIALER: ModemGameType = 2;
pub const ModemGameType_MODEM_ANSWERER: ModemGameType = 3;
pub type anon_0 = i32;
pub const anon_0_RTTI_NONE_STUB: anon_0 = -1;
pub const anon_0_RTTI_AIRCRAFT_STUB: anon_0 = 1;
pub const anon_0_RTTI_ANIM_STUB: anon_0 = 2;
pub const anon_0_RTTI_BUILDING_STUB: anon_0 = 3;
pub const anon_0_RTTI_BULLET_STUB: anon_0 = 4;
pub const anon_0_RTTI_INFANTRY_STUB: anon_0 = 5;
pub const anon_0_RTTI_UNIT_STUB: anon_0 = 6;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_8POINT_T: TextPrintType = 2;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_EFNT: TextPrintType = 9;
pub const TextPrintType_TPF_MEDIUM_COLOR: TextPrintType = 4096;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub unsafe fn operator_bitor_1(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return ((((a as u16) as i32) | ((b as u16) as i32)) as TextPrintType);
}
pub unsafe fn _strlwr_2(mut s: *mut c_char) -> *mut c_char {
    {
        let mut p: *mut c_char = s;
        'loop_: while ((*p) != 0) {
            'for_body: {
                (*p) = ((unsafe { cnc_tolower((((*p) as u8) as i32)) }) as c_char);
            }
            p.postfix_inc();
        }
    }
    return s;
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WIN32_FIND_DATA {
    pub dwFileAttributes: u32,
    pub dwReserved: u32,
    pub cFileName: [c_char; 260],
    pub cAlternateFileName: [c_char; 260],
}
impl Default for WIN32_FIND_DATA {
    fn default() -> Self {
        unsafe {
            WIN32_FIND_DATA {
                dwFileAttributes: 0_u32,
                dwReserved: 0_u32,
                cFileName: [(0 as c_char); 260],
                cAlternateFileName: [(0 as c_char); 260],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_MultiMission_ptr_ {
    Items: [*mut MultiMission; 64],
    ActiveCount: i32,
}
impl Default for DynamicVectorClass_MultiMission_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_MultiMission_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_NodeNameType_ptr_ {
    Items: [*mut NodeNameType; 64],
    ActiveCount: i32,
}
impl Default for DynamicVectorClass_NodeNameType_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_NodeNameType_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_PhoneEntryClass_ptr_ {
    Items: [*mut PhoneEntryClass; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_PhoneEntryClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl Default for DynamicVectorClass_PhoneEntryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_PhoneEntryClass_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_char_ptr_ {
    Items: [*mut c_char; 64],
    ActiveCount: i32,
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            DynamicVectorClass_char_ptr_ {
                Items: [std::ptr::null_mut(); 64],
                ActiveCount: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXAddressClass {
    pub Dummy: i32,
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MessageListClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MPlayerScoreType {
    pub Name: [c_char; 12],
    pub Wins: i32,
    pub Kills: [i32; 4],
    pub Color: PlayerColorType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SerialSettingsType {
    pub Port: i32,
    pub IRQ: i32,
    pub Baud: i32,
    pub DialMethod: DialMethodType,
    pub InitStringIndex: i32,
    pub CallWaitStringIndex: i32,
    pub CallWaitString: [c_char; 16],
    pub Compression: bool,
    pub ErrorCorrection: bool,
    pub HardwareFlowControl: bool,
    pub ModemName: [c_char; 63],
}
impl Default for SerialSettingsType {
    fn default() -> Self {
        unsafe {
            SerialSettingsType {
                Port: 0_i32,
                IRQ: 0_i32,
                Baud: 0_i32,
                DialMethod: 0_u32,
                InitStringIndex: 0_i32,
                CallWaitStringIndex: 0_i32,
                CallWaitString: [(0 as c_char); 16],
                Compression: false,
                ErrorCorrection: false,
                HardwareFlowControl: false,
                ModemName: [(0 as c_char); 63],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NodeNameType {
    pub Name: [c_char; 12],
    pub Address: i32,
    pub House: i32,
    pub Color: i32,
    pub ID: i32,
    pub ProcessTime: i32,
    pub LastTime: u32,
    pub IsOpen: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GlobalPacketType {
    pub Command: i32,
    pub Name: [c_char; 12],
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsType {
    pub ScenarioIndex: i32,
    pub Bases: i32,
    pub Credits: i32,
    pub Tiberium: i32,
    pub Goodies: i32,
    pub Ghosts: i32,
    pub UnitCount: i32,
    pub AIPlayers: i32,
    pub ScenarioDescription: [c_char; 44],
}
impl Default for GameOptionsType {
    fn default() -> Self {
        unsafe {
            GameOptionsType {
                ScenarioIndex: 0_i32,
                Bases: 0_i32,
                Credits: 0_i32,
                Tiberium: 0_i32,
                Goodies: 0_i32,
                Ghosts: 0_i32,
                UnitCount: 0_i32,
                AIPlayers: 0_i32,
                ScenarioDescription: [(0 as c_char); 44],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PhoneEntryClass {
    pub Name: [c_char; 64],
    pub Number: [c_char; 64],
    pub Settings: SerialSettingsType,
}
impl Default for PhoneEntryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PhoneEntryClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Idx: i32,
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
pub struct AircraftClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl AircraftClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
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
pub struct AnimClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl AnimClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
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
pub struct BuildingClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl BuildingClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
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
    pub Coord: i32,
    pub TargetVal: i32,
}
impl BulletClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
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
pub struct InfantryClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl InfantryClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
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
pub struct UnitClass {
    pub Coord: i32,
    pub TargetVal: i32,
}
impl UnitClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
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
pub struct TrapTrackerClass_AircraftClass_ptr_ {
    pub Items: [*mut AircraftClass; 8],
    pub Count_: i32,
}
impl Default for TrapTrackerClass_AircraftClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_AircraftClass_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TrapTrackerClass_AnimClass_ptr_ {
    pub Items: [*mut AnimClass; 8],
    pub Count_: i32,
}
impl Default for TrapTrackerClass_AnimClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_AnimClass_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TrapTrackerClass_BuildingClass_ptr_ {
    pub Items: [*mut BuildingClass; 8],
    pub Count_: i32,
}
impl Default for TrapTrackerClass_BuildingClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_BuildingClass_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TrapTrackerClass_BulletClass_ptr_ {
    pub Items: [*mut BulletClass; 8],
    pub Count_: i32,
}
impl Default for TrapTrackerClass_BulletClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_BulletClass_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TrapTrackerClass_InfantryClass_ptr_ {
    pub Items: [*mut InfantryClass; 8],
    pub Count_: i32,
}
impl Default for TrapTrackerClass_InfantryClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_InfantryClass_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TrapTrackerClass_UnitClass_ptr_ {
    pub Items: [*mut UnitClass; 8],
    pub Count_: i32,
}
impl Default for TrapTrackerClass_UnitClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TrapTrackerClass_UnitClass_ptr_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_10 {
    pub Aircraft: *mut AircraftClass,
    pub Anim: *mut AnimClass,
    pub Building: *mut BuildingClass,
    pub Bullet: *mut BulletClass,
    pub Infantry: *mut InfantryClass,
    pub Unit: *mut UnitClass,
    pub All: *mut c_void,
}
impl Default for anon_10 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TrapObjectType {
    pub Ptr: anon_10,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub Shadow: i32,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicPageClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Pipe {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Straw {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: [c_char; 64],
}
impl CCFileClass {
pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (unsafe { CCFileClass::Set_Name(this, name) });
    }
pub unsafe fn Set_Name(this: *mut Self, mut name: *const c_char) {
        (unsafe {
            let _dst: *mut c_char = (*this).Name.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_40(_dst, name, _size)
        });
        (unsafe {
            let _dst: *mut c_char =
                (*record_22_get_mut())
                    .LastCCFileName
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_40(_dst, ((*this).Name.as_mut_ptr()).cast_const(), _size)
        });
    }
pub unsafe fn Is_Available(this: *const Self) -> bool {
        (*record_22_get_mut())
            .CCFileIsAvailableCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*FileCount_35_get_mut())) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*FileTable_34_get_mut())
                            [(i) as usize]
                            .Name
                            .as_mut_ptr())
                        .cast_const(),
                        (*this).Name.as_ptr(),
                    )) == (0))
                    {
                        return (((*FileTable_34_get_mut())
                            [(i) as usize]
                            .Available)
                            != (0));
                    }
                }
                i.postfix_inc();
            }
        }
        return (false);
    }
pub unsafe fn Read(this: *mut Self, mut data: *mut c_void, mut size: i32) -> i32 {
        (*record_22_get_mut())
            .FileReadCalls
            .postfix_inc();
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = size;
            let mut avail: i32 = (((*record_22_get_mut())
                .FileReadLen)
                - ((*record_22_get_mut()).FileReadPos));
            if ((n) > (avail)) {
                n = avail;
            }
            if ((n) > (0)) {
                {
                    let mut __tmp_6 = {
                        ((*record_22_get_mut())
                            .FileReadData
                            .as_mut_ptr()
                            .offset(
                                ((*record_22_get_mut())
                                    .FileReadPos) as isize,
                            ) as *const c_void)
                    };
                    let mut __tmp_7 = { (n as usize) };
                    if __tmp_7 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_6, data, __tmp_7)
                    }
                    data
                };
                (*record_22_get_mut()).FileReadPos += n;
                if ((n) < (size)) {
                    {
                        let mut __tmp_8 = {
                            ((data as *mut c_char).offset((n) as isize)
                                as *mut c_void)
                        };
                        let mut byte_0 = __tmp_8 as *mut u8;
                        for offset in 0..(((size) - (n)) as usize) {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_8
                    };
                }
            } else {
                {
                    let mut byte_0 = data as *mut u8;
                    for offset in 0..(size as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    data
                };
            }
        }
        return (size);
    }
pub unsafe fn Write(this: *mut Self, mut data: *const c_void, mut size: i32) -> i32 {
        (*record_22_get_mut())
            .FileWriteCalls
            .postfix_inc();
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = size;
            if ((((*record_22_get_mut()).FileWriteLen) + (n))
                > (::std::mem::size_of::<[u8; 2048]>() as i32))
            {
                n = ((::std::mem::size_of::<[u8; 2048]>() as i32)
                    - ((*record_22_get_mut()).FileWriteLen));
            }
            if ((n) > (0)) {
                {
                    let mut __tmp_9 = {
                        ((*record_22_get_mut())
                            .FileWriteData
                            .as_mut_ptr()
                            .offset(
                                ((*record_22_get_mut())
                                    .FileWriteLen) as isize,
                            ) as *mut c_void)
                    };
                    let mut __tmp_10 = { (n as usize) };
                    if __tmp_10 != 0 {
                        ::std::ptr::copy_nonoverlapping(data, __tmp_9, __tmp_10)
                    }
                    __tmp_9
                };
                (*record_22_get_mut()).FileWriteLen += n;
            }
        }
        return (size);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct INIClass {
    pub FileName: [c_char; 64],
}
impl Default for INIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: INIClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub IsHuman: bool,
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
pub struct MultiMission {
    ScenarioDescription: [c_char; 44],
    Filename: [c_char; 12],
    Digest: [c_char; 32],
    IsOfficial: bool,
    IsExpansion: bool,
}
impl MultiMission {
pub unsafe fn Description(this: *const Self) -> *const c_char {
        return ((*this).ScenarioDescription).as_ptr();
    }
pub unsafe fn Get_Filename(this: *const Self) -> *const c_char {
        return ((*this).Filename).as_ptr();
    }
pub unsafe fn Get_Digest(this: *const Self) -> *const c_char {
        return ((*this).Digest).as_ptr();
    }
pub unsafe fn Get_Official(this: *mut Self) -> bool {
        return ((*this).IsOfficial);
    }
pub unsafe fn Get_Expansion(this: *mut Self) -> bool {
        return ((*this).IsExpansion);
    }
pub unsafe fn construct(
        this: *mut Self,
        mut filename: *const c_char,
        mut description: *const c_char,
        mut digest: *const c_char,
        mut official: bool,
        mut expansion: bool,
    ) {
        (&raw mut (*this).ScenarioDescription).write([(0 as c_char); 44]);
        (&raw mut (*this).Filename).write([(0 as c_char); 12]);
        (&raw mut (*this).Digest).write([(0 as c_char); 32]);
        (&raw mut (*this).IsOfficial).write(false);
        (&raw mut (*this).IsExpansion).write(false);
        (unsafe { MultiMission::Set_Filename(this, filename) });
        (unsafe { MultiMission::Set_Description(this, description) });
        (unsafe { MultiMission::Set_Digest(this, digest) });
        (unsafe { MultiMission::Set_Official(this, official) });
        (unsafe { MultiMission::Set_Expansion(this, expansion) });
    }
pub unsafe fn Draw_It(
        this: *const Self,
        mut _a0: i32,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut selected: bool,
        mut flags: TextPrintType,
    ) {
        let mut scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        if (((flags as i32) & (15)) == (TextPrintType_TPF_6PT_GRAD as i32))
            || (((flags as i32) & (15)) == (TextPrintType_TPF_EFNT as i32))
        {
            if selected {
                flags = (unsafe {
                    let _a: TextPrintType = flags;
                    operator_bitor_1(_a, TextPrintType_TPF_BRIGHT_COLOR)
                });
                (unsafe {
                    let _x1: i32 = x;
                    let _y1: i32 = y;
                    let _x2: i32 = (((x) + (width)) - (1));
                    let _y2: i32 = (((y) + (height)) - (1));
                    GraphicPageClass::Fill_Rect(
                        &raw mut (*(*LogicPage_12_get_mut())),
                        _x1,
                        _y1,
                        _x2,
                        _y2,
                        (*scheme).Shadow,
                    )
                });
            } else {
                if !(((flags as i32) & (TextPrintType_TPF_USE_GRAD_PAL as i32)) != 0) {
                    flags = (unsafe {
                        let _a: TextPrintType = flags;
                        operator_bitor_1(_a, TextPrintType_TPF_MEDIUM_COLOR)
                    });
                }
            }
            (unsafe {
                Conquer_Clip_Text_Print_42(
                    (*this).ScenarioDescription.as_ptr(),
                    (x as u32),
                    (y as u32),
                    scheme,
                    0_u32,
                    flags,
                    width,
                    ((*_tabs_69_get_mut()).as_mut_ptr())
                        .cast_const(),
                )
            });
        } else {
            (unsafe {
                Conquer_Clip_Text_Print_42(
                    (*this).ScenarioDescription.as_ptr(),
                    (x as u32),
                    (y as u32),
                    (if selected {
                        (&mut (*ColorRemaps_11_get_mut())
                            [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
                            as *mut RemapControlType)
                    } else {
                        (&mut (*ColorRemaps_11_get_mut())
                            [(PlayerColorType_PCOLOR_GREY) as usize]
                            as *mut RemapControlType)
                    }),
                    0_u32,
                    flags,
                    width,
                    ((*_tabs_69_get_mut()).as_mut_ptr())
                        .cast_const(),
                )
            });
        }
    }
pub unsafe fn Set_Description(this: *mut Self, mut description: *const c_char) {
        if !((description).is_null()) {
            (unsafe {
                let ___dest: *mut c_char = (*this).ScenarioDescription.as_mut_ptr();
                let ___n: usize = ((((::std::mem::size_of::<[c_char; 44]>() as usize)
                    .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
                    as i32) as usize);
                cnc_strncpy(___dest, description, ___n)
            });
            (*this).ScenarioDescription[((((::std::mem::size_of::<[c_char; 44]>() as usize)
                .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
                as i32)
                - (1)) as usize] = ('\0' as c_char);
        }
    }
pub unsafe fn Set_Filename(this: *mut Self, mut filename: *const c_char) {
        if !((filename).is_null()) {
            (unsafe {
                let ___dest: *mut c_char = (*this).Filename.as_mut_ptr();
                let ___n: usize = ((((::std::mem::size_of::<[c_char; 12]>() as usize)
                    .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
                    as i32) as usize);
                cnc_strncpy(___dest, filename, ___n)
            });
            (*this).Filename[((((::std::mem::size_of::<[c_char; 12]>() as usize)
                .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
                as i32)
                - (1)) as usize] = ('\0' as c_char);
        }
    }
pub unsafe fn Set_Digest(this: *mut Self, mut digest: *const c_char) {
        if !((digest).is_null()) {
            (unsafe {
                let ___dest: *mut c_char = (*this).Digest.as_mut_ptr();
                let ___n: usize = ((((::std::mem::size_of::<[c_char; 32]>() as usize)
                    .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
                    as i32) as usize);
                cnc_strncpy(___dest, digest, ___n)
            });
            (*this).Digest[((((::std::mem::size_of::<[c_char; 32]>() as usize)
                .wrapping_div((::std::mem::size_of::<c_char>() as usize)))
                as i32)
                - (1)) as usize] = ('\0' as c_char);
        } else {
            (unsafe { cnc_strcpy((*this).Digest.as_mut_ptr(), c"NODIGEST".as_ptr()) });
        }
    }
pub unsafe fn Set_Official(this: *mut Self, mut official: bool) {
        (*this).IsOfficial = official;
    }
pub unsafe fn Set_Expansion(this: *mut Self, mut expansion: bool) {
        (*this).IsExpansion = expansion;
    }
}
impl Default for MultiMission {
    fn default() -> Self {
        unsafe {
            MultiMission {
                ScenarioDescription: [(0 as c_char); 44],
                Filename: [(0 as c_char); 12],
                Digest: [(0 as c_char); 32],
                IsOfficial: false,
                IsExpansion: false,
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct SessionClass {
    pub Type: GameEnum,
    pub CommProtocol: CommProtocolEnum,
    pub Options: GameOptionsType,
    pub UniqueID: u32,
    pub Handle: [c_char; 12],
    pub PrefColor: PlayerColorType,
    pub ColorIdx: PlayerColorType,
    pub House: HousesType,
    pub ObiWan: i32,
    pub Solo: i32,
    pub MaxPlayers: i32,
    pub NumPlayers: i32,
    pub MaxAhead: u32,
    pub FrameSendRate: u32,
    pub DesiredFrameRate: i32,
    pub ProcessTimer: i32,
    pub ProcessTicks: i32,
    pub ProcessFrames: i32,
    pub LoadGame: i32,
    pub EmergencySave: i32,
    pub Scenarios: DynamicVectorClass_MultiMission_ptr_,
    pub ScenarioFileName: [c_char; 13],
    pub ScenarioDigest: [c_char; 32],
    pub ScenarioFileLength: u32,
    pub ScenarioIsOfficial: bool,
    pub ScenarioRequests: [c_char; 20],
    pub RequestCount: i32,
    pub HostAddress: IPXAddressClass,
    pub Messages: MessageListClass,
    pub MessageAddress: IPXAddressClass,
    pub LastMessage: [c_char; 128],
    pub WWChat: u32,
    pub Score: [MPlayerScoreType; 8],
    pub GamesPlayed: i32,
    pub NumScores: i32,
    pub Winner: i32,
    pub CurGame: i32,
    pub RecordFile: CCFileClass,
    pub Record: u32,
    pub Play: u32,
    pub Attract: u32,
    pub IsBridge: i32,
    pub BridgeNet: IPXAddressClass,
    pub NetStealth: bool,
    pub NetProtect: bool,
    pub NetOpen: bool,
    pub GameName: [c_char; 12],
    pub GPacket: GlobalPacketType,
    pub GPacketlen: i32,
    pub GAddress: IPXAddressClass,
    pub GProductID: u16,
    pub MetaPacket: [c_char; 528],
    pub MetaSize: i32,
    pub Games: DynamicVectorClass_NodeNameType_ptr_,
    pub Players: DynamicVectorClass_NodeNameType_ptr_,
    pub Chat: DynamicVectorClass_NodeNameType_ptr_,
    pub ModemService: u32,
    pub CurPhoneIdx: i32,
    pub SerialDefaults: SerialSettingsType,
    pub ModemType: ModemGameType,
    pub PhoneBook: DynamicVectorClass_PhoneEntryClass_ptr_,
    pub InitStrings: DynamicVectorClass_char_ptr_,
    pub TrapFrame: i32,
    pub TrapObjType: i32,
    pub TrapObject: TrapObjectType,
    pub TrapCoord: i32,
    pub TrapTarget: i32,
    pub TrapCell: *mut CellClass,
    pub TrapCheckHeap: i32,
    pub TrapPrintCRC: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionStubRecord {
    pub PipePutCalls: i32,
    pub PipeLen: i32,
    pub PipeData: [u8; 2048],
    pub StrawGetCalls: i32,
    pub StrawPos: i32,
    pub StrawLen: i32,
    pub StrawData: [u8; 2048],
    pub FileWriteCalls: i32,
    pub FileWriteLen: i32,
    pub FileWriteData: [u8; 2048],
    pub FileReadCalls: i32,
    pub FileReadPos: i32,
    pub FileReadLen: i32,
    pub FileReadData: [u8; 2048],
    pub CCFileCtorCalls: i32,
    pub CCFileIsAvailableCalls: i32,
    pub LastCCFileName: [c_char; 64],
    pub IniLoadCalls: i32,
    pub LastIniFile: [c_char; 64],
    pub FindFirstCalls: i32,
    pub FindNextCalls: i32,
    pub LastFindPattern: [c_char; 32],
    pub CounterstrikeInstalled: i32,
    pub AftermathInstalled: i32,
    pub CSInstalledCalls: i32,
    pub AMInstalledCalls: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub FillRectCalls: i32,
    pub LastFillX1: i32,
    pub LastFillY1: i32,
    pub LastFillX2: i32,
    pub LastFillY2: i32,
    pub LastFillColor: i32,
    pub ClipTextCalls: i32,
    pub LastClipX: i32,
    pub LastClipY: i32,
    pub LastClipBack: i32,
    pub LastClipFlags: i32,
    pub LastClipWidth: i32,
    pub LastClipSchemeShadow: i32,
    pub LastClipText: [c_char; 128],
    pub GetColorSchemeCalls: i32,
    pub MultiMissionCtorCalls: i32,
}
impl Default for SessionStubRecord {
    fn default() -> Self {
        unsafe {
            SessionStubRecord {
                PipePutCalls: 0_i32,
                PipeLen: 0_i32,
                PipeData: [0_u8; 2048],
                StrawGetCalls: 0_i32,
                StrawPos: 0_i32,
                StrawLen: 0_i32,
                StrawData: [0_u8; 2048],
                FileWriteCalls: 0_i32,
                FileWriteLen: 0_i32,
                FileWriteData: [0_u8; 2048],
                FileReadCalls: 0_i32,
                FileReadPos: 0_i32,
                FileReadLen: 0_i32,
                FileReadData: [0_u8; 2048],
                CCFileCtorCalls: 0_i32,
                CCFileIsAvailableCalls: 0_i32,
                LastCCFileName: [(0 as c_char); 64],
                IniLoadCalls: 0_i32,
                LastIniFile: [(0 as c_char); 64],
                FindFirstCalls: 0_i32,
                FindNextCalls: 0_i32,
                LastFindPattern: [(0 as c_char); 32],
                CounterstrikeInstalled: 0_i32,
                AftermathInstalled: 0_i32,
                CSInstalledCalls: 0_i32,
                AMInstalledCalls: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                FillRectCalls: 0_i32,
                LastFillX1: 0_i32,
                LastFillY1: 0_i32,
                LastFillX2: 0_i32,
                LastFillY2: 0_i32,
                LastFillColor: 0_i32,
                ClipTextCalls: 0_i32,
                LastClipX: 0_i32,
                LastClipY: 0_i32,
                LastClipBack: 0_i32,
                LastClipFlags: 0_i32,
                LastClipWidth: 0_i32,
                LastClipSchemeShadow: 0_i32,
                LastClipText: [(0 as c_char); 128],
                GetColorSchemeCalls: 0_i32,
                MultiMissionCtorCalls: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_22_SyncCell<T>(T);
impl<T> std::ops::Deref for record_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_22_SyncCell<T> {}
unsafe impl<T> Send for record_22_SyncCell<T> {}

unsafe fn __static_init_record_22() -> record_22_SyncCell<SessionStubRecord> {
    record_22_SyncCell(unsafe {  <SessionStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_22: std::sync::OnceLock<record_22_SyncCell<SessionStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_22_get() -> &'static SessionStubRecord {
    &record_22.get_or_init(|| unsafe { __static_init_record_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_22_get_mut() -> &'static mut SessionStubRecord {
    let cell = record_22.get_or_init(|| unsafe { __static_init_record_22() });
    &mut (*(cell as *const record_22_SyncCell<SessionStubRecord> as *mut record_22_SyncCell<SessionStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_23_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_23_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_23_SyncCell<T> {}

unsafe fn __static_init_HouseTable_23() -> HouseTable_23_SyncCell<[HouseClass; 16]> {
    HouseTable_23_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static HouseTable_23: std::sync::OnceLock<HouseTable_23_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_23_get() -> &'static [HouseClass; 16] {
    &HouseTable_23.get_or_init(|| unsafe { __static_init_HouseTable_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_23_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = HouseTable_23.get_or_init(|| unsafe { __static_init_HouseTable_23() });
    &mut (*(cell as *const HouseTable_23_SyncCell<[HouseClass; 16]> as *mut HouseTable_23_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AircraftTable_24_SyncCell<T>(T);
impl<T> std::ops::Deref for AircraftTable_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AircraftTable_24_SyncCell<T> {}
unsafe impl<T> Send for AircraftTable_24_SyncCell<T> {}

unsafe fn __static_init_AircraftTable_24() -> AircraftTable_24_SyncCell<[AircraftClass; 8]> {
    AircraftTable_24_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: AircraftClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static AircraftTable_24: std::sync::OnceLock<AircraftTable_24_SyncCell<[AircraftClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AircraftTable_24_get() -> &'static [AircraftClass; 8] {
    &AircraftTable_24.get_or_init(|| unsafe { __static_init_AircraftTable_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AircraftTable_24_get_mut() -> &'static mut [AircraftClass; 8] {
    let cell = AircraftTable_24.get_or_init(|| unsafe { __static_init_AircraftTable_24() });
    &mut (*(cell as *const AircraftTable_24_SyncCell<[AircraftClass; 8]> as *mut AircraftTable_24_SyncCell<[AircraftClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AnimTable_25_SyncCell<T>(T);
impl<T> std::ops::Deref for AnimTable_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AnimTable_25_SyncCell<T> {}
unsafe impl<T> Send for AnimTable_25_SyncCell<T> {}

unsafe fn __static_init_AnimTable_25() -> AnimTable_25_SyncCell<[AnimClass; 8]> {
    AnimTable_25_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: AnimClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static AnimTable_25: std::sync::OnceLock<AnimTable_25_SyncCell<[AnimClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AnimTable_25_get() -> &'static [AnimClass; 8] {
    &AnimTable_25.get_or_init(|| unsafe { __static_init_AnimTable_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AnimTable_25_get_mut() -> &'static mut [AnimClass; 8] {
    let cell = AnimTable_25.get_or_init(|| unsafe { __static_init_AnimTable_25() });
    &mut (*(cell as *const AnimTable_25_SyncCell<[AnimClass; 8]> as *mut AnimTable_25_SyncCell<[AnimClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildingTable_26_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildingTable_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildingTable_26_SyncCell<T> {}
unsafe impl<T> Send for BuildingTable_26_SyncCell<T> {}

unsafe fn __static_init_BuildingTable_26() -> BuildingTable_26_SyncCell<[BuildingClass; 8]> {
    BuildingTable_26_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BuildingClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static BuildingTable_26: std::sync::OnceLock<BuildingTable_26_SyncCell<[BuildingClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildingTable_26_get() -> &'static [BuildingClass; 8] {
    &BuildingTable_26.get_or_init(|| unsafe { __static_init_BuildingTable_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildingTable_26_get_mut() -> &'static mut [BuildingClass; 8] {
    let cell = BuildingTable_26.get_or_init(|| unsafe { __static_init_BuildingTable_26() });
    &mut (*(cell as *const BuildingTable_26_SyncCell<[BuildingClass; 8]> as *mut BuildingTable_26_SyncCell<[BuildingClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BulletTable_27_SyncCell<T>(T);
impl<T> std::ops::Deref for BulletTable_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BulletTable_27_SyncCell<T> {}
unsafe impl<T> Send for BulletTable_27_SyncCell<T> {}

unsafe fn __static_init_BulletTable_27() -> BulletTable_27_SyncCell<[BulletClass; 8]> {
    BulletTable_27_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BulletClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static BulletTable_27: std::sync::OnceLock<BulletTable_27_SyncCell<[BulletClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BulletTable_27_get() -> &'static [BulletClass; 8] {
    &BulletTable_27.get_or_init(|| unsafe { __static_init_BulletTable_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BulletTable_27_get_mut() -> &'static mut [BulletClass; 8] {
    let cell = BulletTable_27.get_or_init(|| unsafe { __static_init_BulletTable_27() });
    &mut (*(cell as *const BulletTable_27_SyncCell<[BulletClass; 8]> as *mut BulletTable_27_SyncCell<[BulletClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryTable_28_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryTable_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryTable_28_SyncCell<T> {}
unsafe impl<T> Send for InfantryTable_28_SyncCell<T> {}

unsafe fn __static_init_InfantryTable_28() -> InfantryTable_28_SyncCell<[InfantryClass; 8]> {
    InfantryTable_28_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: InfantryClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static InfantryTable_28: std::sync::OnceLock<InfantryTable_28_SyncCell<[InfantryClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryTable_28_get() -> &'static [InfantryClass; 8] {
    &InfantryTable_28.get_or_init(|| unsafe { __static_init_InfantryTable_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryTable_28_get_mut() -> &'static mut [InfantryClass; 8] {
    let cell = InfantryTable_28.get_or_init(|| unsafe { __static_init_InfantryTable_28() });
    &mut (*(cell as *const InfantryTable_28_SyncCell<[InfantryClass; 8]> as *mut InfantryTable_28_SyncCell<[InfantryClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTable_29_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTable_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTable_29_SyncCell<T> {}
unsafe impl<T> Send for UnitTable_29_SyncCell<T> {}

unsafe fn __static_init_UnitTable_29() -> UnitTable_29_SyncCell<[UnitClass; 8]> {
    UnitTable_29_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: UnitClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static UnitTable_29: std::sync::OnceLock<UnitTable_29_SyncCell<[UnitClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTable_29_get() -> &'static [UnitClass; 8] {
    &UnitTable_29.get_or_init(|| unsafe { __static_init_UnitTable_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTable_29_get_mut() -> &'static mut [UnitClass; 8] {
    let cell = UnitTable_29.get_or_init(|| unsafe { __static_init_UnitTable_29() });
    &mut (*(cell as *const UnitTable_29_SyncCell<[UnitClass; 8]> as *mut UnitTable_29_SyncCell<[UnitClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemeInstance_30_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemeInstance_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemeInstance_30_SyncCell<T> {}
unsafe impl<T> Send for SchemeInstance_30_SyncCell<T> {}

unsafe fn __static_init_SchemeInstance_30() -> SchemeInstance_30_SyncCell<RemapControlType> {
    SchemeInstance_30_SyncCell(unsafe {
        {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SchemeInstance_30: std::sync::OnceLock<SchemeInstance_30_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_30_get() -> &'static RemapControlType {
    &SchemeInstance_30.get_or_init(|| unsafe { __static_init_SchemeInstance_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_30_get_mut() -> &'static mut RemapControlType {
    let cell = SchemeInstance_30.get_or_init(|| unsafe { __static_init_SchemeInstance_30() });
    &mut (*(cell as *const SchemeInstance_30_SyncCell<RemapControlType> as *mut SchemeInstance_30_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_31_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_31_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_31_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_31() -> LogicPageInstance_31_SyncCell<GraphicPageClass> {
    LogicPageInstance_31_SyncCell(unsafe {  <GraphicPageClass>::default()
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_31: std::sync::OnceLock<LogicPageInstance_31_SyncCell<GraphicPageClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_31_get() -> &'static GraphicPageClass {
    &LogicPageInstance_31.get_or_init(|| unsafe { __static_init_LogicPageInstance_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_31_get_mut() -> &'static mut GraphicPageClass {
    let cell = LogicPageInstance_31.get_or_init(|| unsafe { __static_init_LogicPageInstance_31() });
    &mut (*(cell as *const LogicPageInstance_31_SyncCell<GraphicPageClass> as *mut LogicPageInstance_31_SyncCell<GraphicPageClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_13_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_13_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_13_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_13() -> PlayerPtr_13_SyncCell<*mut HouseClass> {
    PlayerPtr_13_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_13: std::sync::OnceLock<PlayerPtr_13_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_13_get() -> &'static *mut HouseClass {
    &PlayerPtr_13.get_or_init(|| unsafe { __static_init_PlayerPtr_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_13_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_13.get_or_init(|| unsafe { __static_init_PlayerPtr_13() });
    &mut (*(cell as *const PlayerPtr_13_SyncCell<*mut HouseClass> as *mut PlayerPtr_13_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_21_SyncCell<T> {}
unsafe impl<T> Send for Session_21_SyncCell<T> {}

unsafe fn __static_init_Session_21() -> Session_21_SyncCell<SessionClass> {
    Session_21_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: SessionClass = std::mem::zeroed();

                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static Session_21: std::sync::OnceLock<Session_21_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_21_get() -> &'static SessionClass {
    &Session_21.get_or_init(|| unsafe { __static_init_Session_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_21_get_mut() -> &'static mut SessionClass {
    let cell = Session_21.get_or_init(|| unsafe { __static_init_Session_21() });
    &mut (*(cell as *const Session_21_SyncCell<SessionClass> as *mut Session_21_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Aircraft_4_SyncCell<T>(T);
impl<T> std::ops::Deref for Aircraft_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Aircraft_4_SyncCell<T> {}
unsafe impl<T> Send for Aircraft_4_SyncCell<T> {}

unsafe fn __static_init_Aircraft_4() -> Aircraft_4_SyncCell<TrapTrackerClass_AircraftClass_ptr_> {
    Aircraft_4_SyncCell(unsafe {
        {
            let mut __v: TrapTrackerClass_AircraftClass_ptr_ =
                std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Aircraft_4: std::sync::OnceLock<Aircraft_4_SyncCell<TrapTrackerClass_AircraftClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_4_get() -> &'static TrapTrackerClass_AircraftClass_ptr_ {
    &Aircraft_4.get_or_init(|| unsafe { __static_init_Aircraft_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Aircraft_4_get_mut() -> &'static mut TrapTrackerClass_AircraftClass_ptr_ {
    let cell = Aircraft_4.get_or_init(|| unsafe { __static_init_Aircraft_4() });
    &mut (*(cell as *const Aircraft_4_SyncCell<TrapTrackerClass_AircraftClass_ptr_> as *mut Aircraft_4_SyncCell<TrapTrackerClass_AircraftClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Anims_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Anims_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Anims_5_SyncCell<T> {}
unsafe impl<T> Send for Anims_5_SyncCell<T> {}

unsafe fn __static_init_Anims_5() -> Anims_5_SyncCell<TrapTrackerClass_AnimClass_ptr_> {
    Anims_5_SyncCell(unsafe {
        {
            let mut __v: TrapTrackerClass_AnimClass_ptr_ =
                std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Anims_5: std::sync::OnceLock<Anims_5_SyncCell<TrapTrackerClass_AnimClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Anims_5_get() -> &'static TrapTrackerClass_AnimClass_ptr_ {
    &Anims_5.get_or_init(|| unsafe { __static_init_Anims_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Anims_5_get_mut() -> &'static mut TrapTrackerClass_AnimClass_ptr_ {
    let cell = Anims_5.get_or_init(|| unsafe { __static_init_Anims_5() });
    &mut (*(cell as *const Anims_5_SyncCell<TrapTrackerClass_AnimClass_ptr_> as *mut Anims_5_SyncCell<TrapTrackerClass_AnimClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buildings_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Buildings_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buildings_6_SyncCell<T> {}
unsafe impl<T> Send for Buildings_6_SyncCell<T> {}

unsafe fn __static_init_Buildings_6() -> Buildings_6_SyncCell<TrapTrackerClass_BuildingClass_ptr_> {
    Buildings_6_SyncCell(unsafe {
        {
            let mut __v: TrapTrackerClass_BuildingClass_ptr_ =
                std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Buildings_6: std::sync::OnceLock<Buildings_6_SyncCell<TrapTrackerClass_BuildingClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buildings_6_get() -> &'static TrapTrackerClass_BuildingClass_ptr_ {
    &Buildings_6.get_or_init(|| unsafe { __static_init_Buildings_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buildings_6_get_mut() -> &'static mut TrapTrackerClass_BuildingClass_ptr_ {
    let cell = Buildings_6.get_or_init(|| unsafe { __static_init_Buildings_6() });
    &mut (*(cell as *const Buildings_6_SyncCell<TrapTrackerClass_BuildingClass_ptr_> as *mut Buildings_6_SyncCell<TrapTrackerClass_BuildingClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bullets_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Bullets_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bullets_7_SyncCell<T> {}
unsafe impl<T> Send for Bullets_7_SyncCell<T> {}

unsafe fn __static_init_Bullets_7() -> Bullets_7_SyncCell<TrapTrackerClass_BulletClass_ptr_> {
    Bullets_7_SyncCell(unsafe {
        {
            let mut __v: TrapTrackerClass_BulletClass_ptr_ =
                std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Bullets_7: std::sync::OnceLock<Bullets_7_SyncCell<TrapTrackerClass_BulletClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bullets_7_get() -> &'static TrapTrackerClass_BulletClass_ptr_ {
    &Bullets_7.get_or_init(|| unsafe { __static_init_Bullets_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bullets_7_get_mut() -> &'static mut TrapTrackerClass_BulletClass_ptr_ {
    let cell = Bullets_7.get_or_init(|| unsafe { __static_init_Bullets_7() });
    &mut (*(cell as *const Bullets_7_SyncCell<TrapTrackerClass_BulletClass_ptr_> as *mut Bullets_7_SyncCell<TrapTrackerClass_BulletClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Infantry_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Infantry_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Infantry_8_SyncCell<T> {}
unsafe impl<T> Send for Infantry_8_SyncCell<T> {}

unsafe fn __static_init_Infantry_8() -> Infantry_8_SyncCell<TrapTrackerClass_InfantryClass_ptr_> {
    Infantry_8_SyncCell(unsafe {
        {
            let mut __v: TrapTrackerClass_InfantryClass_ptr_ =
                std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Infantry_8: std::sync::OnceLock<Infantry_8_SyncCell<TrapTrackerClass_InfantryClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Infantry_8_get() -> &'static TrapTrackerClass_InfantryClass_ptr_ {
    &Infantry_8.get_or_init(|| unsafe { __static_init_Infantry_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Infantry_8_get_mut() -> &'static mut TrapTrackerClass_InfantryClass_ptr_ {
    let cell = Infantry_8.get_or_init(|| unsafe { __static_init_Infantry_8() });
    &mut (*(cell as *const Infantry_8_SyncCell<TrapTrackerClass_InfantryClass_ptr_> as *mut Infantry_8_SyncCell<TrapTrackerClass_InfantryClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Units_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Units_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Units_9_SyncCell<T> {}
unsafe impl<T> Send for Units_9_SyncCell<T> {}

unsafe fn __static_init_Units_9() -> Units_9_SyncCell<TrapTrackerClass_UnitClass_ptr_> {
    Units_9_SyncCell(unsafe {
        {
            let mut __v: TrapTrackerClass_UnitClass_ptr_ =
                std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Units_9: std::sync::OnceLock<Units_9_SyncCell<TrapTrackerClass_UnitClass_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Units_9_get() -> &'static TrapTrackerClass_UnitClass_ptr_ {
    &Units_9.get_or_init(|| unsafe { __static_init_Units_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Units_9_get_mut() -> &'static mut TrapTrackerClass_UnitClass_ptr_ {
    let cell = Units_9.get_or_init(|| unsafe { __static_init_Units_9() });
    &mut (*(cell as *const Units_9_SyncCell<TrapTrackerClass_UnitClass_ptr_> as *mut Units_9_SyncCell<TrapTrackerClass_UnitClass_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_11_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_11_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_11_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_11() -> ColorRemaps_11_SyncCell<[RemapControlType; 16]> {
    ColorRemaps_11_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_11: std::sync::OnceLock<ColorRemaps_11_SyncCell<[RemapControlType; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_11_get() -> &'static [RemapControlType; 16] {
    &ColorRemaps_11.get_or_init(|| unsafe { __static_init_ColorRemaps_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_11_get_mut() -> &'static mut [RemapControlType; 16] {
    let cell = ColorRemaps_11.get_or_init(|| unsafe { __static_init_ColorRemaps_11() });
    &mut (*(cell as *const ColorRemaps_11_SyncCell<[RemapControlType; 16]> as *mut ColorRemaps_11_SyncCell<[RemapControlType; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_12_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_12_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_12_SyncCell<T> {}

unsafe fn __static_init_LogicPage_12() -> LogicPage_12_SyncCell<*mut GraphicPageClass> {
    LogicPage_12_SyncCell(unsafe {
        (&raw mut (*LogicPageInstance_31_get_mut())
            as *mut GraphicPageClass)

    })
}

/// The static, initialised exactly once.
pub static LogicPage_12: std::sync::OnceLock<LogicPage_12_SyncCell<*mut GraphicPageClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_12_get() -> &'static *mut GraphicPageClass {
    &LogicPage_12.get_or_init(|| unsafe { __static_init_LogicPage_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_12_get_mut() -> &'static mut *mut GraphicPageClass {
    let cell = LogicPage_12.get_or_init(|| unsafe { __static_init_LogicPage_12() });
    &mut (*(cell as *const LogicPage_12_SyncCell<*mut GraphicPageClass> as *mut LogicPage_12_SyncCell<*mut GraphicPageClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IniEntry {
    pub File: [c_char; 64],
    pub Section: [c_char; 32],
    pub Key: [c_char; 64],
    pub Value: [c_char; 128],
}
impl Default for IniEntry {
    fn default() -> Self {
        unsafe {
            IniEntry {
                File: [(0 as c_char); 64],
                Section: [(0 as c_char); 32],
                Key: [(0 as c_char); 64],
                Value: [(0 as c_char); 128],
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IniTable_32_SyncCell<T>(T);
impl<T> std::ops::Deref for IniTable_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IniTable_32_SyncCell<T> {}
unsafe impl<T> Send for IniTable_32_SyncCell<T> {}

unsafe fn __static_init_IniTable_32() -> IniTable_32_SyncCell<[IniEntry; 64]> {
    IniTable_32_SyncCell(unsafe {  [<IniEntry>::default(); 64]
    })
}

/// The static, initialised exactly once.
pub static IniTable_32: std::sync::OnceLock<IniTable_32_SyncCell<[IniEntry; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IniTable_32_get() -> &'static [IniEntry; 64] {
    &IniTable_32.get_or_init(|| unsafe { __static_init_IniTable_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IniTable_32_get_mut() -> &'static mut [IniEntry; 64] {
    let cell = IniTable_32.get_or_init(|| unsafe { __static_init_IniTable_32() });
    &mut (*(cell as *const IniTable_32_SyncCell<[IniEntry; 64]> as *mut IniTable_32_SyncCell<[IniEntry; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IniCount_33_SyncCell<T>(T);
impl<T> std::ops::Deref for IniCount_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IniCount_33_SyncCell<T> {}
unsafe impl<T> Send for IniCount_33_SyncCell<T> {}

unsafe fn __static_init_IniCount_33() -> IniCount_33_SyncCell<i32> {
    IniCount_33_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static IniCount_33: std::sync::OnceLock<IniCount_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IniCount_33_get() -> &'static i32 {
    &IniCount_33.get_or_init(|| unsafe { __static_init_IniCount_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IniCount_33_get_mut() -> &'static mut i32 {
    let cell = IniCount_33.get_or_init(|| unsafe { __static_init_IniCount_33() });
    &mut (*(cell as *const IniCount_33_SyncCell<i32> as *mut IniCount_33_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FileEntry {
    pub Name: [c_char; 64],
    pub Available: i32,
}
impl Default for FileEntry {
    fn default() -> Self {
        unsafe {
            FileEntry {
                Name: [(0 as c_char); 64],
                Available: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileTable_34_SyncCell<T>(T);
impl<T> std::ops::Deref for FileTable_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileTable_34_SyncCell<T> {}
unsafe impl<T> Send for FileTable_34_SyncCell<T> {}

unsafe fn __static_init_FileTable_34() -> FileTable_34_SyncCell<[FileEntry; 16]> {
    FileTable_34_SyncCell(unsafe {  [<FileEntry>::default(); 16]
    })
}

/// The static, initialised exactly once.
pub static FileTable_34: std::sync::OnceLock<FileTable_34_SyncCell<[FileEntry; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileTable_34_get() -> &'static [FileEntry; 16] {
    &FileTable_34.get_or_init(|| unsafe { __static_init_FileTable_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileTable_34_get_mut() -> &'static mut [FileEntry; 16] {
    let cell = FileTable_34.get_or_init(|| unsafe { __static_init_FileTable_34() });
    &mut (*(cell as *const FileTable_34_SyncCell<[FileEntry; 16]> as *mut FileTable_34_SyncCell<[FileEntry; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FileCount_35_SyncCell<T>(T);
impl<T> std::ops::Deref for FileCount_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FileCount_35_SyncCell<T> {}
unsafe impl<T> Send for FileCount_35_SyncCell<T> {}

unsafe fn __static_init_FileCount_35() -> FileCount_35_SyncCell<i32> {
    FileCount_35_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FileCount_35: std::sync::OnceLock<FileCount_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FileCount_35_get() -> &'static i32 {
    &FileCount_35.get_or_init(|| unsafe { __static_init_FileCount_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FileCount_35_get_mut() -> &'static mut i32 {
    let cell = FileCount_35.get_or_init(|| unsafe { __static_init_FileCount_35() });
    &mut (*(cell as *const FileCount_35_SyncCell<i32> as *mut FileCount_35_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FindEntry {
    pub Pattern: [c_char; 32],
    pub FileName: [c_char; 260],
    pub AltName: [c_char; 260],
}
impl Default for FindEntry {
    fn default() -> Self {
        unsafe {
            FindEntry {
                Pattern: [(0 as c_char); 32],
                FileName: [(0 as c_char); 260],
                AltName: [(0 as c_char); 260],
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FindTable_36_SyncCell<T>(T);
impl<T> std::ops::Deref for FindTable_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FindTable_36_SyncCell<T> {}
unsafe impl<T> Send for FindTable_36_SyncCell<T> {}

unsafe fn __static_init_FindTable_36() -> FindTable_36_SyncCell<[FindEntry; 32]> {
    FindTable_36_SyncCell(unsafe {  [<FindEntry>::default(); 32]
    })
}

/// The static, initialised exactly once.
pub static FindTable_36: std::sync::OnceLock<FindTable_36_SyncCell<[FindEntry; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FindTable_36_get() -> &'static [FindEntry; 32] {
    &FindTable_36.get_or_init(|| unsafe { __static_init_FindTable_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FindTable_36_get_mut() -> &'static mut [FindEntry; 32] {
    let cell = FindTable_36.get_or_init(|| unsafe { __static_init_FindTable_36() });
    &mut (*(cell as *const FindTable_36_SyncCell<[FindEntry; 32]> as *mut FindTable_36_SyncCell<[FindEntry; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FindCount_37_SyncCell<T>(T);
impl<T> std::ops::Deref for FindCount_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FindCount_37_SyncCell<T> {}
unsafe impl<T> Send for FindCount_37_SyncCell<T> {}

unsafe fn __static_init_FindCount_37() -> FindCount_37_SyncCell<i32> {
    FindCount_37_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static FindCount_37: std::sync::OnceLock<FindCount_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FindCount_37_get() -> &'static i32 {
    &FindCount_37.get_or_init(|| unsafe { __static_init_FindCount_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FindCount_37_get_mut() -> &'static mut i32 {
    let cell = FindCount_37.get_or_init(|| unsafe { __static_init_FindCount_37() });
    &mut (*(cell as *const FindCount_37_SyncCell<i32> as *mut FindCount_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurFindPattern_38_SyncCell<T>(T);
impl<T> std::ops::Deref for CurFindPattern_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurFindPattern_38_SyncCell<T> {}
unsafe impl<T> Send for CurFindPattern_38_SyncCell<T> {}

unsafe fn __static_init_CurFindPattern_38() -> CurFindPattern_38_SyncCell<[c_char; 32]> {
    CurFindPattern_38_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static CurFindPattern_38: std::sync::OnceLock<CurFindPattern_38_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurFindPattern_38_get() -> &'static [c_char; 32] {
    &CurFindPattern_38.get_or_init(|| unsafe { __static_init_CurFindPattern_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurFindPattern_38_get_mut() -> &'static mut [c_char; 32] {
    let cell = CurFindPattern_38.get_or_init(|| unsafe { __static_init_CurFindPattern_38() });
    &mut (*(cell as *const CurFindPattern_38_SyncCell<[c_char; 32]> as *mut CurFindPattern_38_SyncCell<[c_char; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurFindIndex_39_SyncCell<T>(T);
impl<T> std::ops::Deref for CurFindIndex_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurFindIndex_39_SyncCell<T> {}
unsafe impl<T> Send for CurFindIndex_39_SyncCell<T> {}

unsafe fn __static_init_CurFindIndex_39() -> CurFindIndex_39_SyncCell<i32> {
    CurFindIndex_39_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static CurFindIndex_39: std::sync::OnceLock<CurFindIndex_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurFindIndex_39_get() -> &'static i32 {
    &CurFindIndex_39.get_or_init(|| unsafe { __static_init_CurFindIndex_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurFindIndex_39_get_mut() -> &'static mut i32 {
    let cell = CurFindIndex_39.get_or_init(|| unsafe { __static_init_CurFindIndex_39() });
    &mut (*(cell as *const CurFindIndex_39_SyncCell<i32> as *mut CurFindIndex_39_SyncCell<i32>)).0
}
pub unsafe fn copy_str_40(mut dst: *mut c_char, mut src: *const c_char, mut size: i32) {
    if !(!(src).is_null()) {
        src = c"".as_ptr();
    }
    (unsafe { cnc_strncpy(dst, src, (((size) - (1)) as usize)) });
    (*dst.offset(((size) - (1)) as isize)) = (0 as c_char);
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*record_22_get_mut())
            .GetColorSchemeCalls
            .postfix_inc();
        return (&raw mut (*SchemeInstance_30_get_mut())
            as *mut RemapControlType);
    }
}
impl GraphicPageClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_22_get_mut())
            .FillRectCalls
            .postfix_inc();
        (*record_22_get_mut()).LastFillX1 = x1;
        (*record_22_get_mut()).LastFillY1 = y1;
        (*record_22_get_mut()).LastFillX2 = x2;
        (*record_22_get_mut()).LastFillY2 = y2;
        (*record_22_get_mut()).LastFillColor = color;
    }
}
pub unsafe fn Conquer_Clip_Text_Print_42(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: TextPrintType,
    mut width: i32,
    mut tabs: *const i32,
) {
    (*record_22_get_mut())
        .ClipTextCalls
        .postfix_inc();
    (*record_22_get_mut()).LastClipX = (x as i32);
    (*record_22_get_mut()).LastClipY = (y as i32);
    (*record_22_get_mut()).LastClipBack = (back as i32);
    (*record_22_get_mut()).LastClipFlags = (flag as i32);
    (*record_22_get_mut()).LastClipWidth = width;
    (*record_22_get_mut()).LastClipSchemeShadow =
        if !(fore).is_null() {
            (*fore).Shadow
        } else {
            -1_i32
        };
    (unsafe {
        let _dst: *mut c_char = (*record_22_get_mut())
            .LastClipText
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
        copy_str_40(_dst, text, _size)
    });
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut data: *const c_void, mut size: i32) -> i32 {
        (*record_22_get_mut())
            .PipePutCalls
            .postfix_inc();
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = size;
            if ((((*record_22_get_mut()).PipeLen) + (n))
                > (::std::mem::size_of::<[u8; 2048]>() as i32))
            {
                n = ((::std::mem::size_of::<[u8; 2048]>() as i32)
                    - ((*record_22_get_mut()).PipeLen));
            }
            if ((n) > (0)) {
                {
                    let mut __tmp_1 = {
                        ((*record_22_get_mut())
                            .PipeData
                            .as_mut_ptr()
                            .offset(
                                ((*record_22_get_mut())
                                    .PipeLen) as isize,
                            ) as *mut c_void)
                    };
                    let mut __tmp_2 = { (n as usize) };
                    if __tmp_2 != 0 {
                        ::std::ptr::copy_nonoverlapping(data, __tmp_1, __tmp_2)
                    }
                    __tmp_1
                };
                (*record_22_get_mut()).PipeLen += n;
            }
        }
        return (size);
    }
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut data: *mut c_void, mut size: i32) -> i32 {
        (*record_22_get_mut())
            .StrawGetCalls
            .postfix_inc();
        if (!(data).is_null()) && ((size) > (0)) {
            let mut n: i32 = size;
            let mut avail: i32 = (((*record_22_get_mut())
                .StrawLen)
                - ((*record_22_get_mut()).StrawPos));
            if ((n) > (avail)) {
                n = avail;
            }
            if ((n) > (0)) {
                {
                    let mut __tmp_3 = {
                        ((*record_22_get_mut())
                            .StrawData
                            .as_mut_ptr()
                            .offset(
                                ((*record_22_get_mut())
                                    .StrawPos) as isize,
                            ) as *const c_void)
                    };
                    let mut __tmp_4 = { (n as usize) };
                    if __tmp_4 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_3, data, __tmp_4)
                    }
                    data
                };
                (*record_22_get_mut()).StrawPos += n;
                if ((n) < (size)) {
                    {
                        let mut __tmp_5 = {
                            ((data as *mut c_char).offset((n) as isize)
                                as *mut c_void)
                        };
                        let mut byte_0 = __tmp_5 as *mut u8;
                        for offset in 0..(((size) - (n)) as usize) {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        __tmp_5
                    };
                }
            } else {
                {
                    let mut byte_0 = data as *mut u8;
                    for offset in 0..(size as usize) {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    data
                };
            }
        }
        return (size);
    }
}

impl INIClass {
pub unsafe fn Load(this: *mut Self, file: *mut CCFileClass) -> bool {
        (*record_22_get_mut())
            .IniLoadCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char = (*this).FileName.as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_40(_dst, ((*file).Name.as_mut_ptr()).cast_const(), _size)
        });
        (unsafe {
            let _dst: *mut c_char =
                (*record_22_get_mut())
                    .LastIniFile
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_40(_dst, ((*file).Name.as_mut_ptr()).cast_const(), _size)
        });
        return (true);
    }
pub unsafe fn Entry_Count(this: *const Self, mut section: *const c_char) -> i32 {
        let mut count: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*IniCount_33_get_mut())) {
                'for_body: {
                    if ((cnc_strcmp(
                        ((*IniTable_32_get_mut())
                            [(i) as usize]
                            .File
                            .as_mut_ptr())
                        .cast_const(),
                        (*this).FileName.as_ptr(),
                    )) == (0))
                        && ((cnc_strcmp(
                            ((*IniTable_32_get_mut())
                                [(i) as usize]
                                .Section
                                .as_mut_ptr())
                            .cast_const(),
                            section,
                        )) == (0))
                    {
                        count.postfix_inc();
                    }
                }
                i.postfix_inc();
            }
        }
        return (count);
    }
pub unsafe fn Get_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut index: i32,
    ) -> *const c_char {
        let mut e: *const IniEntry =
            (unsafe { ini_find_43((*this).FileName.as_ptr(), section, std::ptr::null(), index) });
        return (if !(e).is_null() {
            (*e).Key.as_ptr()
        } else {
            c"".as_ptr()
        });
    }
pub unsafe fn Get_String(
        this: *const Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut def: *const c_char,
        mut buf: *mut c_char,
        mut size: i32,
    ) {
        let mut e: *const IniEntry =
            (unsafe { ini_find_43((*this).FileName.as_ptr(), section, key, 0) });
        let mut value: *const c_char = if !(e).is_null() {
            (*e).Value.as_ptr()
        } else {
            (if !(def).is_null() { def } else { c"".as_ptr() })
        };
        if (!(buf).is_null()) && ((size) > (0)) {
            (unsafe { cnc_strncpy(buf, value, (((size) - (1)) as usize)) });
            (*buf.offset(((size) - (1)) as isize)) = (0 as c_char);
        }
    }
pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut def: bool,
    ) -> bool {
        let mut e: *const IniEntry =
            (unsafe { ini_find_43((*this).FileName.as_ptr(), section, key, 0) });
        if !(!(e).is_null()) {
            return (def);
        }
        return ((((cnc_strcmp((*e).Value.as_ptr(), c"1".as_ptr())) == (0))
            || ((cnc_strcmp((*e).Value.as_ptr(), c"true".as_ptr())) == (0)))
            || ((cnc_strcmp((*e).Value.as_ptr(), c"TRUE".as_ptr())) == (0)));
    }
}
pub unsafe fn ini_find_43(
    mut file: *const c_char,
    mut section: *const c_char,
    mut key: *const c_char,
    mut ordinal: i32,
) -> *const IniEntry {
    let mut seen: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*IniCount_33_get_mut())) {
            'for_body: {
                if ((cnc_strcmp(
                    ((*IniTable_32_get_mut())[(i) as usize]
                        .File
                        .as_mut_ptr())
                    .cast_const(),
                    file,
                )) != (0))
                {
                    break 'for_body;
                }
                if ((cnc_strcmp(
                    ((*IniTable_32_get_mut())[(i) as usize]
                        .Section
                        .as_mut_ptr())
                    .cast_const(),
                    section,
                )) != (0))
                {
                    break 'for_body;
                }
                if !(key).is_null() {
                    if ((cnc_strcmp(
                        ((*IniTable_32_get_mut())
                            [(i) as usize]
                            .Key
                            .as_mut_ptr())
                        .cast_const(),
                        key,
                    )) == (0))
                    {
                        return (&mut (*IniTable_32_get_mut())
                            [(i) as usize] as *mut IniEntry)
                            .cast_const();
                    }
                } else {
                    if ((seen) == (ordinal)) {
                        return (&mut (*IniTable_32_get_mut())
                            [(i) as usize] as *mut IniEntry)
                            .cast_const();
                    }
                    seen.postfix_inc();
                }
            }
            i.postfix_inc();
        }
    }
    return std::ptr::null();
}

impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*record_22_get_mut())
            .HouseAsPointerCalls
            .postfix_inc();
        (*record_22_get_mut()).LastHouseArg = house;
        if ((house) < (0)) || ((house) >= (16)) {
            return std::ptr::null_mut();
        }
        return (&mut (*HouseTable_23_get_mut())
            [(house) as usize] as *mut HouseClass);
    }
}
pub unsafe fn Is_Counterstrike_Installed_44() -> bool {
    (*record_22_get_mut())
        .CSInstalledCalls
        .postfix_inc();
    return (((*record_22_get_mut()).CounterstrikeInstalled)
        != (0));
}
pub unsafe fn Is_Aftermath_Installed_45() -> bool {
    (*record_22_get_mut())
        .AMInstalledCalls
        .postfix_inc();
    return (((*record_22_get_mut()).AftermathInstalled)
        != (0));
}
pub unsafe fn fill_find_block_46(mut block: *mut WIN32_FIND_DATA, mut e: *const FindEntry) {
    {
        let mut __tmp_11 = { (block as *mut c_void) };
        let mut byte_0 = __tmp_11 as *mut u8;
        for offset in 0..::std::mem::size_of::<WIN32_FIND_DATA>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_11
    };
    (*block).dwFileAttributes = 0_u32;
    (unsafe {
        let _dst: *mut c_char = (*block).cFileName.as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 260]>() as i32);
        copy_str_40(_dst, (*e).FileName.as_ptr(), _size)
    });
    (unsafe {
        let _dst: *mut c_char = (*block).cAlternateFileName.as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 260]>() as i32);
        copy_str_40(_dst, (*e).AltName.as_ptr(), _size)
    });
}
pub unsafe fn FindFirstFile_47(
    mut pattern: *const c_char,
    mut block: *mut WIN32_FIND_DATA,
) -> *mut c_void {
    (*record_22_get_mut())
        .FindFirstCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char = (*record_22_get_mut())
            .LastFindPattern
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
        copy_str_40(_dst, pattern, _size)
    });
    (unsafe {
        let _dst: *mut c_char =
            (*CurFindPattern_38_get_mut()).as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
        copy_str_40(_dst, pattern, _size)
    });
    (*CurFindIndex_39_get_mut()) = -1_i32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*FindCount_37_get_mut())) {
            'for_body: {
                if ((cnc_strcmp(
                    ((*FindTable_36_get_mut())[(i) as usize]
                        .Pattern
                        .as_mut_ptr())
                    .cast_const(),
                    pattern,
                )) == (0))
                {
                    (*CurFindIndex_39_get_mut()) = i;
                    (unsafe {
                        fill_find_block_46(
                            block,
                            (&mut (*FindTable_36_get_mut())
                                [(i) as usize] as *mut FindEntry)
                                .cast_const(),
                        )
                    });
                    return ((1 as i32) as *mut c_void);
                }
            }
            i.postfix_inc();
        }
    }
    return ((-1_i32 as i32) as *mut c_void);
}
pub unsafe fn FindNextFile_48(
    mut handle: *mut c_void,
    mut block: *mut WIN32_FIND_DATA,
) -> i32 {
    (*record_22_get_mut())
        .FindNextCalls
        .postfix_inc();
    if ((*CurFindIndex_39_get_mut()) < (0)) {
        return (0);
    }
    let mut next: i32 = ((*CurFindIndex_39_get_mut()) + (1));
    if ((next) < (*FindCount_37_get_mut()))
        && ((cnc_strcmp(
            ((*FindTable_36_get_mut())[(next) as usize]
                .Pattern
                .as_mut_ptr())
            .cast_const(),
            ((*CurFindPattern_38_get_mut()).as_mut_ptr())
                .cast_const(),
        )) == (0))
    {
        (*CurFindIndex_39_get_mut()) = next;
        (unsafe {
            fill_find_block_46(
                block,
                (&mut (*FindTable_36_get_mut())
                    [(next) as usize] as *mut FindEntry)
                    .cast_const(),
            )
        });
        return (1);
    }
    return (0);
}
pub unsafe fn CNC_SESSION_Record_Get() -> *mut SessionStubRecord {
    return (&raw mut (*record_22_get_mut())
        as *mut SessionStubRecord);
}
pub unsafe fn CNC_SESSION_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_22_get_mut())
            as *mut SessionStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_22_get_mut())
            as *mut SessionStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*IniTable_32_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[IniEntry; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*IniTable_32_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*IniCount_33_get_mut()) = 0;
    {
        let mut byte_0 = ((*FileTable_34_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[FileEntry; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*FileTable_34_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*FileCount_35_get_mut()) = 0;
    {
        let mut byte_0 = ((*FindTable_36_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[FindEntry; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*FindTable_36_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*FindCount_37_get_mut()) = 0;
    (*CurFindIndex_39_get_mut()) = -1_i32;
    (*CurFindPattern_38_get_mut())[(0) as usize] =
        (0 as c_char);
    {
        let mut byte_0 = ((*HouseTable_23_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_23_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*HouseTable_23_get_mut())[(i) as usize]
                    .IsHuman = false;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((*AircraftTable_24_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[AircraftClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*AircraftTable_24_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*AnimTable_25_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[AnimClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*AnimTable_25_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*BuildingTable_26_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*BuildingTable_26_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*BulletTable_27_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BulletClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*BulletTable_27_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*InfantryTable_28_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[InfantryClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*InfantryTable_28_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*UnitTable_29_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[UnitClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*UnitTable_29_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*Aircraft_4_get_mut()).Items[(i) as usize] =
                    (&mut (*AircraftTable_24_get_mut())
                        [(i) as usize] as *mut AircraftClass);
                (*Anims_5_get_mut()).Items[(i) as usize] =
                    (&mut (*AnimTable_25_get_mut())
                        [(i) as usize] as *mut AnimClass);
                (*Buildings_6_get_mut()).Items[(i) as usize] =
                    (&mut (*BuildingTable_26_get_mut())
                        [(i) as usize] as *mut BuildingClass);
                (*Bullets_7_get_mut()).Items[(i) as usize] =
                    (&mut (*BulletTable_27_get_mut())
                        [(i) as usize] as *mut BulletClass);
                (*Infantry_8_get_mut()).Items[(i) as usize] =
                    (&mut (*InfantryTable_28_get_mut())
                        [(i) as usize] as *mut InfantryClass);
                (*Units_9_get_mut()).Items[(i) as usize] =
                    (&mut (*UnitTable_29_get_mut())
                        [(i) as usize] as *mut UnitClass);
            }
            i.postfix_inc();
        }
    }
    (*Aircraft_4_get_mut()).Count_ = 0;
    (*Anims_5_get_mut()).Count_ = 0;
    (*Buildings_6_get_mut()).Count_ = 0;
    (*Bullets_7_get_mut()).Count_ = 0;
    (*Infantry_8_get_mut()).Count_ = 0;
    (*Units_9_get_mut()).Count_ = 0;
    (*SchemeInstance_30_get_mut()).Shadow = 77;
    {
        let mut byte_0 = ((*ColorRemaps_11_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[RemapControlType; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ColorRemaps_11_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*ColorRemaps_11_get_mut())
        [(PlayerColorType_PCOLOR_DIALOG_BLUE) as usize]
        .Shadow = 101;
    (*ColorRemaps_11_get_mut())
        [(PlayerColorType_PCOLOR_GREY) as usize]
        .Shadow = 102;
    (*PlayerPtr_13_get_mut()) = std::ptr::null_mut();
    {
        let mut byte_0 = ((&raw mut (*Session_21_get_mut())
            as *mut SessionClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Session_21_get_mut())
            as *mut SessionClass) as *mut c_void)
    };
}
pub unsafe fn CNC_SESSION_Ini_Set(
    mut file: *const c_char,
    mut section: *const c_char,
    mut key: *const c_char,
    mut value: *const c_char,
) {
    if ((*IniCount_33_get_mut()) >= (64)) {
        return;
    }
    (unsafe {
        let _dst: *mut c_char = (*IniTable_32_get_mut())
            [(*IniCount_33_get_mut()) as usize]
            .File
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
        copy_str_40(_dst, file, _size)
    });
    (unsafe {
        let _dst: *mut c_char = (*IniTable_32_get_mut())
            [(*IniCount_33_get_mut()) as usize]
            .Section
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
        copy_str_40(_dst, section, _size)
    });
    (unsafe {
        let _dst: *mut c_char = (*IniTable_32_get_mut())
            [(*IniCount_33_get_mut()) as usize]
            .Key
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
        copy_str_40(_dst, key, _size)
    });
    (unsafe {
        let _dst: *mut c_char = (*IniTable_32_get_mut())
            [(*IniCount_33_get_mut()) as usize]
            .Value
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
        copy_str_40(_dst, value, _size)
    });
    (*IniCount_33_get_mut()).postfix_inc();
}
pub unsafe fn CNC_SESSION_File_Set(mut name: *const c_char, mut available: i32) {
    if ((*FileCount_35_get_mut()) >= (16)) {
        return;
    }
    (unsafe {
        let _dst: *mut c_char =
            (*FileTable_34_get_mut())
                [(*FileCount_35_get_mut()) as usize]
                .Name
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
        copy_str_40(_dst, name, _size)
    });
    (*FileTable_34_get_mut())
        [(*FileCount_35_get_mut()) as usize]
        .Available = available;
    (*FileCount_35_get_mut()).postfix_inc();
}
pub unsafe fn CNC_SESSION_Find_Add(
    mut pattern: *const c_char,
    mut filename: *const c_char,
    mut altname: *const c_char,
) {
    if ((*FindCount_37_get_mut()) >= (32)) {
        return;
    }
    (unsafe {
        let _dst: *mut c_char =
            (*FindTable_36_get_mut())
                [(*FindCount_37_get_mut()) as usize]
                .Pattern
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
        copy_str_40(_dst, pattern, _size)
    });
    (unsafe {
        let _dst: *mut c_char =
            (*FindTable_36_get_mut())
                [(*FindCount_37_get_mut()) as usize]
                .FileName
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 260]>() as i32);
        copy_str_40(_dst, filename, _size)
    });
    (unsafe {
        let _dst: *mut c_char =
            (*FindTable_36_get_mut())
                [(*FindCount_37_get_mut()) as usize]
                .AltName
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 260]>() as i32);
        copy_str_40(_dst, altname, _size)
    });
    (*FindCount_37_get_mut()).postfix_inc();
}
pub unsafe fn CNC_SESSION_Straw_Set(mut data: *const c_char, mut len: i32) {
    {
        let mut byte_0 = ((*record_22_get_mut())
            .StrawData
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 2048]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*record_22_get_mut())
            .StrawData
            .as_mut_ptr() as *mut c_void)
    };
    (*record_22_get_mut()).StrawLen = 0;
    (*record_22_get_mut()).StrawPos = 0;
    if (!(data).is_null()) && ((len) > (0)) {
        if ((len) > (::std::mem::size_of::<[u8; 2048]>() as i32)) {
            len = (::std::mem::size_of::<[u8; 2048]>() as i32);
        }
        {
            let mut __tmp_12 = { (data as *const c_void) };
            let mut __tmp_13 = { (len as usize) };
            if __tmp_13 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_12,
                    ((*record_22_get_mut())
                        .StrawData
                        .as_mut_ptr() as *mut c_void),
                    __tmp_13,
                )
            }
            ((*record_22_get_mut())
                .StrawData
                .as_mut_ptr() as *mut c_void)
        };
        (*record_22_get_mut()).StrawLen = len;
    }
}
pub unsafe fn CNC_SESSION_FileRead_Set(mut data: *const c_char, mut len: i32) {
    {
        let mut byte_0 = ((*record_22_get_mut())
            .FileReadData
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 2048]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*record_22_get_mut())
            .FileReadData
            .as_mut_ptr() as *mut c_void)
    };
    (*record_22_get_mut()).FileReadLen = 0;
    (*record_22_get_mut()).FileReadPos = 0;
    if (!(data).is_null()) && ((len) > (0)) {
        if ((len) > (::std::mem::size_of::<[u8; 2048]>() as i32)) {
            len = (::std::mem::size_of::<[u8; 2048]>() as i32);
        }
        {
            let mut __tmp_14 = { (data as *const c_void) };
            let mut __tmp_15 = { (len as usize) };
            if __tmp_15 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_14,
                    ((*record_22_get_mut())
                        .FileReadData
                        .as_mut_ptr() as *mut c_void),
                    __tmp_15,
                )
            }
            ((*record_22_get_mut())
                .FileReadData
                .as_mut_ptr() as *mut c_void)
        };
        (*record_22_get_mut()).FileReadLen = len;
    }
}
pub unsafe fn CNC_SESSION_Counterstrike_Set(mut value: i32) {
    (*record_22_get_mut()).CounterstrikeInstalled = value;
}
pub unsafe fn CNC_SESSION_Aftermath_Set(mut value: i32) {
    (*record_22_get_mut()).AftermathInstalled = value;
}
pub unsafe fn CNC_SESSION_House_Set(mut idx: i32, mut is_human: i32) {
    if ((idx) >= (0)) && ((idx) < (16)) {
        (*HouseTable_23_get_mut())[(idx) as usize].IsHuman =
            ((is_human) != (0));
    }
}
pub unsafe fn CNC_SESSION_Player_Set(mut idx: i32) {
    (*PlayerPtr_13_get_mut()) =
        if (((idx) >= (0)) && ((idx) < (16))) {
            (&mut (*HouseTable_23_get_mut())[(idx) as usize]
                as *mut HouseClass)
        } else {
            std::ptr::null_mut()
        };
}
pub unsafe fn CNC_SESSION_SessionMaxPlayers_Set(mut value: i32) {
    (*Session_21_get_mut()).MaxPlayers = value;
}
pub unsafe fn CNC_SESSION_TrapObject_Set(
    mut tracker: i32,
    mut idx: i32,
    mut coord: i64,
    mut target: i64,
) {
    if ((idx) < (0)) || ((idx) >= (8)) {
        return;
    }
    'switch: {
        match { tracker } {
            __v if __v == 0 => {
                (*AircraftTable_24_get_mut())
                    [(idx) as usize]
                    .Coord = (coord as i32);
                (*AircraftTable_24_get_mut())
                    [(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*AnimTable_25_get_mut())[(idx) as usize]
                    .Coord = (coord as i32);
                (*AnimTable_25_get_mut())[(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*BuildingTable_26_get_mut())
                    [(idx) as usize]
                    .Coord = (coord as i32);
                (*BuildingTable_26_get_mut())
                    [(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*BulletTable_27_get_mut())[(idx) as usize]
                    .Coord = (coord as i32);
                (*BulletTable_27_get_mut())[(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*InfantryTable_28_get_mut())
                    [(idx) as usize]
                    .Coord = (coord as i32);
                (*InfantryTable_28_get_mut())
                    [(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*UnitTable_29_get_mut())[(idx) as usize]
                    .Coord = (coord as i32);
                (*UnitTable_29_get_mut())[(idx) as usize]
                    .TargetVal = (target as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_SESSION_TrapCount_Set(mut tracker: i32, mut count: i32) {
    'switch: {
        match { tracker } {
            __v if __v == 0 => {
                (*Aircraft_4_get_mut()).Count_ = count;
                break 'switch;
            }
            __v if __v == 1 => {
                (*Anims_5_get_mut()).Count_ = count;
                break 'switch;
            }
            __v if __v == 2 => {
                (*Buildings_6_get_mut()).Count_ = count;
                break 'switch;
            }
            __v if __v == 3 => {
                (*Bullets_7_get_mut()).Count_ = count;
                break 'switch;
            }
            __v if __v == 4 => {
                (*Infantry_8_get_mut()).Count_ = count;
                break 'switch;
            }
            __v if __v == 5 => {
                (*Units_9_get_mut()).Count_ = count;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl DynamicVectorClass_MultiMission_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *mut MultiMission) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut *mut MultiMission {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DynamicVectorClass_NodeNameType_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *mut NodeNameType) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut *mut NodeNameType {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut *mut c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_AircraftClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_AnimClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut AnimClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut AnimClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_BuildingClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_BulletClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut BulletClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut BulletClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_InfantryClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        return ((*this).Items[(index) as usize]);
    }
}
impl TrapTrackerClass_UnitClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        return ((*this).Items[(index) as usize]);
    }
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        return ((*this).Items[(index) as usize]);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountMin_15_SyncCell<T>(T);
impl<T> std::ops::Deref for CountMin_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountMin_15_SyncCell<T> {}
unsafe impl<T> Send for CountMin_15_SyncCell<T> {}

unsafe fn __static_init_CountMin_15() -> CountMin_15_SyncCell<[i32; 2]> {
    CountMin_15_SyncCell(unsafe {  [1, 0]
    })
}

/// The static, initialised exactly once.
pub static CountMin_15: std::sync::OnceLock<CountMin_15_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountMin_15_get() -> &'static [i32; 2] {
    &CountMin_15.get_or_init(|| unsafe { __static_init_CountMin_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountMin_15_get_mut() -> &'static mut [i32; 2] {
    let cell = CountMin_15.get_or_init(|| unsafe { __static_init_CountMin_15() });
    &mut (*(cell as *const CountMin_15_SyncCell<[i32; 2]> as *mut CountMin_15_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountMax_16_SyncCell<T>(T);
impl<T> std::ops::Deref for CountMax_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountMax_16_SyncCell<T> {}
unsafe impl<T> Send for CountMax_16_SyncCell<T> {}

unsafe fn __static_init_CountMax_16() -> CountMax_16_SyncCell<[i32; 2]> {
    CountMax_16_SyncCell(unsafe {  [50, 12]
    })
}

/// The static, initialised exactly once.
pub static CountMax_16: std::sync::OnceLock<CountMax_16_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountMax_16_get() -> &'static [i32; 2] {
    &CountMax_16.get_or_init(|| unsafe { __static_init_CountMax_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountMax_16_get_mut() -> &'static mut [i32; 2] {
    let cell = CountMax_16.get_or_init(|| unsafe { __static_init_CountMax_16() });
    &mut (*(cell as *const CountMax_16_SyncCell<[i32; 2]> as *mut CountMax_16_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Descriptions_14_SyncCell<T>(T);
impl<T> std::ops::Deref for Descriptions_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Descriptions_14_SyncCell<T> {}
unsafe impl<T> Send for Descriptions_14_SyncCell<T> {}

unsafe fn __static_init_Descriptions_14() -> Descriptions_14_SyncCell<[[c_char; 40]; 100]> {
    Descriptions_14_SyncCell(unsafe {  [[(0 as c_char); 40]; 100]
    })
}

/// The static, initialised exactly once.
pub static Descriptions_14: std::sync::OnceLock<Descriptions_14_SyncCell<[[c_char; 40]; 100]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Descriptions_14_get() -> &'static [[c_char; 40]; 100] {
    &Descriptions_14.get_or_init(|| unsafe { __static_init_Descriptions_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Descriptions_14_get_mut() -> &'static mut [[c_char; 40]; 100] {
    let cell = Descriptions_14.get_or_init(|| unsafe { __static_init_Descriptions_14() });
    &mut (*(cell as *const Descriptions_14_SyncCell<[[c_char; 40]; 100]> as *mut Descriptions_14_SyncCell<[[c_char; 40]; 100]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlobalPacketNames_17_SyncCell<T>(T);
impl<T> std::ops::Deref for GlobalPacketNames_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlobalPacketNames_17_SyncCell<T> {}
unsafe impl<T> Send for GlobalPacketNames_17_SyncCell<T> {}

unsafe fn __static_init_GlobalPacketNames_17() -> GlobalPacketNames_17_SyncCell<[*mut c_char; 13]> {
    GlobalPacketNames_17_SyncCell(unsafe {
        [
            (c"Game?".as_ptr()).cast_mut(),
            (c"Game!".as_ptr()).cast_mut(),
            (c"Player?".as_ptr()).cast_mut(),
            (c"Player!".as_ptr()).cast_mut(),
            (c"Join?".as_ptr()).cast_mut(),
            (c"Join!".as_ptr()).cast_mut(),
            (c"Reject".as_ptr()).cast_mut(),
            (c"GameOptions".as_ptr()).cast_mut(),
            (c"Sign Off".as_ptr()).cast_mut(),
            (c"GO!".as_ptr()).cast_mut(),
            (c"Message".as_ptr()).cast_mut(),
            (c"Ping".as_ptr()).cast_mut(),
            (c"Load".as_ptr()).cast_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static GlobalPacketNames_17: std::sync::OnceLock<GlobalPacketNames_17_SyncCell<[*mut c_char; 13]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlobalPacketNames_17_get() -> &'static [*mut c_char; 13] {
    &GlobalPacketNames_17.get_or_init(|| unsafe { __static_init_GlobalPacketNames_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlobalPacketNames_17_get_mut() -> &'static mut [*mut c_char; 13] {
    let cell = GlobalPacketNames_17.get_or_init(|| unsafe { __static_init_GlobalPacketNames_17() });
    &mut (*(cell as *const GlobalPacketNames_17_SyncCell<[*mut c_char; 13]> as *mut GlobalPacketNames_17_SyncCell<[*mut c_char; 13]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SerialPacketNames_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SerialPacketNames_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SerialPacketNames_18_SyncCell<T> {}
unsafe impl<T> Send for SerialPacketNames_18_SyncCell<T> {}

unsafe fn __static_init_SerialPacketNames_18() -> SerialPacketNames_18_SyncCell<[*mut c_char; 9]> {
    SerialPacketNames_18_SyncCell(unsafe {
        [
            (c"CONNECT".as_ptr()).cast_mut(),
            (c"GAME_OPTIONS".as_ptr()).cast_mut(),
            (c"SIGN_OFF".as_ptr()).cast_mut(),
            (c"GO".as_ptr()).cast_mut(),
            (c"MESSAGE".as_ptr()).cast_mut(),
            (c"TIMING".as_ptr()).cast_mut(),
            (c"SCORE_SCREEN".as_ptr()).cast_mut(),
            (c"LOADGAME".as_ptr()).cast_mut(),
            (c"LAST_COMMAND".as_ptr()).cast_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static SerialPacketNames_18: std::sync::OnceLock<SerialPacketNames_18_SyncCell<[*mut c_char; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SerialPacketNames_18_get() -> &'static [*mut c_char; 9] {
    &SerialPacketNames_18.get_or_init(|| unsafe { __static_init_SerialPacketNames_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SerialPacketNames_18_get_mut() -> &'static mut [*mut c_char; 9] {
    let cell = SerialPacketNames_18.get_or_init(|| unsafe { __static_init_SerialPacketNames_18() });
    &mut (*(cell as *const SerialPacketNames_18_SyncCell<[*mut c_char; 9]> as *mut SerialPacketNames_18_SyncCell<[*mut c_char; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DialMethodCheck_19_SyncCell<T>(T);
impl<T> std::ops::Deref for DialMethodCheck_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DialMethodCheck_19_SyncCell<T> {}
unsafe impl<T> Send for DialMethodCheck_19_SyncCell<T> {}

unsafe fn __static_init_DialMethodCheck_19() -> DialMethodCheck_19_SyncCell<[*mut c_char; 2]> {
    DialMethodCheck_19_SyncCell(unsafe {
        [(c"T".as_ptr()).cast_mut(), (c"P".as_ptr()).cast_mut()]

    })
}

/// The static, initialised exactly once.
pub static DialMethodCheck_19: std::sync::OnceLock<DialMethodCheck_19_SyncCell<[*mut c_char; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DialMethodCheck_19_get() -> &'static [*mut c_char; 2] {
    &DialMethodCheck_19.get_or_init(|| unsafe { __static_init_DialMethodCheck_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DialMethodCheck_19_get_mut() -> &'static mut [*mut c_char; 2] {
    let cell = DialMethodCheck_19.get_or_init(|| unsafe { __static_init_DialMethodCheck_19() });
    &mut (*(cell as *const DialMethodCheck_19_SyncCell<[*mut c_char; 2]> as *mut DialMethodCheck_19_SyncCell<[*mut c_char; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CallWaitStrings_20_SyncCell<T>(T);
impl<T> std::ops::Deref for CallWaitStrings_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CallWaitStrings_20_SyncCell<T> {}
unsafe impl<T> Send for CallWaitStrings_20_SyncCell<T> {}

unsafe fn __static_init_CallWaitStrings_20() -> CallWaitStrings_20_SyncCell<[*mut c_char; 4]> {
    CallWaitStrings_20_SyncCell(unsafe {
        [
            (c"*70,".as_ptr()).cast_mut(),
            (c"70#,".as_ptr()).cast_mut(),
            (c"1170,".as_ptr()).cast_mut(),
            (c"CUSTOM -                ".as_ptr()).cast_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static CallWaitStrings_20: std::sync::OnceLock<CallWaitStrings_20_SyncCell<[*mut c_char; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CallWaitStrings_20_get() -> &'static [*mut c_char; 4] {
    &CallWaitStrings_20.get_or_init(|| unsafe { __static_init_CallWaitStrings_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CallWaitStrings_20_get_mut() -> &'static mut [*mut c_char; 4] {
    let cell = CallWaitStrings_20.get_or_init(|| unsafe { __static_init_CallWaitStrings_20() });
    &mut (*(cell as *const CallWaitStrings_20_SyncCell<[*mut c_char; 4]> as *mut CallWaitStrings_20_SyncCell<[*mut c_char; 4]>)).0
}
impl SessionClass {
pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { SessionClass::Read_MultiPlayer_Settings(this) });
        (unsafe { SessionClass::Read_Scenario_Descriptions(this) });
        (*this).UniqueID = (unsafe { SessionClass::Compute_Unique_ID(this) });
    }
pub unsafe fn Init(this: *mut Self) {}
pub unsafe fn Create_Connections(this: *mut Self) -> i32 {
        return (1);
    }
pub unsafe fn Am_I_Master(this: *mut Self) -> bool {
        let mut i: i32 = 0_i32;
        let mut house: HousesType = (0 as c_char);
        let mut hptr: *mut HouseClass = std::ptr::null_mut();
        i = 0;
        'loop_: while ((i)
            < ((*Session_21_get_mut()).MaxPlayers))
        {
            'for_body: {
                house = (((HousesType_HOUSE_MULTI1 as i32) + (i)) as HousesType);
                hptr = (unsafe { HouseClass::As_Pointer((house as i32)) });
                if (*hptr).IsHuman {
                    if ((*PlayerPtr_13_get_mut()) == (hptr)) {
                        return (true);
                    } else {
                        return (false);
                    }
                }
            }
            i.postfix_inc();
        }
        return (false);
    }
pub unsafe fn Save_12(this: *const Self, file: *mut Pipe) -> i32 {
        (unsafe {
            let _data: *const c_void =
                ((&(*this).CommProtocol as *const CommProtocolEnum) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<CommProtocolEnum>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).MaxAhead as *const u32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).FrameSendRate as *const u32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).DesiredFrameRate as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).PrefColor as *const PlayerColorType) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).ColorIdx as *const PlayerColorType) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).House as *const HousesType) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).NumPlayers as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).Options.Bases as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).Options.Credits as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).Options.Tiberium as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).Options.Goodies as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).Options.Ghosts as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).Options.UnitCount as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).Options.AIPlayers as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).ObiWan as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&(*this).EmergencySave as *const i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _data, _size)
        });
        return (1);
    }
pub unsafe fn Load_13(this: *mut Self, file: *mut Straw) -> i32 {
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).CommProtocol as *mut CommProtocolEnum) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<CommProtocolEnum>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).MaxAhead as *mut u32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).FrameSendRate as *mut u32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).DesiredFrameRate as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).PrefColor as *mut PlayerColorType) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).ColorIdx as *mut PlayerColorType) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).House as *mut HousesType) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).NumPlayers as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Bases as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Credits as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Tiberium as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Goodies as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Ghosts as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.UnitCount as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.AIPlayers as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).ObiWan as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).EmergencySave as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _data, _size)
        });
        return (1);
    }
pub unsafe fn Save_14(this: *mut Self, file: *mut CCFileClass) -> i32 {
        let mut i: i32 = 0_i32;
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).Type as *mut GameEnum) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<GameEnum>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).CommProtocol as *mut CommProtocolEnum) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<CommProtocolEnum>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).FrameSendRate as *mut u32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).PrefColor as *mut PlayerColorType) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).ColorIdx as *mut PlayerColorType) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).House as *mut HousesType) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).NumPlayers as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).Options.Bases as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).Options.Credits as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).Options.Tiberium as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).Options.Goodies as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).Options.Ghosts as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).Options.UnitCount as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).Options.AIPlayers as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).ObiWan as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *const c_void =
                ((&mut (*this).EmergencySave as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        i = (unsafe { DynamicVectorClass_NodeNameType_ptr_::Count(&raw const (*this).Players) });
        (unsafe {
            let _data: *const c_void = ((&mut i as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Write(&raw mut (*file), _data, _size)
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe { DynamicVectorClass_NodeNameType_ptr_::Count(&raw const (*this).Players) }))
        {
            'for_body: {
                (unsafe {
                    CCFileClass::Write(
                        &raw mut (*file),
                        ((*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_5(
                                &raw mut (*this).Players,
                                i,
                            )
                        })) as *const c_void),
                        (::std::mem::size_of::<NodeNameType>() as i32),
                    )
                });
            }
            i.postfix_inc();
        }
        return (1);
    }
pub unsafe fn Load_15(this: *mut Self, file: *mut CCFileClass) -> i32 {
        let mut count: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut node: *mut NodeNameType = std::ptr::null_mut();
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Type as *mut GameEnum) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<GameEnum>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).CommProtocol as *mut CommProtocolEnum) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<CommProtocolEnum>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).FrameSendRate as *mut u32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).PrefColor as *mut PlayerColorType) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).ColorIdx as *mut PlayerColorType) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<PlayerColorType>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).House as *mut HousesType) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).NumPlayers as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Bases as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Credits as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Tiberium as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Goodies as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.Ghosts as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.UnitCount as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).Options.AIPlayers as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).ObiWan as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void =
                ((&mut (*this).EmergencySave as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        (unsafe {
            let _data: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            CCFileClass::Read(&raw mut (*file), _data, _size)
        });
        i = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                node = (Box::leak(Box::new(<NodeNameType>::default())) as *mut NodeNameType);
                (unsafe {
                    CCFileClass::Read(
                        &raw mut (*file),
                        (node as *mut c_void),
                        (::std::mem::size_of::<NodeNameType>() as i32),
                    )
                });
                (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Add(&raw mut (*this).Players, &node)
                });
            }
            i.postfix_inc();
        }
        return (1);
    }
pub unsafe fn Read_MultiPlayer_Settings(this: *mut Self) {}
pub unsafe fn Write_MultiPlayer_Settings(this: *mut Self) {}
pub unsafe fn Read_Scenario_Descriptions(this: *mut Self) {
        (unsafe { DynamicVectorClass_MultiMission_ptr_::Clear(&raw mut (*this).Scenarios) });
        let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, c"MISSIONS.PKT".as_ptr());
        if (unsafe { CCFileClass::Is_Available(&raw const file) }) {
            let mut ini: INIClass = std::mem::zeroed();
            (unsafe { INIClass::Load(&raw mut ini, &mut file) });
            let mut count: i32 =
                (unsafe { INIClass::Entry_Count(&raw const ini, c"Missions".as_ptr()) });
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (count)) {
                    'for_body: {
                        let mut fname: *const c_char = (unsafe {
                            INIClass::Get_Entry(&raw const ini, c"Missions".as_ptr(), index)
                        });
                        let mut buffer: [c_char; 128] = [(0 as c_char); 128];
                        (unsafe {
                            let _buf: *mut c_char = buffer.as_mut_ptr();
                            let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                            INIClass::Get_String(
                                &raw const ini,
                                c"Missions".as_ptr(),
                                fname,
                                c"".as_ptr(),
                                _buf,
                                _size,
                            )
                        });
                        (unsafe {
                            let mut _object: *mut MultiMission = {
                                let mut __p: *mut MultiMission =
                                    Box::leak(Box::new(std::mem::zeroed()));
                                MultiMission::construct(
                                    __p,
                                    fname,
                                    (buffer.as_mut_ptr()).cast_const(),
                                    std::ptr::null(),
                                    true,
                                    (unsafe {
                                        Is_Mission_Counterstrike((fname as *mut c_char))
                                    }),
                                );
                                __p
                            };
                            DynamicVectorClass_MultiMission_ptr_::Add(
                                &raw mut (*this).Scenarios,
                                &mut _object,
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
        }
        let mut block: WIN32_FIND_DATA = <WIN32_FIND_DATA>::default();
        let mut handle: *mut c_void =
            (unsafe { FindFirstFile_47(c"*.PKT".as_ptr(), (&mut block as *mut WIN32_FIND_DATA)) });
        'loop_: while ((handle) != ((-1_i32 as i32) as *mut c_void)) {
            if (((block.dwFileAttributes) & (((((16) | (2)) | (4)) | (256)) as u32)) == (0_u32)) {
                let mut name: *const c_char =
                    (&mut block.cAlternateFileName[(0) as usize] as *mut c_char).cast_const();
                if (((*name) as i32) == (('\0' as c_char) as i32)) {
                    name = (&mut block.cFileName[(0) as usize] as *mut c_char).cast_const();
                }
                let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, name);
                let mut ini: INIClass = std::mem::zeroed();
                (unsafe { INIClass::Load(&raw mut ini, &mut file) });
                let mut count: i32 =
                    (unsafe { INIClass::Entry_Count(&raw const ini, c"Missions".as_ptr()) });
                {
                    let mut index: i32 = 0;
                    'loop__2: while ((index) < (count)) {
                        'for_body: {
                            let mut fname: *const c_char = (unsafe {
                                INIClass::Get_Entry(&raw const ini, c"Missions".as_ptr(), index)
                            });
                            let mut buffer: [c_char; 128] = [(0 as c_char); 128];
                            (unsafe {
                                let _buf: *mut c_char = buffer.as_mut_ptr();
                                let _size: i32 =
                                    (::std::mem::size_of::<[c_char; 128]>() as i32);
                                INIClass::Get_String(
                                    &raw const ini,
                                    c"Missions".as_ptr(),
                                    fname,
                                    c"".as_ptr(),
                                    _buf,
                                    _size,
                                )
                            });
                            (unsafe {
                                let mut _object: *mut MultiMission = {
                                    let mut __p: *mut MultiMission =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    MultiMission::construct(
                                        __p,
                                        fname,
                                        (buffer.as_mut_ptr()).cast_const(),
                                        std::ptr::null(),
                                        true,
                                        (unsafe {
                                            Is_Mission_Counterstrike(
                                                (fname as *mut c_char),
                                            )
                                        }),
                                    );
                                    __p
                                };
                                DynamicVectorClass_MultiMission_ptr_::Add(
                                    &raw mut (*this).Scenarios,
                                    &mut _object,
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            }
            if ((unsafe { FindNextFile_48(handle, (&mut block as *mut WIN32_FIND_DATA)) }) == (0)) {
                break;
            }
        }
        if (unsafe { Is_Counterstrike_Installed_44() }) {
            let mut file2: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file2, c"CSTRIKE.PKT".as_ptr());
            if (unsafe { CCFileClass::Is_Available(&raw const file2) }) {
                let mut ini: INIClass = std::mem::zeroed();
                (unsafe { INIClass::Load(&raw mut ini, &mut file2) });
                let mut count: i32 =
                    (unsafe { INIClass::Entry_Count(&raw const ini, c"Missions".as_ptr()) });
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (count)) {
                        'for_body: {
                            let mut fname: *const c_char = (unsafe {
                                INIClass::Get_Entry(&raw const ini, c"Missions".as_ptr(), index)
                            });
                            let mut buffer: [c_char; 128] = [(0 as c_char); 128];
                            (unsafe {
                                let _buf: *mut c_char = buffer.as_mut_ptr();
                                let _size: i32 =
                                    (::std::mem::size_of::<[c_char; 128]>() as i32);
                                INIClass::Get_String(
                                    &raw const ini,
                                    c"Missions".as_ptr(),
                                    fname,
                                    c"".as_ptr(),
                                    _buf,
                                    _size,
                                )
                            });
                            (unsafe {
                                let mut _object: *mut MultiMission = {
                                    let mut __p: *mut MultiMission =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    MultiMission::construct(
                                        __p,
                                        fname,
                                        (buffer.as_mut_ptr()).cast_const(),
                                        std::ptr::null(),
                                        true,
                                        (unsafe {
                                            Is_Mission_Counterstrike(
                                                (fname as *mut c_char),
                                            )
                                        }),
                                    );
                                    __p
                                };
                                DynamicVectorClass_MultiMission_ptr_::Add(
                                    &raw mut (*this).Scenarios,
                                    &mut _object,
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
        if (unsafe { Is_Aftermath_Installed_45() }) {
            let mut file2: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file2, c"AFTMATH.PKT".as_ptr());
            if (unsafe { CCFileClass::Is_Available(&raw const file2) }) {
                let mut ini: INIClass = std::mem::zeroed();
                (unsafe { INIClass::Load(&raw mut ini, &mut file2) });
                let mut count: i32 =
                    (unsafe { INIClass::Entry_Count(&raw const ini, c"Missions".as_ptr()) });
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index) < (count)) {
                        'for_body: {
                            let mut fname: *const c_char = (unsafe {
                                INIClass::Get_Entry(&raw const ini, c"Missions".as_ptr(), index)
                            });
                            let mut buffer: [c_char; 128] = [(0 as c_char); 128];
                            (unsafe {
                                let _buf: *mut c_char = buffer.as_mut_ptr();
                                let _size: i32 =
                                    (::std::mem::size_of::<[c_char; 128]>() as i32);
                                INIClass::Get_String(
                                    &raw const ini,
                                    c"Missions".as_ptr(),
                                    fname,
                                    c"".as_ptr(),
                                    _buf,
                                    _size,
                                )
                            });
                            (unsafe {
                                let mut _object: *mut MultiMission = {
                                    let mut __p: *mut MultiMission =
                                        Box::leak(Box::new(std::mem::zeroed()));
                                    MultiMission::construct(
                                        __p,
                                        fname,
                                        (buffer.as_mut_ptr()).cast_const(),
                                        std::ptr::null(),
                                        true,
                                        (unsafe {
                                            Is_Mission_Counterstrike(
                                                (fname as *mut c_char),
                                            )
                                        }),
                                    );
                                    __p
                                };
                                DynamicVectorClass_MultiMission_ptr_::Add(
                                    &raw mut (*this).Scenarios,
                                    &mut _object,
                                )
                            });
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
        let mut file_name: *const c_char = std::ptr::null();
        let mut name_buffer: [c_char; 128] = [(0 as c_char); 128];
        let mut digest_buffer: [c_char; 32] = [(0 as c_char); 32];
        handle =
            (unsafe { FindFirstFile_47(c"*.MPR".as_ptr(), (&mut block as *mut WIN32_FIND_DATA)) });
        'loop_: while ((handle) != ((-1_i32 as i32) as *mut c_void)) {
            if (((block.dwFileAttributes) & (((((16) | (2)) | (4)) | (256)) as u32)) == (0_u32)) {
                file_name =
                    (&mut block.cAlternateFileName[(0) as usize] as *mut c_char).cast_const();
                if (((*file_name) as i32) == (('\0' as c_char) as i32)) {
                    file_name =
                        (&mut block.cFileName[(0) as usize] as *mut c_char).cast_const();
                }
                let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, file_name);
                let mut ini: INIClass = std::mem::zeroed();
                (unsafe { INIClass::Load(&raw mut ini, &mut file) });
                (unsafe {
                    let _buf: *mut c_char = name_buffer.as_mut_ptr();
                    let _size: i32 = (::std::mem::size_of::<[c_char; 128]>() as i32);
                    INIClass::Get_String(
                        &raw const ini,
                        c"Basic".as_ptr(),
                        c"Name".as_ptr(),
                        c"No Name".as_ptr(),
                        _buf,
                        _size,
                    )
                });
                (unsafe {
                    let _buf: *mut c_char = digest_buffer.as_mut_ptr();
                    let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
                    INIClass::Get_String(
                        &raw const ini,
                        c"Digest".as_ptr(),
                        c"1".as_ptr(),
                        c"No Digest".as_ptr(),
                        _buf,
                        _size,
                    )
                });
                (unsafe {
                    let mut _object: *mut MultiMission = {
                        let mut __p: *mut MultiMission =
                            Box::leak(Box::new(std::mem::zeroed()));
                        MultiMission::construct(
                            __p,
                            file_name,
                            (name_buffer.as_mut_ptr()).cast_const(),
                            (digest_buffer.as_mut_ptr()).cast_const(),
                            (unsafe {
                                INIClass::Get_Bool(
                                    &raw const ini,
                                    c"Basic".as_ptr(),
                                    c"Official".as_ptr(),
                                    false,
                                )
                            }),
                            false,
                        );
                        __p
                    };
                    DynamicVectorClass_MultiMission_ptr_::Add(
                        &raw mut (*this).Scenarios,
                        &mut _object,
                    )
                });
            }
            if ((unsafe { FindNextFile_48(handle, (&mut block as *mut WIN32_FIND_DATA)) }) == (0)) {
                break;
            }
        }
    }
pub unsafe fn Free_Scenario_Descriptions(this: *mut Self) {
        let mut i: i32 = 0_i32;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    DynamicVectorClass_MultiMission_ptr_::Count(&raw const (*this).Scenarios)
                }))
            {
                'for_body: {
                    {
                        let mut __p = (*(unsafe {
                            DynamicVectorClass_MultiMission_ptr_::operator_index_5(
                                &raw mut (*this).Scenarios,
                                index,
                            )
                        }));
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
                index.postfix_inc();
            }
        }
        (unsafe { DynamicVectorClass_MultiMission_ptr_::Clear(&raw mut (*this).Scenarios) });
        i = 0;
        'loop_: while ((i)
            < (unsafe { DynamicVectorClass_char_ptr_::Count(&raw const (*this).InitStrings) }))
        {
            'for_body: {
                {
                    let mut __p = (*(unsafe {
                        DynamicVectorClass_char_ptr_::operator_index_5(
                            &raw mut (*this).InitStrings,
                            i,
                        )
                    }));
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            i.postfix_inc();
        }
        (unsafe { DynamicVectorClass_char_ptr_::Clear(&raw mut (*this).InitStrings) });
    }
pub unsafe fn Trap_Object(this: *mut Self) {
        let mut i: i32 = 0_i32;
        (*this).TrapObject.Ptr.All = std::ptr::null_mut();
        match (*this).TrapObjType {
            __v if __v == (anon_0_RTTI_AIRCRAFT_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_AircraftClass_ptr_::Count(
                            &raw const (*Aircraft_4_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_AircraftClass_ptr_::Ptr(
                                &raw mut (*Aircraft_4_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                AircraftClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_AircraftClass_ptr_::Ptr(
                                            &raw mut (*Aircraft_4_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Aircraft = (unsafe {
                                TrapTrackerClass_AircraftClass_ptr_::Ptr(
                                    &raw mut (*Aircraft_4_get_mut()),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            __v if __v == (anon_0_RTTI_ANIM_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_AnimClass_ptr_::Count(
                            &raw const (*Anims_5_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_AnimClass_ptr_::Ptr(
                                &raw mut (*Anims_5_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                AnimClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_AnimClass_ptr_::Ptr(
                                            &raw mut (*Anims_5_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Anim = (unsafe {
                                TrapTrackerClass_AnimClass_ptr_::Ptr(
                                    &raw mut (*Anims_5_get_mut()),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            __v if __v == (anon_0_RTTI_BUILDING_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_BuildingClass_ptr_::Count(
                            &raw const (*Buildings_6_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_BuildingClass_ptr_::Ptr(
                                &raw mut (*Buildings_6_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                BuildingClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_BuildingClass_ptr_::Ptr(
                                            &raw mut (*Buildings_6_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Building = (unsafe {
                                TrapTrackerClass_BuildingClass_ptr_::Ptr(
                                    &raw mut (*Buildings_6_get_mut()),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            __v if __v == (anon_0_RTTI_BULLET_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_BulletClass_ptr_::Count(
                            &raw const (*Bullets_7_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_BulletClass_ptr_::Ptr(
                                &raw mut (*Bullets_7_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                BulletClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_BulletClass_ptr_::Ptr(
                                            &raw mut (*Bullets_7_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Bullet = (unsafe {
                                TrapTrackerClass_BulletClass_ptr_::Ptr(
                                    &raw mut (*Bullets_7_get_mut()),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            __v if __v == (anon_0_RTTI_INFANTRY_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_InfantryClass_ptr_::Count(
                            &raw const (*Infantry_8_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_InfantryClass_ptr_::Ptr(
                                &raw mut (*Infantry_8_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                InfantryClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_InfantryClass_ptr_::Ptr(
                                            &raw mut (*Infantry_8_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Infantry = (unsafe {
                                TrapTrackerClass_InfantryClass_ptr_::Ptr(
                                    &raw mut (*Infantry_8_get_mut()),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            __v if __v == (anon_0_RTTI_UNIT_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_UnitClass_ptr_::Count(
                            &raw const (*Units_9_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_UnitClass_ptr_::Ptr(
                                &raw mut (*Units_9_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                UnitClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_UnitClass_ptr_::Ptr(
                                            &raw mut (*Units_9_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Unit = (unsafe {
                                TrapTrackerClass_UnitClass_ptr_::Ptr(
                                    &raw mut (*Units_9_get_mut()),
                                    i,
                                )
                            });
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            __v if __v == (anon_0_RTTI_NONE_STUB as i32) => {
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_AircraftClass_ptr_::Count(
                            &raw const (*Aircraft_4_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_AircraftClass_ptr_::Raw_Ptr(
                                &raw mut (*Aircraft_4_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                AircraftClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_AircraftClass_ptr_::Raw_Ptr(
                                            &raw mut (*Aircraft_4_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Aircraft = (unsafe {
                                TrapTrackerClass_AircraftClass_ptr_::Raw_Ptr(
                                    &raw mut (*Aircraft_4_get_mut()),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_AIRCRAFT_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_AnimClass_ptr_::Count(
                            &raw const (*Anims_5_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_AnimClass_ptr_::Raw_Ptr(
                                &raw mut (*Anims_5_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                AnimClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_AnimClass_ptr_::Raw_Ptr(
                                            &raw mut (*Anims_5_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Anim = (unsafe {
                                TrapTrackerClass_AnimClass_ptr_::Raw_Ptr(
                                    &raw mut (*Anims_5_get_mut()),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_ANIM_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_BuildingClass_ptr_::Count(
                            &raw const (*Buildings_6_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_BuildingClass_ptr_::Raw_Ptr(
                                &raw mut (*Buildings_6_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                BuildingClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_BuildingClass_ptr_::Raw_Ptr(
                                            &raw mut (*Buildings_6_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Building = (unsafe {
                                TrapTrackerClass_BuildingClass_ptr_::Raw_Ptr(
                                    &raw mut (*Buildings_6_get_mut()),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_BUILDING_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_BulletClass_ptr_::Count(
                            &raw const (*Bullets_7_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_BulletClass_ptr_::Raw_Ptr(
                                &raw mut (*Bullets_7_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                BulletClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_BulletClass_ptr_::Raw_Ptr(
                                            &raw mut (*Bullets_7_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Bullet = (unsafe {
                                TrapTrackerClass_BulletClass_ptr_::Raw_Ptr(
                                    &raw mut (*Bullets_7_get_mut()),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_BULLET_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_InfantryClass_ptr_::Count(
                            &raw const (*Infantry_8_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_InfantryClass_ptr_::Raw_Ptr(
                                &raw mut (*Infantry_8_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                InfantryClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_InfantryClass_ptr_::Raw_Ptr(
                                            &raw mut (*Infantry_8_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Infantry = (unsafe {
                                TrapTrackerClass_InfantryClass_ptr_::Raw_Ptr(
                                    &raw mut (*Infantry_8_get_mut()),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_INFANTRY_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        TrapTrackerClass_UnitClass_ptr_::Count(
                            &raw const (*Units_9_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*(unsafe {
                            TrapTrackerClass_UnitClass_ptr_::Raw_Ptr(
                                &raw mut (*Units_9_get_mut()),
                                i,
                            )
                        }))
                        .Coord)
                            == ((*this).TrapCoord))
                            || ((unsafe {
                                UnitClass::As_Target(
                                    &raw const (*(unsafe {
                                        TrapTrackerClass_UnitClass_ptr_::Raw_Ptr(
                                            &raw mut (*Units_9_get_mut()),
                                            i,
                                        )
                                    })
                                    .cast_const()),
                                )
                            }) == ((*this).TrapTarget))
                        {
                            (*this).TrapObject.Ptr.Unit = (unsafe {
                                TrapTrackerClass_UnitClass_ptr_::Raw_Ptr(
                                    &raw mut (*Units_9_get_mut()),
                                    i,
                                )
                            });
                            (*this).TrapObjType = (anon_0_RTTI_UNIT_STUB as i32);
                            return;
                        }
                    }
                    i.postfix_inc();
                }
            }
            _ => {
            }
        }
    }
pub unsafe fn Compute_Unique_ID(this: *mut Self) -> u32 {
        return 1_u32;
    }
}

pub unsafe fn Is_Mission_Counterstrike(mut file_name: *mut c_char) -> bool {
    let mut scenario_number: i32 = 0;
    if ((unsafe { cnc_isdigit(((*file_name.offset((5) as isize)) as i32)) }) != 0) {
        (unsafe {
            sscanf_66(
                (file_name).cast_const(),
                c"SCM%03d".as_ptr(),
                Box::new([(&mut scenario_number as *mut i32).into()]),
            )
        });
    } else {
        if (!((unsafe { cnc_isdigit(((*file_name.offset((3) as isize)) as i32)) }) != 0))
            || (!((unsafe { cnc_isdigit(((*file_name.offset((4) as isize)) as i32)) }) != 0))
        {
            return (false);
        }
        (unsafe {
            sscanf_66(
                (file_name).cast_const(),
                c"SCM%02d".as_ptr(),
                Box::new([(&mut scenario_number as *mut i32).into()]),
            )
        });
    }
    return ((scenario_number) > (24));
}
pub unsafe fn Is_Mission_Aftermath(mut file_name: *mut c_char) -> bool {
    let mut szCopy: [c_char; 261] = [(0 as c_char); 261];
    (unsafe { cnc_strcpy(szCopy.as_mut_ptr(), (file_name).cast_const()) });
    (unsafe { _strlwr_2(szCopy.as_mut_ptr()) });
    if ((cnc_strstr(szCopy.as_mut_ptr(), c"scm".as_ptr())) != (szCopy.as_mut_ptr())) {
        return false;
    }
    if ((unsafe { cnc_isdigit(((*file_name.offset((5) as isize)) as i32)) }) != 0) {
        return (false);
    }
    if (!((unsafe { cnc_isdigit(((*file_name.offset((3) as isize)) as i32)) }) != 0))
        || (!((unsafe { cnc_isdigit(((*file_name.offset((4) as isize)) as i32)) }) != 0))
    {
        return (true);
    }
    return (false);
}
pub unsafe fn Is_Mission_126x126(mut file_name: *mut c_char) -> bool {
    if ((unsafe { cnc_isdigit(((*file_name.offset((5) as isize)) as i32)) }) != 0) {
        return (false);
    }
    if ((((*file_name.offset((3) as isize)) as i32) >= (('k' as c_char) as i32))
        && (((*file_name.offset((3) as isize)) as i32) <= (('m' as c_char) as i32)))
        || ((((*file_name.offset((3) as isize)) as i32) >= (('K' as c_char) as i32))
            && (((*file_name.offset((3) as isize)) as i32) <= (('M' as c_char) as i32)))
    {
        return (true);
    }
    return (false);
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _tabs_69_SyncCell<T>(T);
impl<T> std::ops::Deref for _tabs_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _tabs_69_SyncCell<T> {}
unsafe impl<T> Send for _tabs_69_SyncCell<T> {}

unsafe fn __static_init__tabs_69() -> _tabs_69_SyncCell<[i32; 4]> {
    _tabs_69_SyncCell(unsafe {  [35, 60, 80, 100]
    })
}

/// The static, initialised exactly once.
pub static _tabs_69: std::sync::OnceLock<_tabs_69_SyncCell<[i32; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _tabs_69_get() -> &'static [i32; 4] {
    &_tabs_69.get_or_init(|| unsafe { __static_init__tabs_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _tabs_69_get_mut() -> &'static mut [i32; 4] {
    let cell = _tabs_69.get_or_init(|| unsafe { __static_init__tabs_69() });
    &mut (*(cell as *const _tabs_69_SyncCell<[i32; 4]> as *mut _tabs_69_SyncCell<[i32; 4]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *record_22_get();
    *HouseTable_23_get();
    *AircraftTable_24_get();
    *AnimTable_25_get();
    *BuildingTable_26_get();
    *BulletTable_27_get();
    *InfantryTable_28_get();
    *UnitTable_29_get();
    *SchemeInstance_30_get();
    *LogicPageInstance_31_get();
    *PlayerPtr_13_get();
    Session_21_get();
    *Aircraft_4_get();
    *Anims_5_get();
    *Buildings_6_get();
    *Bullets_7_get();
    *Infantry_8_get();
    *Units_9_get();
    *ColorRemaps_11_get();
    *LogicPage_12_get();
    *IniTable_32_get();
    *IniCount_33_get();
    *FileTable_34_get();
    *FileCount_35_get();
    *FindTable_36_get();
    *FindCount_37_get();
    *CurFindPattern_38_get();
    *CurFindIndex_39_get();
    *CountMin_15_get();
    *CountMax_16_get();
    *Descriptions_14_get();
    *GlobalPacketNames_17_get();
    *SerialPacketNames_18_get();
    *DialMethodCheck_19_get();
    *CallWaitStrings_20_get();
}
