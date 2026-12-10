use std::ffi::{c_char, c_void};
pub type anon_0 = u32;
pub const anon_0_TBLACK: anon_0 = 0;
pub const anon_0_PURPLE: anon_0 = 1;
pub const anon_0_CYAN: anon_0 = 2;
pub const anon_0_GREEN: anon_0 = 3;
pub const anon_0_LTGREEN: anon_0 = 4;
pub const anon_0_YELLOW: anon_0 = 5;
pub const anon_0_PINK: anon_0 = 6;
pub const anon_0_BROWN: anon_0 = 7;
pub const anon_0_RED: anon_0 = 8;
pub const anon_0_LTCYAN: anon_0 = 9;
pub const anon_0_LTBLUE: anon_0 = 10;
pub const anon_0_BLUE: anon_0 = 11;
pub const anon_0_BLACK: anon_0 = 12;
pub const anon_0_GREY: anon_0 = 13;
pub const anon_0_LTGREY: anon_0 = 14;
pub const anon_0_WHITE: anon_0 = 15;
pub type anon_1 = u32;
pub const anon_1_CC_GDI_COLOR: anon_1 = 5;
pub const anon_1_CC_NOD_COLOR: anon_1 = 8;
pub const anon_1_CC_BLUE_GREEN: anon_1 = 2;
pub const anon_1_CC_BLUE_GREY: anon_1 = 10;
pub const anon_1_CC_ORANGE: anon_1 = 1;
pub const anon_1_CC_GREEN: anon_1 = 3;
pub const anon_1_CC_TAN: anon_1 = 7;
pub const anon_1_CC_GREEN_SHADOW: anon_1 = 140;
pub const anon_1_CC_GREEN_BKGD: anon_1 = 141;
pub const anon_1_CC_LIGHT_GREEN: anon_1 = 159;
pub const anon_1_CC_BRIGHT_GREEN: anon_1 = 167;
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
pub type GameEnum = u32;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
pub type NetCommandType = u32;
pub const NetCommandType_NET_QUERY_GAME: NetCommandType = 0;
pub const NetCommandType_NET_ANSWER_GAME: NetCommandType = 1;
pub const NetCommandType_NET_QUERY_PLAYER: NetCommandType = 2;
pub const NetCommandType_NET_ANSWER_PLAYER: NetCommandType = 3;
pub const NetCommandType_NET_CHAT_ANNOUNCE: NetCommandType = 4;
pub const NetCommandType_NET_CHAT_REQUEST: NetCommandType = 5;
pub const NetCommandType_NET_QUERY_JOIN: NetCommandType = 6;
pub const NetCommandType_NET_CONFIRM_JOIN: NetCommandType = 7;
pub const NetCommandType_NET_REJECT_JOIN: NetCommandType = 8;
pub const NetCommandType_NET_GAME_OPTIONS: NetCommandType = 9;
pub const NetCommandType_NET_SIGN_OFF: NetCommandType = 10;
pub const NetCommandType_NET_GO: NetCommandType = 11;
pub const NetCommandType_NET_MESSAGE: NetCommandType = 12;
pub const NetCommandType_NET_PING: NetCommandType = 13;
pub const NetCommandType_NET_LOADGAME: NetCommandType = 14;
pub type anon_2 = u32;
pub const anon_2_TPF_6PT_GRAD: anon_2 = 6;
pub const anon_2_TPF_NOSHADOW: anon_2 = 16;
pub const anon_2_TPF_FULLSHADOW: anon_2 = 64;
pub const anon_2_TPF_CENTER: anon_2 = 256;
pub const anon_2_TPF_RIGHT: anon_2 = 512;
pub const anon_2_TPF_USE_GRAD_PAL: anon_2 = 16384;
pub type BoxStyleEnum = u8;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_BLUE_UP: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_RAISED_ARROW: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;
pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_DOWN: BoxStyleEnum = 8;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED: BoxStyleEnum = 9;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BOX: BoxStyleEnum = 10;
pub const BoxStyleEnum_BOXSTYLE_GREEN_BORDER: BoxStyleEnum = 11;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 12;
pub type anon_3 = u32;
pub const anon_3_KN_NONE: anon_3 = 0;
pub const anon_3_KN_RETURN: anon_3 = 4109;
pub const anon_3_KN_ESC: anon_3 = 4123;
pub const anon_3_KN_BACKSPACE: anon_3 = 4104;
pub const anon_3_KN_LMOUSE: anon_3 = 4097;
pub const anon_3_KN_F4: anon_3 = 4211;
pub const anon_3_KN_M: anon_3 = 109;
pub const anon_3_KN_BUTTON: anon_3 = 32768;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXAddressClass {
    pub NetworkNumber: [u8; 4],
    pub NodeAddress: [u8; 6],
}
impl IPXAddressClass {
pub unsafe fn construct_1(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        (&raw mut (*this).NetworkNumber).write([0_u8; 4]);
        (&raw mut (*this).NodeAddress).write([0_u8; 6]);
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut c_void) };
            let mut __tmp_1 = { (net as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 4_usize)
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut c_void) };
            let mut __tmp_3 = { (node as *const c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 6_usize)
            }
            __tmp_2
        };
    }
pub unsafe fn operator_eq(this: *const Self, addr: *const IPXAddressClass) -> i32 {
        return (((!({
            let mut sa = core::slice::from_raw_parts(
                ((*this).NetworkNumber.as_ptr() as *const c_void) as *const u8,
                4_usize,
            );
            let mut sb = core::slice::from_raw_parts(
                ((*addr).NetworkNumber.as_ptr() as *const c_void) as *const u8,
                4_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        } != 0))
            && (!({
                let mut sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_ptr() as *const c_void) as *const u8,
                    6_usize,
                );
                let mut sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_ptr() as *const c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            } != 0))) as i32);
    }
pub unsafe fn operator_ne(this: *const Self, addr: *const IPXAddressClass) -> i32 {
        return (!((unsafe { IPXAddressClass::operator_eq(&raw const (*this), addr) }) != 0)
            as i32);
    }
pub unsafe fn Set_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_16 = { ((*this).NetworkNumber.as_mut_ptr() as *mut c_void) };
            let mut __tmp_17 = { (net as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_17, __tmp_16, 4_usize)
            }
            __tmp_16
        };
        {
            let mut __tmp_18 = { ((*this).NodeAddress.as_mut_ptr() as *mut c_void) };
            let mut __tmp_19 = { (node as *const c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, 6_usize)
            }
            __tmp_18
        };
    }
pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_20 = { (net as *mut c_void) };
            let mut __tmp_21 = { ((*this).NetworkNumber.as_mut_ptr() as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_21, __tmp_20, 4_usize)
            }
            __tmp_20
        };
        {
            let mut __tmp_22 = { (node as *mut c_void) };
            let mut __tmp_23 = { ((*this).NodeAddress.as_mut_ptr() as *const c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_23, __tmp_22, 6_usize)
            }
            __tmp_22
        };
    }
pub unsafe fn Is_Broadcast(this: *mut Self) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (6)) {
                'for_body: {
                    if (((*this).NodeAddress[(i) as usize] as i32) != (255)) {
                        return false;
                    }
                }
                i.postfix_inc();
            }
        }
        return true;
    }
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
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsCaptureTheFlag: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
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
#[derive(Copy, Clone, Default)]
pub struct anon_5 {
    pub IsOpen: u32,
    pub Version: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_6 {
    pub House: HousesType,
    pub Color: u32,
    pub NameCRC: u32,
    pub MinVersion: u64,
    pub MaxVersion: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_7 {
    pub Scenario: u8,
    pub Credits: u32,
    pub IsBases: u32,
    pub IsTiberium: u32,
    pub IsGoodies: u32,
    pub IsGhosties: u32,
    pub BuildLevel: u8,
    pub UnitCount: u8,
    pub Seed: i32,
    pub Special: SpecialClass,
    pub GameSpeed: u32,
    pub Version: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_8 {
    pub Buf: [c_char; 28],
    pub Color: u8,
    pub NameCRC: u32,
    pub ID: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_9 {
    pub OneWay: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_10 {
    pub Why: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_11 {
    pub ID: u64,
    pub Color: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union GlobalPacketUnion {
    pub GameInfo: anon_5,
    pub PlayerInfo: anon_6,
    pub ScenarioInfo: anon_7,
    pub Message: anon_8,
    pub ResponseTime: anon_9,
    pub Reject: anon_10,
    pub Chat: anon_11,
}
impl Default for GlobalPacketUnion {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GlobalPacketType {
    pub Command: NetCommandType,
    pub Name: [c_char; 12],
    pub U: GlobalPacketUnion,
}
impl Default for GlobalPacketType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GlobalPacketType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_13 {
    pub IsOpen: u8,
    pub LastTime: u64,
    pub Version: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_14 {
    pub House: HousesType,
    pub Color: u8,
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_15 {
    pub LastTime: u64,
    pub LastChance: u8,
    pub Color: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union NodeNameUnion {
    pub Game: anon_13,
    pub Player: anon_14,
    pub Chat: anon_15,
}
impl Default for NodeNameUnion {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct NodeNameType {
    pub Name: [c_char; 12],
    pub Address: IPXAddressClass,
    pub U: NodeNameUnion,
}
impl Default for NodeNameType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_char_ {
    pub Items: [c_char; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_char_ {
pub unsafe fn Add(this: *mut Self, mut item: c_char) {
        if (((*this).ItemCount) < (64)) {
            (*this).Items[((*this).ItemCount.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Delete_6(this: *mut Self, mut index: i32) {
        if ((index) < (0)) || ((index) >= ((*this).ItemCount)) {
            return;
        }
        {
            let mut i: i32 = index;
            'loop_: while (((i) + (1)) < ((*this).ItemCount)) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        (*this).ItemCount.postfix_dec();
    }
pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut c_char {
        return &mut (*this).Items[(index) as usize];
    }
}
impl Default for DynamicVectorClass_char_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_NodeNameType_ptr_ {
    pub Items: [*mut NodeNameType; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_NodeNameType_ptr_ {
pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut *mut NodeNameType {
        return &mut (*this).Items[(index) as usize];
    }
pub unsafe fn Add(this: *mut Self, mut item: *mut NodeNameType) {
        if (((*this).ItemCount) < (64)) {
            (*this).Items[((*this).ItemCount.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Delete_6(this: *mut Self, mut index: i32) {
        if ((index) < (0)) || ((index) >= ((*this).ItemCount)) {
            return;
        }
        {
            let mut i: i32 = index;
            'loop_: while (((i) + (1)) < ((*this).ItemCount)) {
                'for_body: {
                    (*this).Items[(i) as usize] = (*this).Items[((i) + (1)) as usize];
                }
                i.postfix_inc();
            }
        }
        (*this).ItemCount.postfix_dec();
    }
pub unsafe fn Delete_7(this: *mut Self, mut item: *mut NodeNameType) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ItemCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (item as *mut NodeNameType)) {
                        (unsafe { DynamicVectorClass_NodeNameType_ptr_::Delete_6(this, i) });
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_NodeNameType_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_char_ptr_ {
    pub Items: [*mut c_char; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_char_ptr_ {
pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut *mut c_char {
        return &mut (*this).Items[(index) as usize];
    }
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_int_ {
    pub Items: [i32; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_int_ {
pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut i32 {
        return &mut (*this).Items[(index) as usize];
    }
}
impl Default for DynamicVectorClass_int_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_int_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTUP: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_RIGHTHELD: GadgetClass_FlagEnum = 32;
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
pub const GadgetClass_FlagEnum_RIGHTUP: GadgetClass_FlagEnum = 128;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: i32,
    pub CNC_DrawAllCalls: i32,
    pub CNC_FlagRedrawCalls: i32,
}
impl GadgetClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Flags).write(flags);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write((if (sticky != 0) { 1 } else { 0 } as u32));
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0);
        (&raw mut (*this).CNC_DrawAllCalls).write(0);
        (&raw mut (*this).CNC_FlagRedrawCalls).write(0);
    }
pub unsafe fn Get_ID(this: *const Self) -> u32 {
        return 0_u32;
    }
pub unsafe fn Add_Tail(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        let mut tail: *mut GadgetClass = this;
        'loop_: while !((*tail).Next).is_null() {
            tail = (*tail).Next;
        }
        (*tail).Next = (object);
        (*object).Prev = tail;
        (*object).Next = std::ptr::null_mut();
        return object;
    }
pub unsafe fn Add_Head(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        (*object).Next = this;
        (*object).Prev = std::ptr::null_mut();
        if !((*this).Prev).is_null() {
            (*(*this).Prev).Next = (object);
        }
        (*this).Prev = (object);
        return object;
    }
pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
pub unsafe fn Get_Prev(this: *const Self) -> *mut GadgetClass {
        return (*this).Prev;
    }
pub unsafe fn Zap(this: *mut Self) {
        (unsafe { GadgetClass::Remove(this) });
    }
pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        if !((*this).Prev).is_null() {
            (*(*this).Prev).Next = (*this).Next;
        }
        if !((*this).Next).is_null() {
            (*(*this).Next).Prev = (*this).Prev;
        }
        let mut next: *mut GadgetClass = (*this).Next;
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        return next;
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        if ((*InputHead_118_get_mut())
            >= (*InputTail_119_get_mut()))
        {
            return (anon_3_KN_NONE as i32);
        }
        return ((*InputQueue_117_get_mut())
            [((*InputHead_118_get_mut()).postfix_inc())
                as usize] as i32);
    }
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (*this).CNC_DrawAllCalls.postfix_inc();
        {
            let mut g: *mut GadgetClass = (*this).Next;
            'loop_: while !(g).is_null() {
                'for_body: {
                    (*g).CNC_DrawAllCalls.postfix_inc();
                    (*g).IsToRepaint = 0_u32;
                }
                g = (*g).Next;
            }
        }
        (*this).IsToRepaint = 0_u32;
    }
pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        (*this).IsToRepaint = 0_u32;
        return 0;
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = 1_u32;
        (*this).CNC_FlagRedrawCalls.postfix_inc();
    }
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        {
            let mut g: *mut GadgetClass = this;
            'loop_: while !(g).is_null() {
                'for_body: {
                    (*g).IsToRepaint = 1_u32;
                }
                g = (*g).Next;
            }
        }
    }
pub unsafe fn Clear_Focus(this: *mut Self) {}
pub unsafe fn Set_Focus(this: *mut Self) {}
pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        return false;
    }
pub unsafe fn Disable(this: *mut Self) {
        (*this).IsDisabled = 1_u32;
    }
pub unsafe fn Enable(this: *mut Self) {
        (*this).IsDisabled = 0_u32;
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: i32,
    pub CNC_DrawAllCalls: i32,
    pub CNC_FlagRedrawCalls: i32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
}
impl ControlClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        GadgetClass::construct_1(this as *mut ControlClass as *mut GadgetClass,
            x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
    pub unsafe fn Get_ID(this: *const Self) -> u32 {
        return (*this).ID;
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ToggleClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: i32,
    pub CNC_DrawAllCalls: i32,
    pub CNC_FlagRedrawCalls: i32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
}
impl ToggleClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        ControlClass::construct_1(this as *mut ToggleClass as *mut ControlClass,
            id, x, y, w, h, flags, sticky);
        (&raw mut (*this).IsPressed).write(0_u32);
        (&raw mut (*this).IsOn).write(0_u32);
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = 1_u32;
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = 0_u32;
    }
}
impl Default for ToggleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ToggleClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TextButtonClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: i32,
    pub CNC_DrawAllCalls: i32,
    pub CNC_FlagRedrawCalls: i32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsPressed: u32,
    pub IsOn: u32,
    pub TextID: i32,
    pub String: *const c_char,
    pub PrintFlags: u16,
    pub IsBlackBorder: u32,
}
impl TextButtonClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut text: *const c_char,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        ToggleClass::construct_1(this as *mut TextButtonClass as *mut ToggleClass,
            id, x, y, w, h, 17_u32, 0_i32);
        (&raw mut (*this).TextID).write(0);
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).PrintFlags).write(style);
        (&raw mut (*this).IsBlackBorder).write((if (blackborder != 0) { 1 } else { 0 } as u32));
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        ToggleClass::construct_1(this as *mut TextButtonClass as *mut ToggleClass,
            id, x, y, w, h, 17_u32, 0_i32);
        (&raw mut (*this).TextID).write(text);
        (&raw mut (*this).String).write((unsafe { Text_String_16(text) }));
        (&raw mut (*this).PrintFlags).write(style);
        (&raw mut (*this).IsBlackBorder).write((if (blackborder != 0) { 1 } else { 0 } as u32));
    }
pub unsafe fn Set_Style(this: *mut Self, mut style: u16) {
        (*this).PrintFlags = style;
    }
pub unsafe fn Set_Text_4(this: *mut Self, mut text: *const c_char, mut resize: bool) {
        (*this).String = text;
        (*this).TextID = 0;
    }
pub unsafe fn Set_Text_5(this: *mut Self, mut text: i32, mut resize: bool) {
        (*this).TextID = text;
        (*this).String = (unsafe { Text_String_16(text) });
    }
}
impl Default for TextButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextButtonClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type EditClass_EditStyle = u32;
pub const EditClass_EditStyle_ALPHA: EditClass_EditStyle = 1;
pub const EditClass_EditStyle_NUMERIC: EditClass_EditStyle = 2;
pub const EditClass_EditStyle_MISC: EditClass_EditStyle = 4;
pub const EditClass_EditStyle_UPPERCASE: EditClass_EditStyle = 8;
pub const EditClass_EditStyle_ALPHANUMERIC: EditClass_EditStyle = 7;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EditClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: i32,
    pub CNC_DrawAllCalls: i32,
    pub CNC_FlagRedrawCalls: i32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub String: *mut c_char,
    pub MaxLength: i32,
    pub Length: i32,
    pub Color: i32,
    pub TextFlags: u16,
    pub EditFlags: EditClass_EditStyle,
    pub IsReadOnly: i32,
}
impl EditClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut text: *mut c_char,
        mut max_len: i32,
        mut flags: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut style: EditClass_EditStyle,
    ) {
        ControlClass::construct_1(this as *mut EditClass as *mut ControlClass,
            id as u32, x, y, w, h, 17_u32, 0_i32);
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).MaxLength).write(max_len);
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).Color).write(0);
        (&raw mut (*this).TextFlags).write(flags);
        (&raw mut (*this).EditFlags).write(style);
        (&raw mut (*this).IsReadOnly).write(0);
        if !((*this).String).is_null() {
            (*this).Length = ((cnc_strlen(((*this).String).cast_const())) as i32);
            if (((*this).Length) > ((*this).MaxLength)) {
                (*this).Length = (*this).MaxLength;
            }
        }
    }
pub unsafe fn Set_Color(this: *mut Self, mut color: i32) {
        (*this).Color = color;
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: *mut c_char, mut max_len: i32) {
        (*this).String = text;
        (*this).MaxLength = max_len;
        (*this).Length = if !((*this).String).is_null() {
            ((cnc_strlen(((*this).String).cast_const())) as i32)
        } else {
            0
        };
        if (((*this).Length) > ((*this).MaxLength)) {
            (*this).Length = (*this).MaxLength;
        }
    }
}
impl Default for EditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EditClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: i32,
    pub CNC_DrawAllCalls: i32,
    pub CNC_FlagRedrawCalls: i32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub Items: [*const c_char; 64],
    pub ItemCount: i32,
    pub SelectedIndex: i32,
    pub Tabs: *const i32,
    pub TextFlags: u16,
    pub UpShape: *const c_void,
    pub DownShape: *const c_void,
}
impl ListClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u16,
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        ControlClass::construct_1(this as *mut ListClass as *mut ControlClass,
            id as u32, x, y, w, h, 17_u32, 0_i32);
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).ItemCount).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        (&raw mut (*this).TextFlags).write(flags);
        (&raw mut (*this).UpShape).write(up);
        (&raw mut (*this).DownShape).write(down);
        {
            let mut __tmp_11 = { ((*this).Items.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_11 as *mut u8;
            for offset in 0..::std::mem::size_of::<[*const c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_11
        };
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
pub unsafe fn Add_Item_3(this: *mut Self, mut text: *const c_char) -> i32 {
        if !(!(text).is_null()) {
            return (((*this).ItemCount) - (1));
        }
        if (((*this).ItemCount) >= (64)) {
            return (((*this).ItemCount) - (1));
        }
        (*this).Items[((*this).ItemCount) as usize] = text;
        (*this).ItemCount.postfix_inc();
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
        return (((*this).ItemCount) - (1));
    }
pub unsafe fn Add_Item_4(this: *mut Self, mut text: i32) -> i32 {
        return (unsafe { ListClass::Add_Item_3(this as *mut ListClass, (unsafe { Text_String_16(text) })) });
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        return (*this).SelectedIndex;
    }
pub unsafe fn Current_Item(this: *mut Self) -> *const c_char {
        if (((*this).SelectedIndex) < (0)) || (((*this).SelectedIndex) >= ((*this).ItemCount)) {
            return std::ptr::null();
        }
        return (*this).Items[((*this).SelectedIndex) as usize];
    }
pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const c_char {
        if (((*this).ItemCount) == (0)) {
            return std::ptr::null();
        }
        if ((index) > (((*this).ItemCount) - (1))) {
            index = (((*this).ItemCount) - (1));
        }
        if ((index) < (0)) {
            index = 0;
        }
        return (*this).Items[(index) as usize];
    }
pub unsafe fn Remove_Item(this: *mut Self, mut text: *const c_char) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ItemCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (text)) {
                        {
                            let mut j: i32 = i;
                            'loop__2: while (((j) + (1)) < ((*this).ItemCount)) {
                                'for_body_2: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).ItemCount.postfix_dec();
                        if (((*this).SelectedIndex) >= ((*this).ItemCount)) {
                            (*this).SelectedIndex.postfix_dec();
                            if (((*this).SelectedIndex) < (0)) {
                                (*this).SelectedIndex = 0;
                            }
                        };
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        if ((index) < ((*this).ItemCount)) {
            (*this).SelectedIndex = index;
        }
    }
pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *const i32) {
        (*this).Tabs = tabs;
    }
pub unsafe fn Set_View_Index(this: *mut Self, mut index: i32) -> i32 {
        return (*this).SelectedIndex;
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type ColorListClass_SelectEnum = u32;
pub const ColorListClass_SelectEnum_SELECT_NONE: ColorListClass_SelectEnum = 0;
pub const ColorListClass_SelectEnum_SELECT_HIGHLIGHT: ColorListClass_SelectEnum = 1;
pub const ColorListClass_SelectEnum_SELECT_BOX: ColorListClass_SelectEnum = 2;
pub const ColorListClass_SelectEnum_SELECT_BAR: ColorListClass_SelectEnum = 3;
pub const ColorListClass_SelectEnum_SELECT_INVERT: ColorListClass_SelectEnum = 4;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ColorListClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: i32,
    pub CNC_DrawAllCalls: i32,
    pub CNC_FlagRedrawCalls: i32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub Items: [*const c_char; 64],
    pub ItemCount: i32,
    pub SelectedIndex: i32,
    pub Tabs: *const i32,
    pub TextFlags: u16,
    pub UpShape: *const c_void,
    pub DownShape: *const c_void,
    pub Colors: DynamicVectorClass_char_,
    pub Style: ColorListClass_SelectEnum,
    pub SelectColor: i32,
}
impl ColorListClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u16,
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        
        ListClass::construct_1(this as *mut ColorListClass as *mut ListClass,
            id, x, y, w, h, flags, up, down);
        (&raw mut (*this).Style).write(ColorListClass_SelectEnum_SELECT_NONE);
        (&raw mut (*this).SelectColor).write(-1_i32);
    }
pub unsafe fn Add_Item_3(
        this: *mut Self,
        mut text: *const c_char,
        mut color: c_char,
    ) -> i32 {
        let mut index: i32 = (unsafe { ListClass::Add_Item_3(this as *mut ListClass, text) });
        if ((index) >= (0)) {
            (unsafe { DynamicVectorClass_char_::Add(&raw mut (*this).Colors, color) });
        }
        return index;
    }
pub unsafe fn Add_Item_4(this: *mut Self, mut text: i32, mut color: c_char) -> i32 {
        return (unsafe {
            ColorListClass::Add_Item_3(this, (unsafe { Text_String_16(text) }), color)
        });
    }
pub unsafe fn Remove_Item(this: *mut Self, mut text: *const c_char) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ItemCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (text)) {
                        (unsafe { DynamicVectorClass_char_::Delete_6(&raw mut (*this).Colors, i) });
                        (unsafe { ListClass::Remove_Item(this as *mut ListClass, text) });
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Selected_Style(
        this: *mut Self,
        mut style: ColorListClass_SelectEnum,
        mut color: i32,
    ) {
        (*this).Style = style;
        (*this).SelectColor = color;
    }
}
impl Default for ColorListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ColorListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GaugeClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: i32,
    pub CNC_DrawAllCalls: i32,
    pub CNC_FlagRedrawCalls: i32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub IsColorized: u32,
}
impl GaugeClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        ControlClass::construct_1(this as *mut GaugeClass as *mut ControlClass,
            id, x, y, w, h, 17_u32, 0_i32);
        (&raw mut (*this).MaxValue).write(255);
        (&raw mut (*this).CurValue).write(0);
        (&raw mut (*this).IsColorized).write(0_u32);
    }
pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return (*this).CurValue;
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        let mut old: i32 = (*this).MaxValue;
        (*this).MaxValue = value;
        if (((*this).CurValue) > ((*this).MaxValue)) {
            (*this).CurValue = (*this).MaxValue;
        }
        return old;
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        let mut old: i32 = (*this).CurValue;
        (*this).CurValue = (unsafe { Bound_136(value, 0, (*this).MaxValue) });
        return old;
    }
}
impl Default for GaugeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GaugeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TimerClass {
    pub Now: i64,
}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CountDownTimerClass {
    pub DelayTime: i64,
    pub Started: i64,
    pub ActiveFlag: i32,
}
impl CountDownTimerClass {
pub unsafe fn construct_1(this: *mut Self, mut timer: i32, mut set: i64, mut on: i32) {
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).Started)
            .write((*TickCount_17_get_mut()).Now);
        (&raw mut (*this).ActiveFlag).write(if (on != 0) { 1 } else { 0 });
    }
pub unsafe fn Set(this: *mut Self, mut set: i64, mut start: i32) -> i64 {
        (*this).DelayTime = set;
        (*this).Started = (*TickCount_17_get_mut()).Now;
        (*this).ActiveFlag = 1;
        return (*this).DelayTime;
    }
pub unsafe fn Time(this: *mut Self) -> i64 {
        let mut remain: i64 = (((*this).DelayTime)
            - (((*TickCount_17_get_mut()).Now)
                - ((*this).Started)));
        if ((remain) < (0_i64)) {
            remain = 0_i64;
        }
        return remain;
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub FillCalls: i32,
    pub FillX0: i32,
    pub FillY0: i32,
    pub FillX1: i32,
    pub FillY1: i32,
    pub FillColor: i32,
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
#[derive(Copy, Clone)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: i32,
}
impl Default for AllSurfacesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn MPlayerID_To_ColorIndex_23(mut id: u16) -> PlayerColorType {
    return (((id as i32) >> (4)) as PlayerColorType);
}
pub unsafe fn Build_MPlayerID_24(mut c_idx: i32, mut htype: HousesType) -> u16 {
    return ((((c_idx) << (4)) | (htype as i32)) as u16);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl Default for WWKeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWKeyboardClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct IPXManagerClass {
    pub InitResult: i32,
    pub ServiceCalls: i32,
    pub SendCalls: i32,
    pub LastAck: i32,
    pub LastLen: i32,
    pub LastSent: GlobalPacketType,
    pub TimingRetry: i32,
    pub TimingMaxRetries: i32,
    pub TimingTimeout: i32,
    pub BridgeNetNum: [u8; 4],
    pub NumSendScript: i32,
    pub ResponseTimeScript: u64,
    pub CreateResult: bool,
    pub CreateCalls: i32,
    pub LastCreateID: i32,
    pub LastCreateName: [c_char; 64],
    pub DeleteCalls: i32,
    pub LastDeleteID: i32,
    pub ConnNameBuf: [c_char; 64],
    pub GetCalls: i32,
}
impl Default for IPXManagerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXManagerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TcpipManagerClass {
    pub Connected: i32,
}
impl Default for TcpipManagerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TcpipManagerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_31 = u32;
pub const anon_31_DDE_PACKET_START_MPLAYER_GAME: anon_31 = 0;
pub const anon_31_DDE_PACKET_GAME_RESULTS: anon_31 = 1;
pub const anon_31_DDE_PACKET_HEART_BEAT: anon_31 = 2;
pub const anon_31_DDE_TICKLE: anon_31 = 3;
pub const anon_31_DDE_CONNECTION_FAILED: anon_31 = 4;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DDEServerClass {
    pub GameInfo: *mut c_char,
    pub GameInfoLength: i32,
}
impl Default for DDEServerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DDEServerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub IsHuman: u32,
    pub IsStarted: u32,
    pub HouseID: HousesType,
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
pub struct EventClass {
    pub Opaque: [c_char; 64],
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            EventClass {
                Opaque: [(0 as c_char); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsClass {
    pub GameSpeed: u32,
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub FlagRedrawCalls: i32,
    pub LastForced: i32,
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
pub struct TextLabelClass {
    pub Text: [c_char; 256],
    pub UserData: i32,
}
impl Default for TextLabelClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextLabelClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MessageListClass {
    pub InitCalls: i32,
    pub InitX: i32,
    pub InitY: i32,
    pub InitMaxMsg: i32,
    pub InitMaxChars: i32,
    pub InitHeight: i32,
    pub AddMessageCalls: i32,
    pub LastMessage: [c_char; 256],
    pub LastColor: i32,
    pub LastTimeout: i32,
    pub LastMagic: u16,
    pub LastCRC: u16,
    pub AddEditCalls: i32,
    pub ManageCalls: i32,
    pub InputCalls: i32,
    pub DrawCalls: i32,
    pub EditStorage: [c_char; 256],
    pub EditInitPos: i32,
    pub EditCurPos: i32,
    pub Editing: i32,
    pub PendingRemove: i32,
    pub MaxChars: i32,
}
impl Default for MessageListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageListClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCMessageBox {}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_84 = u32;
pub const anon_84_COMMAND_AND_CONQUER: anon_84 = 43521;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IPXGlobalConnClass {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_CallBackCalls_85_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_CallBackCalls_85_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_CallBackCalls_85_SyncCell<T> {}
unsafe impl<T> Send for Stub_CallBackCalls_85_SyncCell<T> {}

unsafe fn __static_init_Stub_CallBackCalls_85() -> Stub_CallBackCalls_85_SyncCell<i32> {
    Stub_CallBackCalls_85_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_CallBackCalls_85: std::sync::OnceLock<Stub_CallBackCalls_85_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_CallBackCalls_85_get() -> &'static i32 {
    &Stub_CallBackCalls_85.get_or_init(|| unsafe { __static_init_Stub_CallBackCalls_85() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_CallBackCalls_85_get_mut() -> &'static mut i32 {
    let cell = Stub_CallBackCalls_85.get_or_init(|| unsafe { __static_init_Stub_CallBackCalls_85() });
    &mut (*(cell as *const Stub_CallBackCalls_85_SyncCell<i32> as *mut Stub_CallBackCalls_85_SyncCell<i32>)).0
}
pub unsafe fn Call_Back_116() {
    (*Stub_CallBackCalls_85_get_mut()).postfix_inc();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputQueue_117_SyncCell<T>(T);
impl<T> std::ops::Deref for InputQueue_117_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputQueue_117_SyncCell<T> {}
unsafe impl<T> Send for InputQueue_117_SyncCell<T> {}

unsafe fn __static_init_InputQueue_117() -> InputQueue_117_SyncCell<[i32; 256]> {
    InputQueue_117_SyncCell(unsafe {  [0_i32; 256] 
    })
}

/// The static, initialised exactly once.
pub static InputQueue_117: std::sync::OnceLock<InputQueue_117_SyncCell<[i32; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputQueue_117_get() -> &'static [i32; 256] {
    &InputQueue_117.get_or_init(|| unsafe { __static_init_InputQueue_117() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputQueue_117_get_mut() -> &'static mut [i32; 256] {
    let cell = InputQueue_117.get_or_init(|| unsafe { __static_init_InputQueue_117() });
    &mut (*(cell as *const InputQueue_117_SyncCell<[i32; 256]> as *mut InputQueue_117_SyncCell<[i32; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputHead_118_SyncCell<T>(T);
impl<T> std::ops::Deref for InputHead_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputHead_118_SyncCell<T> {}
unsafe impl<T> Send for InputHead_118_SyncCell<T> {}

unsafe fn __static_init_InputHead_118() -> InputHead_118_SyncCell<i32> {
    InputHead_118_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static InputHead_118: std::sync::OnceLock<InputHead_118_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputHead_118_get() -> &'static i32 {
    &InputHead_118.get_or_init(|| unsafe { __static_init_InputHead_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputHead_118_get_mut() -> &'static mut i32 {
    let cell = InputHead_118.get_or_init(|| unsafe { __static_init_InputHead_118() });
    &mut (*(cell as *const InputHead_118_SyncCell<i32> as *mut InputHead_118_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputTail_119_SyncCell<T>(T);
impl<T> std::ops::Deref for InputTail_119_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputTail_119_SyncCell<T> {}
unsafe impl<T> Send for InputTail_119_SyncCell<T> {}

unsafe fn __static_init_InputTail_119() -> InputTail_119_SyncCell<i32> {
    InputTail_119_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static InputTail_119: std::sync::OnceLock<InputTail_119_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputTail_119_get() -> &'static i32 {
    &InputTail_119.get_or_init(|| unsafe { __static_init_InputTail_119() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputTail_119_get_mut() -> &'static mut i32 {
    let cell = InputTail_119.get_or_init(|| unsafe { __static_init_InputTail_119() });
    &mut (*(cell as *const InputTail_119_SyncCell<i32> as *mut InputTail_119_SyncCell<i32>)).0
}
pub unsafe fn Stub_PushKey_120(mut key: i32) {
    (*InputQueue_117_get_mut())
        [((*InputTail_119_get_mut()) % (256)) as usize] = key;
    (*InputTail_119_get_mut()).postfix_inc();
}
pub unsafe fn Stub_ClearKeys_121() {
    (*InputHead_118_get_mut()) = 0;
    (*InputTail_119_get_mut()) = 0;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlobalQueue_122_SyncCell<T>(T);
impl<T> std::ops::Deref for GlobalQueue_122_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlobalQueue_122_SyncCell<T> {}
unsafe impl<T> Send for GlobalQueue_122_SyncCell<T> {}

unsafe fn __static_init_GlobalQueue_122() -> GlobalQueue_122_SyncCell<[GlobalPacketType; 64]> {
    GlobalQueue_122_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: GlobalPacketType = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static GlobalQueue_122: std::sync::OnceLock<GlobalQueue_122_SyncCell<[GlobalPacketType; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlobalQueue_122_get() -> &'static [GlobalPacketType; 64] {
    &GlobalQueue_122.get_or_init(|| unsafe { __static_init_GlobalQueue_122() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlobalQueue_122_get_mut() -> &'static mut [GlobalPacketType; 64] {
    let cell = GlobalQueue_122.get_or_init(|| unsafe { __static_init_GlobalQueue_122() });
    &mut (*(cell as *const GlobalQueue_122_SyncCell<[GlobalPacketType; 64]> as *mut GlobalQueue_122_SyncCell<[GlobalPacketType; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlobalAddrQueue_123_SyncCell<T>(T);
impl<T> std::ops::Deref for GlobalAddrQueue_123_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlobalAddrQueue_123_SyncCell<T> {}
unsafe impl<T> Send for GlobalAddrQueue_123_SyncCell<T> {}

unsafe fn __static_init_GlobalAddrQueue_123() -> GlobalAddrQueue_123_SyncCell<[IPXAddressClass; 64]> {
    GlobalAddrQueue_123_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static GlobalAddrQueue_123: std::sync::OnceLock<GlobalAddrQueue_123_SyncCell<[IPXAddressClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlobalAddrQueue_123_get() -> &'static [IPXAddressClass; 64] {
    &GlobalAddrQueue_123.get_or_init(|| unsafe { __static_init_GlobalAddrQueue_123() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlobalAddrQueue_123_get_mut() -> &'static mut [IPXAddressClass; 64] {
    let cell = GlobalAddrQueue_123.get_or_init(|| unsafe { __static_init_GlobalAddrQueue_123() });
    &mut (*(cell as *const GlobalAddrQueue_123_SyncCell<[IPXAddressClass; 64]> as *mut GlobalAddrQueue_123_SyncCell<[IPXAddressClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlobalHead_124_SyncCell<T>(T);
impl<T> std::ops::Deref for GlobalHead_124_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlobalHead_124_SyncCell<T> {}
unsafe impl<T> Send for GlobalHead_124_SyncCell<T> {}

unsafe fn __static_init_GlobalHead_124() -> GlobalHead_124_SyncCell<i32> {
    GlobalHead_124_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static GlobalHead_124: std::sync::OnceLock<GlobalHead_124_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlobalHead_124_get() -> &'static i32 {
    &GlobalHead_124.get_or_init(|| unsafe { __static_init_GlobalHead_124() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlobalHead_124_get_mut() -> &'static mut i32 {
    let cell = GlobalHead_124.get_or_init(|| unsafe { __static_init_GlobalHead_124() });
    &mut (*(cell as *const GlobalHead_124_SyncCell<i32> as *mut GlobalHead_124_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GlobalTail_125_SyncCell<T>(T);
impl<T> std::ops::Deref for GlobalTail_125_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GlobalTail_125_SyncCell<T> {}
unsafe impl<T> Send for GlobalTail_125_SyncCell<T> {}

unsafe fn __static_init_GlobalTail_125() -> GlobalTail_125_SyncCell<i32> {
    GlobalTail_125_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static GlobalTail_125: std::sync::OnceLock<GlobalTail_125_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GlobalTail_125_get() -> &'static i32 {
    &GlobalTail_125.get_or_init(|| unsafe { __static_init_GlobalTail_125() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GlobalTail_125_get_mut() -> &'static mut i32 {
    let cell = GlobalTail_125.get_or_init(|| unsafe { __static_init_GlobalTail_125() });
    &mut (*(cell as *const GlobalTail_125_SyncCell<i32> as *mut GlobalTail_125_SyncCell<i32>)).0
}
pub unsafe fn Stub_PushGlobalPacket_126(
    packet: *const GlobalPacketType,
    address: *const IPXAddressClass,
) {
    (*GlobalQueue_122_get_mut())
        [((*GlobalTail_125_get_mut()) % (64)) as usize] =
        (*packet);
    (*GlobalAddrQueue_123_get_mut())
        [((*GlobalTail_125_get_mut()) % (64)) as usize] =
        (*address);
    (*GlobalTail_125_get_mut()).postfix_inc();
}
pub unsafe fn Stub_ClearGlobalPackets_127() {
    (*GlobalHead_124_get_mut()) = 0;
    (*GlobalTail_125_get_mut()) = 0;
}
pub unsafe fn Stub_PendingGlobalPackets_128() -> i32 {
    return ((*GlobalTail_125_get_mut())
        - (*GlobalHead_124_get_mut()));
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_VersionValue_86_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_VersionValue_86_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_VersionValue_86_SyncCell<T> {}
unsafe impl<T> Send for Stub_VersionValue_86_SyncCell<T> {}

unsafe fn __static_init_Stub_VersionValue_86() -> Stub_VersionValue_86_SyncCell<i32> {
    Stub_VersionValue_86_SyncCell(unsafe {  2 
    })
}

/// The static, initialised exactly once.
pub static Stub_VersionValue_86: std::sync::OnceLock<Stub_VersionValue_86_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_VersionValue_86_get() -> &'static i32 {
    &Stub_VersionValue_86.get_or_init(|| unsafe { __static_init_Stub_VersionValue_86() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_VersionValue_86_get_mut() -> &'static mut i32 {
    let cell = Stub_VersionValue_86.get_or_init(|| unsafe { __static_init_Stub_VersionValue_86() });
    &mut (*(cell as *const Stub_VersionValue_86_SyncCell<i32> as *mut Stub_VersionValue_86_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ReadSettingsCalls_87_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ReadSettingsCalls_87_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ReadSettingsCalls_87_SyncCell<T> {}
unsafe impl<T> Send for Stub_ReadSettingsCalls_87_SyncCell<T> {}

unsafe fn __static_init_Stub_ReadSettingsCalls_87() -> Stub_ReadSettingsCalls_87_SyncCell<i32> {
    Stub_ReadSettingsCalls_87_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_ReadSettingsCalls_87: std::sync::OnceLock<Stub_ReadSettingsCalls_87_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadSettingsCalls_87_get() -> &'static i32 {
    &Stub_ReadSettingsCalls_87.get_or_init(|| unsafe { __static_init_Stub_ReadSettingsCalls_87() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ReadSettingsCalls_87_get_mut() -> &'static mut i32 {
    let cell = Stub_ReadSettingsCalls_87.get_or_init(|| unsafe { __static_init_Stub_ReadSettingsCalls_87() });
    &mut (*(cell as *const Stub_ReadSettingsCalls_87_SyncCell<i32> as *mut Stub_ReadSettingsCalls_87_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_WriteSettingsCalls_88_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_WriteSettingsCalls_88_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_WriteSettingsCalls_88_SyncCell<T> {}
unsafe impl<T> Send for Stub_WriteSettingsCalls_88_SyncCell<T> {}

unsafe fn __static_init_Stub_WriteSettingsCalls_88() -> Stub_WriteSettingsCalls_88_SyncCell<i32> {
    Stub_WriteSettingsCalls_88_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_WriteSettingsCalls_88: std::sync::OnceLock<Stub_WriteSettingsCalls_88_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_WriteSettingsCalls_88_get() -> &'static i32 {
    &Stub_WriteSettingsCalls_88.get_or_init(|| unsafe { __static_init_Stub_WriteSettingsCalls_88() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_WriteSettingsCalls_88_get_mut() -> &'static mut i32 {
    let cell = Stub_WriteSettingsCalls_88.get_or_init(|| unsafe { __static_init_Stub_WriteSettingsCalls_88() });
    &mut (*(cell as *const Stub_WriteSettingsCalls_88_SyncCell<i32> as *mut Stub_WriteSettingsCalls_88_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SpawnWChatResult_89_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SpawnWChatResult_89_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SpawnWChatResult_89_SyncCell<T> {}
unsafe impl<T> Send for Stub_SpawnWChatResult_89_SyncCell<T> {}

unsafe fn __static_init_Stub_SpawnWChatResult_89() -> Stub_SpawnWChatResult_89_SyncCell<i32> {
    Stub_SpawnWChatResult_89_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_SpawnWChatResult_89: std::sync::OnceLock<Stub_SpawnWChatResult_89_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpawnWChatResult_89_get() -> &'static i32 {
    &Stub_SpawnWChatResult_89.get_or_init(|| unsafe { __static_init_Stub_SpawnWChatResult_89() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SpawnWChatResult_89_get_mut() -> &'static mut i32 {
    let cell = Stub_SpawnWChatResult_89.get_or_init(|| unsafe { __static_init_Stub_SpawnWChatResult_89() });
    &mut (*(cell as *const Stub_SpawnWChatResult_89_SyncCell<i32> as *mut Stub_SpawnWChatResult_89_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SendDDECalls_90_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SendDDECalls_90_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SendDDECalls_90_SyncCell<T> {}
unsafe impl<T> Send for Stub_SendDDECalls_90_SyncCell<T> {}

unsafe fn __static_init_Stub_SendDDECalls_90() -> Stub_SendDDECalls_90_SyncCell<i32> {
    Stub_SendDDECalls_90_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_SendDDECalls_90: std::sync::OnceLock<Stub_SendDDECalls_90_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SendDDECalls_90_get() -> &'static i32 {
    &Stub_SendDDECalls_90.get_or_init(|| unsafe { __static_init_Stub_SendDDECalls_90() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SendDDECalls_90_get_mut() -> &'static mut i32 {
    let cell = Stub_SendDDECalls_90.get_or_init(|| unsafe { __static_init_Stub_SendDDECalls_90() });
    &mut (*(cell as *const Stub_SendDDECalls_90_SyncCell<i32> as *mut Stub_SendDDECalls_90_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SendDDEResult_91_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SendDDEResult_91_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SendDDEResult_91_SyncCell<T> {}
unsafe impl<T> Send for Stub_SendDDEResult_91_SyncCell<T> {}

unsafe fn __static_init_Stub_SendDDEResult_91() -> Stub_SendDDEResult_91_SyncCell<i32> {
    Stub_SendDDEResult_91_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static Stub_SendDDEResult_91: std::sync::OnceLock<Stub_SendDDEResult_91_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SendDDEResult_91_get() -> &'static i32 {
    &Stub_SendDDEResult_91.get_or_init(|| unsafe { __static_init_Stub_SendDDEResult_91() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SendDDEResult_91_get_mut() -> &'static mut i32 {
    let cell = Stub_SendDDEResult_91.get_or_init(|| unsafe { __static_init_Stub_SendDDEResult_91() });
    &mut (*(cell as *const Stub_SendDDEResult_91_SyncCell<i32> as *mut Stub_SendDDEResult_91_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MessageBoxCalls_92_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MessageBoxCalls_92_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MessageBoxCalls_92_SyncCell<T> {}
unsafe impl<T> Send for Stub_MessageBoxCalls_92_SyncCell<T> {}

unsafe fn __static_init_Stub_MessageBoxCalls_92() -> Stub_MessageBoxCalls_92_SyncCell<i32> {
    Stub_MessageBoxCalls_92_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_MessageBoxCalls_92: std::sync::OnceLock<Stub_MessageBoxCalls_92_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MessageBoxCalls_92_get() -> &'static i32 {
    &Stub_MessageBoxCalls_92.get_or_init(|| unsafe { __static_init_Stub_MessageBoxCalls_92() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MessageBoxCalls_92_get_mut() -> &'static mut i32 {
    let cell = Stub_MessageBoxCalls_92.get_or_init(|| unsafe { __static_init_Stub_MessageBoxCalls_92() });
    &mut (*(cell as *const Stub_MessageBoxCalls_92_SyncCell<i32> as *mut Stub_MessageBoxCalls_92_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastMessageBoxText_93_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastMessageBoxText_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastMessageBoxText_93_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastMessageBoxText_93_SyncCell<T> {}

unsafe fn __static_init_Stub_LastMessageBoxText_93() -> Stub_LastMessageBoxText_93_SyncCell<i32> {
    Stub_LastMessageBoxText_93_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastMessageBoxText_93: std::sync::OnceLock<Stub_LastMessageBoxText_93_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastMessageBoxText_93_get() -> &'static i32 {
    &Stub_LastMessageBoxText_93.get_or_init(|| unsafe { __static_init_Stub_LastMessageBoxText_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastMessageBoxText_93_get_mut() -> &'static mut i32 {
    let cell = Stub_LastMessageBoxText_93.get_or_init(|| unsafe { __static_init_Stub_LastMessageBoxText_93() });
    &mut (*(cell as *const Stub_LastMessageBoxText_93_SyncCell<i32> as *mut Stub_LastMessageBoxText_93_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastMessageBoxCaption_94_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastMessageBoxCaption_94_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastMessageBoxCaption_94_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastMessageBoxCaption_94_SyncCell<T> {}

unsafe fn __static_init_Stub_LastMessageBoxCaption_94() -> Stub_LastMessageBoxCaption_94_SyncCell<i32> {
    Stub_LastMessageBoxCaption_94_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastMessageBoxCaption_94: std::sync::OnceLock<Stub_LastMessageBoxCaption_94_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastMessageBoxCaption_94_get() -> &'static i32 {
    &Stub_LastMessageBoxCaption_94.get_or_init(|| unsafe { __static_init_Stub_LastMessageBoxCaption_94() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastMessageBoxCaption_94_get_mut() -> &'static mut i32 {
    let cell = Stub_LastMessageBoxCaption_94.get_or_init(|| unsafe { __static_init_Stub_LastMessageBoxCaption_94() });
    &mut (*(cell as *const Stub_LastMessageBoxCaption_94_SyncCell<i32> as *mut Stub_LastMessageBoxCaption_94_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DebugStringCalls_95_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DebugStringCalls_95_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DebugStringCalls_95_SyncCell<T> {}
unsafe impl<T> Send for Stub_DebugStringCalls_95_SyncCell<T> {}

unsafe fn __static_init_Stub_DebugStringCalls_95() -> Stub_DebugStringCalls_95_SyncCell<i32> {
    Stub_DebugStringCalls_95_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_DebugStringCalls_95: std::sync::OnceLock<Stub_DebugStringCalls_95_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DebugStringCalls_95_get() -> &'static i32 {
    &Stub_DebugStringCalls_95.get_or_init(|| unsafe { __static_init_Stub_DebugStringCalls_95() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DebugStringCalls_95_get_mut() -> &'static mut i32 {
    let cell = Stub_DebugStringCalls_95.get_or_init(|| unsafe { __static_init_Stub_DebugStringCalls_95() });
    &mut (*(cell as *const Stub_DebugStringCalls_95_SyncCell<i32> as *mut Stub_DebugStringCalls_95_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastDebugString_96_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastDebugString_96_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastDebugString_96_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastDebugString_96_SyncCell<T> {}

unsafe fn __static_init_Stub_LastDebugString_96() -> Stub_LastDebugString_96_SyncCell<[c_char; 256]> {
    Stub_LastDebugString_96_SyncCell(unsafe {  [(0 as c_char); 256] 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastDebugString_96: std::sync::OnceLock<Stub_LastDebugString_96_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastDebugString_96_get() -> &'static [c_char; 256] {
    &Stub_LastDebugString_96.get_or_init(|| unsafe { __static_init_Stub_LastDebugString_96() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastDebugString_96_get_mut() -> &'static mut [c_char; 256] {
    let cell = Stub_LastDebugString_96.get_or_init(|| unsafe { __static_init_Stub_LastDebugString_96() });
    &mut (*(cell as *const Stub_LastDebugString_96_SyncCell<[c_char; 256]> as *mut Stub_LastDebugString_96_SyncCell<[c_char; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_TextPrintCalls_97_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_TextPrintCalls_97_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_TextPrintCalls_97_SyncCell<T> {}
unsafe impl<T> Send for Stub_TextPrintCalls_97_SyncCell<T> {}

unsafe fn __static_init_Stub_TextPrintCalls_97() -> Stub_TextPrintCalls_97_SyncCell<i32> {
    Stub_TextPrintCalls_97_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_TextPrintCalls_97: std::sync::OnceLock<Stub_TextPrintCalls_97_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_TextPrintCalls_97_get() -> &'static i32 {
    &Stub_TextPrintCalls_97.get_or_init(|| unsafe { __static_init_Stub_TextPrintCalls_97() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_TextPrintCalls_97_get_mut() -> &'static mut i32 {
    let cell = Stub_TextPrintCalls_97.get_or_init(|| unsafe { __static_init_Stub_TextPrintCalls_97() });
    &mut (*(cell as *const Stub_TextPrintCalls_97_SyncCell<i32> as *mut Stub_TextPrintCalls_97_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastPrintText_98_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastPrintText_98_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastPrintText_98_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastPrintText_98_SyncCell<T> {}

unsafe fn __static_init_Stub_LastPrintText_98() -> Stub_LastPrintText_98_SyncCell<[c_char; 256]> {
    Stub_LastPrintText_98_SyncCell(unsafe {  [(0 as c_char); 256] 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastPrintText_98: std::sync::OnceLock<Stub_LastPrintText_98_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintText_98_get() -> &'static [c_char; 256] {
    &Stub_LastPrintText_98.get_or_init(|| unsafe { __static_init_Stub_LastPrintText_98() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintText_98_get_mut() -> &'static mut [c_char; 256] {
    let cell = Stub_LastPrintText_98.get_or_init(|| unsafe { __static_init_Stub_LastPrintText_98() });
    &mut (*(cell as *const Stub_LastPrintText_98_SyncCell<[c_char; 256]> as *mut Stub_LastPrintText_98_SyncCell<[c_char; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastPrintX_99_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastPrintX_99_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastPrintX_99_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastPrintX_99_SyncCell<T> {}

unsafe fn __static_init_Stub_LastPrintX_99() -> Stub_LastPrintX_99_SyncCell<i32> {
    Stub_LastPrintX_99_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastPrintX_99: std::sync::OnceLock<Stub_LastPrintX_99_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintX_99_get() -> &'static i32 {
    &Stub_LastPrintX_99.get_or_init(|| unsafe { __static_init_Stub_LastPrintX_99() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintX_99_get_mut() -> &'static mut i32 {
    let cell = Stub_LastPrintX_99.get_or_init(|| unsafe { __static_init_Stub_LastPrintX_99() });
    &mut (*(cell as *const Stub_LastPrintX_99_SyncCell<i32> as *mut Stub_LastPrintX_99_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastPrintY_100_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastPrintY_100_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastPrintY_100_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastPrintY_100_SyncCell<T> {}

unsafe fn __static_init_Stub_LastPrintY_100() -> Stub_LastPrintY_100_SyncCell<i32> {
    Stub_LastPrintY_100_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastPrintY_100: std::sync::OnceLock<Stub_LastPrintY_100_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintY_100_get() -> &'static i32 {
    &Stub_LastPrintY_100.get_or_init(|| unsafe { __static_init_Stub_LastPrintY_100() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintY_100_get_mut() -> &'static mut i32 {
    let cell = Stub_LastPrintY_100.get_or_init(|| unsafe { __static_init_Stub_LastPrintY_100() });
    &mut (*(cell as *const Stub_LastPrintY_100_SyncCell<i32> as *mut Stub_LastPrintY_100_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastPrintFore_101_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastPrintFore_101_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastPrintFore_101_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastPrintFore_101_SyncCell<T> {}

unsafe fn __static_init_Stub_LastPrintFore_101() -> Stub_LastPrintFore_101_SyncCell<i32> {
    Stub_LastPrintFore_101_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastPrintFore_101: std::sync::OnceLock<Stub_LastPrintFore_101_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintFore_101_get() -> &'static i32 {
    &Stub_LastPrintFore_101.get_or_init(|| unsafe { __static_init_Stub_LastPrintFore_101() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintFore_101_get_mut() -> &'static mut i32 {
    let cell = Stub_LastPrintFore_101.get_or_init(|| unsafe { __static_init_Stub_LastPrintFore_101() });
    &mut (*(cell as *const Stub_LastPrintFore_101_SyncCell<i32> as *mut Stub_LastPrintFore_101_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastPrintBack_102_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastPrintBack_102_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastPrintBack_102_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastPrintBack_102_SyncCell<T> {}

unsafe fn __static_init_Stub_LastPrintBack_102() -> Stub_LastPrintBack_102_SyncCell<i32> {
    Stub_LastPrintBack_102_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastPrintBack_102: std::sync::OnceLock<Stub_LastPrintBack_102_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintBack_102_get() -> &'static i32 {
    &Stub_LastPrintBack_102.get_or_init(|| unsafe { __static_init_Stub_LastPrintBack_102() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintBack_102_get_mut() -> &'static mut i32 {
    let cell = Stub_LastPrintBack_102.get_or_init(|| unsafe { __static_init_Stub_LastPrintBack_102() });
    &mut (*(cell as *const Stub_LastPrintBack_102_SyncCell<i32> as *mut Stub_LastPrintBack_102_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LastPrintFlags_103_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LastPrintFlags_103_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LastPrintFlags_103_SyncCell<T> {}
unsafe impl<T> Send for Stub_LastPrintFlags_103_SyncCell<T> {}

unsafe fn __static_init_Stub_LastPrintFlags_103() -> Stub_LastPrintFlags_103_SyncCell<u16> {
    Stub_LastPrintFlags_103_SyncCell(unsafe {  0_u16 
    })
}

/// The static, initialised exactly once.
pub static Stub_LastPrintFlags_103: std::sync::OnceLock<Stub_LastPrintFlags_103_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintFlags_103_get() -> &'static u16 {
    &Stub_LastPrintFlags_103.get_or_init(|| unsafe { __static_init_Stub_LastPrintFlags_103() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LastPrintFlags_103_get_mut() -> &'static mut u16 {
    let cell = Stub_LastPrintFlags_103.get_or_init(|| unsafe { __static_init_Stub_LastPrintFlags_103() });
    &mut (*(cell as *const Stub_LastPrintFlags_103_SyncCell<u16> as *mut Stub_LastPrintFlags_103_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DialogBoxCalls_104_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DialogBoxCalls_104_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DialogBoxCalls_104_SyncCell<T> {}
unsafe impl<T> Send for Stub_DialogBoxCalls_104_SyncCell<T> {}

unsafe fn __static_init_Stub_DialogBoxCalls_104() -> Stub_DialogBoxCalls_104_SyncCell<i32> {
    Stub_DialogBoxCalls_104_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_DialogBoxCalls_104: std::sync::OnceLock<Stub_DialogBoxCalls_104_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DialogBoxCalls_104_get() -> &'static i32 {
    &Stub_DialogBoxCalls_104.get_or_init(|| unsafe { __static_init_Stub_DialogBoxCalls_104() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DialogBoxCalls_104_get_mut() -> &'static mut i32 {
    let cell = Stub_DialogBoxCalls_104.get_or_init(|| unsafe { __static_init_Stub_DialogBoxCalls_104() });
    &mut (*(cell as *const Stub_DialogBoxCalls_104_SyncCell<i32> as *mut Stub_DialogBoxCalls_104_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_DrawBoxCalls_105_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_DrawBoxCalls_105_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_DrawBoxCalls_105_SyncCell<T> {}
unsafe impl<T> Send for Stub_DrawBoxCalls_105_SyncCell<T> {}

unsafe fn __static_init_Stub_DrawBoxCalls_105() -> Stub_DrawBoxCalls_105_SyncCell<i32> {
    Stub_DrawBoxCalls_105_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_DrawBoxCalls_105: std::sync::OnceLock<Stub_DrawBoxCalls_105_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawBoxCalls_105_get() -> &'static i32 {
    &Stub_DrawBoxCalls_105.get_or_init(|| unsafe { __static_init_Stub_DrawBoxCalls_105() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_DrawBoxCalls_105_get_mut() -> &'static mut i32 {
    let cell = Stub_DrawBoxCalls_105.get_or_init(|| unsafe { __static_init_Stub_DrawBoxCalls_105() });
    &mut (*(cell as *const Stub_DrawBoxCalls_105_SyncCell<i32> as *mut Stub_DrawBoxCalls_105_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_LoadTitleCalls_106_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_LoadTitleCalls_106_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_LoadTitleCalls_106_SyncCell<T> {}
unsafe impl<T> Send for Stub_LoadTitleCalls_106_SyncCell<T> {}

unsafe fn __static_init_Stub_LoadTitleCalls_106() -> Stub_LoadTitleCalls_106_SyncCell<i32> {
    Stub_LoadTitleCalls_106_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_LoadTitleCalls_106: std::sync::OnceLock<Stub_LoadTitleCalls_106_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadTitleCalls_106_get() -> &'static i32 {
    &Stub_LoadTitleCalls_106.get_or_init(|| unsafe { __static_init_Stub_LoadTitleCalls_106() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_LoadTitleCalls_106_get_mut() -> &'static mut i32 {
    let cell = Stub_LoadTitleCalls_106.get_or_init(|| unsafe { __static_init_Stub_LoadTitleCalls_106() });
    &mut (*(cell as *const Stub_LoadTitleCalls_106_SyncCell<i32> as *mut Stub_LoadTitleCalls_106_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetPaletteCalls_107_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetPaletteCalls_107_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetPaletteCalls_107_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetPaletteCalls_107_SyncCell<T> {}

unsafe fn __static_init_Stub_SetPaletteCalls_107() -> Stub_SetPaletteCalls_107_SyncCell<i32> {
    Stub_SetPaletteCalls_107_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetPaletteCalls_107: std::sync::OnceLock<Stub_SetPaletteCalls_107_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetPaletteCalls_107_get() -> &'static i32 {
    &Stub_SetPaletteCalls_107.get_or_init(|| unsafe { __static_init_Stub_SetPaletteCalls_107() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetPaletteCalls_107_get_mut() -> &'static mut i32 {
    let cell = Stub_SetPaletteCalls_107.get_or_init(|| unsafe { __static_init_Stub_SetPaletteCalls_107() });
    &mut (*(cell as *const Stub_SetPaletteCalls_107_SyncCell<i32> as *mut Stub_SetPaletteCalls_107_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_BlitCalls_108_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_BlitCalls_108_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_BlitCalls_108_SyncCell<T> {}
unsafe impl<T> Send for Stub_BlitCalls_108_SyncCell<T> {}

unsafe fn __static_init_Stub_BlitCalls_108() -> Stub_BlitCalls_108_SyncCell<i32> {
    Stub_BlitCalls_108_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_BlitCalls_108: std::sync::OnceLock<Stub_BlitCalls_108_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_BlitCalls_108_get() -> &'static i32 {
    &Stub_BlitCalls_108.get_or_init(|| unsafe { __static_init_Stub_BlitCalls_108() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_BlitCalls_108_get_mut() -> &'static mut i32 {
    let cell = Stub_BlitCalls_108.get_or_init(|| unsafe { __static_init_Stub_BlitCalls_108() });
    &mut (*(cell as *const Stub_BlitCalls_108_SyncCell<i32> as *mut Stub_BlitCalls_108_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_MouseState_109_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_MouseState_109_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_MouseState_109_SyncCell<T> {}
unsafe impl<T> Send for Stub_MouseState_109_SyncCell<T> {}

unsafe fn __static_init_Stub_MouseState_109() -> Stub_MouseState_109_SyncCell<i32> {
    Stub_MouseState_109_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_MouseState_109: std::sync::OnceLock<Stub_MouseState_109_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseState_109_get() -> &'static i32 {
    &Stub_MouseState_109.get_or_init(|| unsafe { __static_init_Stub_MouseState_109() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_MouseState_109_get_mut() -> &'static mut i32 {
    let cell = Stub_MouseState_109.get_or_init(|| unsafe { __static_init_Stub_MouseState_109() });
    &mut (*(cell as *const Stub_MouseState_109_SyncCell<i32> as *mut Stub_MouseState_109_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ShowMouseCalls_110_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ShowMouseCalls_110_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ShowMouseCalls_110_SyncCell<T> {}
unsafe impl<T> Send for Stub_ShowMouseCalls_110_SyncCell<T> {}

unsafe fn __static_init_Stub_ShowMouseCalls_110() -> Stub_ShowMouseCalls_110_SyncCell<i32> {
    Stub_ShowMouseCalls_110_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_ShowMouseCalls_110: std::sync::OnceLock<Stub_ShowMouseCalls_110_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShowMouseCalls_110_get() -> &'static i32 {
    &Stub_ShowMouseCalls_110.get_or_init(|| unsafe { __static_init_Stub_ShowMouseCalls_110() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShowMouseCalls_110_get_mut() -> &'static mut i32 {
    let cell = Stub_ShowMouseCalls_110.get_or_init(|| unsafe { __static_init_Stub_ShowMouseCalls_110() });
    &mut (*(cell as *const Stub_ShowMouseCalls_110_SyncCell<i32> as *mut Stub_ShowMouseCalls_110_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_HideMouseCalls_111_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_HideMouseCalls_111_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_HideMouseCalls_111_SyncCell<T> {}
unsafe impl<T> Send for Stub_HideMouseCalls_111_SyncCell<T> {}

unsafe fn __static_init_Stub_HideMouseCalls_111() -> Stub_HideMouseCalls_111_SyncCell<i32> {
    Stub_HideMouseCalls_111_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_HideMouseCalls_111: std::sync::OnceLock<Stub_HideMouseCalls_111_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_HideMouseCalls_111_get() -> &'static i32 {
    &Stub_HideMouseCalls_111.get_or_init(|| unsafe { __static_init_Stub_HideMouseCalls_111() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_HideMouseCalls_111_get_mut() -> &'static mut i32 {
    let cell = Stub_HideMouseCalls_111.get_or_init(|| unsafe { __static_init_Stub_HideMouseCalls_111() });
    &mut (*(cell as *const Stub_HideMouseCalls_111_SyncCell<i32> as *mut Stub_HideMouseCalls_111_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FocusChecks_112_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FocusChecks_112_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FocusChecks_112_SyncCell<T> {}
unsafe impl<T> Send for Stub_FocusChecks_112_SyncCell<T> {}

unsafe fn __static_init_Stub_FocusChecks_112() -> Stub_FocusChecks_112_SyncCell<i32> {
    Stub_FocusChecks_112_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_FocusChecks_112: std::sync::OnceLock<Stub_FocusChecks_112_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FocusChecks_112_get() -> &'static i32 {
    &Stub_FocusChecks_112.get_or_init(|| unsafe { __static_init_Stub_FocusChecks_112() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FocusChecks_112_get_mut() -> &'static mut i32 {
    let cell = Stub_FocusChecks_112.get_or_init(|| unsafe { __static_init_Stub_FocusChecks_112() });
    &mut (*(cell as *const Stub_FocusChecks_112_SyncCell<i32> as *mut Stub_FocusChecks_112_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_FocusAfterChecks_113_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_FocusAfterChecks_113_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_FocusAfterChecks_113_SyncCell<T> {}
unsafe impl<T> Send for Stub_FocusAfterChecks_113_SyncCell<T> {}

unsafe fn __static_init_Stub_FocusAfterChecks_113() -> Stub_FocusAfterChecks_113_SyncCell<i32> {
    Stub_FocusAfterChecks_113_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_FocusAfterChecks_113: std::sync::OnceLock<Stub_FocusAfterChecks_113_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_FocusAfterChecks_113_get() -> &'static i32 {
    &Stub_FocusAfterChecks_113.get_or_init(|| unsafe { __static_init_Stub_FocusAfterChecks_113() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_FocusAfterChecks_113_get_mut() -> &'static mut i32 {
    let cell = Stub_FocusAfterChecks_113.get_or_init(|| unsafe { __static_init_Stub_FocusAfterChecks_113() });
    &mut (*(cell as *const Stub_FocusAfterChecks_113_SyncCell<i32> as *mut Stub_FocusAfterChecks_113_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_ShowWindowCalls_114_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_ShowWindowCalls_114_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_ShowWindowCalls_114_SyncCell<T> {}
unsafe impl<T> Send for Stub_ShowWindowCalls_114_SyncCell<T> {}

unsafe fn __static_init_Stub_ShowWindowCalls_114() -> Stub_ShowWindowCalls_114_SyncCell<i32> {
    Stub_ShowWindowCalls_114_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_ShowWindowCalls_114: std::sync::OnceLock<Stub_ShowWindowCalls_114_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShowWindowCalls_114_get() -> &'static i32 {
    &Stub_ShowWindowCalls_114.get_or_init(|| unsafe { __static_init_Stub_ShowWindowCalls_114() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_ShowWindowCalls_114_get_mut() -> &'static mut i32 {
    let cell = Stub_ShowWindowCalls_114.get_or_init(|| unsafe { __static_init_Stub_ShowWindowCalls_114() });
    &mut (*(cell as *const Stub_ShowWindowCalls_114_SyncCell<i32> as *mut Stub_ShowWindowCalls_114_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TheirProcessTime_74_SyncCell<T>(T);
impl<T> std::ops::Deref for TheirProcessTime_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TheirProcessTime_74_SyncCell<T> {}
unsafe impl<T> Send for TheirProcessTime_74_SyncCell<T> {}

unsafe fn __static_init_TheirProcessTime_74() -> TheirProcessTime_74_SyncCell<[i32; 5]> {
    TheirProcessTime_74_SyncCell(unsafe {  [0_i32; 5] 
    })
}

/// The static, initialised exactly once.
pub static TheirProcessTime_74: std::sync::OnceLock<TheirProcessTime_74_SyncCell<[i32; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TheirProcessTime_74_get() -> &'static [i32; 5] {
    &TheirProcessTime_74.get_or_init(|| unsafe { __static_init_TheirProcessTime_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TheirProcessTime_74_get_mut() -> &'static mut [i32; 5] {
    let cell = TheirProcessTime_74.get_or_init(|| unsafe { __static_init_TheirProcessTime_74() });
    &mut (*(cell as *const TheirProcessTime_74_SyncCell<[i32; 5]> as *mut TheirProcessTime_74_SyncCell<[i32; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BuildLevel_75_SyncCell<T>(T);
impl<T> std::ops::Deref for BuildLevel_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BuildLevel_75_SyncCell<T> {}
unsafe impl<T> Send for BuildLevel_75_SyncCell<T> {}

unsafe fn __static_init_BuildLevel_75() -> BuildLevel_75_SyncCell<u32> {
    BuildLevel_75_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static BuildLevel_75: std::sync::OnceLock<BuildLevel_75_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_75_get() -> &'static u32 {
    &BuildLevel_75.get_or_init(|| unsafe { __static_init_BuildLevel_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BuildLevel_75_get_mut() -> &'static mut u32 {
    let cell = BuildLevel_75.get_or_init(|| unsafe { __static_init_BuildLevel_75() });
    &mut (*(cell as *const BuildLevel_75_SyncCell<u32> as *mut BuildLevel_75_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Seed_76_SyncCell<T>(T);
impl<T> std::ops::Deref for Seed_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Seed_76_SyncCell<T> {}
unsafe impl<T> Send for Seed_76_SyncCell<T> {}

unsafe fn __static_init_Seed_76() -> Seed_76_SyncCell<i32> {
    Seed_76_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Seed_76: std::sync::OnceLock<Seed_76_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Seed_76_get() -> &'static i32 {
    &Seed_76.get_or_init(|| unsafe { __static_init_Seed_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Seed_76_get_mut() -> &'static mut i32 {
    let cell = Seed_76.get_or_init(|| unsafe { __static_init_Seed_76() });
    &mut (*(cell as *const Seed_76_SyncCell<i32> as *mut Seed_76_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CustomSeed_77_SyncCell<T>(T);
impl<T> std::ops::Deref for CustomSeed_77_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CustomSeed_77_SyncCell<T> {}
unsafe impl<T> Send for CustomSeed_77_SyncCell<T> {}

unsafe fn __static_init_CustomSeed_77() -> CustomSeed_77_SyncCell<i32> {
    CustomSeed_77_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static CustomSeed_77: std::sync::OnceLock<CustomSeed_77_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_77_get() -> &'static i32 {
    &CustomSeed_77.get_or_init(|| unsafe { __static_init_CustomSeed_77() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CustomSeed_77_get_mut() -> &'static mut i32 {
    let cell = CustomSeed_77.get_or_init(|| unsafe { __static_init_CustomSeed_77() });
    &mut (*(cell as *const CustomSeed_77_SyncCell<i32> as *mut CustomSeed_77_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMax_78_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMax_78_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMax_78_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMax_78_SyncCell<T> {}

unsafe fn __static_init_MPlayerMax_78() -> MPlayerMax_78_SyncCell<i32> {
    MPlayerMax_78_SyncCell(unsafe {  6 
    })
}

/// The static, initialised exactly once.
pub static MPlayerMax_78: std::sync::OnceLock<MPlayerMax_78_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_78_get() -> &'static i32 {
    &MPlayerMax_78.get_or_init(|| unsafe { __static_init_MPlayerMax_78() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMax_78_get_mut() -> &'static mut i32 {
    let cell = MPlayerMax_78.get_or_init(|| unsafe { __static_init_MPlayerMax_78() });
    &mut (*(cell as *const MPlayerMax_78_SyncCell<i32> as *mut MPlayerMax_78_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameStatisticsPacketSent_79_SyncCell<T>(T);
impl<T> std::ops::Deref for GameStatisticsPacketSent_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameStatisticsPacketSent_79_SyncCell<T> {}
unsafe impl<T> Send for GameStatisticsPacketSent_79_SyncCell<T> {}

unsafe fn __static_init_GameStatisticsPacketSent_79() -> GameStatisticsPacketSent_79_SyncCell<bool> {
    GameStatisticsPacketSent_79_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static GameStatisticsPacketSent_79: std::sync::OnceLock<GameStatisticsPacketSent_79_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameStatisticsPacketSent_79_get() -> &'static bool {
    &GameStatisticsPacketSent_79.get_or_init(|| unsafe { __static_init_GameStatisticsPacketSent_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameStatisticsPacketSent_79_get_mut() -> &'static mut bool {
    let cell = GameStatisticsPacketSent_79.get_or_init(|| unsafe { __static_init_GameStatisticsPacketSent_79() });
    &mut (*(cell as *const GameStatisticsPacketSent_79_SyncCell<bool> as *mut GameStatisticsPacketSent_79_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Stub_SetForegroundCalls_115_SyncCell<T>(T);
impl<T> std::ops::Deref for Stub_SetForegroundCalls_115_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Stub_SetForegroundCalls_115_SyncCell<T> {}
unsafe impl<T> Send for Stub_SetForegroundCalls_115_SyncCell<T> {}

unsafe fn __static_init_Stub_SetForegroundCalls_115() -> Stub_SetForegroundCalls_115_SyncCell<i32> {
    Stub_SetForegroundCalls_115_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static Stub_SetForegroundCalls_115: std::sync::OnceLock<Stub_SetForegroundCalls_115_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetForegroundCalls_115_get() -> &'static i32 {
    &Stub_SetForegroundCalls_115.get_or_init(|| unsafe { __static_init_Stub_SetForegroundCalls_115() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Stub_SetForegroundCalls_115_get_mut() -> &'static mut i32 {
    let cell = Stub_SetForegroundCalls_115.get_or_init(|| unsafe { __static_init_Stub_SetForegroundCalls_115() });
    &mut (*(cell as *const Stub_SetForegroundCalls_115_SyncCell<i32> as *mut Stub_SetForegroundCalls_115_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteStorage_129_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteStorage_129_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteStorage_129_SyncCell<T> {}
unsafe impl<T> Send for PaletteStorage_129_SyncCell<T> {}

unsafe fn __static_init_PaletteStorage_129() -> PaletteStorage_129_SyncCell<[u8; 768]> {
    PaletteStorage_129_SyncCell(unsafe {  [0_u8; 768] 
    })
}

/// The static, initialised exactly once.
pub static PaletteStorage_129: std::sync::OnceLock<PaletteStorage_129_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteStorage_129_get() -> &'static [u8; 768] {
    &PaletteStorage_129.get_or_init(|| unsafe { __static_init_PaletteStorage_129() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteStorage_129_get_mut() -> &'static mut [u8; 768] {
    let cell = PaletteStorage_129.get_or_init(|| unsafe { __static_init_PaletteStorage_129() });
    &mut (*(cell as *const PaletteStorage_129_SyncCell<[u8; 768]> as *mut PaletteStorage_129_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ipx_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Ipx_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ipx_29_SyncCell<T> {}
unsafe impl<T> Send for Ipx_29_SyncCell<T> {}

unsafe fn __static_init_Ipx_29() -> Ipx_29_SyncCell<IPXManagerClass> {
    Ipx_29_SyncCell(unsafe { 
    {
        let mut __v: IPXManagerClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Ipx_29: std::sync::OnceLock<Ipx_29_SyncCell<IPXManagerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ipx_29_get() -> &'static IPXManagerClass {
    &Ipx_29.get_or_init(|| unsafe { __static_init_Ipx_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ipx_29_get_mut() -> &'static mut IPXManagerClass {
    let cell = Ipx_29.get_or_init(|| unsafe { __static_init_Ipx_29() });
    &mut (*(cell as *const Ipx_29_SyncCell<IPXManagerClass> as *mut Ipx_29_SyncCell<IPXManagerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Winsock_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Winsock_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Winsock_30_SyncCell<T> {}
unsafe impl<T> Send for Winsock_30_SyncCell<T> {}

unsafe fn __static_init_Winsock_30() -> Winsock_30_SyncCell<TcpipManagerClass> {
    Winsock_30_SyncCell(unsafe { 
        {
            let mut __v: TcpipManagerClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Winsock_30: std::sync::OnceLock<Winsock_30_SyncCell<TcpipManagerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Winsock_30_get() -> &'static TcpipManagerClass {
    &Winsock_30.get_or_init(|| unsafe { __static_init_Winsock_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Winsock_30_get_mut() -> &'static mut TcpipManagerClass {
    let cell = Winsock_30.get_or_init(|| unsafe { __static_init_Winsock_30() });
    &mut (*(cell as *const Winsock_30_SyncCell<TcpipManagerClass> as *mut Winsock_30_SyncCell<TcpipManagerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDEServer_32_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_32_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_32_SyncCell<T> {}

unsafe fn __static_init_DDEServer_32() -> DDEServer_32_SyncCell<DDEServerClass> {
    DDEServer_32_SyncCell(unsafe { 
        {
            let mut __v: DDEServerClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DDEServer_32: std::sync::OnceLock<DDEServer_32_SyncCell<DDEServerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_32_get() -> &'static DDEServerClass {
    &DDEServer_32.get_or_init(|| unsafe { __static_init_DDEServer_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_32_get_mut() -> &'static mut DDEServerClass {
    let cell = DDEServer_32.get_or_init(|| unsafe { __static_init_DDEServer_32() });
    &mut (*(cell as *const DDEServer_32_SyncCell<DDEServerClass> as *mut DDEServer_32_SyncCell<DDEServerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_17_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_17_SyncCell<T> {}
unsafe impl<T> Send for TickCount_17_SyncCell<T> {}

unsafe fn __static_init_TickCount_17() -> TickCount_17_SyncCell<TimerClass> {
    TickCount_17_SyncCell(unsafe { 
        {
            let mut __v: TimerClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TickCount_17: std::sync::OnceLock<TickCount_17_SyncCell<TimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_17_get() -> &'static TimerClass {
    &TickCount_17.get_or_init(|| unsafe { __static_init_TickCount_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_17_get_mut() -> &'static mut TimerClass {
    let cell = TickCount_17.get_or_init(|| unsafe { __static_init_TickCount_17() });
    &mut (*(cell as *const TickCount_17_SyncCell<TimerClass> as *mut TickCount_17_SyncCell<TimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Special_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Special_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Special_36_SyncCell<T> {}
unsafe impl<T> Send for Special_36_SyncCell<T> {}

unsafe fn __static_init_Special_36() -> Special_36_SyncCell<SpecialClass> {
    Special_36_SyncCell(unsafe { 
        {
            let mut __v: SpecialClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Special_36: std::sync::OnceLock<Special_36_SyncCell<SpecialClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Special_36_get() -> &'static SpecialClass {
    &Special_36.get_or_init(|| unsafe { __static_init_Special_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Special_36_get_mut() -> &'static mut SpecialClass {
    let cell = Special_36.get_or_init(|| unsafe { __static_init_Special_36() });
    &mut (*(cell as *const Special_36_SyncCell<SpecialClass> as *mut Special_36_SyncCell<SpecialClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_33_SyncCell<T> {}
unsafe impl<T> Send for Options_33_SyncCell<T> {}

unsafe fn __static_init_Options_33() -> Options_33_SyncCell<GameOptionsClass> {
    Options_33_SyncCell(unsafe { 
        {
            let mut __v: GameOptionsClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Options_33: std::sync::OnceLock<Options_33_SyncCell<GameOptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_33_get() -> &'static GameOptionsClass {
    &Options_33.get_or_init(|| unsafe { __static_init_Options_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_33_get_mut() -> &'static mut GameOptionsClass {
    let cell = Options_33.get_or_init(|| unsafe { __static_init_Options_33() });
    &mut (*(cell as *const Options_33_SyncCell<GameOptionsClass> as *mut Options_33_SyncCell<GameOptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_34_SyncCell<T> {}
unsafe impl<T> Send for Map_34_SyncCell<T> {}

unsafe fn __static_init_Map_34() -> Map_34_SyncCell<MapClass> {
    Map_34_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_34: std::sync::OnceLock<Map_34_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_34_get() -> &'static MapClass {
    &Map_34.get_or_init(|| unsafe { __static_init_Map_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_34_get_mut() -> &'static mut MapClass {
    let cell = Map_34.get_or_init(|| unsafe { __static_init_Map_34() });
    &mut (*(cell as *const Map_34_SyncCell<MapClass> as *mut Map_34_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Messages_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Messages_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Messages_35_SyncCell<T> {}
unsafe impl<T> Send for Messages_35_SyncCell<T> {}

unsafe fn __static_init_Messages_35() -> Messages_35_SyncCell<MessageListClass> {
    Messages_35_SyncCell(unsafe { 
        {
            let mut __v: MessageListClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Messages_35: std::sync::OnceLock<Messages_35_SyncCell<MessageListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Messages_35_get() -> &'static MessageListClass {
    &Messages_35.get_or_init(|| unsafe { __static_init_Messages_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Messages_35_get_mut() -> &'static mut MessageListClass {
    let cell = Messages_35.get_or_init(|| unsafe { __static_init_Messages_35() });
    &mut (*(cell as *const Messages_35_SyncCell<MessageListClass> as *mut Messages_35_SyncCell<MessageListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_18_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_18_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_18() -> SeenBuff_18_SyncCell<GraphicViewPortClass> {
    SeenBuff_18_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_18: std::sync::OnceLock<SeenBuff_18_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_18_get() -> &'static GraphicViewPortClass {
    &SeenBuff_18.get_or_init(|| unsafe { __static_init_SeenBuff_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_18_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_18.get_or_init(|| unsafe { __static_init_SeenBuff_18() });
    &mut (*(cell as *const SeenBuff_18_SyncCell<GraphicViewPortClass> as *mut SeenBuff_18_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_19_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_19_SyncCell<T> {}
unsafe impl<T> Send for HidPage_19_SyncCell<T> {}

unsafe fn __static_init_HidPage_19() -> HidPage_19_SyncCell<GraphicViewPortClass> {
    HidPage_19_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_19: std::sync::OnceLock<HidPage_19_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_19_get() -> &'static GraphicViewPortClass {
    &HidPage_19.get_or_init(|| unsafe { __static_init_HidPage_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_19_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = HidPage_19.get_or_init(|| unsafe { __static_init_HidPage_19() });
    &mut (*(cell as *const HidPage_19_SyncCell<GraphicViewPortClass> as *mut HidPage_19_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_20_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_20_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_20_SyncCell<T> {}

unsafe fn __static_init_LogicPage_20() -> LogicPage_20_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_20_SyncCell(unsafe { 
        (&raw mut (*SeenBuff_18_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_20: std::sync::OnceLock<LogicPage_20_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_20_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_20.get_or_init(|| unsafe { __static_init_LogicPage_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_20_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_20.get_or_init(|| unsafe { __static_init_LogicPage_20() });
    &mut (*(cell as *const LogicPage_20_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_20_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_21_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_21_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_21_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_21() -> AllSurfaces_21_SyncCell<AllSurfacesClass> {
    AllSurfaces_21_SyncCell(unsafe { 
        {
            let mut __v: AllSurfacesClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_21: std::sync::OnceLock<AllSurfaces_21_SyncCell<AllSurfacesClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_21_get() -> &'static AllSurfacesClass {
    &AllSurfaces_21.get_or_init(|| unsafe { __static_init_AllSurfaces_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_21_get_mut() -> &'static mut AllSurfacesClass {
    let cell = AllSurfaces_21.get_or_init(|| unsafe { __static_init_AllSurfaces_21() });
    &mut (*(cell as *const AllSurfaces_21_SyncCell<AllSurfacesClass> as *mut AllSurfaces_21_SyncCell<AllSurfacesClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Palette_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Palette_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Palette_22_SyncCell<T> {}
unsafe impl<T> Send for Palette_22_SyncCell<T> {}

unsafe fn __static_init_Palette_22() -> Palette_22_SyncCell<*mut u8> {
    Palette_22_SyncCell(unsafe { 
    (*PaletteStorage_129_get_mut()).as_mut_ptr()

    })
}

/// The static, initialised exactly once.
pub static Palette_22: std::sync::OnceLock<Palette_22_SyncCell<*mut u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Palette_22_get() -> &'static *mut u8 {
    &Palette_22.get_or_init(|| unsafe { __static_init_Palette_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Palette_22_get_mut() -> &'static mut *mut u8 {
    let cell = Palette_22.get_or_init(|| unsafe { __static_init_Palette_22() });
    &mut (*(cell as *const Palette_22_SyncCell<*mut u8> as *mut Palette_22_SyncCell<*mut u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardStorage_130_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardStorage_130_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardStorage_130_SyncCell<T> {}
unsafe impl<T> Send for KeyboardStorage_130_SyncCell<T> {}

unsafe fn __static_init_KeyboardStorage_130() -> KeyboardStorage_130_SyncCell<WWKeyboardClass> {
    KeyboardStorage_130_SyncCell(unsafe { 
        {
            let mut __v: WWKeyboardClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static KeyboardStorage_130: std::sync::OnceLock<KeyboardStorage_130_SyncCell<WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardStorage_130_get() -> &'static WWKeyboardClass {
    &KeyboardStorage_130.get_or_init(|| unsafe { __static_init_KeyboardStorage_130() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardStorage_130_get_mut() -> &'static mut WWKeyboardClass {
    let cell = KeyboardStorage_130.get_or_init(|| unsafe { __static_init_KeyboardStorage_130() });
    &mut (*(cell as *const KeyboardStorage_130_SyncCell<WWKeyboardClass> as *mut KeyboardStorage_130_SyncCell<WWKeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_25_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_25_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_25_SyncCell<T> {}

unsafe fn __static_init__Kbd_25() -> _Kbd_25_SyncCell<*mut WWKeyboardClass> {
    _Kbd_25_SyncCell(unsafe { 
        (&raw mut (*KeyboardStorage_130_get_mut())
            as *mut WWKeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static _Kbd_25: std::sync::OnceLock<_Kbd_25_SyncCell<*mut WWKeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_25_get() -> &'static *mut WWKeyboardClass {
    &_Kbd_25.get_or_init(|| unsafe { __static_init__Kbd_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_25_get_mut() -> &'static mut *mut WWKeyboardClass {
    let cell = _Kbd_25.get_or_init(|| unsafe { __static_init__Kbd_25() });
    &mut (*(cell as *const _Kbd_25_SyncCell<*mut WWKeyboardClass> as *mut _Kbd_25_SyncCell<*mut WWKeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameInFocus_26_SyncCell<T>(T);
impl<T> std::ops::Deref for GameInFocus_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameInFocus_26_SyncCell<T> {}
unsafe impl<T> Send for GameInFocus_26_SyncCell<T> {}

unsafe fn __static_init_GameInFocus_26() -> GameInFocus_26_SyncCell<bool> {
    GameInFocus_26_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static GameInFocus_26: std::sync::OnceLock<GameInFocus_26_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_26_get() -> &'static bool {
    &GameInFocus_26.get_or_init(|| unsafe { __static_init_GameInFocus_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_26_get_mut() -> &'static mut bool {
    let cell = GameInFocus_26.get_or_init(|| unsafe { __static_init_GameInFocus_26() });
    &mut (*(cell as *const GameInFocus_26_SyncCell<bool> as *mut GameInFocus_26_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InMainLoop_27_SyncCell<T>(T);
impl<T> std::ops::Deref for InMainLoop_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InMainLoop_27_SyncCell<T> {}
unsafe impl<T> Send for InMainLoop_27_SyncCell<T> {}

unsafe fn __static_init_InMainLoop_27() -> InMainLoop_27_SyncCell<bool> {
    InMainLoop_27_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static InMainLoop_27: std::sync::OnceLock<InMainLoop_27_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InMainLoop_27_get() -> &'static bool {
    &InMainLoop_27.get_or_init(|| unsafe { __static_init_InMainLoop_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InMainLoop_27_get_mut() -> &'static mut bool {
    let cell = InMainLoop_27.get_or_init(|| unsafe { __static_init_InMainLoop_27() });
    &mut (*(cell as *const InMainLoop_27_SyncCell<bool> as *mut InMainLoop_27_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MainWindow_28_SyncCell<T>(T);
impl<T> std::ops::Deref for MainWindow_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MainWindow_28_SyncCell<T> {}
unsafe impl<T> Send for MainWindow_28_SyncCell<T> {}

unsafe fn __static_init_MainWindow_28() -> MainWindow_28_SyncCell<*mut c_void> {
    MainWindow_28_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MainWindow_28: std::sync::OnceLock<MainWindow_28_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_28_get() -> &'static *mut c_void {
    &MainWindow_28.get_or_init(|| unsafe { __static_init_MainWindow_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MainWindow_28_get_mut() -> &'static mut *mut c_void {
    let cell = MainWindow_28.get_or_init(|| unsafe { __static_init_MainWindow_28() });
    &mut (*(cell as *const MainWindow_28_SyncCell<*mut c_void> as *mut MainWindow_28_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameToPlay_37_SyncCell<T>(T);
impl<T> std::ops::Deref for GameToPlay_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameToPlay_37_SyncCell<T> {}
unsafe impl<T> Send for GameToPlay_37_SyncCell<T> {}

unsafe fn __static_init_GameToPlay_37() -> GameToPlay_37_SyncCell<GameEnum> {
    GameToPlay_37_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static GameToPlay_37: std::sync::OnceLock<GameToPlay_37_SyncCell<GameEnum>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_37_get() -> &'static GameEnum {
    &GameToPlay_37.get_or_init(|| unsafe { __static_init_GameToPlay_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameToPlay_37_get_mut() -> &'static mut GameEnum {
    let cell = GameToPlay_37.get_or_init(|| unsafe { __static_init_GameToPlay_37() });
    &mut (*(cell as *const GameToPlay_37_SyncCell<GameEnum> as *mut GameToPlay_37_SyncCell<GameEnum>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scenario_38_SyncCell<T>(T);
impl<T> std::ops::Deref for Scenario_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scenario_38_SyncCell<T> {}
unsafe impl<T> Send for Scenario_38_SyncCell<T> {}

unsafe fn __static_init_Scenario_38() -> Scenario_38_SyncCell<u32> {
    Scenario_38_SyncCell(unsafe {  0_u32 
    })
}

/// The static, initialised exactly once.
pub static Scenario_38: std::sync::OnceLock<Scenario_38_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scenario_38_get() -> &'static u32 {
    &Scenario_38.get_or_init(|| unsafe { __static_init_Scenario_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scenario_38_get_mut() -> &'static mut u32 {
    let cell = Scenario_38.get_or_init(|| unsafe { __static_init_Scenario_38() });
    &mut (*(cell as *const Scenario_38_SyncCell<u32> as *mut Scenario_38_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioIdx_39_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioIdx_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioIdx_39_SyncCell<T> {}
unsafe impl<T> Send for ScenarioIdx_39_SyncCell<T> {}

unsafe fn __static_init_ScenarioIdx_39() -> ScenarioIdx_39_SyncCell<i32> {
    ScenarioIdx_39_SyncCell(unsafe {  -1_i32 
    })
}

/// The static, initialised exactly once.
pub static ScenarioIdx_39: std::sync::OnceLock<ScenarioIdx_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioIdx_39_get() -> &'static i32 {
    &ScenarioIdx_39.get_or_init(|| unsafe { __static_init_ScenarioIdx_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioIdx_39_get_mut() -> &'static mut i32 {
    let cell = ScenarioIdx_39.get_or_init(|| unsafe { __static_init_ScenarioIdx_39() });
    &mut (*(cell as *const ScenarioIdx_39_SyncCell<i32> as *mut ScenarioIdx_39_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsV107_40_SyncCell<T>(T);
impl<T> std::ops::Deref for IsV107_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsV107_40_SyncCell<T> {}
unsafe impl<T> Send for IsV107_40_SyncCell<T> {}

unsafe fn __static_init_IsV107_40() -> IsV107_40_SyncCell<bool> {
    IsV107_40_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsV107_40: std::sync::OnceLock<IsV107_40_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsV107_40_get() -> &'static bool {
    &IsV107_40.get_or_init(|| unsafe { __static_init_IsV107_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsV107_40_get_mut() -> &'static mut bool {
    let cell = IsV107_40.get_or_init(|| unsafe { __static_init_IsV107_40() });
    &mut (*(cell as *const IsV107_40_SyncCell<bool> as *mut IsV107_40_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetOpen_41_SyncCell<T>(T);
impl<T> std::ops::Deref for NetOpen_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetOpen_41_SyncCell<T> {}
unsafe impl<T> Send for NetOpen_41_SyncCell<T> {}

unsafe fn __static_init_NetOpen_41() -> NetOpen_41_SyncCell<bool> {
    NetOpen_41_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NetOpen_41: std::sync::OnceLock<NetOpen_41_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetOpen_41_get() -> &'static bool {
    &NetOpen_41.get_or_init(|| unsafe { __static_init_NetOpen_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetOpen_41_get_mut() -> &'static mut bool {
    let cell = NetOpen_41.get_or_init(|| unsafe { __static_init_NetOpen_41() });
    &mut (*(cell as *const NetOpen_41_SyncCell<bool> as *mut NetOpen_41_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NetStealth_42_SyncCell<T>(T);
impl<T> std::ops::Deref for NetStealth_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NetStealth_42_SyncCell<T> {}
unsafe impl<T> Send for NetStealth_42_SyncCell<T> {}

unsafe fn __static_init_NetStealth_42() -> NetStealth_42_SyncCell<bool> {
    NetStealth_42_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NetStealth_42: std::sync::OnceLock<NetStealth_42_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NetStealth_42_get() -> &'static bool {
    &NetStealth_42.get_or_init(|| unsafe { __static_init_NetStealth_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NetStealth_42_get_mut() -> &'static mut bool {
    let cell = NetStealth_42.get_or_init(|| unsafe { __static_init_NetStealth_42() });
    &mut (*(cell as *const NetStealth_42_SyncCell<bool> as *mut NetStealth_42_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsBridge_43_SyncCell<T>(T);
impl<T> std::ops::Deref for IsBridge_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsBridge_43_SyncCell<T> {}
unsafe impl<T> Send for IsBridge_43_SyncCell<T> {}

unsafe fn __static_init_IsBridge_43() -> IsBridge_43_SyncCell<i32> {
    IsBridge_43_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static IsBridge_43: std::sync::OnceLock<IsBridge_43_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsBridge_43_get() -> &'static i32 {
    &IsBridge_43.get_or_init(|| unsafe { __static_init_IsBridge_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsBridge_43_get_mut() -> &'static mut i32 {
    let cell = IsBridge_43.get_or_init(|| unsafe { __static_init_IsBridge_43() });
    &mut (*(cell as *const IsBridge_43_SyncCell<i32> as *mut IsBridge_43_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BridgeNet_44_SyncCell<T>(T);
impl<T> std::ops::Deref for BridgeNet_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BridgeNet_44_SyncCell<T> {}
unsafe impl<T> Send for BridgeNet_44_SyncCell<T> {}

unsafe fn __static_init_BridgeNet_44() -> BridgeNet_44_SyncCell<IPXAddressClass> {
    BridgeNet_44_SyncCell(unsafe { 
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static BridgeNet_44: std::sync::OnceLock<BridgeNet_44_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BridgeNet_44_get() -> &'static IPXAddressClass {
    &BridgeNet_44.get_or_init(|| unsafe { __static_init_BridgeNet_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BridgeNet_44_get_mut() -> &'static mut IPXAddressClass {
    let cell = BridgeNet_44.get_or_init(|| unsafe { __static_init_BridgeNet_44() });
    &mut (*(cell as *const BridgeNet_44_SyncCell<IPXAddressClass> as *mut BridgeNet_44_SyncCell<IPXAddressClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MetaPacket_45_SyncCell<T>(T);
impl<T> std::ops::Deref for MetaPacket_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MetaPacket_45_SyncCell<T> {}
unsafe impl<T> Send for MetaPacket_45_SyncCell<T> {}

unsafe fn __static_init_MetaPacket_45() -> MetaPacket_45_SyncCell<*mut c_char> {
    MetaPacket_45_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static MetaPacket_45: std::sync::OnceLock<MetaPacket_45_SyncCell<*mut c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MetaPacket_45_get() -> &'static *mut c_char {
    &MetaPacket_45.get_or_init(|| unsafe { __static_init_MetaPacket_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MetaPacket_45_get_mut() -> &'static mut *mut c_char {
    let cell = MetaPacket_45.get_or_init(|| unsafe { __static_init_MetaPacket_45() });
    &mut (*(cell as *const MetaPacket_45_SyncCell<*mut c_char> as *mut MetaPacket_45_SyncCell<*mut c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MetaSize_46_SyncCell<T>(T);
impl<T> std::ops::Deref for MetaSize_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MetaSize_46_SyncCell<T> {}
unsafe impl<T> Send for MetaSize_46_SyncCell<T> {}

unsafe fn __static_init_MetaSize_46() -> MetaSize_46_SyncCell<i32> {
    MetaSize_46_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MetaSize_46: std::sync::OnceLock<MetaSize_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MetaSize_46_get() -> &'static i32 {
    &MetaSize_46.get_or_init(|| unsafe { __static_init_MetaSize_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MetaSize_46_get_mut() -> &'static mut i32 {
    let cell = MetaSize_46.get_or_init(|| unsafe { __static_init_MetaSize_46() });
    &mut (*(cell as *const MetaSize_46_SyncCell<i32> as *mut MetaSize_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GPacket_47_SyncCell<T>(T);
impl<T> std::ops::Deref for GPacket_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GPacket_47_SyncCell<T> {}
unsafe impl<T> Send for GPacket_47_SyncCell<T> {}

unsafe fn __static_init_GPacket_47() -> GPacket_47_SyncCell<GlobalPacketType> {
    GPacket_47_SyncCell(unsafe { 
        {
            let mut __v: GlobalPacketType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GPacket_47: std::sync::OnceLock<GPacket_47_SyncCell<GlobalPacketType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GPacket_47_get() -> &'static GlobalPacketType {
    &GPacket_47.get_or_init(|| unsafe { __static_init_GPacket_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GPacket_47_get_mut() -> &'static mut GlobalPacketType {
    let cell = GPacket_47.get_or_init(|| unsafe { __static_init_GPacket_47() });
    &mut (*(cell as *const GPacket_47_SyncCell<GlobalPacketType> as *mut GPacket_47_SyncCell<GlobalPacketType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GPacketlen_48_SyncCell<T>(T);
impl<T> std::ops::Deref for GPacketlen_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GPacketlen_48_SyncCell<T> {}
unsafe impl<T> Send for GPacketlen_48_SyncCell<T> {}

unsafe fn __static_init_GPacketlen_48() -> GPacketlen_48_SyncCell<i32> {
    GPacketlen_48_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static GPacketlen_48: std::sync::OnceLock<GPacketlen_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GPacketlen_48_get() -> &'static i32 {
    &GPacketlen_48.get_or_init(|| unsafe { __static_init_GPacketlen_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GPacketlen_48_get_mut() -> &'static mut i32 {
    let cell = GPacketlen_48.get_or_init(|| unsafe { __static_init_GPacketlen_48() });
    &mut (*(cell as *const GPacketlen_48_SyncCell<i32> as *mut GPacketlen_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GAddress_49_SyncCell<T>(T);
impl<T> std::ops::Deref for GAddress_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GAddress_49_SyncCell<T> {}
unsafe impl<T> Send for GAddress_49_SyncCell<T> {}

unsafe fn __static_init_GAddress_49() -> GAddress_49_SyncCell<IPXAddressClass> {
    GAddress_49_SyncCell(unsafe { 
        {
            let mut __v: IPXAddressClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GAddress_49: std::sync::OnceLock<GAddress_49_SyncCell<IPXAddressClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GAddress_49_get() -> &'static IPXAddressClass {
    &GAddress_49.get_or_init(|| unsafe { __static_init_GAddress_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GAddress_49_get_mut() -> &'static mut IPXAddressClass {
    let cell = GAddress_49.get_or_init(|| unsafe { __static_init_GAddress_49() });
    &mut (*(cell as *const GAddress_49_SyncCell<IPXAddressClass> as *mut GAddress_49_SyncCell<IPXAddressClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GProductID_50_SyncCell<T>(T);
impl<T> std::ops::Deref for GProductID_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GProductID_50_SyncCell<T> {}
unsafe impl<T> Send for GProductID_50_SyncCell<T> {}

unsafe fn __static_init_GProductID_50() -> GProductID_50_SyncCell<u16> {
    GProductID_50_SyncCell(unsafe {  0_u16 
    })
}

/// The static, initialised exactly once.
pub static GProductID_50: std::sync::OnceLock<GProductID_50_SyncCell<u16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GProductID_50_get() -> &'static u16 {
    &GProductID_50.get_or_init(|| unsafe { __static_init_GProductID_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GProductID_50_get_mut() -> &'static mut u16 {
    let cell = GProductID_50.get_or_init(|| unsafe { __static_init_GProductID_50() });
    &mut (*(cell as *const GProductID_50_SyncCell<u16> as *mut GProductID_50_SyncCell<u16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerName_51_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerName_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerName_51_SyncCell<T> {}
unsafe impl<T> Send for MPlayerName_51_SyncCell<T> {}

unsafe fn __static_init_MPlayerName_51() -> MPlayerName_51_SyncCell<[c_char; 12]> {
    MPlayerName_51_SyncCell(unsafe {  [(0 as c_char); 12] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerName_51: std::sync::OnceLock<MPlayerName_51_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerName_51_get() -> &'static [c_char; 12] {
    &MPlayerName_51.get_or_init(|| unsafe { __static_init_MPlayerName_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerName_51_get_mut() -> &'static mut [c_char; 12] {
    let cell = MPlayerName_51.get_or_init(|| unsafe { __static_init_MPlayerName_51() });
    &mut (*(cell as *const MPlayerName_51_SyncCell<[c_char; 12]> as *mut MPlayerName_51_SyncCell<[c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGameName_52_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGameName_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGameName_52_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGameName_52_SyncCell<T> {}

unsafe fn __static_init_MPlayerGameName_52() -> MPlayerGameName_52_SyncCell<[c_char; 12]> {
    MPlayerGameName_52_SyncCell(unsafe {  [(0 as c_char); 12] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGameName_52: std::sync::OnceLock<MPlayerGameName_52_SyncCell<[c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGameName_52_get() -> &'static [c_char; 12] {
    &MPlayerGameName_52.get_or_init(|| unsafe { __static_init_MPlayerGameName_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGameName_52_get_mut() -> &'static mut [c_char; 12] {
    let cell = MPlayerGameName_52.get_or_init(|| unsafe { __static_init_MPlayerGameName_52() });
    &mut (*(cell as *const MPlayerGameName_52_SyncCell<[c_char; 12]> as *mut MPlayerGameName_52_SyncCell<[c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerNames_53_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerNames_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerNames_53_SyncCell<T> {}
unsafe impl<T> Send for MPlayerNames_53_SyncCell<T> {}

unsafe fn __static_init_MPlayerNames_53() -> MPlayerNames_53_SyncCell<[[c_char; 12]; 6]> {
    MPlayerNames_53_SyncCell(unsafe {  [[(0 as c_char); 12]; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerNames_53: std::sync::OnceLock<MPlayerNames_53_SyncCell<[[c_char; 12]; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_53_get() -> &'static [[c_char; 12]; 6] {
    &MPlayerNames_53.get_or_init(|| unsafe { __static_init_MPlayerNames_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerNames_53_get_mut() -> &'static mut [[c_char; 12]; 6] {
    let cell = MPlayerNames_53.get_or_init(|| unsafe { __static_init_MPlayerNames_53() });
    &mut (*(cell as *const MPlayerNames_53_SyncCell<[[c_char; 12]; 6]> as *mut MPlayerNames_53_SyncCell<[[c_char; 12]; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerID_54_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerID_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerID_54_SyncCell<T> {}
unsafe impl<T> Send for MPlayerID_54_SyncCell<T> {}

unsafe fn __static_init_MPlayerID_54() -> MPlayerID_54_SyncCell<[u8; 6]> {
    MPlayerID_54_SyncCell(unsafe {  [0_u8; 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerID_54: std::sync::OnceLock<MPlayerID_54_SyncCell<[u8; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_54_get() -> &'static [u8; 6] {
    &MPlayerID_54.get_or_init(|| unsafe { __static_init_MPlayerID_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerID_54_get_mut() -> &'static mut [u8; 6] {
    let cell = MPlayerID_54.get_or_init(|| unsafe { __static_init_MPlayerID_54() });
    &mut (*(cell as *const MPlayerID_54_SyncCell<[u8; 6]> as *mut MPlayerID_54_SyncCell<[u8; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerHouses_55_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerHouses_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerHouses_55_SyncCell<T> {}
unsafe impl<T> Send for MPlayerHouses_55_SyncCell<T> {}

unsafe fn __static_init_MPlayerHouses_55() -> MPlayerHouses_55_SyncCell<[HousesType; 6]> {
    MPlayerHouses_55_SyncCell(unsafe {  [(0 as c_char); 6] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerHouses_55: std::sync::OnceLock<MPlayerHouses_55_SyncCell<[HousesType; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouses_55_get() -> &'static [HousesType; 6] {
    &MPlayerHouses_55.get_or_init(|| unsafe { __static_init_MPlayerHouses_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouses_55_get_mut() -> &'static mut [HousesType; 6] {
    let cell = MPlayerHouses_55.get_or_init(|| unsafe { __static_init_MPlayerHouses_55() });
    &mut (*(cell as *const MPlayerHouses_55_SyncCell<[HousesType; 6]> as *mut MPlayerHouses_55_SyncCell<[HousesType; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCount_56_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCount_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCount_56_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCount_56_SyncCell<T> {}

unsafe fn __static_init_MPlayerCount_56() -> MPlayerCount_56_SyncCell<i32> {
    MPlayerCount_56_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCount_56: std::sync::OnceLock<MPlayerCount_56_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_56_get() -> &'static i32 {
    &MPlayerCount_56.get_or_init(|| unsafe { __static_init_MPlayerCount_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCount_56_get_mut() -> &'static mut i32 {
    let cell = MPlayerCount_56.get_or_init(|| unsafe { __static_init_MPlayerCount_56() });
    &mut (*(cell as *const MPlayerCount_56_SyncCell<i32> as *mut MPlayerCount_56_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerLocalID_57_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerLocalID_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerLocalID_57_SyncCell<T> {}
unsafe impl<T> Send for MPlayerLocalID_57_SyncCell<T> {}

unsafe fn __static_init_MPlayerLocalID_57() -> MPlayerLocalID_57_SyncCell<u8> {
    MPlayerLocalID_57_SyncCell(unsafe {  0_u8 
    })
}

/// The static, initialised exactly once.
pub static MPlayerLocalID_57: std::sync::OnceLock<MPlayerLocalID_57_SyncCell<u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_57_get() -> &'static u8 {
    &MPlayerLocalID_57.get_or_init(|| unsafe { __static_init_MPlayerLocalID_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerLocalID_57_get_mut() -> &'static mut u8 {
    let cell = MPlayerLocalID_57.get_or_init(|| unsafe { __static_init_MPlayerLocalID_57() });
    &mut (*(cell as *const MPlayerLocalID_57_SyncCell<u8> as *mut MPlayerLocalID_57_SyncCell<u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerColorIdx_58_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerColorIdx_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerColorIdx_58_SyncCell<T> {}
unsafe impl<T> Send for MPlayerColorIdx_58_SyncCell<T> {}

unsafe fn __static_init_MPlayerColorIdx_58() -> MPlayerColorIdx_58_SyncCell<i32> {
    MPlayerColorIdx_58_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerColorIdx_58: std::sync::OnceLock<MPlayerColorIdx_58_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerColorIdx_58_get() -> &'static i32 {
    &MPlayerColorIdx_58.get_or_init(|| unsafe { __static_init_MPlayerColorIdx_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerColorIdx_58_get_mut() -> &'static mut i32 {
    let cell = MPlayerColorIdx_58.get_or_init(|| unsafe { __static_init_MPlayerColorIdx_58() });
    &mut (*(cell as *const MPlayerColorIdx_58_SyncCell<i32> as *mut MPlayerColorIdx_58_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerPrefColor_59_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerPrefColor_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerPrefColor_59_SyncCell<T> {}
unsafe impl<T> Send for MPlayerPrefColor_59_SyncCell<T> {}

unsafe fn __static_init_MPlayerPrefColor_59() -> MPlayerPrefColor_59_SyncCell<i32> {
    MPlayerPrefColor_59_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerPrefColor_59: std::sync::OnceLock<MPlayerPrefColor_59_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerPrefColor_59_get() -> &'static i32 {
    &MPlayerPrefColor_59.get_or_init(|| unsafe { __static_init_MPlayerPrefColor_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerPrefColor_59_get_mut() -> &'static mut i32 {
    let cell = MPlayerPrefColor_59.get_or_init(|| unsafe { __static_init_MPlayerPrefColor_59() });
    &mut (*(cell as *const MPlayerPrefColor_59_SyncCell<i32> as *mut MPlayerPrefColor_59_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerHouse_60_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerHouse_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerHouse_60_SyncCell<T> {}
unsafe impl<T> Send for MPlayerHouse_60_SyncCell<T> {}

unsafe fn __static_init_MPlayerHouse_60() -> MPlayerHouse_60_SyncCell<HousesType> {
    MPlayerHouse_60_SyncCell(unsafe {  HousesType_HOUSE_GOOD 
    })
}

/// The static, initialised exactly once.
pub static MPlayerHouse_60: std::sync::OnceLock<MPlayerHouse_60_SyncCell<HousesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouse_60_get() -> &'static HousesType {
    &MPlayerHouse_60.get_or_init(|| unsafe { __static_init_MPlayerHouse_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerHouse_60_get_mut() -> &'static mut HousesType {
    let cell = MPlayerHouse_60.get_or_init(|| unsafe { __static_init_MPlayerHouse_60() });
    &mut (*(cell as *const MPlayerHouse_60_SyncCell<HousesType> as *mut MPlayerHouse_60_SyncCell<HousesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerBases_61_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerBases_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerBases_61_SyncCell<T> {}
unsafe impl<T> Send for MPlayerBases_61_SyncCell<T> {}

unsafe fn __static_init_MPlayerBases_61() -> MPlayerBases_61_SyncCell<i32> {
    MPlayerBases_61_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerBases_61: std::sync::OnceLock<MPlayerBases_61_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_61_get() -> &'static i32 {
    &MPlayerBases_61.get_or_init(|| unsafe { __static_init_MPlayerBases_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerBases_61_get_mut() -> &'static mut i32 {
    let cell = MPlayerBases_61.get_or_init(|| unsafe { __static_init_MPlayerBases_61() });
    &mut (*(cell as *const MPlayerBases_61_SyncCell<i32> as *mut MPlayerBases_61_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCredits_62_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCredits_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCredits_62_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCredits_62_SyncCell<T> {}

unsafe fn __static_init_MPlayerCredits_62() -> MPlayerCredits_62_SyncCell<i32> {
    MPlayerCredits_62_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCredits_62: std::sync::OnceLock<MPlayerCredits_62_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_62_get() -> &'static i32 {
    &MPlayerCredits_62.get_or_init(|| unsafe { __static_init_MPlayerCredits_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCredits_62_get_mut() -> &'static mut i32 {
    let cell = MPlayerCredits_62.get_or_init(|| unsafe { __static_init_MPlayerCredits_62() });
    &mut (*(cell as *const MPlayerCredits_62_SyncCell<i32> as *mut MPlayerCredits_62_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTiberium_63_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTiberium_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTiberium_63_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTiberium_63_SyncCell<T> {}

unsafe fn __static_init_MPlayerTiberium_63() -> MPlayerTiberium_63_SyncCell<i32> {
    MPlayerTiberium_63_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerTiberium_63: std::sync::OnceLock<MPlayerTiberium_63_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_63_get() -> &'static i32 {
    &MPlayerTiberium_63.get_or_init(|| unsafe { __static_init_MPlayerTiberium_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTiberium_63_get_mut() -> &'static mut i32 {
    let cell = MPlayerTiberium_63.get_or_init(|| unsafe { __static_init_MPlayerTiberium_63() });
    &mut (*(cell as *const MPlayerTiberium_63_SyncCell<i32> as *mut MPlayerTiberium_63_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGoodies_64_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGoodies_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGoodies_64_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGoodies_64_SyncCell<T> {}

unsafe fn __static_init_MPlayerGoodies_64() -> MPlayerGoodies_64_SyncCell<i32> {
    MPlayerGoodies_64_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGoodies_64: std::sync::OnceLock<MPlayerGoodies_64_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_64_get() -> &'static i32 {
    &MPlayerGoodies_64.get_or_init(|| unsafe { __static_init_MPlayerGoodies_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGoodies_64_get_mut() -> &'static mut i32 {
    let cell = MPlayerGoodies_64.get_or_init(|| unsafe { __static_init_MPlayerGoodies_64() });
    &mut (*(cell as *const MPlayerGoodies_64_SyncCell<i32> as *mut MPlayerGoodies_64_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGhosts_65_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGhosts_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGhosts_65_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGhosts_65_SyncCell<T> {}

unsafe fn __static_init_MPlayerGhosts_65() -> MPlayerGhosts_65_SyncCell<i32> {
    MPlayerGhosts_65_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGhosts_65: std::sync::OnceLock<MPlayerGhosts_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_65_get() -> &'static i32 {
    &MPlayerGhosts_65.get_or_init(|| unsafe { __static_init_MPlayerGhosts_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGhosts_65_get_mut() -> &'static mut i32 {
    let cell = MPlayerGhosts_65.get_or_init(|| unsafe { __static_init_MPlayerGhosts_65() });
    &mut (*(cell as *const MPlayerGhosts_65_SyncCell<i32> as *mut MPlayerGhosts_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerSolo_66_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerSolo_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerSolo_66_SyncCell<T> {}
unsafe impl<T> Send for MPlayerSolo_66_SyncCell<T> {}

unsafe fn __static_init_MPlayerSolo_66() -> MPlayerSolo_66_SyncCell<i32> {
    MPlayerSolo_66_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static MPlayerSolo_66: std::sync::OnceLock<MPlayerSolo_66_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerSolo_66_get() -> &'static i32 {
    &MPlayerSolo_66.get_or_init(|| unsafe { __static_init_MPlayerSolo_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerSolo_66_get_mut() -> &'static mut i32 {
    let cell = MPlayerSolo_66.get_or_init(|| unsafe { __static_init_MPlayerSolo_66() });
    &mut (*(cell as *const MPlayerSolo_66_SyncCell<i32> as *mut MPlayerSolo_66_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerUnitCount_67_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerUnitCount_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerUnitCount_67_SyncCell<T> {}
unsafe impl<T> Send for MPlayerUnitCount_67_SyncCell<T> {}

unsafe fn __static_init_MPlayerUnitCount_67() -> MPlayerUnitCount_67_SyncCell<i32> {
    MPlayerUnitCount_67_SyncCell(unsafe {  10 
    })
}

/// The static, initialised exactly once.
pub static MPlayerUnitCount_67: std::sync::OnceLock<MPlayerUnitCount_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_67_get() -> &'static i32 {
    &MPlayerUnitCount_67.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerUnitCount_67_get_mut() -> &'static mut i32 {
    let cell = MPlayerUnitCount_67.get_or_init(|| unsafe { __static_init_MPlayerUnitCount_67() });
    &mut (*(cell as *const MPlayerUnitCount_67_SyncCell<i32> as *mut MPlayerUnitCount_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerMaxAhead_68_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerMaxAhead_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerMaxAhead_68_SyncCell<T> {}
unsafe impl<T> Send for MPlayerMaxAhead_68_SyncCell<T> {}

unsafe fn __static_init_MPlayerMaxAhead_68() -> MPlayerMaxAhead_68_SyncCell<u64> {
    MPlayerMaxAhead_68_SyncCell(unsafe {  3_u64 
    })
}

/// The static, initialised exactly once.
pub static MPlayerMaxAhead_68: std::sync::OnceLock<MPlayerMaxAhead_68_SyncCell<u64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMaxAhead_68_get() -> &'static u64 {
    &MPlayerMaxAhead_68.get_or_init(|| unsafe { __static_init_MPlayerMaxAhead_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerMaxAhead_68_get_mut() -> &'static mut u64 {
    let cell = MPlayerMaxAhead_68.get_or_init(|| unsafe { __static_init_MPlayerMaxAhead_68() });
    &mut (*(cell as *const MPlayerMaxAhead_68_SyncCell<u64> as *mut MPlayerMaxAhead_68_SyncCell<u64>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCountMin_69_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCountMin_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCountMin_69_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCountMin_69_SyncCell<T> {}

unsafe fn __static_init_MPlayerCountMin_69() -> MPlayerCountMin_69_SyncCell<[i32; 2]> {
    MPlayerCountMin_69_SyncCell(unsafe {  [1, 0] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCountMin_69: std::sync::OnceLock<MPlayerCountMin_69_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMin_69_get() -> &'static [i32; 2] {
    &MPlayerCountMin_69.get_or_init(|| unsafe { __static_init_MPlayerCountMin_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMin_69_get_mut() -> &'static mut [i32; 2] {
    let cell = MPlayerCountMin_69.get_or_init(|| unsafe { __static_init_MPlayerCountMin_69() });
    &mut (*(cell as *const MPlayerCountMin_69_SyncCell<[i32; 2]> as *mut MPlayerCountMin_69_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerCountMax_70_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerCountMax_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerCountMax_70_SyncCell<T> {}
unsafe impl<T> Send for MPlayerCountMax_70_SyncCell<T> {}

unsafe fn __static_init_MPlayerCountMax_70() -> MPlayerCountMax_70_SyncCell<[i32; 2]> {
    MPlayerCountMax_70_SyncCell(unsafe {  [50, 12] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerCountMax_70: std::sync::OnceLock<MPlayerCountMax_70_SyncCell<[i32; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMax_70_get() -> &'static [i32; 2] {
    &MPlayerCountMax_70.get_or_init(|| unsafe { __static_init_MPlayerCountMax_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerCountMax_70_get_mut() -> &'static mut [i32; 2] {
    let cell = MPlayerCountMax_70.get_or_init(|| unsafe { __static_init_MPlayerCountMax_70() });
    &mut (*(cell as *const MPlayerCountMax_70_SyncCell<[i32; 2]> as *mut MPlayerCountMax_70_SyncCell<[i32; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerGColors_72_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerGColors_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerGColors_72_SyncCell<T> {}
unsafe impl<T> Send for MPlayerGColors_72_SyncCell<T> {}

unsafe fn __static_init_MPlayerGColors_72() -> MPlayerGColors_72_SyncCell<[i32; 6]> {
    MPlayerGColors_72_SyncCell(unsafe {  [5, 127, 135, 26, 4, 202] 
    })
}

/// The static, initialised exactly once.
pub static MPlayerGColors_72: std::sync::OnceLock<MPlayerGColors_72_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGColors_72_get() -> &'static [i32; 6] {
    &MPlayerGColors_72.get_or_init(|| unsafe { __static_init_MPlayerGColors_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerGColors_72_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerGColors_72.get_or_init(|| unsafe { __static_init_MPlayerGColors_72() });
    &mut (*(cell as *const MPlayerGColors_72_SyncCell<[i32; 6]> as *mut MPlayerGColors_72_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerTColors_71_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerTColors_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerTColors_71_SyncCell<T> {}
unsafe impl<T> Send for MPlayerTColors_71_SyncCell<T> {}

unsafe fn __static_init_MPlayerTColors_71() -> MPlayerTColors_71_SyncCell<[i32; 6]> {
    MPlayerTColors_71_SyncCell(unsafe { 
        [
            (anon_1_CC_GDI_COLOR as i32),
            (anon_1_CC_NOD_COLOR as i32),
            (anon_1_CC_BLUE_GREEN as i32),
            (anon_1_CC_ORANGE as i32),
            (anon_1_CC_GREEN as i32),
            (anon_1_CC_BLUE_GREY as i32),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static MPlayerTColors_71: std::sync::OnceLock<MPlayerTColors_71_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_71_get() -> &'static [i32; 6] {
    &MPlayerTColors_71.get_or_init(|| unsafe { __static_init_MPlayerTColors_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerTColors_71_get_mut() -> &'static mut [i32; 6] {
    let cell = MPlayerTColors_71.get_or_init(|| unsafe { __static_init_MPlayerTColors_71() });
    &mut (*(cell as *const MPlayerTColors_71_SyncCell<[i32; 6]> as *mut MPlayerTColors_71_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorUsed_73_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorUsed_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorUsed_73_SyncCell<T> {}
unsafe impl<T> Send for ColorUsed_73_SyncCell<T> {}

unsafe fn __static_init_ColorUsed_73() -> ColorUsed_73_SyncCell<[i32; 6]> {
    ColorUsed_73_SyncCell(unsafe {  [0_i32; 6] 
    })
}

/// The static, initialised exactly once.
pub static ColorUsed_73: std::sync::OnceLock<ColorUsed_73_SyncCell<[i32; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorUsed_73_get() -> &'static [i32; 6] {
    &ColorUsed_73.get_or_init(|| unsafe { __static_init_ColorUsed_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorUsed_73_get_mut() -> &'static mut [i32; 6] {
    let cell = ColorUsed_73.get_or_init(|| unsafe { __static_init_ColorUsed_73() });
    &mut (*(cell as *const ColorUsed_73_SyncCell<[i32; 6]> as *mut ColorUsed_73_SyncCell<[i32; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Games_80_SyncCell<T>(T);
impl<T> std::ops::Deref for Games_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Games_80_SyncCell<T> {}
unsafe impl<T> Send for Games_80_SyncCell<T> {}

unsafe fn __static_init_Games_80() -> Games_80_SyncCell<DynamicVectorClass_NodeNameType_ptr_> {
    Games_80_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Games_80: std::sync::OnceLock<Games_80_SyncCell<DynamicVectorClass_NodeNameType_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Games_80_get() -> &'static DynamicVectorClass_NodeNameType_ptr_ {
    &Games_80.get_or_init(|| unsafe { __static_init_Games_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Games_80_get_mut() -> &'static mut DynamicVectorClass_NodeNameType_ptr_ {
    let cell = Games_80.get_or_init(|| unsafe { __static_init_Games_80() });
    &mut (*(cell as *const Games_80_SyncCell<DynamicVectorClass_NodeNameType_ptr_> as *mut Games_80_SyncCell<DynamicVectorClass_NodeNameType_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Players_81_SyncCell<T>(T);
impl<T> std::ops::Deref for Players_81_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Players_81_SyncCell<T> {}
unsafe impl<T> Send for Players_81_SyncCell<T> {}

unsafe fn __static_init_Players_81() -> Players_81_SyncCell<DynamicVectorClass_NodeNameType_ptr_> {
    Players_81_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Players_81: std::sync::OnceLock<Players_81_SyncCell<DynamicVectorClass_NodeNameType_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Players_81_get() -> &'static DynamicVectorClass_NodeNameType_ptr_ {
    &Players_81.get_or_init(|| unsafe { __static_init_Players_81() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Players_81_get_mut() -> &'static mut DynamicVectorClass_NodeNameType_ptr_ {
    let cell = Players_81.get_or_init(|| unsafe { __static_init_Players_81() });
    &mut (*(cell as *const Players_81_SyncCell<DynamicVectorClass_NodeNameType_ptr_> as *mut Players_81_SyncCell<DynamicVectorClass_NodeNameType_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerScenarios_82_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerScenarios_82_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerScenarios_82_SyncCell<T> {}
unsafe impl<T> Send for MPlayerScenarios_82_SyncCell<T> {}

unsafe fn __static_init_MPlayerScenarios_82() -> MPlayerScenarios_82_SyncCell<DynamicVectorClass_char_ptr_> {
    MPlayerScenarios_82_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_char_ptr_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static MPlayerScenarios_82: std::sync::OnceLock<MPlayerScenarios_82_SyncCell<DynamicVectorClass_char_ptr_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScenarios_82_get() -> &'static DynamicVectorClass_char_ptr_ {
    &MPlayerScenarios_82.get_or_init(|| unsafe { __static_init_MPlayerScenarios_82() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerScenarios_82_get_mut() -> &'static mut DynamicVectorClass_char_ptr_ {
    let cell = MPlayerScenarios_82.get_or_init(|| unsafe { __static_init_MPlayerScenarios_82() });
    &mut (*(cell as *const MPlayerScenarios_82_SyncCell<DynamicVectorClass_char_ptr_> as *mut MPlayerScenarios_82_SyncCell<DynamicVectorClass_char_ptr_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MPlayerFilenum_83_SyncCell<T>(T);
impl<T> std::ops::Deref for MPlayerFilenum_83_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MPlayerFilenum_83_SyncCell<T> {}
unsafe impl<T> Send for MPlayerFilenum_83_SyncCell<T> {}

unsafe fn __static_init_MPlayerFilenum_83() -> MPlayerFilenum_83_SyncCell<DynamicVectorClass_int_> {
    MPlayerFilenum_83_SyncCell(unsafe { 
        {
            let mut __v: DynamicVectorClass_int_ = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static MPlayerFilenum_83: std::sync::OnceLock<MPlayerFilenum_83_SyncCell<DynamicVectorClass_int_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MPlayerFilenum_83_get() -> &'static DynamicVectorClass_int_ {
    &MPlayerFilenum_83.get_or_init(|| unsafe { __static_init_MPlayerFilenum_83() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MPlayerFilenum_83_get_mut() -> &'static mut DynamicVectorClass_int_ {
    let cell = MPlayerFilenum_83.get_or_init(|| unsafe { __static_init_MPlayerFilenum_83() });
    &mut (*(cell as *const MPlayerFilenum_83_SyncCell<DynamicVectorClass_int_> as *mut MPlayerFilenum_83_SyncCell<DynamicVectorClass_int_>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HousePool_131_SyncCell<T>(T);
impl<T> std::ops::Deref for HousePool_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HousePool_131_SyncCell<T> {}
unsafe impl<T> Send for HousePool_131_SyncCell<T> {}

unsafe fn __static_init_HousePool_131() -> HousePool_131_SyncCell<[HouseClass; 10]> {
    HousePool_131_SyncCell(unsafe { 
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HousePool_131: std::sync::OnceLock<HousePool_131_SyncCell<[HouseClass; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HousePool_131_get() -> &'static [HouseClass; 10] {
    &HousePool_131.get_or_init(|| unsafe { __static_init_HousePool_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HousePool_131_get_mut() -> &'static mut [HouseClass; 10] {
    let cell = HousePool_131.get_or_init(|| unsafe { __static_init_HousePool_131() });
    &mut (*(cell as *const HousePool_131_SyncCell<[HouseClass; 10]> as *mut HousePool_131_SyncCell<[HouseClass; 10]>)).0
}
pub unsafe fn Stub_SetTick_132(mut now: i64) {
    (*TickCount_17_get_mut()).Now = now;
}
pub unsafe fn Stub_SetMouseState_133(mut count: i32) {
    (*Stub_MouseState_109_get_mut()) = count;
}
pub unsafe fn Stub_SetFocusAfterChecks_134(mut count: i32) {
    (*Stub_FocusAfterChecks_113_get_mut()) = count;
}
pub unsafe fn Stub_ResetAll_135() {
    (*InputHead_118_get_mut()) = 0;
    (*InputTail_119_get_mut()) = 0;
    (*GlobalHead_124_get_mut()) = 0;
    (*GlobalTail_125_get_mut()) = 0;
    (*Stub_ReadSettingsCalls_87_get_mut()) = 0;
    (*Stub_WriteSettingsCalls_88_get_mut()) = 0;
    (*Stub_SpawnWChatResult_89_get_mut()) = 0;
    (*Stub_SendDDECalls_90_get_mut()) = 0;
    (*Stub_SendDDEResult_91_get_mut()) = 1;
    (*Stub_MessageBoxCalls_92_get_mut()) = 0;
    (*Stub_LastMessageBoxText_93_get_mut()) = 0;
    (*Stub_LastMessageBoxCaption_94_get_mut()) = 0;
    (*Stub_DebugStringCalls_95_get_mut()) = 0;
    (*Stub_LastDebugString_96_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_TextPrintCalls_97_get_mut()) = 0;
    (*Stub_LastPrintText_98_get_mut())[(0) as usize] =
        (0 as c_char);
    (*Stub_LastPrintX_99_get_mut()) = 0;
    (*Stub_LastPrintY_100_get_mut()) = 0;
    (*Stub_LastPrintFore_101_get_mut()) = 0;
    (*Stub_LastPrintBack_102_get_mut()) = 0;
    (*Stub_LastPrintFlags_103_get_mut()) = 0_u16;
    (*Stub_DialogBoxCalls_104_get_mut()) = 0;
    (*Stub_DrawBoxCalls_105_get_mut()) = 0;
    (*Stub_LoadTitleCalls_106_get_mut()) = 0;
    (*Stub_SetPaletteCalls_107_get_mut()) = 0;
    (*Stub_BlitCalls_108_get_mut()) = 0;
    (*Stub_MouseState_109_get_mut()) = 0;
    (*Stub_ShowMouseCalls_110_get_mut()) = 0;
    (*Stub_HideMouseCalls_111_get_mut()) = 0;
    (*Stub_FocusChecks_112_get_mut()) = 0;
    (*Stub_FocusAfterChecks_113_get_mut()) = 0;
    (*Stub_CallBackCalls_85_get_mut()) = 0;
    (*Stub_ShowWindowCalls_114_get_mut()) = 0;
    (*Stub_SetForegroundCalls_115_get_mut()) = 0;
    (*TickCount_17_get_mut()).Now = 0_i64;
    (*Ipx_29_get_mut()).InitResult = 1;
    (*Ipx_29_get_mut()).ServiceCalls = 0;
    (*Ipx_29_get_mut()).SendCalls = 0;
    (*Ipx_29_get_mut()).LastAck = 0;
    (*Ipx_29_get_mut()).LastLen = 0;
    (*Ipx_29_get_mut()).TimingRetry = 0;
    (*Ipx_29_get_mut()).TimingMaxRetries = 0;
    (*Ipx_29_get_mut()).TimingTimeout = 0;
    (*Ipx_29_get_mut()).NumSendScript = 0;
    (*Ipx_29_get_mut()).ResponseTimeScript = 0_u64;
    (*Ipx_29_get_mut()).CreateResult = true;
    (*Ipx_29_get_mut()).CreateCalls = 0;
    (*Ipx_29_get_mut()).LastCreateID = 0;
    (*Ipx_29_get_mut()).LastCreateName[(0) as usize] =
        (0 as c_char);
    (*Ipx_29_get_mut()).DeleteCalls = 0;
    (*Ipx_29_get_mut()).LastDeleteID = 0;
    (*Ipx_29_get_mut()).GetCalls = 0;
    (*Winsock_30_get_mut()).Connected = 0;
    (*GameInFocus_26_get_mut()) = true;
    (*InMainLoop_27_get_mut()) = false;
    (*GameToPlay_37_get_mut()) = GameEnum_GAME_NORMAL;
    (*Scenario_38_get_mut()) = 0_u32;
    (*ScenarioIdx_39_get_mut()) = -1_i32;
    (*IsV107_40_get_mut()) = false;
    (*NetOpen_41_get_mut()) = false;
    (*NetStealth_42_get_mut()) = false;
    (*IsBridge_43_get_mut()) = 0;
    (*MetaPacket_45_get_mut()) = std::ptr::null_mut();
    (*MetaSize_46_get_mut()) = 0;
    (*GProductID_50_get_mut()) = 0_u16;
    {
        let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
            as *mut GlobalPacketType) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*GPacket_47_get_mut())
            as *mut GlobalPacketType) as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*GAddress_49_get_mut())
            as *mut IPXAddressClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<IPXAddressClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*GAddress_49_get_mut())
            as *mut IPXAddressClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*BridgeNet_44_get_mut())
            as *mut IPXAddressClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<IPXAddressClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*BridgeNet_44_get_mut())
            as *mut IPXAddressClass) as *mut c_void)
    };
    (*MPlayerName_51_get_mut())[(0) as usize] =
        (0 as c_char);
    (*MPlayerGameName_52_get_mut())[(0) as usize] =
        (0 as c_char);
    {
        let mut byte_0 = ((*MPlayerNames_53_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[c_char; 12]; 6]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*MPlayerNames_53_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*MPlayerID_54_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 6]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*MPlayerID_54_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*MPlayerHouses_55_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HousesType; 6]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*MPlayerHouses_55_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*MPlayerCount_56_get_mut()) = 0;
    (*MPlayerLocalID_57_get_mut()) = 0_u8;
    (*MPlayerColorIdx_58_get_mut()) = 0;
    (*MPlayerPrefColor_59_get_mut()) = 0;
    (*MPlayerHouse_60_get_mut()) = HousesType_HOUSE_GOOD;
    (*MPlayerBases_61_get_mut()) = 0;
    (*MPlayerCredits_62_get_mut()) = 0;
    (*MPlayerTiberium_63_get_mut()) = 0;
    (*MPlayerGoodies_64_get_mut()) = 0;
    (*MPlayerGhosts_65_get_mut()) = 0;
    (*MPlayerSolo_66_get_mut()) = 0;
    (*MPlayerUnitCount_67_get_mut()) = 10;
    (*MPlayerMaxAhead_68_get_mut()) = 3_u64;
    {
        let mut byte_0 = ((*ColorUsed_73_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 6]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ColorUsed_73_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TheirProcessTime_74_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 5]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TheirProcessTime_74_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*BuildLevel_75_get_mut()) = 0_u32;
    (*Seed_76_get_mut()) = 0;
    (*CustomSeed_77_get_mut()) = 0;
    (*MPlayerMax_78_get_mut()) = 6;
    (*GameStatisticsPacketSent_79_get_mut()) = false;
    {
        let mut byte_0 = ((*HousePool_131_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 10]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HousePool_131_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (*HousePool_131_get_mut())[(i) as usize]
                    .HouseID = ((i) as HousesType);
            }
            i.postfix_inc();
        }
    }
    (*Options_33_get_mut()).GameSpeed = 0_u32;
    {
        let mut byte_0 = ((&raw mut (*Special_36_get_mut())
            as *mut SpecialClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SpecialClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Special_36_get_mut())
            as *mut SpecialClass) as *mut c_void)
    };
    (*Map_34_get_mut()).FlagRedrawCalls = 0;
    (*Map_34_get_mut()).LastForced = 0;
    (*Messages_35_get_mut()) = {
        let mut __v: MessageListClass = std::mem::zeroed();
        
        __v
    };
    (unsafe {
        DynamicVectorClass_NodeNameType_ptr_::Clear(
            &raw mut (*Games_80_get_mut()),
        )
    });
    (unsafe {
        DynamicVectorClass_NodeNameType_ptr_::Clear(
            &raw mut (*Players_81_get_mut()),
        )
    });
    (unsafe {
        DynamicVectorClass_char_ptr_::Clear(
            &raw mut (*MPlayerScenarios_82_get_mut()),
        )
    });
    (unsafe {
        DynamicVectorClass_int_::Clear(
            &raw mut (*MPlayerFilenum_83_get_mut()),
        )
    });
    (*SeenBuff_18_get_mut()).Width = 320;
    (*SeenBuff_18_get_mut()).Height = 200;
    (*HidPage_19_get_mut()).Width = 320;
    (*HidPage_19_get_mut()).Height = 200;
    (*LogicPage_20_get_mut()) =
        (&raw mut (*SeenBuff_18_get_mut())
            as *mut GraphicViewPortClass);
    (*AllSurfaces_21_get_mut()).SurfacesRestored = 0;
    (*(*_Kbd_25_get_mut())).MouseQX = 0;
    (*(*_Kbd_25_get_mut())).MouseQY = 0;
    (*Stub_VersionValue_86_get_mut()) = 2;
}

impl TimerClass {
pub unsafe fn Time(this: *mut Self) -> i64 {
        return (*this).Now;
    }
pub unsafe fn Set(this: *mut Self, mut value: i64, mut start: i32) -> i64 {
        (*this).Now = value;
        return (*this).Now;
    }
}

impl GraphicViewPortClass {
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut color: u8,
    ) {
        (*this).FillCalls.postfix_inc();
        (*this).FillX0 = sx;
        (*this).FillY0 = sy;
        (*this).FillX1 = dx;
        (*this).FillY1 = dy;
        (*this).FillColor = (color as i32);
    }
}

pub unsafe fn RecordPrint_137(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
) {
    (*Stub_TextPrintCalls_97_get_mut()).postfix_inc();
    (unsafe {
        let ___dest: *mut c_char =
            (*Stub_LastPrintText_98_get_mut()).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize);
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
    (*Stub_LastPrintText_98_get_mut())
        [((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
        (0 as c_char);
    (*Stub_LastPrintX_99_get_mut()) = (x as i32);
    (*Stub_LastPrintY_100_get_mut()) = (y as i32);
    (*Stub_LastPrintFore_101_get_mut()) = (fore as i32);
    (*Stub_LastPrintBack_102_get_mut()) = (back as i32);
    (*Stub_LastPrintFlags_103_get_mut()) = flag;
}
pub unsafe fn Fancy_Text_Print_139(
    mut text: *const c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
) {
    (unsafe { RecordPrint_137(text, x, y, fore, back, flag) });
}
pub unsafe fn Fancy_Text_Print_140(
    mut text: i32,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
) {
    (unsafe { RecordPrint_137((unsafe { Text_String_16(text) }), x, y, fore, back, flag) });
}
pub unsafe fn Dialog_Box_141(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*Stub_DialogBoxCalls_104_get_mut()).postfix_inc();
}
pub unsafe fn Draw_Caption_142(mut text: i32, mut x: i32, mut y: i32, mut w: i32) {}
pub unsafe fn Draw_Box_143(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: BoxStyleEnum,
    mut filled: i32,
) {
    (*Stub_DrawBoxCalls_105_get_mut()).postfix_inc();
}
pub unsafe fn Format_Window_String_144(
    mut string: *mut c_char,
    mut maxlinelen: i32,
    width: *mut i32,
    height: *mut i32,
) -> i32 {
    (*width) = ((unsafe { String_Pixel_Width_145((string).cast_const()) }) as i32);
    (*height) = 6;
    return 0;
}
pub unsafe fn Load_Title_Screen_146(
    mut name: *mut c_char,
    mut video_page: *mut GraphicViewPortClass,
    mut palette: *mut u8,
) {
    (*Stub_LoadTitleCalls_106_get_mut()).postfix_inc();
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_147() {
    (*Stub_BlitCalls_108_get_mut()).postfix_inc();
}
pub unsafe fn Set_Palette_148(mut palette: *mut u8) {
    (*Stub_SetPaletteCalls_107_get_mut()).postfix_inc();
}
pub unsafe fn Set_Logic_Page_149(page: *mut GraphicViewPortClass) {
    (*LogicPage_20_get_mut()) = (page);
}
pub unsafe fn Hires_Retrieve_150(mut name: *mut c_char) -> *const c_void {
    let mut slot: *mut c_char = (*storage_151_get_mut())
        [((*next_152_get_mut()) % (16)) as usize]
        .as_mut_ptr();
    (*next_152_get_mut()).postfix_inc();
    (unsafe {
        cnc_strncpy(
            slot,
            if !(name).is_null() {
                (name).cast_const()
            } else {
                c"".as_ptr()
            },
            (::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize),
        )
    });
    (*slot.offset(
        ((::std::mem::size_of::<[c_char; 32]>() as usize).wrapping_sub(1_usize)) as isize,
    )) = (0 as c_char);
    return (slot as *const c_void);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct storage_151_SyncCell<T>(T);
impl<T> std::ops::Deref for storage_151_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for storage_151_SyncCell<T> {}
unsafe impl<T> Send for storage_151_SyncCell<T> {}

unsafe fn __static_init_storage_151() -> storage_151_SyncCell<[[c_char; 32]; 16]> {
    storage_151_SyncCell(unsafe {  [[(0 as c_char); 32]; 16] 
    })
}

/// The static, initialised exactly once.
pub static storage_151: std::sync::OnceLock<storage_151_SyncCell<[[c_char; 32]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn storage_151_get() -> &'static [[c_char; 32]; 16] {
    &storage_151.get_or_init(|| unsafe { __static_init_storage_151() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn storage_151_get_mut() -> &'static mut [[c_char; 32]; 16] {
    let cell = storage_151.get_or_init(|| unsafe { __static_init_storage_151() });
    &mut (*(cell as *const storage_151_SyncCell<[[c_char; 32]; 16]> as *mut storage_151_SyncCell<[[c_char; 32]; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct next_152_SyncCell<T>(T);
impl<T> std::ops::Deref for next_152_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for next_152_SyncCell<T> {}
unsafe impl<T> Send for next_152_SyncCell<T> {}

unsafe fn __static_init_next_152() -> next_152_SyncCell<i32> {
    next_152_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static next_152: std::sync::OnceLock<next_152_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn next_152_get() -> &'static i32 {
    &next_152.get_or_init(|| unsafe { __static_init_next_152() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn next_152_get_mut() -> &'static mut i32 {
    let cell = next_152.get_or_init(|| unsafe { __static_init_next_152() });
    &mut (*(cell as *const next_152_SyncCell<i32> as *mut next_152_SyncCell<i32>)).0
}
pub unsafe fn String_Pixel_Width_145(mut string: *const c_char) -> u32 {
    return if !(string).is_null() {
        ((cnc_strlen(string)) as u32).wrapping_mul((6_u32 as u32))
    } else {
        0_u32
    };
}
pub unsafe fn Text_String_16(mut string: i32) -> *const c_char {
    'switch: {
        match { string } {
            __v if __v == 296 => {
                return c"Connection to %s lost!".as_ptr();
            }
            __v if __v == 297 => {
                return c"%s has left the game.".as_ptr();
            }
            __v if __v == 337 => {
                return c"From %s:%s".as_ptr();
            }
            __v if __v == 277 => {
                return c"%s\'s Game".as_ptr();
            }
            __v if __v == 278 => {
                return c"[%s\'s Game]".as_ptr();
            }
            __v if __v == 666 => {
                return c"Reconnecting to %s".as_ptr();
            }
            __v if __v == 668 => {
                return c"Time allowed: %02d seconds".as_ptr();
            }
            __v if __v == 241 => {
                return c"GDI".as_ptr();
            }
            __v if __v == 242 => {
                return c"NOD".as_ptr();
            }
            _ => {
                (unsafe {
                    crate::cnc_snprintf(
                        (*buf_153_get_mut()).as_mut_ptr()
                            as *mut c_char,
                        ::std::mem::size_of::<[c_char; 64]>() as usize,
                        c"TXT%d".as_ptr() as *const c_char,
                        (string),
                    )
                });
                return ((*buf_153_get_mut()).as_mut_ptr())
                    .cast_const();
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buf_153_SyncCell<T>(T);
impl<T> std::ops::Deref for buf_153_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buf_153_SyncCell<T> {}
unsafe impl<T> Send for buf_153_SyncCell<T> {}

unsafe fn __static_init_buf_153() -> buf_153_SyncCell<[c_char; 64]> {
    buf_153_SyncCell(unsafe {  [(0 as c_char); 64] 
    })
}

/// The static, initialised exactly once.
pub static buf_153: std::sync::OnceLock<buf_153_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buf_153_get() -> &'static [c_char; 64] {
    &buf_153.get_or_init(|| unsafe { __static_init_buf_153() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buf_153_get_mut() -> &'static mut [c_char; 64] {
    let cell = buf_153.get_or_init(|| unsafe { __static_init_buf_153() });
    &mut (*(cell as *const buf_153_SyncCell<[c_char; 64]> as *mut buf_153_SyncCell<[c_char; 64]>)).0
}
pub unsafe fn Show_Mouse_154() {
    (*Stub_ShowMouseCalls_110_get_mut()).postfix_inc();
    if ((*Stub_MouseState_109_get_mut()) > (0)) {
        (*Stub_MouseState_109_get_mut()).postfix_dec();
    }
}
pub unsafe fn Hide_Mouse_155() {
    (*Stub_HideMouseCalls_111_get_mut()).postfix_inc();
}
pub unsafe fn Get_Mouse_State_156() -> i32 {
    return (*Stub_MouseState_109_get_mut());
}
pub unsafe fn Bound_136(mut original: i32, mut min: i32, mut max: i32) -> i32 {
    if ((original) < (min)) {
        return min;
    }
    if ((original) > (max)) {
        return max;
    }
    return original;
}
pub unsafe fn strupr_157(mut str: *mut c_char) -> *mut c_char {
    {
        let mut p: *mut c_char = str;
        'loop_: while (!(p).is_null()) && ((*p) != 0) {
            'for_body: {
                if (((*p) as i32) >= (('a' as c_char) as i32))
                    && (((*p) as i32) <= (('z' as c_char) as i32))
                {
                    (*p) = (((((*p) as i32) - (('a' as c_char) as i32))
                        + (('A' as c_char) as i32))
                        as c_char);
                }
            }
            p.postfix_inc();
        }
    }
    return str;
}
pub unsafe fn stricmp_158(mut first: *const c_char, mut second: *const c_char) -> i32 {
    if (!(!(first).is_null())) || (!(!(second).is_null())) {
        return if ((first) == (second)) { 0 } else { -1_i32 };
    }
    'loop_: while ((*first) != 0) && ((*second) != 0) {
        let mut a: c_char = (*first);
        let mut b: c_char = (*second);
        if ((a as i32) >= (('a' as c_char) as i32))
            && ((a as i32) <= (('z' as c_char) as i32))
        {
            a = ((((a as i32) - (('a' as c_char) as i32)) + (('A' as c_char) as i32))
                as c_char);
        }
        if ((b as i32) >= (('a' as c_char) as i32))
            && ((b as i32) <= (('z' as c_char) as i32))
        {
            b = ((((b as i32) - (('a' as c_char) as i32)) + (('A' as c_char) as i32))
                as c_char);
        }
        if ((a as i32) != (b as i32)) {
            return ((a as i32) - (b as i32));
        }
        first.postfix_inc();
        second.postfix_inc();
    }
    return (((*first) as i32) - ((*second) as i32));
}
pub unsafe fn Calculate_CRC_159(mut buffer: *mut c_void, mut length: i64) -> i64 {
    let mut crc: u32 = 0_u32;
    let mut p: *const u8 = (buffer as *const u8);
    let mut words: i64 = ((length) / (4_i64));
    {
        let mut i: i64 = 0_i64;
        'loop_: while ((i) < (words)) {
            'for_body: {
                let mut word: u32 = (((((*p.offset((0) as isize)) as u32)
                    | (((*p.offset((1) as isize)) as u32) << (8)))
                    | (((*p.offset((2) as isize)) as u32) << (16)))
                    | (((*p.offset((3) as isize)) as u32) << (24)));
                crc = (((crc) << (1)) | ((crc) >> (31)));
                crc = (crc).wrapping_add(word);
                p = (p).wrapping_add((4 as i32) as usize);
            }
            i.postfix_inc();
        }
    }
    let mut rest: i64 = ((length) & (3_i64));
    if (rest != 0) {
        let mut word: u32 = 0_u32;
        {
            let mut i: i64 = 0_i64;
            'loop_: while ((i) < (rest)) {
                'for_body: {
                    word |= (((*p.offset((i) as isize)) as u32) << ((8_i64) * (i)));
                }
                i.postfix_inc();
            }
        }
        crc = (((crc) << (1)) | ((crc) >> (31)));
        crc = (crc).wrapping_add(word);
    }
    return (crc as i64);
}
pub unsafe fn Add_CRC_160(mut crc: *mut u32, mut val: u32) {
    let mut hibit: i32 = 0_i32;
    if (((*crc) & (2147483648_u32)) != 0) {
        hibit = 1;
    } else {
        hibit = 0;
    }
    (*crc) = (*crc).wrapping_mul(2_u32);
    (*crc) = (*crc).wrapping_add(val);
    (*crc) = (*crc).wrapping_add((hibit as u32));
}
pub unsafe fn Cardinal_To_Fixed_161(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return 65535_u32;
    }
    return (((cardinal as u32) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_162(mut base: u32, mut fixed: u32) -> u32 {
    let mut temp: u32 = (((base).wrapping_mul(fixed)) as u32).wrapping_add((128_u32 as u32));
    if (((temp) & (4278190080_u32)) != 0) {
        return 65535_u32;
    }
    return (((temp) >> (8)) as u32);
}
pub unsafe fn Version_Number_163() -> i32 {
    return (*Stub_VersionValue_86_get_mut());
}
pub unsafe fn CCDebugString_164(mut string: *mut c_char) {
    (*Stub_DebugStringCalls_95_get_mut()).postfix_inc();
    (unsafe {
        let ___dest: *mut c_char =
            (*Stub_LastDebugString_96_get_mut()).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize);
        cnc_strncpy(
            ___dest,
            if !(string).is_null() {
                (string).cast_const()
            } else {
                c"".as_ptr()
            },
            ___n,
        )
    });
    (*Stub_LastDebugString_96_get_mut())
        [((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
        (0 as c_char);
}
pub unsafe fn Read_MultiPlayer_Settings_165() {
    (*Stub_ReadSettingsCalls_87_get_mut()).postfix_inc();
}
pub unsafe fn Write_MultiPlayer_Settings_166() {
    (*Stub_WriteSettingsCalls_88_get_mut()).postfix_inc();
}
pub unsafe fn Spawn_WChat_167(mut can_launch: bool) -> bool {
    return ((*Stub_SpawnWChatResult_89_get_mut()) != (0));
}
impl Keyboard {
pub unsafe fn Check() -> i32 {
        (*Stub_FocusChecks_112_get_mut()).postfix_inc();
        if ((*Stub_FocusAfterChecks_113_get_mut()) > (0)) {
            (*Stub_FocusAfterChecks_113_get_mut())
                .postfix_dec();
            if ((*Stub_FocusAfterChecks_113_get_mut()) == (0))
            {
                (*GameInFocus_26_get_mut()) = true;
            }
        }
        return (anon_3_KN_NONE as i32);
    }
pub unsafe fn Get() -> i32 {
        return (anon_3_KN_NONE as i32);
    }
pub unsafe fn Clear() {}
}

pub unsafe fn ShowWindow_168(mut hwnd: *mut c_void, mut cmd: i32) -> i32 {
    (*Stub_ShowWindowCalls_114_get_mut()).postfix_inc();
    return 1;
}
pub unsafe fn SetForegroundWindow_169(mut hwnd: *mut c_void) -> i32 {
    (*Stub_SetForegroundCalls_115_get_mut()).postfix_inc();
    return 1;
}
impl IPXManagerClass {
pub unsafe fn Init(this: *mut Self) -> i32 {
        return (*this).InitResult;
    }
pub unsafe fn Is_IPX(this: *mut Self) -> i32 {
        return (*this).InitResult;
    }
pub unsafe fn Set_Timing(
        this: *mut Self,
        mut retrydelta: u64,
        mut maxretries: u64,
        mut timeout: u64,
    ) {
        (*this).TimingRetry = (retrydelta as i32);
        (*this).TimingMaxRetries = (maxretries as i32);
        (*this).TimingTimeout = (timeout as i32);
    }
pub unsafe fn Set_Bridge(this: *mut Self, mut bridge: *mut u8) {
        {
            let mut __tmp_24 = { ((*this).BridgeNetNum.as_mut_ptr() as *mut c_void) };
            let mut __tmp_25 = { (bridge as *const c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_25, __tmp_24, 4_usize)
            }
            __tmp_24
        };
    }
pub unsafe fn Create_Connection(
        this: *mut Self,
        mut id: i32,
        mut name: *mut c_char,
        mut address: *mut IPXAddressClass,
    ) -> bool {
        (*this).CreateCalls.postfix_inc();
        (*this).LastCreateID = id;
        (unsafe {
            let ___dest: *mut c_char = (*this).LastCreateName.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(name).is_null() {
                    (name).cast_const()
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*this).LastCreateName
            [((::std::mem::size_of::<[c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            (0 as c_char);
        return (*this).CreateResult;
    }
pub unsafe fn Delete_Connection(this: *mut Self, mut id: i32) -> bool {
        (*this).DeleteCalls.postfix_inc();
        (*this).LastDeleteID = id;
        return true;
    }
pub unsafe fn Num_Connections(this: *mut Self) -> i32 {
        return 0;
    }
pub unsafe fn Connection_ID(this: *mut Self, mut index: i32) -> i32 {
        return index;
    }
pub unsafe fn Connection_Name(this: *mut Self, mut id: i32) -> *mut c_char {
        (unsafe {
            crate::cnc_snprintf(
                (*this).ConnNameBuf.as_mut_ptr() as *mut c_char,
                ::std::mem::size_of::<[c_char; 64]>() as usize,
                c"CONN%d".as_ptr() as *const c_char,
                (id),
            )
        });
        return (*this).ConnNameBuf.as_mut_ptr();
    }
pub unsafe fn Connection_Address(this: *mut Self, mut id: i32) -> *mut IPXAddressClass {
        return std::ptr::null_mut();
    }
pub unsafe fn Connection_Index(this: *mut Self, mut id: i32) -> i32 {
        return id;
    }
pub unsafe fn Send_Global_Message(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
        mut ack_req: i32,
        mut address: *mut IPXAddressClass,
    ) -> i32 {
        (*this).SendCalls.postfix_inc();
        (*this).LastAck = ack_req;
        (*this).LastLen = buflen;
        if (!(buf).is_null()) && ((buflen) >= (::std::mem::size_of::<GlobalPacketType>() as i32)) {
            (*this).LastSent = (*(buf as *mut GlobalPacketType));
        } else {
            {
                let mut __tmp_26 =
                    { ((&mut (*this).LastSent as *mut GlobalPacketType) as *mut c_void) };
                let mut byte_0 = __tmp_26 as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_26
            };
            if (!(buf).is_null()) && ((buflen) > (0)) {
                {
                    let mut __tmp_27 = {
                        ((&mut (*this).LastSent as *mut GlobalPacketType) as *mut c_void)
                    };
                    let mut __tmp_28 = { (buf).cast_const() };
                    let mut __tmp_29 = {
                        (if ((buflen) < (::std::mem::size_of::<GlobalPacketType>() as i32)) {
                            buflen
                        } else {
                            (::std::mem::size_of::<GlobalPacketType>() as i32)
                        } as usize)
                    };
                    if __tmp_29 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_28, __tmp_27, __tmp_29)
                    }
                    __tmp_27
                };
            }
        }
        return 1;
    }
pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
        mut address: *mut IPXAddressClass,
        mut product_id: *mut u16,
    ) -> i32 {
        (*this).GetCalls.postfix_inc();
        if ((*GlobalHead_124_get_mut())
            >= (*GlobalTail_125_get_mut()))
        {
            return 0;
        }
        let mut packet: GlobalPacketType =
            (*GlobalQueue_122_get_mut())
                [((*GlobalHead_124_get_mut()) % (64))
                    as usize];
        let mut addr: IPXAddressClass =
            (*GlobalAddrQueue_123_get_mut())
                [((*GlobalHead_124_get_mut()) % (64))
                    as usize];
        (*GlobalHead_124_get_mut()).postfix_inc();
        if !(buf).is_null() {
            {
                let mut __tmp_30 =
                    { ((&mut packet as *mut GlobalPacketType) as *const c_void) };
                if ::std::mem::size_of::<GlobalPacketType>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_30,
                        buf,
                        ::std::mem::size_of::<GlobalPacketType>(),
                    )
                }
                buf
            };
        }
        if !(buflen).is_null() {
            (*buflen) = (::std::mem::size_of::<GlobalPacketType>() as i32);
        }
        if !(address).is_null() {
            (*address) = addr;
        }
        if !(product_id).is_null() {
            (*product_id) = (anon_84_COMMAND_AND_CONQUER as u16);
        }
        return 1;
    }
pub unsafe fn Service(this: *mut Self) -> i32 {
        (*this).ServiceCalls.postfix_inc();
        (*TickCount_17_get_mut())
            .Now
            .postfix_inc();
        return 0;
    }
pub unsafe fn Global_Num_Send(this: *mut Self) -> i32 {
        return (*this).NumSendScript;
    }
pub unsafe fn Global_Num_Receive(this: *mut Self) -> i32 {
        return (unsafe { Stub_PendingGlobalPackets_128() });
    }
pub unsafe fn Global_Response_Time(this: *mut Self) -> u64 {
        return (*this).ResponseTimeScript;
    }
pub unsafe fn Configure_Debug(
        this: *mut Self,
        mut index: i32,
        mut offset: i32,
        mut size: i32,
        mut names: *mut *mut c_char,
        mut maxnames: i32,
    ) {
    }
pub unsafe fn Mono_Debug_Print(this: *mut Self, mut index: i32, mut refresh: i32) {}
}

impl TcpipManagerClass {
    pub unsafe fn Get_Connected(this: *mut Self) -> i32 {
        return (*this).Connected;
    }
}
impl DDEServerClass {
pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> *mut c_char {
        return (*this).GameInfo;
    }
pub unsafe fn Get_MPlayer_Game_Info_Length(this: *mut Self) -> i32 {
        return (*this).GameInfoLength;
    }
}

pub unsafe fn Send_Data_To_DDE_Server_170(
    mut data: *mut c_char,
    mut length: i32,
    mut packet_type: i32,
) -> i32 {
    (*Stub_SendDDECalls_90_get_mut()).postfix_inc();
    return ((*Stub_SendDDEResult_91_get_mut()) as i32);
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        if ((house as i32) < (HousesType_HOUSE_GOOD as i32))
            || ((house as i32) >= (HousesType_HOUSE_COUNT as i32))
        {
            return (&mut (*HousePool_131_get_mut())
                [(0) as usize] as *mut HouseClass);
        }
        return (&mut (*HousePool_131_get_mut())
            [(house as i32) as usize] as *mut HouseClass);
    }
}
impl MapClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut forced: bool) {
        (*this).FlagRedrawCalls.postfix_inc();
        (*this).LastForced = if forced { 1 } else { 0 };
    }
}
impl MessageListClass {
pub unsafe fn Init(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut max_msg: i32,
        mut maxchars: i32,
        mut height: i32,
    ) {
        (*this).InitCalls.postfix_inc();
        (*this).InitX = x;
        (*this).InitY = y;
        (*this).InitMaxMsg = max_msg;
        (*this).InitMaxChars = maxchars;
        (*this).InitHeight = height;
        (*this).MaxChars = maxchars;
        (*this).Editing = 0;
        (*this).PendingRemove = 0;
        (*this).EditStorage[(0) as usize] = (0 as c_char);
        (*this).EditInitPos = 0;
        (*this).EditCurPos = 0;
    }
pub unsafe fn Add_Message(
        this: *mut Self,
        mut txt: *mut c_char,
        mut color: i32,
        mut style: u16,
        mut timeout: i32,
        mut magic_number: u16,
        mut crc: u16,
    ) -> *mut TextLabelClass {
        (*this).AddMessageCalls.postfix_inc();
        (unsafe {
            let ___dest: *mut c_char = (*this).LastMessage.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(txt).is_null() {
                    (txt).cast_const()
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*this).LastMessage
            [((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            (0 as c_char);
        (*this).LastColor = color;
        (*this).LastTimeout = timeout;
        (*this).LastMagic = magic_number;
        (*this).LastCRC = crc;
        return std::ptr::null_mut();
    }
pub unsafe fn Add_Edit(
        this: *mut Self,
        mut color: i32,
        mut style: u16,
        mut to: *mut c_char,
        mut width: i32,
    ) -> *mut TextLabelClass {
        (*this).AddEditCalls.postfix_inc();
        if ((*this).Editing != 0) {
            return std::ptr::null_mut();
        }
        (unsafe {
            let ___dest: *mut c_char = (*this).EditStorage.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize);
            cnc_strncpy(
                ___dest,
                if !(to).is_null() {
                    (to).cast_const()
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*this).EditStorage
            [((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            (0 as c_char);
        (*this).EditInitPos =
            ((cnc_strlen(((*this).EditStorage.as_mut_ptr()).cast_const())) as i32);
        (*this).EditCurPos = (*this).EditInitPos;
        (*this).Editing = 1;
        (*this).PendingRemove = 0;
        return std::ptr::null_mut();
    }
pub unsafe fn Get_Edit_Buf(this: *mut Self) -> *mut c_char {
        if !((*this).Editing != 0) {
            return std::ptr::null_mut();
        }
        return (*this)
            .EditStorage
            .as_mut_ptr()
            .offset(((*this).EditInitPos) as isize);
    }
pub unsafe fn Manage(this: *mut Self) -> i32 {
        (*this).ManageCalls.postfix_inc();
        if ((*this).PendingRemove != 0) {
            (*this).Editing = 0;
            (*this).PendingRemove = 0;
            return 1;
        }
        return 0;
    }
pub unsafe fn Input(this: *mut Self, mut input: *mut i32) -> i32 {
        (*this).InputCalls.postfix_inc();
        if ((*input) == (anon_3_KN_NONE as i32)) {
            return 0;
        }
        if !((*this).Editing != 0) {
            return 0;
        }
        let mut ascii: i32 = ((*input) & (255));
        if ((ascii) == ((anon_3_KN_ESC as i32) & (255))) {
            (*this).PendingRemove = 1;
            (*input) = (anon_3_KN_NONE as i32);
            return 0;
        }
        if ((ascii) == ((anon_3_KN_RETURN as i32) & (255))) {
            (*this).PendingRemove = 1;
            (*input) = (anon_3_KN_NONE as i32);
            return 3;
        }
        if ((ascii) == ((anon_3_KN_BACKSPACE as i32) & (255))) {
            if (((*this).EditCurPos) > ((*this).EditInitPos)) {
                (*this).EditCurPos.postfix_dec();
                (*this).EditStorage[((*this).EditCurPos) as usize] = (0 as c_char);
                (*input) = (anon_3_KN_NONE as i32);
                return 2;
            }
            (*input) = (anon_3_KN_NONE as i32);
            return 0;
        }
        if (((!(((*input) & (4096)) != 0)) && (!(((*input) & (anon_3_KN_BUTTON as i32)) != 0)))
            && ((ascii) >= ((' ' as c_char) as i32)))
            && ((ascii) <= (127))
        {
            if ((((*this).EditCurPos) - ((*this).EditInitPos)) < (((*this).MaxChars) - (1)))
                && (((*this).EditCurPos)
                    < ((::std::mem::size_of::<[c_char; 256]>() as i32) - (1)))
            {
                (*this).EditStorage[((*this).EditCurPos.postfix_inc()) as usize] =
                    (ascii as c_char);
                (*this).EditStorage[((*this).EditCurPos) as usize] = (0 as c_char);
                (*input) = (anon_3_KN_NONE as i32);
                return 1;
            }
        }
        (*input) = (anon_3_KN_NONE as i32);
        return 0;
    }
pub unsafe fn Draw(this: *mut Self) {
        (*this).DrawCalls.postfix_inc();
    }
pub unsafe fn Num_Messages(this: *mut Self) -> i32 {
        return (*this).AddMessageCalls;
    }
pub unsafe fn Set_Width(this: *mut Self, mut width: i32) {}
}

impl CCMessageBox {
pub unsafe fn Process_2(this: *mut Self, mut text: i32) -> i32 {
        (*Stub_MessageBoxCalls_92_get_mut()).postfix_inc();
        (*Stub_LastMessageBoxText_93_get_mut()) = text;
        (*Stub_LastMessageBoxCaption_94_get_mut()) = 0;
        return 0;
    }
pub unsafe fn Process_3(this: *mut Self, mut text: i32, mut caption: i32) -> i32 {
        (*Stub_MessageBoxCalls_92_get_mut()).postfix_inc();
        (*Stub_LastMessageBoxText_93_get_mut()) = text;
        (*Stub_LastMessageBoxCaption_94_get_mut()) = caption;
        return 0;
    }
pub unsafe fn Process_4(
        this: *mut Self,
        mut text: i32,
        mut caption: i32,
        mut unused: *mut c_void,
    ) -> i32 {
        return (unsafe { CCMessageBox::Process_3(this, text, caption) });
    }
}

pub unsafe fn MAX_171(mut a: u64, mut b: u64) -> u64 {
    return if ((a) > (b)) { a } else { b };
}
pub unsafe fn MAX_172(mut a: u32, mut b: u32) -> u32 {
    return if ((a) > (b)) { a } else { b };
}
pub type JoinStateType = i32;
pub const JoinStateType_JOIN_REJECTED: JoinStateType = -1;
pub const JoinStateType_JOIN_NOTHING: JoinStateType = 0;
pub const JoinStateType_JOIN_WAIT_CONFIRM: JoinStateType = 1;
pub const JoinStateType_JOIN_CONFIRMED: JoinStateType = 2;
pub const JoinStateType_JOIN_GAME_START: JoinStateType = 3;
pub type JoinEventType = u32;
pub const JoinEventType_EV_NONE: JoinEventType = 0;
pub const JoinEventType_EV_STATE_CHANGE: JoinEventType = 1;
pub const JoinEventType_EV_NEW_GAME: JoinEventType = 2;
pub const JoinEventType_EV_NEW_PLAYER: JoinEventType = 3;
pub const JoinEventType_EV_PLAYER_SIGNOFF: JoinEventType = 4;
pub const JoinEventType_EV_GAME_SIGNOFF: JoinEventType = 5;
pub const JoinEventType_EV_GAME_OPTIONS: JoinEventType = 6;
pub const JoinEventType_EV_MESSAGE: JoinEventType = 7;
pub unsafe fn Init_Network_173() -> bool {
    let mut net: [u8; 4] = <[u8; 4]>::default();
    let mut node: [u8; 6] = <[u8; 6]>::default();
    if !((unsafe {
        IPXManagerClass::Init(&raw mut (*Ipx_29_get_mut()))
    }) != 0)
    {
        return (false);
    }
    if !(!(*MetaPacket_45_get_mut()).is_null()) {
        (*MetaPacket_45_get_mut()) = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(::std::mem::size_of::<EventClass>() as usize).wrapping_mul(256_usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    }
    if !(((*GameToPlay_37_get_mut()) as i32)
        == (GameEnum_GAME_INTERNET as i32))
    {
        if ((*IsBridge_43_get_mut()) != 0) {
            (unsafe {
                IPXAddressClass::Get_Address(
                    &raw mut (*BridgeNet_44_get_mut()),
                    net.as_mut_ptr(),
                    node.as_mut_ptr(),
                )
            });
            (unsafe {
                IPXManagerClass::Set_Bridge(
                    &raw mut (*Ipx_29_get_mut()),
                    net.as_mut_ptr(),
                )
            });
        }
    }
    return (true);
}
pub unsafe fn Shutdown_Network_174() {
    {
        let mut __p = (*MetaPacket_45_get_mut());
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<c_char>(),
            )))
        }
    };
    (*MetaPacket_45_get_mut()) = std::ptr::null_mut();
    (*MPlayerGameName_52_get_mut())[(0) as usize] =
        (0 as c_char);
}
pub unsafe fn Process_Global_Packet_175(
    mut packet: *mut GlobalPacketType,
    mut address: *mut IPXAddressClass,
) -> bool {
    let mut mypacket: GlobalPacketType = std::mem::zeroed();
    if (((*packet).Command as i32) == (NetCommandType_NET_QUERY_GAME as i32))
        && (((*NetStealth_42_get_mut()) as i32) == (0))
    {
        if (((cnc_strlen(
            ((*MPlayerName_51_get_mut()).as_mut_ptr())
                .cast_const(),
        )) > (0_usize))
            && ((cnc_strlen(
                ((*MPlayerGameName_52_get_mut()).as_mut_ptr())
                    .cast_const(),
            )) > (0_usize)))
            && ((!(*NetOpen_41_get_mut()))
                || ((*NetOpen_41_get_mut())
                    && (!(cnc_strcmp(
                        ((*MPlayerName_51_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((*MPlayerGameName_52_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                    ) != 0))))
        {
            {
                let mut __tmp_0 = { (packet as *mut c_void) };
                let mut byte_0 = __tmp_0 as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
            mypacket.Command = NetCommandType_NET_ANSWER_GAME;
            (unsafe {
                cnc_strcpy(
                    mypacket.Name.as_mut_ptr(),
                    ((*MPlayerGameName_52_get_mut())
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            if (*IsV107_40_get_mut()) {
                mypacket.U.GameInfo.Version = 1_u64;
            } else {
                mypacket.U.GameInfo.Version = 2_u64;
            }
            mypacket.U.GameInfo.IsOpen =
                ((*NetOpen_41_get_mut()) as u32);
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&mut mypacket as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    1,
                    address,
                )
            });
        }
        return (true);
    } else {
        if (((((*packet).Command as i32) == (NetCommandType_NET_QUERY_PLAYER as i32))
            && (!(cnc_strcmp(
                ((*packet).Name.as_mut_ptr()).cast_const(),
                ((*MPlayerGameName_52_get_mut()).as_mut_ptr())
                    .cast_const(),
            ) != 0)))
            && ((cnc_strlen(
                ((*MPlayerGameName_52_get_mut()).as_mut_ptr())
                    .cast_const(),
            )) > (0_usize)))
            && (((*NetStealth_42_get_mut()) as i32) == (0))
        {
            {
                let mut __tmp_1 = { (packet as *mut c_void) };
                let mut byte_0 = __tmp_1 as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_1
            };
            mypacket.Command = NetCommandType_NET_ANSWER_PLAYER;
            (unsafe {
                cnc_strcpy(
                    mypacket.Name.as_mut_ptr(),
                    ((*MPlayerName_51_get_mut()).as_mut_ptr())
                        .cast_const(),
                )
            });
            mypacket.U.PlayerInfo.House =
                (*MPlayerHouse_60_get_mut());
            mypacket.U.PlayerInfo.Color =
                ((*MPlayerColorIdx_58_get_mut()) as u32);
            mypacket.U.PlayerInfo.NameCRC = ((unsafe {
                Compute_Name_CRC_177(
                    (*MPlayerGameName_52_get_mut())
                        .as_mut_ptr(),
                )
            }) as u32);
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&mut mypacket as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    1,
                    address,
                )
            });
            return (true);
        }
    }
    return (false);
}
pub unsafe fn Destroy_Connection_178(mut id: i32, mut error: i32) {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut house: HousesType = (0 as c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut txt: [c_char; 80] = [(0 as c_char); 80];
    txt[(0) as usize] = ('\0' as c_char);
    if ((error) == (1)) {
        (unsafe {
            cnc_sprintf(
                txt.as_mut_ptr(),
                (unsafe { Text_String_16(296) }),
                Box::new([CrtArg::Str(unsafe { IPXManagerClass::Connection_Name(
                        &raw mut (*Ipx_29_get_mut()),
                        id,
                    ) })]),
            )
        });
    } else if ((error) == (0)) {
        (unsafe {
            cnc_sprintf(
                txt.as_mut_ptr(),
                (unsafe { Text_String_16(297) }),
                Box::new([CrtArg::Str(unsafe { IPXManagerClass::Connection_Name(
                        &raw mut (*Ipx_29_get_mut()),
                        id,
                    ) })]),
            )
        });
    }
    if (cnc_strlen((txt.as_mut_ptr()).cast_const()) != 0) {
        (unsafe {
            MessageListClass::Add_Message(
                &raw mut (*Messages_35_get_mut()),
                txt.as_mut_ptr(),
                (*MPlayerTColors_71_get_mut())
                    [(unsafe { MPlayerID_To_ColorIndex_23(((id as u8) as u16)) }) as usize],
                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_FULLSHADOW as i32)) as u16),
                600,
                0_u16,
                0_u16,
            )
        });
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*Map_34_get_mut()),
                false,
            )
        });
    }
    (unsafe {
        IPXManagerClass::Delete_Connection(
            &raw mut (*Ipx_29_get_mut()),
            id,
        )
    });
    i = 0;
    'loop_: while ((i) < (*MPlayerCount_56_get_mut())) {
        'for_body: {
            if (((*MPlayerID_54_get_mut())[(i) as usize]
                as i32)
                == ((id as u8) as i32))
            {
                house = (*MPlayerHouses_55_get_mut())
                    [(i) as usize];
                housep = (unsafe { HouseClass::As_Pointer(house) });
                (*housep).IsHuman = (false as u32);
                (*housep).IsStarted = (true as u32);
                j = i;
                'loop__3: while ((j)
                    < ((*MPlayerCount_56_get_mut()) - (1)))
                {
                    'for_body_3: {
                        (*MPlayerID_54_get_mut())
                            [(j) as usize] =
                            (*MPlayerID_54_get_mut())
                                [((j) + (1)) as usize];
                        (*MPlayerHouses_55_get_mut())
                            [(j) as usize] =
                            (*MPlayerHouses_55_get_mut())
                                [((j) + (1)) as usize];
                        (unsafe {
                            let ___dest: *mut c_char =
                                (*MPlayerNames_53_get_mut())
                                    [(j) as usize]
                                    .as_mut_ptr();
                            let ___src: *const c_char =
                                ((*MPlayerNames_53_get_mut())
                                    [((j) + (1)) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                            cnc_strcpy(___dest, ___src)
                        });
                        (*TheirProcessTime_74_get_mut())
                            [(j) as usize] =
                            (*TheirProcessTime_74_get_mut())
                                [((j) + (1)) as usize];
                    }
                    j.postfix_inc();
                }
            }
        }
        i.postfix_inc();
    }
    (*MPlayerCount_56_get_mut()).postfix_dec();
    if ((*MPlayerCount_56_get_mut()) == (1)) {
        (unsafe {
            cnc_sprintf(
                txt.as_mut_ptr(),
                c"%s".as_ptr(),
                Box::new([CrtArg::Str((unsafe { Text_String_16(670) }))]),
            )
        });
        (unsafe {
            MessageListClass::Add_Message(
                &raw mut (*Messages_35_get_mut()),
                txt.as_mut_ptr(),
                (*MPlayerTColors_71_get_mut())
                    [(unsafe { MPlayerID_To_ColorIndex_23(((id as u8) as u16)) }) as usize],
                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_FULLSHADOW as i32)) as u16),
                600,
                0_u16,
                0_u16,
            )
        });
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*Map_34_get_mut()),
                false,
            )
        });
    }
}
pub unsafe fn Remote_Connect_180() -> bool {
    let mut rc: i32 = 0_i32;
    let mut stealth: i32 = 0_i32;
    (unsafe {
        IPXManagerClass::Set_Timing(
            &raw mut (*Ipx_29_get_mut()),
            30_u64,
            (-1_i32 as u64),
            600_u64,
        )
    });
    stealth = ((*NetStealth_42_get_mut()) as i32);
    (*NetStealth_42_get_mut()) = false;
    (*MPlayerGameName_52_get_mut())[(0) as usize] =
        (0 as c_char);
    (*NetOpen_41_get_mut()) = true;
    (unsafe { Read_MultiPlayer_Settings_165() });
    'loop_: while true {
        rc = (unsafe { Net_Join_Dialog_181() });
        if ((rc) == (-1_i32)) {
            (*NetStealth_42_get_mut()) = (stealth != 0);
            (*NetOpen_41_get_mut()) = false;
            return (false);
        } else {
            if ((rc) == (0)) {
                (unsafe { Write_MultiPlayer_Settings_166() });
                (*NetStealth_42_get_mut()) = (stealth != 0);
                (*NetOpen_41_get_mut()) = false;
                return (true);
            } else {
                if ((rc) == (1)) {
                    if ((unsafe { Net_New_Dialog_182() }) != 0) {
                        (unsafe { Write_MultiPlayer_Settings_166() });
                        (*NetOpen_41_get_mut()) = false;
                        (*NetStealth_42_get_mut()) =
                            (stealth != 0);
                        (*NetOpen_41_get_mut()) = false;
                        return (true);
                    } else {
                        continue 'loop_;
                    }
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Server_Remote_Connect_183() -> bool {
    let mut stealth: i32 = 0_i32;
    (unsafe {
        IPXManagerClass::Set_Timing(
            &raw mut (*Ipx_29_get_mut()),
            30_u64,
            (-1_i32 as u64),
            600_u64,
        )
    });
    stealth = ((*NetStealth_42_get_mut()) as i32);
    (*NetStealth_42_get_mut()) = false;
    (*NetOpen_41_get_mut()) = true;
    (unsafe { Read_MultiPlayer_Settings_165() });
    if !((unsafe { Net_Fake_New_Dialog_184() }) != 0) {
        (unsafe { Write_MultiPlayer_Settings_166() });
        return (false);
    }
    (*NetOpen_41_get_mut()) = false;
    (*NetStealth_42_get_mut()) = (stealth != 0);
    (unsafe { Write_MultiPlayer_Settings_166() });
    return (true);
}
pub unsafe fn Client_Remote_Connect_185() -> bool {
    let mut rc: i32 = 0_i32;
    let mut stealth: i32 = 0_i32;
    (unsafe {
        IPXManagerClass::Set_Timing(
            &raw mut (*Ipx_29_get_mut()),
            30_u64,
            (-1_i32 as u64),
            600_u64,
        )
    });
    stealth = ((*NetStealth_42_get_mut()) as i32);
    (*NetStealth_42_get_mut()) = false;
    (*NetOpen_41_get_mut()) = true;
    (unsafe { Read_MultiPlayer_Settings_165() });
    rc = (unsafe { Net_Fake_Join_Dialog_186() });
    (unsafe { Write_MultiPlayer_Settings_166() });
    (*NetStealth_42_get_mut()) = (stealth != 0);
    (*NetOpen_41_get_mut()) = false;
    if ((rc) == (-1_i32)) {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Net_Join_Dialog_181() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*SeenBuff_18_get_mut()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    let mut d_dialog_w: i32 = ((287) * (factor));
    let mut d_dialog_h: i32 = ((198) * (factor));
    let mut d_dialog_x: i32 = ((((320) * (factor)) - (d_dialog_w)) / (2));
    let mut d_dialog_y: i32 = ((((200) * (factor)) - (d_dialog_h)) / (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_txt6_h: i32 = (((6) * (factor)) + (1));
    let mut d_margin1: i32 = ((5) * (factor));
    let mut d_margin2: i32 = ((2) * (factor));
    let mut d_name_w: i32 = ((70) * (factor));
    let mut d_name_h: i32 = ((9) * (factor));
    let mut d_name_x: i32 = ((d_dialog_cx) - ((10) * (factor)));
    let mut d_name_y: i32 = ((((d_dialog_y) + (d_margin1)) + (d_txt6_h)) + (d_txt6_h));
    let mut d_gdi_w: i32 = ((30) * (factor));
    let mut d_gdi_h: i32 = ((9) * (factor));
    let mut d_gdi_x: i32 = ((d_dialog_cx) - ((10) * (factor)));
    let mut d_gdi_y: i32 = (((d_name_y) + (d_name_h)) + (d_margin2));
    let mut d_nod_w: i32 = ((30) * (factor));
    let mut d_nod_h: i32 = ((9) * (factor));
    let mut d_nod_x: i32 = ((d_gdi_x) + (d_gdi_w));
    let mut d_nod_y: i32 = (((d_name_y) + (d_name_h)) + (d_margin2));
    let mut d_color_w: i32 = ((10) * (factor));
    let mut d_color_h: i32 = ((9) * (factor));
    let mut d_color_y: i32 = (((d_nod_y) + (d_nod_h)) + (d_margin2));
    let mut d_gamelist_w: i32 = ((160) * (factor));
    let mut d_gamelist_h: i32 = ((27) * (factor));
    let mut d_gamelist_x: i32 = ((d_dialog_x) + (d_margin1));
    let mut d_gamelist_y: i32 = ((((d_color_y) + (d_color_h)) + (d_margin1)) + (d_txt6_h));
    let mut d_playerlist_w: i32 = ((106) * (factor));
    let mut d_playerlist_h: i32 = ((27) * (factor));
    let mut d_playerlist_x: i32 =
        ((((d_dialog_x) + (d_dialog_w)) - (d_margin1)) - (d_playerlist_w));
    let mut d_playerlist_y: i32 = ((((d_color_y) + (d_color_h)) + (d_margin1)) + (d_txt6_h));
    let mut d_msg1_y: i32 = (((d_gamelist_y) + (d_gamelist_h)) + (d_margin1));
    let mut d_msg2_y: i32 = ((d_msg1_y) + (d_txt6_h));
    let mut d_msg3_y: i32 = ((d_msg2_y) + (d_txt6_h));
    let mut d_msg4_y: i32 = ((d_msg3_y) + (d_txt6_h));
    let mut d_msg5_y: i32 = ((d_msg4_y) + (d_txt6_h));
    let mut d_join_w: i32 = ((40) * (factor));
    let mut d_join_h: i32 = ((9) * (factor));
    let mut d_join_x: i32 = (((d_dialog_x) + ((d_dialog_w) / (6))) - ((d_join_w) / (2)));
    let mut d_join_y: i32 = (((d_msg5_y) + (d_txt6_h)) + (d_margin1));
    let mut d_cancel_w: i32 = ((40) * (factor));
    let mut d_cancel_h: i32 = ((9) * (factor));
    let mut d_cancel_x: i32 = ((d_dialog_cx) - ((d_cancel_w) / (2)));
    let mut d_cancel_y: i32 = (((d_msg5_y) + (d_txt6_h)) + (d_margin1));
    let mut d_new_w: i32 = ((40) * (factor));
    let mut d_new_h: i32 = ((9) * (factor));
    let mut d_new_x: i32 = (((d_dialog_x) + (((d_dialog_w) * (5)) / (6))) - ((d_new_w) / (2)));
    let mut d_new_y: i32 = (((d_msg5_y) + (d_txt6_h)) + (d_margin1));
    let mut d_message_w: i32 = ((d_dialog_w) - ((d_margin1) * (2)));
    let mut d_message_h: i32 = ((34) * (factor));
    let mut d_message_x: i32 = ((d_dialog_x) + (d_margin1));
    let mut d_message_y: i32 = (((d_cancel_y) + (d_cancel_h)) + (d_margin1));
    let mut d_send_w: i32 = ((80) * (factor));
    let mut d_send_h: i32 = ((9) * (factor));
    let mut d_send_x: i32 = ((d_dialog_cx) - ((d_send_w) / (2)));
    let mut d_send_y: i32 = (((d_message_y) + (d_message_h)) + (d_margin2));
    let mut display: RedrawType = RedrawType_REDRAW_ALL;
    let mut process: bool = true;
    let mut input: i32 = 0_i32;
    let mut cbox_x: [i32; 6] = [
        d_gdi_x,
        ((d_gdi_x) + (d_color_w)),
        ((d_gdi_x) + ((d_color_w) * (2))),
        ((d_gdi_x) + ((d_color_w) * (3))),
        ((d_gdi_x) + ((d_color_w) * (4))),
        ((d_gdi_x) + ((d_color_w) * (5))),
    ];
    let mut joinstate: JoinStateType = JoinStateType_JOIN_NOTHING;
    let mut namebuf: [c_char; 12] = [(0 as c_char); 12];
    let mut tabs: [i32; 1] = [((77) * (factor))];
    let mut game_index: i32 = -1_i32;
    let mut join_index: i32 = -1_i32;
    let mut rc: i32 = 0;
    let mut event: JoinEventType = 0_u32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut txt: [c_char; 80] = [(0 as c_char); 80];
    let mut p: *const c_char = std::ptr::null();
    let mut parms_received: i32 = 0_i32;
    let mut found: i32 = 0_i32;
    let mut tmp_id: [u8; 6] = [0_u8; 6];
    let mut min_index: i32 = 0_i32;
    let mut min_id: u8 = 0_u8;
    let mut id: u8 = 0_u8;
    let mut item: *mut c_char = std::ptr::null_mut();
    let mut starttime: u64 = 0_u64;
    let mut who: *mut NodeNameType = std::ptr::null_mut();
    let mut message_length: i32 = 0_i32;
    let mut sent_so_far: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    let mut up_button: *const c_void = std::ptr::null();
    let mut down_button: *const c_void = std::ptr::null();
    if (*InMainLoop_27_get_mut()) {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN.SHP".as_ptr()).cast_mut()) });
    } else {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP2.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN2.SHP".as_ptr()).cast_mut()) });
    }
    let mut commands: *mut GadgetClass = std::ptr::null_mut();
    let mut name_edt: EditClass = std::mem::zeroed();
    EditClass::construct_1(&raw mut name_edt, 
            (anon_187_BUTTON_NAME as i32),
            namebuf.as_mut_ptr(),
            12,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_name_x,
            d_name_y,
            d_name_w,
            d_name_h,
            EditClass_EditStyle_ALPHANUMERIC
        );
    let mut gdibtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut gdibtn, 
            (anon_187_BUTTON_GDI as u32),
            241,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_gdi_x,
            d_gdi_y,
            d_gdi_w,
            d_gdi_h,
            (false as i32)
        );
    let mut nodbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut nodbtn, 
            (anon_187_BUTTON_NOD as u32),
            242,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_nod_x,
            d_nod_y,
            d_nod_w,
            d_nod_h,
            (false as i32)
        );
    let mut gamelist: ListClass = std::mem::zeroed();
    ListClass::construct_1(&raw mut gamelist, 
            (anon_187_BUTTON_GAMELIST as i32),
            d_gamelist_x,
            d_gamelist_y,
            d_gamelist_w,
            d_gamelist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        );
    let mut playerlist: ColorListClass = std::mem::zeroed();
    ColorListClass::construct_1(&raw mut playerlist, 
            (anon_187_BUTTON_PLAYERLIST as i32),
            d_playerlist_x,
            d_playerlist_y,
            d_playerlist_w,
            d_playerlist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        );
    let mut joinbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut joinbtn, 
            (anon_187_BUTTON_JOIN as u32),
            256,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_join_x,
            d_join_y,
            d_join_w,
            d_join_h,
            (false as i32)
        );
    let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut cancelbtn, 
            (anon_187_BUTTON_CANCEL as u32),
            27,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h,
            (false as i32)
        );
    let mut newbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut newbtn, 
            (anon_187_BUTTON_NEW as u32),
            255,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_new_x,
            d_new_y,
            d_new_w,
            d_new_h,
            (false as i32)
        );
    let mut sendbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut sendbtn, 
            (anon_187_BUTTON_SEND as u32),
            257,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_send_x,
            d_send_y,
            d_send_w,
            d_send_h,
            (false as i32)
        );
    (unsafe { ListClass::Set_Tabs((&raw mut playerlist as *mut ListClass), (tabs.as_mut_ptr()).cast_const()) });
    (*MPlayerColorIdx_58_get_mut()) =
        (*MPlayerPrefColor_59_get_mut());
    (unsafe {
        cnc_strcpy(
            namebuf.as_mut_ptr(),
            ((*MPlayerName_51_get_mut()).as_mut_ptr())
                .cast_const(),
        )
    });
    (unsafe { EditClass::Set_Text(&raw mut name_edt, namebuf.as_mut_ptr(), 12) });
    (unsafe {
        EditClass::Set_Color(
            &raw mut name_edt,
            (*MPlayerTColors_71_get_mut())
                [(*MPlayerColorIdx_58_get_mut()) as usize],
        )
    });
    (unsafe {
        ColorListClass::Set_Selected_Style(
            &raw mut playerlist,
            ColorListClass_SelectEnum_SELECT_NONE,
            -1_i32,
        )
    });
    if (((*MPlayerHouse_60_get_mut()) as i32)
        == (HousesType_HOUSE_GOOD as i32))
    {
        (unsafe { ToggleClass::Turn_On((&raw mut gdibtn as *mut ToggleClass)) });
    } else {
        (unsafe { ToggleClass::Turn_On((&raw mut nodbtn as *mut ToggleClass)) });
    }
    (unsafe {
        Fancy_Text_Print_139(
            c"".as_ptr(),
            0_u32,
            0_u32,
            (anon_1_CC_GREEN as u32),
            (anon_0_TBLACK as u32),
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
        )
    });
    (unsafe {
        MessageListClass::Init(
            &raw mut (*Messages_35_get_mut()),
            ((d_message_x) + (2)),
            ((d_message_y) + (2)),
            4,
            ((28) * (3)),
            d_txt6_h,
        )
    });
    (unsafe { Send_Join_Queries_188(game_index, 1, 0) });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass),
            (*Palette_22_get_mut()),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Set_Palette_148((*Palette_22_get_mut())) });
    'loop_: while ((unsafe { Get_Mouse_State_156() }) > (0)) {
        (unsafe { Show_Mouse_154() });
    }
    'loop_: while process {
        if ((*AllSurfaces_21_get_mut()).SurfacesRestored != 0)
        {
            (*AllSurfaces_21_get_mut()).SurfacesRestored = 0;
            display = RedrawType_REDRAW_ALL;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_155() });
            if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                (unsafe {
                    Load_Title_Screen_146(
                        (c"HTITLE.PCX".as_ptr()).cast_mut(),
                        (&raw mut (*HidPage_19_get_mut())
                            as *mut GraphicViewPortClass),
                        (*Palette_22_get_mut()),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
                (unsafe {
                    Set_Palette_148((*Palette_22_get_mut()))
                });
                (unsafe { Dialog_Box_141(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                (unsafe { Draw_Caption_142(254, d_dialog_x, d_dialog_y, d_dialog_w) });
                (unsafe {
                    Fancy_Text_Print_140(
                        258,
                        (((d_name_x) - (5)) as u32),
                        (((d_name_y) + (1)) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_RIGHT as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_NOSHADOW as i32)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_140(
                        259,
                        (((d_gdi_x) - (5)) as u32),
                        (((d_gdi_y) + (1)) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_RIGHT as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_NOSHADOW as i32)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_140(
                        260,
                        (((cbox_x[(0) as usize]) - (5)) as u32),
                        (((d_color_y) + (1)) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_RIGHT as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_NOSHADOW as i32)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_140(
                        261,
                        (((d_gamelist_x) + ((d_gamelist_w) / (2))) as u32),
                        (((d_gamelist_y) - (d_txt6_h)) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_NOSHADOW as i32)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_140(
                        262,
                        (((d_playerlist_x) + ((d_playerlist_w) / (2))) as u32),
                        (((d_playerlist_y) - (d_txt6_h)) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_NOSHADOW as i32)) as u16),
                    )
                });
                if ((joinstate as i32) > (JoinStateType_JOIN_NOTHING as i32)) {
                    (unsafe {
                        Fancy_Text_Print_139(
                            (namebuf.as_mut_ptr()).cast_const(),
                            (d_name_x as u32),
                            (((d_name_y) + (1)) as u32),
                            (anon_1_CC_GREEN as u32),
                            (anon_0_TBLACK as u32),
                            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                | (anon_2_TPF_NOSHADOW as i32))
                                as u16),
                        )
                    });
                    if (((*MPlayerHouse_60_get_mut()) as i32)
                        == (HousesType_HOUSE_GOOD as i32))
                    {
                        (unsafe {
                            Fancy_Text_Print_140(
                                241,
                                (d_gdi_x as u32),
                                (((d_gdi_y) + (1)) as u32),
                                (anon_1_CC_GREEN as u32),
                                (anon_0_TBLACK as u32),
                                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_NOSHADOW as i32))
                                    as u16),
                            )
                        });
                    } else {
                        (unsafe {
                            Fancy_Text_Print_140(
                                242,
                                (d_gdi_x as u32),
                                (((d_gdi_y) + (1)) as u32),
                                (anon_1_CC_GREEN as u32),
                                (anon_0_TBLACK as u32),
                                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_NOSHADOW as i32))
                                    as u16),
                            )
                        });
                    }
                }
                (unsafe { GadgetClass::Zap((&raw mut cancelbtn as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut gamelist as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut playerlist as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut gdibtn as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut nodbtn as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut name_edt as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut joinbtn as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut newbtn as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut sendbtn as *mut GadgetClass)) });
                commands = (&mut cancelbtn as *mut TextButtonClass as *mut GadgetClass);
                (unsafe { GadgetClass::Add_Tail((&raw mut gamelist as *mut GadgetClass), &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail((&raw mut playerlist as *mut GadgetClass), &mut (*commands)) });
                if ((joinstate as i32) <= (JoinStateType_JOIN_NOTHING as i32)) {
                    (unsafe { GadgetClass::Add_Tail((&raw mut gdibtn as *mut GadgetClass), &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail((&raw mut nodbtn as *mut GadgetClass), &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail((&raw mut name_edt as *mut GadgetClass), &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail((&raw mut joinbtn as *mut GadgetClass), &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail((&raw mut newbtn as *mut GadgetClass), &mut (*commands)) });
                }
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    (unsafe { GadgetClass::Add_Tail((&raw mut sendbtn as *mut GadgetClass), &mut (*commands)) });
                }
            }
            if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
            }
            if ((display as i32) >= (RedrawType_REDRAW_COLORS as i32)) {
                i = 0;
                'loop__4: while ((i) < (6)) {
                    'for_body: {
                        (unsafe {
                            let _sx: i32 = ((cbox_x[(i) as usize]) + (1));
                            let _sy: i32 = ((d_color_y) + (1));
                            let _dx: i32 = ((((cbox_x[(i) as usize]) + (1)) + (d_color_w)) - (2));
                            let _dy: i32 = ((((d_color_y) + (1)) + (d_color_h)) - (2));
                            let _color: u8 = ((*MPlayerGColors_72_get_mut())[(i) as usize] as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*LogicPage_20_get_mut())),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        if ((i)
                            == (*MPlayerColorIdx_58_get_mut()))
                        {
                            (unsafe {
                                Draw_Box_143(
                                    cbox_x[(i) as usize],
                                    d_color_y,
                                    d_color_w,
                                    d_color_h,
                                    BoxStyleEnum_BOXSTYLE_GREEN_DOWN,
                                    (false as i32),
                                )
                            });
                        } else {
                            (unsafe {
                                Draw_Box_143(
                                    cbox_x[(i) as usize],
                                    d_color_y,
                                    d_color_w,
                                    d_color_h,
                                    BoxStyleEnum_BOXSTYLE_GREEN_RAISED,
                                    (false as i32),
                                )
                            });
                        }
                    }
                    i.postfix_inc();
                }
            }
            if ((display as i32) >= (RedrawType_REDRAW_MESSAGE as i32)) {
                (unsafe {
                    Draw_Box_143(
                        d_message_x,
                        d_message_y,
                        d_message_w,
                        d_message_h,
                        BoxStyleEnum_BOXSTYLE_GREEN_BORDER,
                        (true as i32),
                    )
                });
                (unsafe {
                    MessageListClass::Draw(
                        &raw mut (*Messages_35_get_mut()),
                    )
                });
                (unsafe {
                    let _sx: i32 = ((d_dialog_x) + (2));
                    let _dx: i32 = (((d_dialog_x) + (d_dialog_w)) - (4));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*LogicPage_20_get_mut())),
                        _sx,
                        d_msg1_y,
                        _dx,
                        ((d_msg5_y) + (d_txt6_h)),
                        (anon_0_BLACK as u8),
                    )
                });
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32))
                    && (parms_received != 0)
                {
                    p = (unsafe { Text_String_16(263) });
                    if ((*ScenarioIdx_39_get_mut())
                        != (-1_i32))
                    {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([
                                    CrtArg::Str(p),
                                    CrtArg::Str((*(unsafe { DynamicVectorClass_char_ptr_::operator_index_3(
                                            &raw mut (*MPlayerScenarios_82_get_mut()),
                                            (*ScenarioIdx_39_get_mut()),
                                        )
                                     }))),
                                ]),
                            )
                        });
                        (unsafe {
                            Fancy_Text_Print_139(
                                (txt.as_mut_ptr()).cast_const(),
                                (d_dialog_cx as u32),
                                (d_msg1_y as u32),
                                (anon_1_CC_GREEN as u32),
                                (anon_0_TBLACK as u32),
                                (((((anon_2_TPF_6PT_GRAD as i32)
                                    | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_NOSHADOW as i32))
                                    | (anon_2_TPF_CENTER as i32))
                                    as u16),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(264) }))]),
                            )
                        });
                        (unsafe {
                            Fancy_Text_Print_139(
                                (txt.as_mut_ptr()).cast_const(),
                                (d_dialog_cx as u32),
                                (d_msg1_y as u32),
                                (anon_1_CC_NOD_COLOR as u32),
                                (anon_0_TBLACK as u32),
                                (((((anon_2_TPF_6PT_GRAD as i32)
                                    | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_NOSHADOW as i32))
                                    | (anon_2_TPF_CENTER as i32))
                                    as u16),
                            )
                        });
                    }
                    p = (unsafe { Text_String_16(265) });
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%s %d".as_ptr(),
                            Box::new([
                                CrtArg::Str(p),
                                (*MPlayerCredits_62_get_mut())
                                    .into(),
                            ]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_139(
                            (txt.as_mut_ptr()).cast_const(),
                            (d_dialog_cx as u32),
                            (d_msg2_y as u32),
                            (anon_1_CC_GREEN as u32),
                            (anon_0_TBLACK as u32),
                            (((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                | (anon_2_TPF_NOSHADOW as i32))
                                | (anon_2_TPF_CENTER as i32)) as u16),
                        )
                    });
                    p = (unsafe { Text_String_16(638) });
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%s %d".as_ptr(),
                            Box::new([
                                CrtArg::Str(p),
                                (*MPlayerUnitCount_67_get_mut())
                                .into(),
                            ]),
                        )
                    });
                    (unsafe {
                        Fancy_Text_Print_139(
                            (txt.as_mut_ptr()).cast_const(),
                            (((d_dialog_x) + ((d_dialog_w) / (4))) as u32)
                                .wrapping_sub((unsafe { String_Pixel_Width_145(p) })),
                            (d_msg3_y as u32),
                            (anon_1_CC_GREEN as u32),
                            (anon_0_TBLACK as u32),
                            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                | (anon_2_TPF_NOSHADOW as i32))
                                as u16),
                        )
                    });
                    p = (unsafe { Text_String_16(639) });
                    if ((*BuildLevel_75_get_mut()) <= (7_u32))
                    {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %d".as_ptr(),
                                Box::new([
                                    CrtArg::Str(p),
                                    (*BuildLevel_75_get_mut())
                                        .into(),
                                ]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(txt.as_mut_ptr(), c"%s **".as_ptr(), Box::new([CrtArg::Str(p)]))
                        });
                    }
                    (unsafe {
                        Fancy_Text_Print_139(
                            (txt.as_mut_ptr()).cast_const(),
                            ((((d_dialog_x) + (d_dialog_w)) - ((d_dialog_w) / (4))) as u32)
                                .wrapping_sub((unsafe { String_Pixel_Width_145(p) })),
                            (d_msg3_y as u32),
                            (anon_1_CC_GREEN as u32),
                            (anon_0_TBLACK as u32),
                            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                | (anon_2_TPF_NOSHADOW as i32))
                                as u16),
                        )
                    });
                    p = (unsafe { Text_String_16(266) });
                    if ((*MPlayerBases_61_get_mut()) != 0) {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(189) }))]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(190) }))]),
                            )
                        });
                    }
                    (unsafe {
                        Fancy_Text_Print_139(
                            (txt.as_mut_ptr()).cast_const(),
                            (((d_dialog_x) + ((d_dialog_w) / (4))) as u32)
                                .wrapping_sub((unsafe { String_Pixel_Width_145(p) })),
                            (d_msg4_y as u32),
                            (anon_1_CC_GREEN as u32),
                            (anon_0_TBLACK as u32),
                            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                | (anon_2_TPF_NOSHADOW as i32))
                                as u16),
                        )
                    });
                    p = (unsafe { Text_String_16(267) });
                    if ((*MPlayerTiberium_63_get_mut()) != 0) {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(189) }))]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(190) }))]),
                            )
                        });
                    }
                    (unsafe {
                        Fancy_Text_Print_139(
                            (txt.as_mut_ptr()).cast_const(),
                            (((d_dialog_x) + ((d_dialog_w) / (4))) as u32)
                                .wrapping_sub((unsafe { String_Pixel_Width_145(p) })),
                            (d_msg5_y as u32),
                            (anon_1_CC_GREEN as u32),
                            (anon_0_TBLACK as u32),
                            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                | (anon_2_TPF_NOSHADOW as i32))
                                as u16),
                        )
                    });
                    p = (unsafe { Text_String_16(268) });
                    if ((*MPlayerGoodies_64_get_mut()) != 0) {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(189) }))]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(190) }))]),
                            )
                        });
                    }
                    (unsafe {
                        Fancy_Text_Print_139(
                            (txt.as_mut_ptr()).cast_const(),
                            ((((d_dialog_x) + (d_dialog_w)) - ((d_dialog_w) / (4))) as u32)
                                .wrapping_sub((unsafe { String_Pixel_Width_145(p) })),
                            (d_msg4_y as u32),
                            (anon_1_CC_GREEN as u32),
                            (anon_0_TBLACK as u32),
                            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                | (anon_2_TPF_NOSHADOW as i32))
                                as u16),
                        )
                    });
                    if ((*Special_36_get_mut())
                        .IsCaptureTheFlag
                        != 0)
                    {
                        p = (unsafe { Text_String_16(671) });
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(189) }))]),
                            )
                        });
                    } else {
                        p = (unsafe { Text_String_16(269) });
                        if ((*MPlayerGhosts_65_get_mut()) != 0)
                        {
                            (unsafe {
                                cnc_sprintf(
                                    txt.as_mut_ptr(),
                                    c"%s %s".as_ptr(),
                                    Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(189) }))]),
                                )
                            });
                        } else {
                            (unsafe {
                                cnc_sprintf(
                                    txt.as_mut_ptr(),
                                    c"%s %s".as_ptr(),
                                    Box::new([CrtArg::Str(p), CrtArg::Str((unsafe { Text_String_16(190) }))]),
                                )
                            });
                        }
                    }
                    (unsafe {
                        Fancy_Text_Print_139(
                            (txt.as_mut_ptr()).cast_const(),
                            ((((d_dialog_x) + (d_dialog_w)) - ((d_dialog_w) / (4))) as u32)
                                .wrapping_sub((unsafe { String_Pixel_Width_145(p) })),
                            (d_msg5_y as u32),
                            (anon_1_CC_GREEN as u32),
                            (anon_0_TBLACK as u32),
                            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                | (anon_2_TPF_NOSHADOW as i32))
                                as u16),
                        )
                    });
                } else {
                    if ((joinstate as i32) == (JoinStateType_JOIN_REJECTED as i32)) {
                        (unsafe {
                            Fancy_Text_Print_140(
                                270,
                                (d_dialog_cx as u32),
                                (d_msg3_y as u32),
                                (anon_1_CC_GREEN as u32),
                                (anon_0_TBLACK as u32),
                                (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                                    | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_NOSHADOW as i32))
                                    as u16),
                            )
                        });
                    }
                }
            }
            (unsafe { Show_Mouse_154() });
            display = RedrawType_REDRAW_NONE;
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        switch!(match input {
            __v if __v == (anon_3_KN_LMOUSE as i32) => {
                if ((joinstate as i32) > (JoinStateType_JOIN_NOTHING as i32)) {
                    break;
                }
                if (((((*(*_Kbd_25_get_mut())).MouseQX)
                    > (cbox_x[(0) as usize]))
                    && (((*(*_Kbd_25_get_mut())).MouseQX)
                        < ((cbox_x[((6) - (1)) as usize]) + (d_color_w))))
                    && (((*(*_Kbd_25_get_mut())).MouseQY)
                        > (d_color_y)))
                    && (((*(*_Kbd_25_get_mut())).MouseQY)
                        < ((d_color_y) + (d_color_h)))
                {
                    (*MPlayerPrefColor_59_get_mut()) =
                        ((((*(*_Kbd_25_get_mut())).MouseQX)
                            - (cbox_x[(0) as usize]))
                            / (d_color_w));
                    (*MPlayerColorIdx_58_get_mut()) =
                        (*MPlayerPrefColor_59_get_mut());
                    (unsafe {
                        EditClass::Set_Color(
                            &raw mut name_edt,
                            (*MPlayerTColors_71_get_mut())
                                [(*MPlayerColorIdx_58_get_mut()) as usize],
                        )
                    });
                    (unsafe { GadgetClass::Flag_To_Redraw((&raw mut name_edt as *mut GadgetClass)) });
                    display = RedrawType_REDRAW_COLORS;
                }
                break;
            }
            __v if __v == ((anon_187_BUTTON_GAMELIST as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, game_index) });
                } else {
                    if ((unsafe { ListClass::Current_Index(&raw mut gamelist) }) != (game_index)) {
                        (unsafe {
                            Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass))
                        });
                        game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                        (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
                    }
                }
                break;
            }
            __v if __v == ((anon_187_BUTTON_GDI as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*MPlayerHouse_60_get_mut()) =
                    HousesType_HOUSE_GOOD;
                (unsafe { ToggleClass::Turn_On((&raw mut gdibtn as *mut ToggleClass)) });
                (unsafe { ToggleClass::Turn_Off((&raw mut nodbtn as *mut ToggleClass)) });
                break;
            }
            __v if __v == ((anon_187_BUTTON_NOD as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*MPlayerHouse_60_get_mut()) =
                    HousesType_HOUSE_BAD;
                (unsafe { ToggleClass::Turn_Off((&raw mut gdibtn as *mut ToggleClass)) });
                (unsafe { ToggleClass::Turn_On((&raw mut nodbtn as *mut ToggleClass)) });
                break;
            }
            __v if __v == ((anon_187_BUTTON_JOIN as i32) | (anon_3_KN_BUTTON as i32)) => {
                (unsafe { GadgetClass::Clear_Focus((&raw mut name_edt as *mut GadgetClass)) });
                (unsafe { GadgetClass::Flag_To_Redraw((&raw mut name_edt as *mut GadgetClass)) });
                join_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                parms_received = 0;
                if ((unsafe {
                    Request_To_Join_190(
                        namebuf.as_mut_ptr(),
                        join_index,
                        (&mut playerlist as *mut ColorListClass as *mut ListClass),
                        (*MPlayerHouse_60_get_mut()),
                        (*MPlayerColorIdx_58_get_mut()),
                    )
                }) != 0)
                {
                    joinstate = JoinStateType_JOIN_WAIT_CONFIRM;
                } else {
                    display = RedrawType_REDRAW_ALL;
                }
                break;
            }
            __v if __v == ((anon_3_KN_ESC) as i32) => {
                if !((unsafe {
                    MessageListClass::Get_Edit_Buf(
                        &raw mut (*Messages_35_get_mut()),
                    )
                })
                .is_null())
                {
                    (unsafe {
                        MessageListClass::Input(
                            &raw mut (*Messages_35_get_mut()),
                            &mut input,
                        )
                    });
                    display = RedrawType_REDRAW_MESSAGE;
                    break;
                }
            }
            __v if __v == ((anon_187_BUTTON_CANCEL as i32) | (anon_3_KN_BUTTON as i32)) => {
                {
                    let mut byte_0 =
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void) as *mut u8;
                    for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void)
                };
                (*GPacket_47_get_mut()).Command =
                    NetCommandType_NET_SIGN_OFF;
                (unsafe {
                    cnc_strcpy(
                        (*GPacket_47_get_mut())
                            .Name
                            .as_mut_ptr(),
                        ((*MPlayerName_51_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                    )
                });
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    if ((unsafe { ListClass::Count((&raw const playerlist as *const ListClass)) }) != 0) {
                        item = ((unsafe { ListClass::Get_Item((&raw const playerlist as *const ListClass), 0) })
                            as *mut c_char);
                        (unsafe {
                            ColorListClass::Remove_Item(&raw mut playerlist, (item).cast_const())
                        });
                        {
                            let mut __p = item;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                    __p,
                                    cnc_malloc_usable_size(__p as *mut c_void)
                                        / ::std::mem::size_of::<c_char>(),
                                )))
                            }
                        };
                        (unsafe { GadgetClass::Flag_To_Redraw((&raw mut playerlist as *mut GadgetClass)) });
                    }
                    if ((unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*Players_81_get_mut()),
                        )
                    }) != 0)
                    {
                        who = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                0,
                            )
                        }));
                        (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                                &raw mut (*Players_81_get_mut()),
                                0,
                            )
                        });
                        {
                            let mut __p = who;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    i = 0;
                    'loop__5: while ((i)
                        < (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*Players_81_get_mut()),
                            )
                        }))
                    {
                        'for_body: {
                            (unsafe {
                                IPXManagerClass::Send_Global_Message(
                                    &raw mut (*Ipx_29_get_mut()),
                                    ((&raw mut (*GPacket_47_get_mut())
                                        as *mut GlobalPacketType)
                                        as *mut c_void),
                                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                                    1,
                                    (&mut ((*(*(unsafe {
                                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                            &raw mut (*Players_81_get_mut()),
                                            i,
                                        )
                                    })))
                                    .Address)
                                        as *mut IPXAddressClass),
                                )
                            });
                            (unsafe {
                                IPXManagerClass::Service(
                                    &raw mut (*Ipx_29_get_mut()),
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        std::ptr::null_mut(),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        std::ptr::null_mut(),
                    )
                });
                if ((*IsBridge_43_get_mut()) != 0) {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            (&raw mut (*BridgeNet_44_get_mut())
                                as *mut IPXAddressClass),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            (&raw mut (*BridgeNet_44_get_mut())
                                as *mut IPXAddressClass),
                        )
                    });
                }
                'loop__6: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) > (0))
                    && ((unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    }) != (0))
                {}
                if ((joinstate as i32) != (JoinStateType_JOIN_CONFIRMED as i32)) {
                    process = false;
                    rc = -1_i32;
                } else {
                    (*MPlayerGameName_52_get_mut())
                        [(0) as usize] = (0 as c_char);
                    joinstate = JoinStateType_JOIN_NOTHING;
                    display = RedrawType_REDRAW_ALL;
                }
                break;
            }
            __v if __v == ((anon_187_BUTTON_NEW as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((cnc_strlen((namebuf.as_mut_ptr()).cast_const())) == (0_usize)) {
                    {
                        let mut __tmp_2: CCMessageBox = std::mem::zeroed();
                        (unsafe {
                            CCMessageBox::Process_2(
                                &mut (*{
                                    
                                    &mut __tmp_2
                                }),
                                273,
                            )
                        })
                    };
                    display = RedrawType_REDRAW_ALL;
                    break;
                }
                found = 0;
                i = 0;
                'loop__7: while ((i)
                    < (unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*Games_80_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if !((unsafe {
                            stricmp_158(
                                ((*(*(unsafe {
                                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                        &raw mut (*Games_80_get_mut()),
                                        i,
                                    )
                                })))
                                .Name
                                .as_mut_ptr())
                                .cast_const(),
                                (namebuf.as_mut_ptr()).cast_const(),
                            )
                        }) != 0)
                        {
                            found = 1;
                            {
                                let mut __tmp_3: CCMessageBox = std::mem::zeroed();
                                (unsafe {
                                    CCMessageBox::Process_2(
                                        &mut (*{
                                            
                                            &mut __tmp_3
                                        }),
                                        663,
                                    )
                                })
                            };
                            display = RedrawType_REDRAW_ALL;
                            break 'loop__7;
                        }
                    }
                    i.postfix_inc();
                }
                if (found != 0) {
                    break;
                }
                (unsafe {
                    cnc_strcpy(
                        (*MPlayerName_51_get_mut())
                            .as_mut_ptr(),
                        (namebuf.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe {
                    cnc_strcpy(
                        (*MPlayerGameName_52_get_mut())
                            .as_mut_ptr(),
                        (namebuf.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { GadgetClass::Clear_Focus((&raw mut name_edt as *mut GadgetClass)) });
                (unsafe { GadgetClass::Flag_To_Redraw((&raw mut name_edt as *mut GadgetClass)) });
                rc = 1;
                process = false;
                break;
            }
            _ => {
                if (unsafe {
                    MessageListClass::Get_Edit_Buf(
                        &raw mut (*Messages_35_get_mut()),
                    )
                })
                .is_null()
                {
                    if ((((input) == (anon_3_KN_M as i32))
                        && ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)))
                        || ((input) == ((anon_187_BUTTON_SEND as i32) | (anon_3_KN_BUTTON as i32))))
                        || ((input) == (anon_3_KN_F4 as i32))
                    {
                        {
                            let mut __tmp_4 = { (txt.as_mut_ptr() as *mut c_void) };
                            let mut byte_0 = __tmp_4 as *mut u8;
                            for offset in 0..80_usize {
                                *byte_0.offset(offset as isize) = 0 as u8;
                            }
                            __tmp_4
                        };
                        (unsafe { cnc_strcpy(txt.as_mut_ptr(), (unsafe { Text_String_16(294) })) });
                        (unsafe {
                            MessageListClass::Add_Edit(
                                &raw mut (*Messages_35_get_mut()),
                                (*MPlayerTColors_71_get_mut())
                                    [(*MPlayerColorIdx_58_get_mut()) as usize],
                                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_FULLSHADOW as i32))
                                    as u16),
                                txt.as_mut_ptr(),
                                ((d_message_w) - ((70) * (factor))),
                            )
                        });
                        if ((joinstate as i32) <= (JoinStateType_JOIN_NOTHING as i32)) {
                            (unsafe { GadgetClass::Clear_Focus((&raw mut name_edt as *mut GadgetClass)) });
                            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut name_edt as *mut GadgetClass)) });
                        }
                        display = RedrawType_REDRAW_MESSAGE;
                        break;
                    }
                } else if ((input) == ((anon_187_BUTTON_SEND as i32) | (anon_3_KN_BUTTON as i32))) {
                    input = (anon_3_KN_RETURN as i32);
                }
                if ((unsafe {
                    MessageListClass::Manage(
                        &raw mut (*Messages_35_get_mut()),
                    )
                }) != 0)
                {
                    display = RedrawType_REDRAW_MESSAGE;
                }
                i = (unsafe {
                    MessageListClass::Input(
                        &raw mut (*Messages_35_get_mut()),
                        &mut input,
                    )
                });
                if ((i) == (1)) {
                    (unsafe {
                        MessageListClass::Draw(
                            &raw mut (*Messages_35_get_mut()),
                        )
                    });
                } else {
                    if ((i) == (2)) {
                        display = RedrawType_REDRAW_MESSAGE;
                    } else {
                        if ((i) == (3)) {
                            let mut actual_message_size: i64 = 0_i64;
                            let mut the_string: *mut c_char = std::ptr::null_mut();
                            sent_so_far = 0;
                            magic_number = 64206_u16;
                            message_length = ((cnc_strlen(
                                (unsafe {
                                    MessageListClass::Get_Edit_Buf(
                                        &raw mut (*Messages_35_get_mut()),
                                    )
                                })
                                .cast_const(),
                            )) as i32);
                            crc = (((unsafe {
                                Calculate_CRC_159(
                                    ((unsafe {
                                        MessageListClass::Get_Edit_Buf(
                                            &raw mut (*Messages_35_get_mut()),
                                        )
                                    }) as *mut c_void),
                                    (message_length as i64),
                                )
                            }) & (65535_i64)) as u16);
                            'loop__8: while ((sent_so_far) < (message_length)) {
                                (*GPacket_47_get_mut())
                                    .Command = NetCommandType_NET_MESSAGE;
                                (unsafe {
                                    cnc_strcpy(
                                        (*GPacket_47_get_mut())
                                        .Name
                                        .as_mut_ptr(),
                                        (namebuf.as_mut_ptr()).cast_const(),
                                    )
                                });
                                {
                                    let mut __tmp_5 = {
                                        ((unsafe {
                                            MessageListClass::Get_Edit_Buf(
                                                &raw mut (*Messages_35_get_mut()),
                                            )
                                        })
                                        .offset((sent_so_far) as isize)
                                            as *const c_void)
                                    };
                                    if (((28) - (5)) as usize) != 0 {
                                        ::std::ptr::copy_nonoverlapping(
                                            __tmp_5,
                                            ((*GPacket_47_get_mut())
                                            .U
                                            .Message
                                            .Buf
                                            .as_mut_ptr()
                                                as *mut c_void),
                                            (((28) - (5)) as usize),
                                        )
                                    }
                                    ((*GPacket_47_get_mut())
                                        .U
                                        .Message
                                        .Buf
                                        .as_mut_ptr()
                                        as *mut c_void)
                                };
                                actual_message_size = (((28) - (5)) as i64);
                                the_string =
                                    (*GPacket_47_get_mut())
                                        .U
                                        .Message
                                        .Buf
                                        .as_mut_ptr();
                                'loop__9: while (((((28) - (5)) as i64) - (actual_message_size))
                                    < (10_i64))
                                    && (((*the_string.offset((actual_message_size) as isize))
                                        as i32)
                                        != ((' ' as c_char) as i32))
                                {
                                    actual_message_size.prefix_dec();
                                }
                                if (((*the_string.offset((actual_message_size) as isize)) as i32)
                                    == ((' ' as c_char) as i32))
                                {
                                    {
                                        let mut i: i32 = 0;
                                        'loop__10: while ((i as i64)
                                            < ((((28) - (5)) as i64) - (actual_message_size)))
                                        {
                                            'for_body: {
                                                (*the_string.offset(
                                                    ((i as i64) + (actual_message_size)) as isize,
                                                )) = (0 as c_char);
                                            }
                                            i.postfix_inc();
                                        }
                                    }
                                } else {
                                    actual_message_size = (((28) - (5)) as i64);
                                }
                                (*((*GPacket_47_get_mut())
                                    .U
                                    .Message
                                    .Buf
                                    .as_mut_ptr()
                                    .offset((28) as isize)
                                    .offset(-((5) as isize)))) = (0 as c_char);
                                (*(((*GPacket_47_get_mut())
                                    .U
                                    .Message
                                    .Buf
                                    .as_mut_ptr()
                                    .offset((28) as isize)
                                    .offset(-((4) as isize)))
                                    as *mut u16)) = magic_number;
                                (*(((*GPacket_47_get_mut())
                                    .U
                                    .Message
                                    .Buf
                                    .as_mut_ptr()
                                    .offset((28) as isize)
                                    .offset(-((2) as isize)))
                                    as *mut u16)) = crc;
                                (*GPacket_47_get_mut())
                                    .U
                                    .Message
                                    .ID = ((unsafe {
                                    Build_MPlayerID_24(
                                        (*MPlayerColorIdx_58_get_mut()),
                                        (*MPlayerHouse_60_get_mut()),
                                    )
                                }) as u64);
                                (*GPacket_47_get_mut())
                                    .U
                                    .Message
                                    .NameCRC = ((unsafe {
                                    Compute_Name_CRC_177(
                                        (*MPlayerGameName_52_get_mut())
                                        .as_mut_ptr(),
                                    )
                                }) as u32);
                                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                                    i = 1;
                                    'loop__11: while ((i)
                                        < (unsafe {
                                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                                &raw const (*Players_81_get_mut()),
                                            )
                                        }))
                                    {
                                        'for_body: {
                                            (unsafe {
                                                IPXManagerClass :: Send_Global_Message ( &raw mut (*Ipx_29_get_mut()) , ( ( &raw mut (*GPacket_47_get_mut()) as *mut GlobalPacketType ) as *mut c_void ) , ( ::std::mem::size_of::<GlobalPacketType>() as i32 ) , 1 , ( & mut ( ( * ( * ( unsafe { DynamicVectorClass_NodeNameType_ptr_ :: operator_index_3 ( &raw mut (*Players_81_get_mut()) , i , ) } ) ) ) . Address ) as *mut IPXAddressClass ) , )
                                            });
                                            (unsafe {
                                                IPXManagerClass::Service(
                                                    &raw mut (*Ipx_29_get_mut()),
                                                )
                                            });
                                        }
                                        i.postfix_inc();
                                    }
                                    (unsafe {
                                        cnc_sprintf(
                                            txt.as_mut_ptr(),
                                            (unsafe { Text_String_16(337) }),
                                            Box::new([
                                                CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                                                CrtArg::Str(((*GPacket_47_get_mut()).U.Message.Buf.as_mut_ptr())),
                                            ]),
                                        )
                                    });
                                    (unsafe {
                                        MessageListClass::Add_Message(
                                            &raw mut (*Messages_35_get_mut()),
                                            txt.as_mut_ptr(),
                                            (*MPlayerTColors_71_get_mut())
                                                [(*MPlayerColorIdx_58_get_mut())
                                                    as usize],
                                            ((((anon_2_TPF_6PT_GRAD as i32)
                                                | (anon_2_TPF_USE_GRAD_PAL as i32))
                                                | (anon_2_TPF_FULLSHADOW as i32))
                                                as u16),
                                            600,
                                            magic_number,
                                            crc,
                                        )
                                    });
                                } else {
                                    i = 0;
                                    'loop__12: while ((i)
                                        < (unsafe {
                                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                                &raw const (*Players_81_get_mut()),
                                            )
                                        }))
                                    {
                                        'for_body: {
                                            (unsafe {
                                                IPXManagerClass :: Send_Global_Message ( &raw mut (*Ipx_29_get_mut()) , ( ( &raw mut (*GPacket_47_get_mut()) as *mut GlobalPacketType ) as *mut c_void ) , ( ::std::mem::size_of::<GlobalPacketType>() as i32 ) , 1 , ( & mut ( ( * ( * ( unsafe { DynamicVectorClass_NodeNameType_ptr_ :: operator_index_3 ( &raw mut (*Players_81_get_mut()) , i , ) } ) ) ) . Address ) as *mut IPXAddressClass ) , )
                                            });
                                            (unsafe {
                                                IPXManagerClass::Service(
                                                    &raw mut (*Ipx_29_get_mut()),
                                                )
                                            });
                                        }
                                        i.postfix_inc();
                                    }
                                }
                                magic_number.postfix_inc();
                                sent_so_far = ((sent_so_far as i64) + actual_message_size) as i32;
                            }
                        }
                    }
                }
                break;
            }
        });
        (unsafe { Send_Join_Queries_188(game_index, 0, 0) });
        event = (unsafe {
            Get_Join_Responses_191(
                (&mut joinstate as *mut JoinStateType),
                (&mut gamelist as *mut ListClass),
                (&mut playerlist as *mut ColorListClass),
                join_index,
            )
        });
        if ((event as i32) == (JoinEventType_EV_STATE_CHANGE as i32)) {
            display = RedrawType_REDRAW_ALL;
            if ((joinstate as i32) == (JoinStateType_JOIN_GAME_START as i32)) {
                rc = 0;
                process = false;
            } else {
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    (unsafe { Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass)) });
                    item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((12) + (4)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                    if (((*MPlayerHouse_60_get_mut()) as i32)
                        == (HousesType_HOUSE_GOOD as i32))
                    {
                        (unsafe {
                            cnc_sprintf(
                                item,
                                c"%s\t%s".as_ptr(),
                                Box::new([
                                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                                    CrtArg::Str((unsafe { Text_String_16(241) })),
                                ]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                item,
                                c"%s\t%s".as_ptr(),
                                Box::new([
                                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                                    CrtArg::Str((unsafe { Text_String_16(242) })),
                                ]),
                            )
                        });
                    }
                    (unsafe {
                        ColorListClass::Add_Item_3(
                            &raw mut playerlist,
                            (item).cast_const(),
                            ((*MPlayerTColors_71_get_mut())
                                [(*MPlayerColorIdx_58_get_mut()) as usize] as c_char),
                        )
                    });
                    who = {
                        let mut __p: *mut NodeNameType =
                            Box::leak(Box::new(std::mem::zeroed()));
                        
                        __p
                    };
                    (unsafe {
                        cnc_strcpy(
                            (*who).Name.as_mut_ptr(),
                            ((*MPlayerName_51_get_mut())
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    (*who).Address = {
                        let mut __v: IPXAddressClass = std::mem::zeroed();
                        
                        __v
                    };
                    (*who).U.Player.House =
                        (*MPlayerHouse_60_get_mut());
                    (*who).U.Player.Color =
                        ((*MPlayerColorIdx_58_get_mut())
                            as u8);
                    (unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Add(
                            &raw mut (*Players_81_get_mut()),
                            who,
                        )
                    });
                    (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
                } else {
                    if ((joinstate as i32) == (JoinStateType_JOIN_REJECTED as i32)) {
                        if ((unsafe { ListClass::Count((&raw const playerlist as *const ListClass)) }) != 0) {
                            item = ((unsafe { ListClass::Get_Item((&raw const playerlist as *const ListClass), 0) })
                                as *mut c_char);
                            if !(item).is_null() {
                                (unsafe {
                                    ColorListClass::Remove_Item(
                                        &raw mut playerlist,
                                        (item).cast_const(),
                                    )
                                });
                                {
                                    let mut __p = item;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(
                                            ::std::slice::from_raw_parts_mut(
                                                __p,
                                                cnc_malloc_usable_size(
                                                    __p as *mut c_void,
                                                ) / ::std::mem::size_of::<c_char>(),
                                            ),
                                        ))
                                    }
                                };
                                (unsafe { GadgetClass::Flag_To_Redraw((&raw mut playerlist as *mut GadgetClass)) });
                            }
                        }
                        if ((unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*Players_81_get_mut()),
                            )
                        }) != 0)
                        {
                            who = (*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    0,
                                )
                            }));
                            (unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                                    &raw mut (*Players_81_get_mut()),
                                    0,
                                )
                            });
                            {
                                let mut __p = who;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                        (unsafe {
                            MessageListClass::Init(
                                &raw mut (*Messages_35_get_mut()),
                                ((d_message_x) + (2)),
                                ((d_message_y) + (2)),
                                4,
                                ((28) * (3)),
                                d_txt6_h,
                            )
                        });
                    }
                }
            }
        } else if ((event as i32) == (JoinEventType_EV_NEW_GAME as i32))
            && ((unsafe { ListClass::Count((&raw const gamelist as *const ListClass)) }) == (1))
        {
            (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, 0) });
            game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
            (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
        } else if ((event as i32) == (JoinEventType_EV_GAME_OPTIONS as i32)) {
            parms_received = 1;
            display = RedrawType_REDRAW_MESSAGE;
        } else if ((event as i32) == (JoinEventType_EV_MESSAGE as i32)) {
            display = RedrawType_REDRAW_MESSAGE;
        } else if ((event as i32) == (JoinEventType_EV_GAME_SIGNOFF as i32)) {
            if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                game_index.postfix_dec();
                join_index.postfix_dec();
                (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, join_index) });
            } else {
                (unsafe { GadgetClass::Flag_To_Redraw((&raw mut gamelist as *mut GadgetClass)) });
                (unsafe { Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass)) });
                game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
            }
        }
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*Ipx_29_get_mut()),
            )
        });
        i = 0;
        'loop__13: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Games_80_get_mut()),
                )
            }))
        {
            'for_body: {
                if ((((unsafe {
                    TimerClass::Time(
                        &raw mut (*TickCount_17_get_mut()),
                    )
                }) as u64)
                    .wrapping_sub(
                        (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Games_80_get_mut()),
                                i,
                            )
                        })))
                        .U.Game
                        .LastTime,
                    ))
                    > (400_u64))
                {
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Games_80_get_mut()),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*Games_80_get_mut()),
                            _item,
                        )
                    });
                    item = ((unsafe { ListClass::Get_Item((&raw const gamelist as *const ListClass), i) })
                        as *mut c_char);
                    (unsafe { ListClass::Remove_Item(&raw mut gamelist, (item).cast_const()) });
                    {
                        let mut __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<c_char>(),
                            )))
                        }
                    };
                    if ((i) <= (game_index)) {
                        (unsafe { GadgetClass::Flag_To_Redraw((&raw mut gamelist as *mut GadgetClass)) });
                        (unsafe {
                            Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass))
                        });
                        game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                        (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
                    }
                }
            }
            i.postfix_inc();
        }
        (unsafe { Call_Back_116() });
    }
    if ((rc) == (0)) {
        if ((*ScenarioIdx_39_get_mut()) == (-1_i32)) {
            {
                let mut __tmp_6: CCMessageBox = std::mem::zeroed();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            
                            &mut __tmp_6
                        }),
                        271,
                    )
                })
            };
            if ((unsafe { ListClass::Count((&raw const playerlist as *const ListClass)) }) != 0) {
                item = ((unsafe { ListClass::Get_Item((&raw const playerlist as *const ListClass), 0) })
                    as *mut c_char);
                (unsafe { ColorListClass::Remove_Item(&raw mut playerlist, (item).cast_const()) });
                {
                    let mut __p = item;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            cnc_malloc_usable_size(__p as *mut c_void)
                                / ::std::mem::size_of::<c_char>(),
                        )))
                    }
                };
                (unsafe { GadgetClass::Flag_To_Redraw((&raw mut playerlist as *mut GadgetClass)) });
            }
            if ((unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }) != 0)
            {
                who = (*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                        &raw mut (*Players_81_get_mut()),
                        0,
                    )
                }));
                (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                        &raw mut (*Players_81_get_mut()),
                        0,
                    )
                });
                {
                    let mut __p = who;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            {
                let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
            };
            (*GPacket_47_get_mut()).Command =
                NetCommandType_NET_SIGN_OFF;
            (unsafe {
                cnc_strcpy(
                    (*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr(),
                    ((*MPlayerName_51_get_mut()).as_mut_ptr())
                        .cast_const(),
                )
            });
            i = 0;
            'loop__14: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*Players_81_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address) as *mut IPXAddressClass),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    });
                }
                i.postfix_inc();
            }
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            if ((*IsBridge_43_get_mut()) != 0) {
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*BridgeNet_44_get_mut())
                            as *mut IPXAddressClass),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*BridgeNet_44_get_mut())
                            as *mut IPXAddressClass),
                    )
                });
            }
            'loop_: while ((unsafe {
                IPXManagerClass::Global_Num_Send(
                    &raw mut (*Ipx_29_get_mut()),
                )
            }) > (0))
                && ((unsafe {
                    IPXManagerClass::Service(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) != (0))
            {}
            rc = -1_i32;
        } else {
            (*MPlayerCount_56_get_mut()) = (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            });
            (*MPlayerLocalID_57_get_mut()) = ((unsafe {
                Build_MPlayerID_24(
                    (*MPlayerColorIdx_58_get_mut()),
                    (*MPlayerHouse_60_get_mut()),
                )
            })
                as u8);
            (*Scenario_38_get_mut()) = ((*(unsafe {
                DynamicVectorClass_int_::operator_index_3(
                    &raw mut (*MPlayerFilenum_83_get_mut()),
                    (*ScenarioIdx_39_get_mut()),
                )
            }))
                as u32);
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*Players_81_get_mut()),
                    )
                }))
            {
                'for_body: {
                    if (cnc_strcmp(
                        ((*MPlayerName_51_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        })))
                        .Name
                        .as_mut_ptr())
                        .cast_const(),
                    ) != 0)
                    {
                        id = ((unsafe {
                            let _c_idx: i32 = ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .U.Player
                            .Color as i32);
                            let _htype: HousesType = (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .U.Player
                            .House;
                            Build_MPlayerID_24(_c_idx, _htype)
                        }) as u8);
                        tmp_id[(i) as usize] = id;
                        (unsafe {
                            let _name: *mut c_char = (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr();
                            let _address: *mut IPXAddressClass = (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address)
                                as *mut IPXAddressClass);
                            IPXManagerClass::Create_Connection(
                                &raw mut (*Ipx_29_get_mut()),
                                (id as i32),
                                _name,
                                _address,
                            )
                        });
                    } else {
                        tmp_id[(i) as usize] =
                            (*MPlayerLocalID_57_get_mut());
                    }
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*MPlayerCount_56_get_mut()))
            {
                'for_body: {
                    min_index = 0;
                    min_id = 255_u8;
                    j = 0;
                    'loop__15: while ((j)
                        < (*MPlayerCount_56_get_mut()))
                    {
                        'for_body_4: {
                            if ((tmp_id[(j) as usize] as i32) < (min_id as i32)) {
                                min_id = tmp_id[(j) as usize];
                                min_index = j;
                            }
                        }
                        j.postfix_inc();
                    }
                    (*MPlayerID_54_get_mut())[(i) as usize] =
                        tmp_id[(min_index) as usize];
                    tmp_id[(min_index) as usize] = 255_u8;
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*MPlayerCount_56_get_mut()))
            {
                'for_body: {
                    if (((*MPlayerID_54_get_mut())
                        [(i) as usize] as i32)
                        == ((*MPlayerLocalID_57_get_mut())
                            as i32))
                    {
                        (unsafe {
                            cnc_strcpy(
                                (*MPlayerNames_53_get_mut())
                                    [(i) as usize]
                                    .as_mut_ptr(),
                                ((*MPlayerName_51_get_mut())
                                    .as_mut_ptr())
                                .cast_const(),
                            )
                        });
                    } else {
                        (unsafe {
                            let ___dest: *mut c_char =
                                (*MPlayerNames_53_get_mut())
                                    [(i) as usize]
                                    .as_mut_ptr();
                            let ___src: *const c_char = (unsafe {
                                IPXManagerClass::Connection_Name(
                                    &raw mut (*Ipx_29_get_mut()),
                                    ((*MPlayerID_54_get_mut())
                                        [(i) as usize] as i32),
                                )
                            })
                            .cast_const();
                            cnc_strcpy(___dest, ___src)
                        });
                    }
                }
                i.postfix_inc();
            }
        }
        i = ((unsafe {
            MAX_171(
                (unsafe {
                    IPXManagerClass::Global_Response_Time(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                })
                .wrapping_mul(2_u64),
                60_u64,
            )
        }) as i32);
        starttime = ((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) as u64);
        'loop_: while ((((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) as u64)
            .wrapping_sub(starttime))
            < ((i as u32) as u64))
        {
            (unsafe {
                IPXManagerClass::Service(
                    &raw mut (*Ipx_29_get_mut()),
                )
            });
        }
    }
    (unsafe {
        let _retrydelta: u64 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*Ipx_29_get_mut()),
            )
        })
        .wrapping_add(2_u64);
        let _timeout: u64 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*Ipx_29_get_mut()),
            )
        })
        .wrapping_mul(4_u64);
        IPXManagerClass::Set_Timing(
            &raw mut (*Ipx_29_get_mut()),
            _retrydelta,
            (-1_i32 as u64),
            _timeout,
        )
    });
    (unsafe { Clear_Game_List_192((&mut gamelist as *mut ListClass)) });
    (unsafe { Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass)) });
    (unsafe { Hide_Mouse_155() });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass),
            (*Palette_22_get_mut()),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Show_Mouse_154() });
    return (rc);
}
pub type anon_187 = u32;
pub const anon_187_BUTTON_NAME: anon_187 = 100;
pub const anon_187_BUTTON_GDI: anon_187 = 101;
pub const anon_187_BUTTON_NOD: anon_187 = 102;
pub const anon_187_BUTTON_GAMELIST: anon_187 = 103;
pub const anon_187_BUTTON_PLAYERLIST: anon_187 = 104;
pub const anon_187_BUTTON_JOIN: anon_187 = 105;
pub const anon_187_BUTTON_CANCEL: anon_187 = 106;
pub const anon_187_BUTTON_NEW: anon_187 = 107;
pub const anon_187_BUTTON_SEND: anon_187 = 108;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_MESSAGE: RedrawType = 1;
pub const RedrawType_REDRAW_COLORS: RedrawType = 2;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 3;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 4;
pub const RedrawType_REDRAW_ALL: RedrawType = 4;
pub unsafe fn Clear_Game_List_192(mut gamelist: *mut ListClass) {
    let mut item: *mut c_char = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    'loop_: while ((unsafe { ListClass::Count(&raw const (*(gamelist).cast_const())) }) != 0) {
        item = ((unsafe { ListClass::Get_Item(&raw const (*(gamelist).cast_const()), 0) })
            as *mut c_char);
        (unsafe { ListClass::Remove_Item(&raw mut (*gamelist), (item).cast_const()) });
        {
            let mut __p = item;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<c_char>(),
                )))
            }
        };
    }
    (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*gamelist) as *mut GadgetClass)) });
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*Games_80_get_mut()),
            )
        }))
    {
        'for_body: {
            {
                let mut __p = (*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                        &raw mut (*Games_80_get_mut()),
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
    (unsafe {
        DynamicVectorClass_NodeNameType_ptr_::Clear(
            &raw mut (*Games_80_get_mut()),
        )
    });
}
pub unsafe fn Clear_Player_List_189(mut playerlist: *mut ListClass) {
    let mut item: *mut c_char = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    'loop_: while ((unsafe { ListClass::Count(&raw const (*(playerlist).cast_const())) }) != 0) {
        item = ((unsafe { ListClass::Get_Item(&raw const (*(playerlist).cast_const()), 0) })
            as *mut c_char);
        (unsafe { ListClass::Remove_Item(&raw mut (*playerlist), (item).cast_const()) });
        {
            let mut __p = item;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<c_char>(),
                )))
            }
        };
    }
    (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*playerlist) as *mut GadgetClass)) });
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*Players_81_get_mut()),
            )
        }))
    {
        'for_body: {
            {
                let mut __p = (*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                        &raw mut (*Players_81_get_mut()),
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
    (unsafe {
        DynamicVectorClass_NodeNameType_ptr_::Clear(
            &raw mut (*Players_81_get_mut()),
        )
    });
}
pub unsafe fn Request_To_Join_190(
    mut playername: *mut c_char,
    mut join_index: i32,
    mut playerlist: *mut ListClass,
    mut house: HousesType,
    mut color: i32,
) -> i32 {
    let mut i: i32 = 0_i32;
    playerlist = playerlist;
    if (((unsafe {
        DynamicVectorClass_NodeNameType_ptr_::Count(
            &raw const (*Games_80_get_mut()),
        )
    }) == (0))
        || ((join_index)
            > (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Games_80_get_mut()),
                )
            })))
        || ((join_index) < (0))
    {
        {
            let mut __tmp_7: CCMessageBox = std::mem::zeroed();
            (unsafe {
                CCMessageBox::Process_2(
                    &mut (*{
                        
                        &mut __tmp_7
                    }),
                    272,
                )
            })
        };
        return ((false) as i32);
    }
    if ((cnc_strlen((playername).cast_const())) == (0_usize)) {
        {
            let mut __tmp_8: CCMessageBox = std::mem::zeroed();
            (unsafe {
                CCMessageBox::Process_2(
                    &mut (*{
                        
                        &mut __tmp_8
                    }),
                    273,
                )
            })
        };
        return ((false) as i32);
    }
    if !((*(*(unsafe {
        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Games_80_get_mut()),
            join_index,
        )
    })))
    .U.Game
    .IsOpen
        != 0)
    {
        {
            let mut __tmp_9: CCMessageBox = std::mem::zeroed();
            (unsafe {
                CCMessageBox::Process_2(
                    &mut (*{
                        
                        &mut __tmp_9
                    }),
                    664,
                )
            })
        };
        return ((false) as i32);
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*Players_81_get_mut()),
            )
        }))
    {
        'for_body: {
            if !((unsafe {
                stricmp_158(
                    (playername).cast_const(),
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                )
            }) != 0)
            {
                {
                    let mut __tmp_10: CCMessageBox = std::mem::zeroed();
                    (unsafe {
                        CCMessageBox::Process_2(
                            &mut (*{
                                
                                &mut __tmp_10
                            }),
                            665,
                        )
                    })
                };
                return ((false) as i32);
            }
        }
        i.postfix_inc();
    }
    let mut v: i32 = 0_i32;
    if (*IsV107_40_get_mut()) {
        v = 1;
    } else {
        v = 2;
    }
    if (((*(*(unsafe {
        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*Games_80_get_mut()),
            join_index,
        )
    })))
    .U.Game
    .Version)
        > (v as u64))
    {
        {
            let mut __tmp_11: CCMessageBox = std::mem::zeroed();
            (unsafe {
                CCMessageBox::Process_2(
                    &mut (*{
                        
                        &mut __tmp_11
                    }),
                    275,
                )
            })
        };
        return ((false) as i32);
    } else {
        if (((*(*(unsafe {
            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                &raw mut (*Games_80_get_mut()),
                join_index,
            )
        })))
        .U.Game
        .Version)
            < (v as u64))
        {
            {
                let mut __tmp_12: CCMessageBox = std::mem::zeroed();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            
                            &mut __tmp_12
                        }),
                        276,
                    )
                })
            };
            return ((false) as i32);
        }
    }
    (unsafe {
        cnc_strcpy(
            (*MPlayerName_51_get_mut()).as_mut_ptr(),
            (playername).cast_const(),
        )
    });
    {
        let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
            as *mut GlobalPacketType) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*GPacket_47_get_mut())
            as *mut GlobalPacketType) as *mut c_void)
    };
    (*GPacket_47_get_mut()).Command =
        NetCommandType_NET_QUERY_JOIN;
    (unsafe {
        cnc_strcpy(
            (*GPacket_47_get_mut())
                .Name
                .as_mut_ptr(),
            ((*MPlayerName_51_get_mut()).as_mut_ptr())
                .cast_const(),
        )
    });
    (*GPacket_47_get_mut())
        .U
        .PlayerInfo
        .House = house;
    (*GPacket_47_get_mut())
        .U
        .PlayerInfo
        .Color = (color as u32);
    (unsafe {
        IPXManagerClass::Send_Global_Message(
            &raw mut (*Ipx_29_get_mut()),
            ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void),
            (::std::mem::size_of::<GlobalPacketType>() as i32),
            1,
            (&mut ((*(*(unsafe {
                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                    &raw mut (*Games_80_get_mut()),
                    join_index,
                )
            })))
            .Address) as *mut IPXAddressClass),
        )
    });
    return ((true) as i32);
}
pub unsafe fn Send_Join_Queries_188(mut curgame: i32, mut gamenow: i32, mut playernow: i32) {
    if (((unsafe {
        TimerClass::Time(&raw mut (*TickCount_17_get_mut()))
    }) - ((*lasttime1_193_get_mut()) as i64))
        > (120_i64))
        || (gamenow != 0)
    {
        (*lasttime1_193_get_mut()) = ((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) as i32);
        {
            let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void)
                as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void)
        };
        (*GPacket_47_get_mut()).Command =
            NetCommandType_NET_QUERY_GAME;
        (unsafe {
            IPXManagerClass::Send_Global_Message(
                &raw mut (*Ipx_29_get_mut()),
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void),
                (::std::mem::size_of::<GlobalPacketType>() as i32),
                0,
                std::ptr::null_mut(),
            )
        });
        if ((*IsBridge_43_get_mut()) != 0) {
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    (&raw mut (*BridgeNet_44_get_mut())
                        as *mut IPXAddressClass),
                )
            });
        }
    }
    if (((curgame) != (-1_i32))
        && ((curgame)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Games_80_get_mut()),
                )
            })))
        && ((((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) - ((*lasttime2_194_get_mut()) as i64))
            > (35_i64))
            || (playernow != 0))
    {
        (*lasttime2_194_get_mut()) = ((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) as i32);
        {
            let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void)
                as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void)
        };
        (*GPacket_47_get_mut()).Command =
            NetCommandType_NET_QUERY_PLAYER;
        (unsafe {
            cnc_strcpy(
                (*GPacket_47_get_mut())
                    .Name
                    .as_mut_ptr(),
                ((*(*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                        &raw mut (*Games_80_get_mut()),
                        curgame,
                    )
                })))
                .Name
                .as_mut_ptr())
                .cast_const(),
            )
        });
        (unsafe {
            IPXManagerClass::Send_Global_Message(
                &raw mut (*Ipx_29_get_mut()),
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void),
                (::std::mem::size_of::<GlobalPacketType>() as i32),
                0,
                std::ptr::null_mut(),
            )
        });
        if ((*IsBridge_43_get_mut()) != 0) {
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    (&raw mut (*BridgeNet_44_get_mut())
                        as *mut IPXAddressClass),
                )
            });
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct lasttime1_193_SyncCell<T>(T);
impl<T> std::ops::Deref for lasttime1_193_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for lasttime1_193_SyncCell<T> {}
unsafe impl<T> Send for lasttime1_193_SyncCell<T> {}

unsafe fn __static_init_lasttime1_193() -> lasttime1_193_SyncCell<i32> {
    lasttime1_193_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static lasttime1_193: std::sync::OnceLock<lasttime1_193_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn lasttime1_193_get() -> &'static i32 {
    &lasttime1_193.get_or_init(|| unsafe { __static_init_lasttime1_193() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn lasttime1_193_get_mut() -> &'static mut i32 {
    let cell = lasttime1_193.get_or_init(|| unsafe { __static_init_lasttime1_193() });
    &mut (*(cell as *const lasttime1_193_SyncCell<i32> as *mut lasttime1_193_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct lasttime2_194_SyncCell<T>(T);
impl<T> std::ops::Deref for lasttime2_194_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for lasttime2_194_SyncCell<T> {}
unsafe impl<T> Send for lasttime2_194_SyncCell<T> {}

unsafe fn __static_init_lasttime2_194() -> lasttime2_194_SyncCell<i32> {
    lasttime2_194_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static lasttime2_194: std::sync::OnceLock<lasttime2_194_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn lasttime2_194_get() -> &'static i32 {
    &lasttime2_194.get_or_init(|| unsafe { __static_init_lasttime2_194() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn lasttime2_194_get_mut() -> &'static mut i32 {
    let cell = lasttime2_194.get_or_init(|| unsafe { __static_init_lasttime2_194() });
    &mut (*(cell as *const lasttime2_194_SyncCell<i32> as *mut lasttime2_194_SyncCell<i32>)).0
}
pub unsafe fn Get_Join_Responses_191(
    mut joinstate: *mut JoinStateType,
    mut gamelist: *mut ListClass,
    mut playerlist: *mut ColorListClass,
    mut join_index: i32,
) -> JoinEventType {
    let mut rc: i32 = 0_i32;
    let mut item: *mut c_char = std::ptr::null_mut();
    let mut who: *mut NodeNameType = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    let mut found: i32 = 0_i32;
    let mut retcode: JoinEventType = JoinEventType_EV_NONE;
    let mut txt: [c_char; 80] = [(0 as c_char); 80];
    let mut color: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    rc = (unsafe {
        IPXManagerClass::Get_Global_Message(
            &raw mut (*Ipx_29_get_mut()),
            ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void),
            (&raw mut (*GPacketlen_48_get_mut()) as *mut i32),
            (&raw mut (*GAddress_49_get_mut())
                as *mut IPXAddressClass),
            (&raw mut (*GProductID_50_get_mut()) as *mut u16),
        )
    });
    if (!(rc != 0))
        || (((*GProductID_50_get_mut()) as i32)
            != (anon_84_COMMAND_AND_CONQUER as i32))
    {
        return (JoinEventType_EV_NONE);
    }
    if (((*joinstate) as i32) == (JoinStateType_JOIN_CONFIRMED as i32))
        && (((unsafe {
            Process_Global_Packet_175(
                (&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType),
                (&raw mut (*GAddress_49_get_mut())
                    as *mut IPXAddressClass),
            )
        }) as i32)
            != (0))
    {
        return (JoinEventType_EV_NONE);
    }
    if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_ANSWER_GAME as i32))
    {
        retcode = JoinEventType_EV_NONE;
        found = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Games_80_get_mut()),
                )
            }))
        {
            'for_body: {
                if !(cnc_strcmp(
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Games_80_get_mut()),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    ((*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0)
                {
                    found = 1;
                    (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Games_80_get_mut()),
                            i,
                        )
                    })))
                    .U.Game
                    .LastTime = ((unsafe {
                        TimerClass::Time(
                            &raw mut (*TickCount_17_get_mut()),
                        )
                    }) as u64);
                    if (((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Games_80_get_mut()),
                            i,
                        )
                    })))
                    .U.Game
                    .IsOpen as u32)
                        != ((*GPacket_47_get_mut())
                            .U
                            .GameInfo
                            .IsOpen))
                    {
                        item = ((unsafe {
                            ListClass::Get_Item(&raw const (*(gamelist).cast_const()), i)
                        }) as *mut c_char);
                        if ((*GPacket_47_get_mut())
                            .U
                            .GameInfo
                            .IsOpen
                            != 0)
                        {
                            (unsafe {
                                cnc_sprintf(
                                    item,
                                    (unsafe { Text_String_16(277) }),
                                    Box::new([CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr()))]),
                                )
                            });
                        } else {
                            (unsafe {
                                cnc_sprintf(
                                    item,
                                    (unsafe { Text_String_16(278) }),
                                    Box::new([CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr()))]),
                                )
                            });
                        }
                        (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Games_80_get_mut()),
                                i,
                            )
                        })))
                        .U.Game
                        .IsOpen = ((*GPacket_47_get_mut())
                            .U
                            .GameInfo
                            .IsOpen as u8);
                        (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*gamelist) as *mut GadgetClass)) });
                        if ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Games_80_get_mut()),
                                i,
                            )
                        })))
                        .U.Game
                        .IsOpen
                            != 0)
                        {
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Games_80_get_mut()),
                                    i,
                                )
                            })))
                            .Address =
                                (*GAddress_49_get_mut());
                        }
                    }
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if ((found) == (0)) {
            who = {
                let mut __p: *mut NodeNameType = Box::leak(Box::new(std::mem::zeroed()));
                
                __p
            };
            (unsafe {
                cnc_strcpy(
                    (*who).Name.as_mut_ptr(),
                    ((*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*who).Address = (*GAddress_49_get_mut());
            (*who).U.Game.Version =
                (*GPacket_47_get_mut())
                    .U
                    .GameInfo
                    .Version;
            (*who).U.Game.IsOpen =
                ((*GPacket_47_get_mut())
                    .U
                    .GameInfo
                    .IsOpen as u8);
            (*who).U.Game.LastTime = ((unsafe {
                TimerClass::Time(
                    &raw mut (*TickCount_17_get_mut()),
                )
            }) as u64);
            (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Add(
                    &raw mut (*Games_80_get_mut()),
                    who,
                )
            });
            item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((12) + (9)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            if ((*GPacket_47_get_mut())
                .U
                .GameInfo
                .IsOpen
                != 0)
            {
                (unsafe {
                    cnc_sprintf(
                        item,
                        (unsafe { Text_String_16(277) }),
                        Box::new([
                            CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr())),
                        ]),
                    )
                });
            } else {
                (unsafe {
                    cnc_sprintf(
                        item,
                        (unsafe { Text_String_16(278) }),
                        Box::new([
                            CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr())),
                        ]),
                    )
                });
            }
            (unsafe { ListClass::Add_Item_3(&raw mut (*gamelist), (item).cast_const()) });
            retcode = JoinEventType_EV_NEW_GAME;
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_ANSWER_PLAYER as i32))
    {
        retcode = JoinEventType_EV_NONE;
        found = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }))
        {
            'for_body: {
                if ((unsafe {
                    IPXAddressClass::operator_eq(
                        &raw const (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        })))
                        .Address,
                        &(*GAddress_49_get_mut()),
                    )
                }) != 0)
                {
                    (unsafe {
                        cnc_strcpy(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr(),
                            ((*GPacket_47_get_mut())
                                .Name
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .U.Player
                    .House = (*GPacket_47_get_mut())
                        .U
                        .PlayerInfo
                        .House;
                    (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .U.Player
                    .Color = ((*GPacket_47_get_mut())
                        .U
                        .PlayerInfo
                        .Color as u8);
                    (*(unsafe {
                        DynamicVectorClass_char_::operator_index_3(&raw mut (*playerlist).Colors, i)
                    })) = ((*MPlayerTColors_71_get_mut())
                        [((*GPacket_47_get_mut())
                            .U
                            .PlayerInfo
                            .Color) as usize] as c_char);
                    found = 1;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        i = (unsafe { ListClass::Current_Index(&raw mut (*gamelist)) });
        if ((unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*Games_80_get_mut()),
            )
        }) != 0)
            && (((*GPacket_47_get_mut())
                .U
                .PlayerInfo
                .NameCRC)
                != (unsafe {
                    Compute_Name_CRC_177(
                        (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Games_80_get_mut()),
                                i,
                            )
                        })))
                        .Name
                        .as_mut_ptr(),
                    )
                }))
        {
            found = 1;
        }
        if !(cnc_strcmp(
            ((*GPacket_47_get_mut())
                .Name
                .as_mut_ptr())
            .cast_const(),
            ((*MPlayerName_51_get_mut()).as_mut_ptr())
                .cast_const(),
        ) != 0)
        {
            found = 1;
        }
        if ((found) == (0)) {
            who = {
                let mut __p: *mut NodeNameType = Box::leak(Box::new(std::mem::zeroed()));
                
                __p
            };
            (unsafe {
                cnc_strcpy(
                    (*who).Name.as_mut_ptr(),
                    ((*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*who).Address = (*GAddress_49_get_mut());
            (*who).U.Player.House =
                (*GPacket_47_get_mut())
                    .U
                    .PlayerInfo
                    .House;
            (*who).U.Player.Color =
                ((*GPacket_47_get_mut())
                    .U
                    .PlayerInfo
                    .Color as u8);
            (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Add(
                    &raw mut (*Players_81_get_mut()),
                    who,
                )
            });
            item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((12) + (4)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            if (((*GPacket_47_get_mut())
                .U
                .PlayerInfo
                .House as i32)
                == (HousesType_HOUSE_GOOD as i32))
            {
                (unsafe {
                    cnc_sprintf(
                        item,
                        c"%s\t%s".as_ptr(),
                        Box::new([
                            CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr())),
                            CrtArg::Str((unsafe { Text_String_16(241) })),
                        ]),
                    )
                });
            } else {
                (unsafe {
                    cnc_sprintf(
                        item,
                        c"%s\t%s".as_ptr(),
                        Box::new([
                            CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr())),
                            CrtArg::Str((unsafe { Text_String_16(242) })),
                        ]),
                    )
                });
            }
            (unsafe {
                ColorListClass::Add_Item_3(
                    &raw mut (*playerlist),
                    (item).cast_const(),
                    ((*MPlayerTColors_71_get_mut())
                        [((*who).U.Player.Color) as usize]
                        as c_char),
                )
            });
            retcode = JoinEventType_EV_NEW_PLAYER;
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_CONFIRM_JOIN as i32))
    {
        if (((*joinstate) as i32) != (JoinStateType_JOIN_CONFIRMED as i32)) {
            (unsafe {
                cnc_strcpy(
                    (*MPlayerGameName_52_get_mut())
                        .as_mut_ptr(),
                    ((*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*MPlayerHouse_60_get_mut()) =
                (*GPacket_47_get_mut())
                    .U
                    .PlayerInfo
                    .House;
            (*MPlayerColorIdx_58_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .PlayerInfo
                    .Color as i32);
            (*joinstate) = JoinStateType_JOIN_CONFIRMED;
            retcode = JoinEventType_EV_STATE_CHANGE;
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_REJECT_JOIN as i32))
    {
        if (((*joinstate) as i32) != (JoinStateType_JOIN_REJECTED as i32)) {
            {
                let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
            };
            (*GPacket_47_get_mut()).Command =
                NetCommandType_NET_SIGN_OFF;
            (unsafe {
                cnc_strcpy(
                    (*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr(),
                    ((*MPlayerName_51_get_mut()).as_mut_ptr())
                        .cast_const(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            if ((*IsBridge_43_get_mut()) != 0) {
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*BridgeNet_44_get_mut())
                            as *mut IPXAddressClass),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*BridgeNet_44_get_mut())
                            as *mut IPXAddressClass),
                    )
                });
            }
            'loop_: while ((unsafe {
                IPXManagerClass::Global_Num_Send(
                    &raw mut (*Ipx_29_get_mut()),
                )
            }) > (0))
                && ((unsafe {
                    IPXManagerClass::Service(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) != (0))
            {}
            (*MPlayerGameName_52_get_mut())[(0) as usize] =
                (0 as c_char);
            (*joinstate) = JoinStateType_JOIN_REJECTED;
            retcode = JoinEventType_EV_STATE_CHANGE;
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_GAME_OPTIONS as i32))
    {
        if (((*joinstate) as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
            (*MPlayerCredits_62_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .Credits as i32);
            (*MPlayerBases_61_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .IsBases as i32);
            (*MPlayerTiberium_63_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .IsTiberium as i32);
            (*MPlayerGoodies_64_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .IsGoodies as i32);
            (*MPlayerGhosts_65_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .IsGhosties as i32);
            (*BuildLevel_75_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .BuildLevel as u32);
            (*MPlayerUnitCount_67_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .UnitCount as i32);
            (*Seed_76_get_mut()) =
                (*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .Seed;
            (*Special_36_get_mut()) =
                (*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .Special;
            (*Options_33_get_mut()).GameSpeed =
                (*GPacket_47_get_mut())
                    .U
                    .ScenarioInfo
                    .GameSpeed;
            if ((*MPlayerTiberium_63_get_mut()) != 0) {
                (*Special_36_get_mut()).IsTGrowth = 1_u32;
                (*Special_36_get_mut()).IsTSpread = 1_u32;
            } else {
                (*Special_36_get_mut()).IsTGrowth = 0_u32;
                (*Special_36_get_mut()).IsTSpread = 0_u32;
            }
            if ((unsafe {
                TcpipManagerClass::Get_Connected(
                    &raw mut (*Winsock_30_get_mut()),
                )
            }) != 0)
            {
                (*ScenarioIdx_39_get_mut()) =
                    ((*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Scenario as i32);
            } else {
                (*ScenarioIdx_39_get_mut()) = -1_i32;
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorClass_int_::Count(
                            &raw const (*MPlayerFilenum_83_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        if (((*GPacket_47_get_mut())
                            .U
                            .ScenarioInfo
                            .Scenario as i32)
                            == (*(unsafe {
                                DynamicVectorClass_int_::operator_index_3(
                                    &raw mut (*MPlayerFilenum_83_get_mut()),
                                    i,
                                )
                            })))
                        {
                            (*ScenarioIdx_39_get_mut()) = i;
                        }
                    }
                    i.postfix_inc();
                }
            }
            retcode = JoinEventType_EV_GAME_OPTIONS;
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_SIGN_OFF as i32))
    {
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Games_80_get_mut()),
                )
            }))
        {
            'for_body: {
                if (!(cnc_strcmp(
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Games_80_get_mut()),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    ((*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0))
                    && ((unsafe {
                        IPXAddressClass::operator_eq(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Games_80_get_mut()),
                                    i,
                                )
                            })))
                            .Address,
                            &(*GAddress_49_get_mut()),
                        )
                    }) != 0)
                {
                    if ((i) == (unsafe { ListClass::Current_Index(&raw mut (*gamelist)) })) {
                        (unsafe { Clear_Player_List_189(playerlist as *mut ListClass) });
                    }
                    if (((*joinstate) as i32) > (JoinStateType_JOIN_NOTHING as i32))
                        && ((i) == (join_index))
                    {
                        (*joinstate) = JoinStateType_JOIN_REJECTED;
                        retcode = JoinEventType_EV_STATE_CHANGE;
                    }
                    if ((retcode as i32) == (JoinEventType_EV_NONE as i32)) {
                        if ((i) <= (unsafe { ListClass::Current_Index(&raw mut (*gamelist)) })) {
                            retcode = JoinEventType_EV_GAME_SIGNOFF;
                        } else {
                            retcode = JoinEventType_EV_PLAYER_SIGNOFF;
                        }
                    }
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Games_80_get_mut()),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*Games_80_get_mut()),
                            _item,
                        )
                    });
                    item =
                        ((unsafe { ListClass::Get_Item(&raw const (*(gamelist).cast_const()), i) })
                            as *mut c_char);
                    (unsafe { ListClass::Remove_Item(&raw mut (*gamelist), (item).cast_const()) });
                    {
                        let mut __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<c_char>(),
                            )))
                        }
                    };
                    (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*gamelist) as *mut GadgetClass)) });
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }))
        {
            'for_body: {
                if ((unsafe {
                    IPXAddressClass::operator_eq(
                        &raw const (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        })))
                        .Address,
                        &(*GAddress_49_get_mut()),
                    )
                }) != 0)
                {
                    item = ((unsafe { ListClass::Get_Item((&raw const (*playerlist) as *const ListClass), i) })
                        as *mut c_char);
                    (unsafe {
                        ColorListClass::Remove_Item(&raw mut (*playerlist), (item).cast_const())
                    });
                    {
                        let mut __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<c_char>(),
                            )))
                        }
                    };
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*Players_81_get_mut()),
                            _item,
                        )
                    });
                    (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*playerlist) as *mut GadgetClass)) });
                    if ((retcode as i32) == (JoinEventType_EV_NONE as i32)) {
                        retcode = JoinEventType_EV_PLAYER_SIGNOFF;
                    }
                }
            }
            i.postfix_inc();
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_GO as i32))
    {
        if (((*joinstate) as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
            (*MPlayerMaxAhead_68_get_mut()) =
                ((*GPacket_47_get_mut())
                    .U
                    .ResponseTime
                    .OneWay as u64);
            (*joinstate) = JoinStateType_JOIN_GAME_START;
            retcode = JoinEventType_EV_STATE_CHANGE;
            (unsafe {
                CCDebugString_164((c"C&C95 - Received the \'GO\' packet\n".as_ptr()).cast_mut())
            });
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_MESSAGE as i32))
    {
        (unsafe {
            cnc_sprintf(
                txt.as_mut_ptr(),
                (unsafe { Text_String_16(337) }),
                Box::new([
                    CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr())),
                    CrtArg::Str(((*GPacket_47_get_mut()).U.Message.Buf.as_mut_ptr())),
                ]),
            )
        });
        magic_number = (*(((*GPacket_47_get_mut())
            .U
            .Message
            .Buf
            .as_mut_ptr()
            .offset((28) as isize)
            .offset(-((4) as isize))) as *mut u16));
        crc = (*(((*GPacket_47_get_mut())
            .U
            .Message
            .Buf
            .as_mut_ptr()
            .offset((28) as isize)
            .offset(-((2) as isize))) as *mut u16));
        color = ((unsafe {
            MPlayerID_To_ColorIndex_23(
                ((*GPacket_47_get_mut())
                    .U
                    .Message
                    .ID as u16),
            )
        }) as i32);
        (unsafe {
            MessageListClass::Add_Message(
                &raw mut (*Messages_35_get_mut()),
                txt.as_mut_ptr(),
                (*MPlayerTColors_71_get_mut())
                    [(color) as usize],
                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_FULLSHADOW as i32)) as u16),
                1200,
                magic_number,
                crc,
            )
        });
        retcode = JoinEventType_EV_MESSAGE;
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_PING as i32))
    {
        retcode = JoinEventType_EV_NONE;
    } else {
        retcode = JoinEventType_EV_NONE;
    }
    return (retcode);
}
pub unsafe fn Net_New_Dialog_182() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*SeenBuff_18_get_mut()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    let mut d_dialog_w: i32 = ((287) * (factor));
    let mut d_dialog_h: i32 = ((177) * (factor));
    let mut d_dialog_x: i32 = ((((320) * (factor)) - (d_dialog_w)) / (2));
    let mut d_dialog_y: i32 = ((((200) * (factor)) - (d_dialog_h)) / (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_txt6_h: i32 = (((6) * (factor)) + (1));
    let mut d_margin1: i32 = ((5) * (factor));
    let mut d_margin2: i32 = ((2) * (factor));
    let mut d_playerlist_w: i32 = ((106) * (factor));
    let mut d_playerlist_h: i32 = ((27) * (factor));
    let mut d_playerlist_x: i32 = ((d_dialog_x) + (d_margin1));
    let mut d_playerlist_y: i32 = (((d_dialog_y) + (d_margin1)) + ((d_txt6_h) * (3)));
    let mut d_scenariolist_w: i32 = ((162) * (factor));
    let mut d_scenariolist_h: i32 = ((27) * (factor));
    let mut d_scenariolist_x: i32 =
        ((((d_dialog_x) + (d_dialog_w)) - (d_margin1)) - (d_scenariolist_w));
    let mut d_scenariolist_y: i32 = (((d_dialog_y) + (d_margin1)) + ((d_txt6_h) * (3)));
    let mut d_reject_w: i32 = ((45) * (factor));
    let mut d_reject_h: i32 = ((9) * (factor));
    let mut d_reject_x: i32 =
        (((d_playerlist_x) + ((d_playerlist_w) / (2))) - ((d_reject_w) / (2)));
    let mut d_reject_y: i32 = (((d_playerlist_y) + (d_playerlist_h)) + (d_margin2));
    let mut d_count_w: i32 = ((25) * (factor));
    let mut d_count_h: i32 = d_txt6_h;
    let mut d_count_x: i32 = ((d_scenariolist_x) + ((d_scenariolist_w) / (2)));
    let mut d_count_y: i32 = (((d_scenariolist_y) + (d_scenariolist_h)) + (d_margin2));
    let mut d_level_w: i32 = ((25) * (factor));
    let mut d_level_h: i32 = d_txt6_h;
    let mut d_level_x: i32 = ((d_scenariolist_x) + ((d_scenariolist_w) / (2)));
    let mut d_level_y: i32 = ((d_count_y) + (d_count_h));
    let mut d_credits_w: i32 = (((((5) - (1)) * (7)) * (factor)) + ((4) * (factor)));
    let mut d_credits_h: i32 = ((9) * (factor));
    let mut d_credits_x: i32 = ((d_dialog_cx) + ((2) * (factor)));
    let mut d_credits_y: i32 = (((d_level_y) + (d_level_h)) + (d_margin1));
    let mut d_bases_w: i32 = ((100) * (factor));
    let mut d_bases_h: i32 = ((9) * (factor));
    let mut d_bases_x: i32 = (((d_dialog_cx) - (d_bases_w)) - (d_margin2));
    let mut d_bases_y: i32 = (((d_credits_y) + (d_credits_h)) + (d_margin2));
    let mut d_tiberium_w: i32 = ((100) * (factor));
    let mut d_tiberium_h: i32 = ((9) * (factor));
    let mut d_tiberium_x: i32 = (((d_dialog_cx) - (d_bases_w)) - (d_margin2));
    let mut d_tiberium_y: i32 = (((d_bases_y) + (d_bases_h)) + (d_margin2));
    let mut d_goodies_w: i32 = ((100) * (factor));
    let mut d_goodies_h: i32 = ((9) * (factor));
    let mut d_goodies_x: i32 = ((d_dialog_cx) + (d_margin2));
    let mut d_goodies_y: i32 = (((d_credits_y) + (d_credits_h)) + (d_margin2));
    let mut d_ghosts_w: i32 = ((100) * (factor));
    let mut d_ghosts_h: i32 = ((9) * (factor));
    let mut d_ghosts_x: i32 = ((d_dialog_cx) + (d_margin2));
    let mut d_ghosts_y: i32 = (((d_goodies_y) + (d_goodies_h)) + (d_margin2));
    let mut d_ok_w: i32 = ((45) * (factor));
    let mut d_ok_h: i32 = ((9) * (factor));
    let mut d_ok_x: i32 =
        ((((d_dialog_cx) - (d_margin2)) - ((d_bases_w) / (2))) - ((d_ok_w) / (2)));
    let mut d_ok_y: i32 = (((d_ghosts_y) + (d_ghosts_h)) + (d_margin1));
    let mut d_cancel_w: i32 = ((45) * (factor));
    let mut d_cancel_h: i32 = ((9) * (factor));
    let mut d_cancel_x: i32 =
        ((((d_dialog_cx) + (d_margin2)) + ((d_goodies_w) / (2))) - ((d_cancel_w) / (2)));
    let mut d_cancel_y: i32 = (((d_ghosts_y) + (d_ghosts_h)) + (d_margin1));
    let mut d_message_w: i32 = ((d_dialog_w) - ((d_margin1) * (2)));
    let mut d_message_h: i32 = ((34) * (factor));
    let mut d_message_x: i32 = ((d_dialog_x) + (d_margin1));
    let mut d_message_y: i32 = (((d_cancel_y) + (d_cancel_h)) + (d_margin1));
    let mut d_send_w: i32 = ((80) * (factor));
    let mut d_send_h: i32 = ((9) * (factor));
    let mut d_send_x: i32 = ((d_dialog_cx) - ((d_send_w) / (2)));
    let mut d_send_y: i32 = (((d_message_y) + (d_message_h)) + (d_margin2));
    let mut display: RedrawType_2 = RedrawType_2_REDRAW_ALL;
    let mut process: bool = true;
    let mut input: i32 = 0_i32;
    let mut credbuf: [c_char; 5] = [(0 as c_char); 5];
    let mut old_cred: i32 = 0_i32;
    let mut transmit: i32 = 0_i32;
    let mut ok_timer: i64 = 0_i64;
    let mut index: i32 = 0_i32;
    let mut rc: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut item: *mut c_char = std::ptr::null_mut();
    let mut tabs: [i32; 1] = [((77) * (factor))];
    let mut ping_timer: i64 = 0_i64;
    let mut tmp_id: [u8; 6] = [0_u8; 6];
    let mut min_index: i32 = 0_i32;
    let mut min_id: u8 = 0_u8;
    let mut id: u8 = 0_u8;
    let mut txt: [c_char; 80] = [(0 as c_char); 80];
    let mut whahoppa: JoinEventType = 0_u32;
    let mut message_length: i32 = 0_i32;
    let mut sent_so_far: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    let mut commands: *mut GadgetClass = std::ptr::null_mut();
    let mut up_button: *const c_void = std::ptr::null();
    let mut down_button: *const c_void = std::ptr::null();
    if (*InMainLoop_27_get_mut()) {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN.SHP".as_ptr()).cast_mut()) });
    } else {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP2.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN2.SHP".as_ptr()).cast_mut()) });
    }
    let mut playerlist: ColorListClass = std::mem::zeroed();
    ColorListClass::construct_1(&raw mut playerlist, 
            (anon_195_BUTTON_PLAYERLIST as i32),
            d_playerlist_x,
            d_playerlist_y,
            d_playerlist_w,
            d_playerlist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        );
    let mut scenariolist: ListClass = std::mem::zeroed();
    ListClass::construct_1(&raw mut scenariolist, 
            (anon_195_BUTTON_SCENARIOLIST as i32),
            d_scenariolist_x,
            d_scenariolist_y,
            d_scenariolist_w,
            d_scenariolist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        );
    let mut credit_edt: EditClass = std::mem::zeroed();
    EditClass::construct_1(&raw mut credit_edt, 
            (anon_195_BUTTON_CREDITS as i32),
            credbuf.as_mut_ptr(),
            5,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_credits_x,
            d_credits_y,
            d_credits_w,
            d_credits_h,
            EditClass_EditStyle_ALPHANUMERIC
        );
    let mut rejectbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut rejectbtn, 
            (anon_195_BUTTON_REJECT as u32),
            280,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_reject_x,
            d_reject_y,
            d_reject_w,
            d_reject_h,
            (false as i32)
        );
    let mut countgauge: GaugeClass = std::mem::zeroed();
    GaugeClass::construct_1(&raw mut countgauge, 
            (anon_195_BUTTON_COUNT as u32),
            d_count_x,
            d_count_y,
            d_count_w,
            d_count_h
        );
    let mut levelgauge: GaugeClass = std::mem::zeroed();
    GaugeClass::construct_1(&raw mut levelgauge, 
            (anon_195_BUTTON_LEVEL as u32),
            d_level_x,
            d_level_y,
            d_level_w,
            d_level_h
        );
    let mut basesbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut basesbtn, 
            (anon_195_BUTTON_BASES as u32),
            284,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_bases_x,
            d_bases_y,
            d_bases_w,
            d_bases_h,
            (false as i32)
        );
    let mut tiberiumbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut tiberiumbtn, 
            (anon_195_BUTTON_TIBERIUM as u32),
            68,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_tiberium_x,
            d_tiberium_y,
            d_tiberium_w,
            d_tiberium_h,
            (false as i32)
        );
    let mut goodiesbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut goodiesbtn, 
            (anon_195_BUTTON_GOODIES as u32),
            286,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_goodies_x,
            d_goodies_y,
            d_goodies_w,
            d_goodies_h,
            (false as i32)
        );
    let mut ghostsbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut ghostsbtn, 
            (anon_195_BUTTON_GHOSTS as u32),
            288,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_ghosts_x,
            d_ghosts_y,
            d_ghosts_w,
            d_ghosts_h,
            (false as i32)
        );
    let mut okbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut okbtn, 
            (anon_195_BUTTON_OK as u32),
            37,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_ok_x,
            d_ok_y,
            d_ok_w,
            d_ok_h,
            (false as i32)
        );
    let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut cancelbtn, 
            (anon_195_BUTTON_CANCEL as u32),
            27,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h,
            (false as i32)
        );
    let mut sendbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut sendbtn, 
            (anon_195_BUTTON_SEND as u32),
            257,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_send_x,
            d_send_y,
            d_send_w,
            d_send_h,
            (false as i32)
        );
    commands = (&mut playerlist as *mut ColorListClass as *mut GadgetClass);
    (unsafe { GadgetClass::Add_Tail((&raw mut scenariolist as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut credit_edt as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut rejectbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut countgauge as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut levelgauge as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut basesbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut tiberiumbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut goodiesbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut ghostsbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut okbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut cancelbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail((&raw mut sendbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { ListClass::Set_Tabs((&raw mut playerlist as *mut ListClass), (tabs.as_mut_ptr()).cast_const()) });
    if ((*first_time_196_get_mut()) != 0) {
        (*MPlayerCredits_62_get_mut()) = 3000;
        (*MPlayerBases_61_get_mut()) = 1;
        (*MPlayerTiberium_63_get_mut()) = 0;
        (*MPlayerGoodies_64_get_mut()) = 0;
        (*MPlayerGhosts_65_get_mut()) = 0;
        (*Special_36_get_mut()).IsCaptureTheFlag = 0_u32;
        (*MPlayerUnitCount_67_get_mut()) =
            ((((*MPlayerCountMax_70_get_mut())
                [(*MPlayerBases_61_get_mut()) as usize])
                + ((*MPlayerCountMin_69_get_mut())
                    [(*MPlayerBases_61_get_mut()) as usize]))
                / (2));
        (*first_time_196_get_mut()) = 0;
    }
    if ((*MPlayerBases_61_get_mut()) != 0) {
        (unsafe { ToggleClass::Turn_On((&raw mut basesbtn as *mut ToggleClass)) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut basesbtn, 283, false) });
    }
    if ((*MPlayerTiberium_63_get_mut()) != 0) {
        (unsafe { ToggleClass::Turn_On((&raw mut tiberiumbtn as *mut ToggleClass)) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut tiberiumbtn, 67, false) });
    }
    if ((*MPlayerGoodies_64_get_mut()) != 0) {
        (unsafe { ToggleClass::Turn_On((&raw mut goodiesbtn as *mut ToggleClass)) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut goodiesbtn, 285, false) });
    }
    if ((*MPlayerGhosts_65_get_mut()) != 0) {
        (unsafe { ToggleClass::Turn_On((&raw mut ghostsbtn as *mut ToggleClass)) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 287, false) });
    }
    if ((*Special_36_get_mut()).IsCaptureTheFlag != 0) {
        (*MPlayerGhosts_65_get_mut()) = 0;
        (unsafe { ToggleClass::Turn_On((&raw mut ghostsbtn as *mut ToggleClass)) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 644, false) });
    }
    (unsafe {
        cnc_sprintf(
            credbuf.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(*MPlayerCredits_62_get_mut()).into()]),
        )
    });
    (unsafe { EditClass::Set_Text(&raw mut credit_edt, credbuf.as_mut_ptr(), 5) });
    old_cred = (*MPlayerCredits_62_get_mut());
    (unsafe { GaugeClass::Set_Maximum(&raw mut levelgauge, ((7) - (1))) });
    (unsafe {
        GaugeClass::Set_Value(
            &raw mut levelgauge,
            (((*BuildLevel_75_get_mut()).wrapping_sub(1_u32))
                as i32),
        )
    });
    (unsafe {
        GaugeClass::Set_Maximum(
            &raw mut countgauge,
            (((*MPlayerCountMax_70_get_mut())
                [(*MPlayerBases_61_get_mut()) as usize])
                - ((*MPlayerCountMin_69_get_mut())
                    [(*MPlayerBases_61_get_mut()) as usize])),
        )
    });
    (unsafe {
        GaugeClass::Set_Value(
            &raw mut countgauge,
            ((*MPlayerUnitCount_67_get_mut())
                - ((*MPlayerCountMin_69_get_mut())
                    [(*MPlayerBases_61_get_mut()) as usize])),
        )
    });
    (*Special_36_get_mut()).IsTGrowth =
        ((*MPlayerTiberium_63_get_mut()) as u32);
    (*Special_36_get_mut()).IsTSpread =
        ((*MPlayerTiberium_63_get_mut()) as u32);
    transmit = 0;
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_char_ptr_::Count(
                &raw const (*MPlayerScenarios_82_get_mut()),
            )
        }))
    {
        'for_body: {
            (unsafe {
                ListClass::Add_Item_3(
                    &raw mut scenariolist,
                    (unsafe {
                        strupr_157(
                            (*(unsafe {
                                DynamicVectorClass_char_ptr_::operator_index_3(
                                    &raw mut (*MPlayerScenarios_82_get_mut()),
                                    i,
                                )
                            })),
                        )
                    })
                    .cast_const(),
                )
            });
        }
        i.postfix_inc();
    }
    (*ScenarioIdx_39_get_mut()) = 0;
    i = 0;
    'loop_: while ((i) < (6)) {
        'for_body: {
            (*ColorUsed_73_get_mut())[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    (*ColorUsed_73_get_mut())
        [(*MPlayerColorIdx_58_get_mut()) as usize] = 1;
    (unsafe {
        ColorListClass::Set_Selected_Style(
            &raw mut playerlist,
            ColorListClass_SelectEnum_SELECT_BAR,
            (anon_1_CC_GREEN_SHADOW as i32),
        )
    });
    (unsafe {
        let _x: i32 = ((d_message_x) + ((2) * (factor)));
        let _y: i32 = ((d_message_y) + ((2) * (factor)));
        MessageListClass::Init(
            &raw mut (*Messages_35_get_mut()),
            _x,
            _y,
            4,
            ((28) * (3)),
            d_txt6_h,
        )
    });
    item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((12) + (4)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    if (((*MPlayerHouse_60_get_mut()) as i32)
        == (HousesType_HOUSE_GOOD as i32))
    {
        (unsafe {
            cnc_sprintf(
                item,
                c"%s\t%s".as_ptr(),
                Box::new([
                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                    CrtArg::Str((unsafe { Text_String_16(241) })),
                ]),
            )
        });
    } else {
        (unsafe {
            cnc_sprintf(
                item,
                c"%s\t%s".as_ptr(),
                Box::new([
                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                    CrtArg::Str((unsafe { Text_String_16(242) })),
                ]),
            )
        });
    }
    (unsafe {
        ColorListClass::Add_Item_3(
            &raw mut playerlist,
            (item).cast_const(),
            ((*MPlayerTColors_71_get_mut())
                [(*MPlayerColorIdx_58_get_mut()) as usize]
                as c_char),
        )
    });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass),
            (*Palette_22_get_mut()),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Set_Palette_148((*Palette_22_get_mut())) });
    'loop_: while ((unsafe { Get_Mouse_State_156() }) > (0)) {
        (unsafe { Show_Mouse_154() });
    }
    'loop_: while process {
        if ((*AllSurfaces_21_get_mut()).SurfacesRestored != 0)
        {
            (*AllSurfaces_21_get_mut()).SurfacesRestored = 0;
            display = RedrawType_2_REDRAW_ALL;
        }
        if ((display as i32) == (RedrawType_2_REDRAW_UNIT_COUNT as i32)) {
            (unsafe {
                let _sx: i32 = (((d_count_x) + (d_count_w)) + ((2) * (factor)));
                let _sy: i32 = d_count_y;
                let _dx: i32 = ((((d_count_x) + (d_count_w)) + ((2) * (factor))) + (20));
                let _dy: i32 = ((d_count_y) + (12));
                GraphicViewPortClass::Fill_Rect(
                    &raw mut (*(*LogicPage_20_get_mut())),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    0_u8,
                )
            });
            (unsafe {
                cnc_sprintf(
                    txt.as_mut_ptr(),
                    c"%d".as_ptr(),
                    Box::new([(*MPlayerUnitCount_67_get_mut())
                    .into()]),
                )
            });
            (unsafe {
                Fancy_Text_Print_139(
                    (txt.as_mut_ptr()).cast_const(),
                    ((((d_count_x) + (d_count_w)) + ((2) * (factor))) as u32),
                    (d_count_y as u32),
                    (anon_1_CC_GREEN as u32),
                    (anon_0_TBLACK as u32),
                    ((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                        | (anon_2_TPF_USE_GRAD_PAL as i32)) as u16),
                )
            });
            display = RedrawType_2_REDRAW_NONE;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_155() });
            if ((display as i32) >= (RedrawType_2_REDRAW_BACKGROUND as i32)) {
                (unsafe {
                    Load_Title_Screen_146(
                        (c"HTITLE.PCX".as_ptr()).cast_mut(),
                        (&raw mut (*HidPage_19_get_mut())
                            as *mut GraphicViewPortClass),
                        (*Palette_22_get_mut()),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
                (unsafe {
                    Set_Palette_148((*Palette_22_get_mut()))
                });
                (unsafe { Dialog_Box_141(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                (unsafe { Draw_Caption_142(279, d_dialog_x, d_dialog_y, d_dialog_w) });
                (unsafe {
                    Fancy_Text_Print_140(
                        262,
                        (((d_playerlist_x) + ((d_playerlist_w) / (2))) as u32),
                        (((d_playerlist_y) - (d_txt6_h)) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_CENTER as i32)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_140(
                        289,
                        (((d_scenariolist_x) + ((d_scenariolist_w) / (2))) as u32),
                        (((d_scenariolist_y) - (d_txt6_h)) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_CENTER as i32)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_140(
                        638,
                        (((d_count_x) - ((2) * (factor))) as u32),
                        (d_count_y as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_RIGHT as i32)) as u16),
                    )
                });
                (unsafe {
                    cnc_sprintf(
                        txt.as_mut_ptr(),
                        c"%d".as_ptr(),
                        Box::new([(*MPlayerUnitCount_67_get_mut())
                        .into()]),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_139(
                        (txt.as_mut_ptr()).cast_const(),
                        ((((d_count_x) + (d_count_w)) + ((2) * (factor))) as u32),
                        (d_count_y as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        ((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32)) as u16),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_140(
                        639,
                        (((d_level_x) - ((2) * (factor))) as u32),
                        (d_level_y as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_RIGHT as i32)) as u16),
                    )
                });
                if ((*BuildLevel_75_get_mut()) <= (7_u32)) {
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(*BuildLevel_75_get_mut())
                            .into()]),
                        )
                    });
                } else {
                    (unsafe { cnc_sprintf(txt.as_mut_ptr(), c"**".as_ptr(), Box::new([])) });
                }
                (unsafe {
                    Fancy_Text_Print_139(
                        (txt.as_mut_ptr()).cast_const(),
                        ((((d_level_x) + (d_level_w)) + ((2) * (factor))) as u32),
                        (d_level_y as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        ((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32)) as u16),
                    )
                });
                (unsafe {
                    let _x: u32 = (((d_credits_x) - ((5) * (factor))) as u32);
                    let _y: u32 = (((d_credits_y) + ((1) * (factor))) as u32);
                    Fancy_Text_Print_140(
                        265,
                        _x,
                        _y,
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        (((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_RIGHT as i32)) as u16),
                    )
                });
            }
            if ((display as i32) >= (RedrawType_2_REDRAW_BUTTONS as i32)) {
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
            }
            if ((display as i32) >= (RedrawType_2_REDRAW_MESSAGE as i32)) {
                (unsafe {
                    Draw_Box_143(
                        d_message_x,
                        d_message_y,
                        d_message_w,
                        d_message_h,
                        BoxStyleEnum_BOXSTYLE_GREEN_BORDER,
                        (true as i32),
                    )
                });
                (unsafe {
                    MessageListClass::Draw(
                        &raw mut (*Messages_35_get_mut()),
                    )
                });
            }
            (unsafe { Show_Mouse_154() });
            display = RedrawType_2_REDRAW_NONE;
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        switch!(match input {
            __v if __v == ((anon_195_BUTTON_SCENARIOLIST as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((unsafe { ListClass::Current_Index(&raw mut scenariolist) })
                    != (*ScenarioIdx_39_get_mut()))
                {
                    (*ScenarioIdx_39_get_mut()) =
                        (unsafe { ListClass::Current_Index(&raw mut scenariolist) });
                    (*MPlayerCredits_62_get_mut()) =
                        (unsafe { cnc_atoi((credbuf.as_mut_ptr()).cast_const()) });
                    transmit = 1;
                }
                break;
            }
            __v if __v == ((anon_195_BUTTON_REJECT as i32) | (anon_3_KN_BUTTON as i32)) => {
                index = (unsafe { ListClass::Current_Index((&raw mut playerlist as *mut ListClass)) });
                if ((index) == (0)) {
                    {
                        let mut __tmp_13: CCMessageBox = std::mem::zeroed();
                        (unsafe {
                            CCMessageBox::Process_3(
                                &mut (*{
                                    
                                    &mut __tmp_13
                                }),
                                281,
                                292,
                            )
                        })
                    };
                    display = RedrawType_2_REDRAW_ALL;
                    break;
                } else {
                    if ((index) < (0))
                        || ((index) >= (unsafe { ListClass::Count((&raw const playerlist as *const ListClass)) }))
                    {
                        {
                            let mut __tmp_14: CCMessageBox = std::mem::zeroed();
                            (unsafe {
                                CCMessageBox::Process_3(
                                    &mut (*{
                                        
                                        &mut __tmp_14
                                    }),
                                    282,
                                    292,
                                )
                            })
                        };
                        display = RedrawType_2_REDRAW_ALL;
                        break;
                    }
                }
                {
                    let mut byte_0 =
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void) as *mut u8;
                    for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void)
                };
                (*GPacket_47_get_mut()).Command =
                    NetCommandType_NET_REJECT_JOIN;
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        1,
                        (&mut ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                ((index) - (1)),
                            )
                        })))
                        .Address) as *mut IPXAddressClass),
                    )
                });
                break;
            }
            __v if __v == ((anon_195_BUTTON_COUNT as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*MPlayerUnitCount_67_get_mut()) =
                    ((unsafe { GaugeClass::Get_Value(&raw const countgauge) })
                        + ((*MPlayerCountMin_69_get_mut())
                            [(*MPlayerBases_61_get_mut())
                                as usize]));
                (unsafe { Hide_Mouse_155() });
                (unsafe {
                    let _sx: i32 = (((d_count_x) + (d_count_w)) + ((2) * (factor)));
                    let _sy: i32 = d_count_y;
                    let _dx: i32 = (((d_count_x) + (d_count_w)) + ((14) * (factor)));
                    let _dy: i32 = ((d_count_y) + ((6) * (factor)));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*LogicPage_20_get_mut())),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        (anon_0_BLACK as u8),
                    )
                });
                (unsafe {
                    cnc_sprintf(
                        txt.as_mut_ptr(),
                        c"%d".as_ptr(),
                        Box::new([(*MPlayerUnitCount_67_get_mut())
                        .into()]),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_139(
                        (txt.as_mut_ptr()).cast_const(),
                        ((((d_count_x) + (d_count_w)) + ((2) * (factor))) as u32),
                        (d_count_y as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        ((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32)) as u16),
                    )
                });
                (unsafe { Show_Mouse_154() });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_195_BUTTON_LEVEL as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*BuildLevel_75_get_mut()) =
                    (((unsafe { GaugeClass::Get_Value(&raw const levelgauge) }) + (1)) as u32);
                if ((*BuildLevel_75_get_mut()) > (7_u32)) {
                    (*BuildLevel_75_get_mut()) = 7_u32;
                }
                (unsafe { Hide_Mouse_155() });
                (unsafe {
                    let _sx: i32 = (((d_level_x) + (d_level_w)) + ((2) * (factor)));
                    let _sy: i32 = d_level_y;
                    let _dx: i32 = (((d_level_x) + (d_level_w)) + ((14) * (factor)));
                    let _dy: i32 = ((d_level_y) + ((6) * (factor)));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*LogicPage_20_get_mut())),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        (anon_0_BLACK as u8),
                    )
                });
                if ((*BuildLevel_75_get_mut()) <= (7_u32)) {
                    (unsafe {
                        cnc_sprintf(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(*BuildLevel_75_get_mut())
                            .into()]),
                        )
                    });
                } else {
                    (unsafe { cnc_sprintf(txt.as_mut_ptr(), c"**".as_ptr(), Box::new([])) });
                }
                (unsafe {
                    Fancy_Text_Print_139(
                        (txt.as_mut_ptr()).cast_const(),
                        ((((d_level_x) + (d_level_w)) + ((2) * (factor))) as u32),
                        (d_level_y as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        ((((anon_2_TPF_NOSHADOW as i32) | (anon_2_TPF_6PT_GRAD as i32))
                            | (anon_2_TPF_USE_GRAD_PAL as i32)) as u16),
                    )
                });
                (unsafe { Show_Mouse_154() });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_195_BUTTON_CREDITS as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*MPlayerCredits_62_get_mut()) =
                    (unsafe { cnc_atoi((credbuf.as_mut_ptr()).cast_const()) });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_195_BUTTON_BASES as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((*MPlayerBases_61_get_mut()) != 0) {
                    (*MPlayerBases_61_get_mut()) = 0;
                    (unsafe { ToggleClass::Turn_Off((&raw mut basesbtn as *mut ToggleClass)) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut basesbtn, 284, false) });
                    (*MPlayerUnitCount_67_get_mut()) =
                        (((unsafe {
                            let _base: u32 = ((((*MPlayerCountMax_70_get_mut())[(0) as usize])
                                - ((*MPlayerCountMin_69_get_mut())[(0) as usize]))
                                as u32);
                            let _fixed: u32 = (unsafe {
                                let _base: u32 = ((((*MPlayerCountMax_70_get_mut())[(1) as usize])
                                    - ((*MPlayerCountMin_69_get_mut())[(1) as usize]))
                                    as u32);
                                let _cardinal: u32 = (((*MPlayerUnitCount_67_get_mut()) - ((*MPlayerCountMin_69_get_mut())[(1) as usize]))
                                    as u32);
                                Cardinal_To_Fixed_161(_base, _cardinal)
                            });
                            Fixed_To_Cardinal_162(_base, _fixed)
                        })
                        .wrapping_add(
                            ((*MPlayerCountMin_69_get_mut())
                                [(0) as usize] as u32),
                        )) as i32);
                } else {
                    (*MPlayerBases_61_get_mut()) = 1;
                    (unsafe { ToggleClass::Turn_On((&raw mut basesbtn as *mut ToggleClass)) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut basesbtn, 283, false) });
                    (*MPlayerUnitCount_67_get_mut()) =
                        (((unsafe {
                            let _base: u32 = ((((*MPlayerCountMax_70_get_mut())[(1) as usize])
                                - ((*MPlayerCountMin_69_get_mut())[(1) as usize]))
                                as u32);
                            let _fixed: u32 = (unsafe {
                                let _base: u32 = ((((*MPlayerCountMax_70_get_mut())[(0) as usize])
                                    - ((*MPlayerCountMin_69_get_mut())[(0) as usize]))
                                    as u32);
                                let _cardinal: u32 = (((*MPlayerUnitCount_67_get_mut()) - ((*MPlayerCountMin_69_get_mut())[(0) as usize]))
                                    as u32);
                                Cardinal_To_Fixed_161(_base, _cardinal)
                            });
                            Fixed_To_Cardinal_162(_base, _fixed)
                        })
                        .wrapping_add(
                            ((*MPlayerCountMin_69_get_mut())
                                [(1) as usize] as u32),
                        )) as i32);
                }
                (*MPlayerCredits_62_get_mut()) =
                    (unsafe { cnc_atoi((credbuf.as_mut_ptr()).cast_const()) });
                (unsafe {
                    GaugeClass::Set_Maximum(
                        &raw mut countgauge,
                        (((*MPlayerCountMax_70_get_mut())
                            [(*MPlayerBases_61_get_mut())
                                as usize])
                            - ((*MPlayerCountMin_69_get_mut())[(*MPlayerBases_61_get_mut()) as usize])),
                    )
                });
                (unsafe {
                    GaugeClass::Set_Value(
                        &raw mut countgauge,
                        ((*MPlayerUnitCount_67_get_mut())
                            - ((*MPlayerCountMin_69_get_mut())[(*MPlayerBases_61_get_mut()) as usize])),
                    )
                });
                transmit = 1;
                (unsafe { GadgetClass::Flag_To_Redraw((&raw mut countgauge as *mut GadgetClass)) });
                display = RedrawType_2_REDRAW_UNIT_COUNT;
                break;
            }
            __v if __v == ((anon_195_BUTTON_TIBERIUM as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((*MPlayerTiberium_63_get_mut()) != 0) {
                    (*MPlayerTiberium_63_get_mut()) = 0;
                    (*Special_36_get_mut()).IsTGrowth = 0_u32;
                    (*Special_36_get_mut()).IsTSpread = 0_u32;
                    (unsafe { ToggleClass::Turn_Off((&raw mut tiberiumbtn as *mut ToggleClass)) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut tiberiumbtn, 68, false) });
                } else {
                    (*MPlayerTiberium_63_get_mut()) = 1;
                    (*Special_36_get_mut()).IsTGrowth = 1_u32;
                    (*Special_36_get_mut()).IsTSpread = 1_u32;
                    (unsafe { ToggleClass::Turn_On((&raw mut tiberiumbtn as *mut ToggleClass)) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut tiberiumbtn, 67, false) });
                }
                (*MPlayerCredits_62_get_mut()) =
                    (unsafe { cnc_atoi((credbuf.as_mut_ptr()).cast_const()) });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_195_BUTTON_GOODIES as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((*MPlayerGoodies_64_get_mut()) != 0) {
                    (*MPlayerGoodies_64_get_mut()) = 0;
                    (unsafe { ToggleClass::Turn_Off((&raw mut goodiesbtn as *mut ToggleClass)) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut goodiesbtn, 286, false) });
                } else {
                    (*MPlayerGoodies_64_get_mut()) = 1;
                    (unsafe { ToggleClass::Turn_On((&raw mut goodiesbtn as *mut ToggleClass)) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut goodiesbtn, 285, false) });
                }
                (*MPlayerCredits_62_get_mut()) =
                    (unsafe { cnc_atoi((credbuf.as_mut_ptr()).cast_const()) });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_195_BUTTON_GHOSTS as i32) | (anon_3_KN_BUTTON as i32)) => {
                if (!((*MPlayerGhosts_65_get_mut()) != 0))
                    && (!((*Special_36_get_mut())
                        .IsCaptureTheFlag
                        != 0))
                {
                    (*MPlayerGhosts_65_get_mut()) = 1;
                    (*Special_36_get_mut()).IsCaptureTheFlag =
                        0_u32;
                    (unsafe { ToggleClass::Turn_On((&raw mut ghostsbtn as *mut ToggleClass)) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 287, false) });
                } else {
                    if ((*MPlayerGhosts_65_get_mut()) != 0) {
                        (*MPlayerGhosts_65_get_mut()) = 0;
                        (*Special_36_get_mut())
                            .IsCaptureTheFlag = 1_u32;
                        (unsafe { ToggleClass::Turn_On((&raw mut ghostsbtn as *mut ToggleClass)) });
                        (unsafe { TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 644, false) });
                    } else {
                        if ((*Special_36_get_mut())
                            .IsCaptureTheFlag
                            != 0)
                        {
                            (*MPlayerGhosts_65_get_mut()) = 0;
                            (*Special_36_get_mut())
                                .IsCaptureTheFlag = 0_u32;
                            (unsafe { ToggleClass::Turn_Off((&raw mut ghostsbtn as *mut ToggleClass)) });
                            (unsafe {
                                TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 288, false)
                            });
                        }
                    }
                }
                (*MPlayerCredits_62_get_mut()) =
                    (unsafe { cnc_atoi((credbuf.as_mut_ptr()).cast_const()) });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_195_BUTTON_OK as i32) | (anon_3_KN_BUTTON as i32)) => {
                i = ((unsafe {
                    MAX_171(
                        (unsafe {
                            IPXManagerClass::Global_Response_Time(
                                &raw mut (*Ipx_29_get_mut()),
                            )
                        })
                        .wrapping_mul(2_u64),
                        60_u64,
                    )
                }) as i32);
                'loop__16: while (((unsafe {
                    TimerClass::Time(
                        &raw mut (*TickCount_17_get_mut()),
                    )
                }) - (ok_timer))
                    < (i as i64))
                {
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    });
                }
                if ((*MPlayerSolo_66_get_mut()) != 0)
                    || ((unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*Players_81_get_mut()),
                        )
                    }) > (0))
                {
                    rc = 1;
                    process = false;
                } else {
                    {
                        let mut __tmp_15: CCMessageBox = std::mem::zeroed();
                        (unsafe {
                            CCMessageBox::Process_4(
                                &mut (*{
                                    
                                    &mut __tmp_15
                                }),
                                291,
                                292,
                                std::ptr::null_mut(),
                            )
                        })
                    };
                    display = RedrawType_2_REDRAW_ALL;
                }
                break;
            }
            __v if __v == ((anon_3_KN_ESC) as i32) => {
                if !((unsafe {
                    MessageListClass::Get_Edit_Buf(
                        &raw mut (*Messages_35_get_mut()),
                    )
                })
                .is_null())
                {
                    (unsafe {
                        MessageListClass::Input(
                            &raw mut (*Messages_35_get_mut()),
                            &mut input,
                        )
                    });
                    if ((display as i32) < (RedrawType_2_REDRAW_MESSAGE as i32)) {
                        display = RedrawType_2_REDRAW_MESSAGE;
                    }
                    break;
                }
            }
            __v if __v == ((anon_195_BUTTON_CANCEL as i32) | (anon_3_KN_BUTTON as i32)) => {
                {
                    let mut byte_0 =
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void) as *mut u8;
                    for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void)
                };
                (*GPacket_47_get_mut()).Command =
                    NetCommandType_NET_SIGN_OFF;
                (unsafe {
                    cnc_strcpy(
                        (*GPacket_47_get_mut())
                            .Name
                            .as_mut_ptr(),
                        ((*MPlayerName_51_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        std::ptr::null_mut(),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        std::ptr::null_mut(),
                    )
                });
                'loop__17: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) > (0))
                    && ((unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    }) != (0))
                {}
                if ((*IsBridge_43_get_mut()) != 0) {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            (&raw mut (*BridgeNet_44_get_mut())
                                as *mut IPXAddressClass),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            (&raw mut (*BridgeNet_44_get_mut())
                                as *mut IPXAddressClass),
                        )
                    });
                }
                'loop__18: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) > (0))
                    && ((unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    }) != (0))
                {}
                i = 0;
                'loop__19: while ((i)
                    < (unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*Players_81_get_mut()),
                        )
                    }))
                {
                    'for_body: {
                        (unsafe {
                            IPXManagerClass::Send_Global_Message(
                                &raw mut (*Ipx_29_get_mut()),
                                ((&raw mut (*GPacket_47_get_mut()) as *mut GlobalPacketType)
                                    as *mut c_void),
                                (::std::mem::size_of::<GlobalPacketType>() as i32),
                                1,
                                (&mut ((*(*(unsafe {
                                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                        &raw mut (*Players_81_get_mut()),
                                        i,
                                    )
                                })))
                                .Address) as *mut IPXAddressClass),
                            )
                        });
                        (unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*Ipx_29_get_mut()),
                            )
                        });
                    }
                    i.postfix_inc();
                }
                'loop__20: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) > (0))
                    && ((unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    }) != (0))
                {}
                (*MPlayerGameName_52_get_mut())
                    [(0) as usize] = (0 as c_char);
                process = false;
                rc = (false as i32);
                break;
            }
            _ => {
                if (unsafe {
                    MessageListClass::Get_Edit_Buf(
                        &raw mut (*Messages_35_get_mut()),
                    )
                })
                .is_null()
                {
                    if (((input) == (anon_3_KN_M as i32))
                        || ((input) == ((anon_195_BUTTON_SEND as i32) | (anon_3_KN_BUTTON as i32))))
                        || ((input) == (anon_3_KN_F4 as i32))
                    {
                        {
                            let mut __tmp_16 = { (txt.as_mut_ptr() as *mut c_void) };
                            let mut byte_0 = __tmp_16 as *mut u8;
                            for offset in 0..80_usize {
                                *byte_0.offset(offset as isize) = 0 as u8;
                            }
                            __tmp_16
                        };
                        (unsafe { cnc_strcpy(txt.as_mut_ptr(), (unsafe { Text_String_16(294) })) });
                        (unsafe {
                            MessageListClass::Add_Edit(
                                &raw mut (*Messages_35_get_mut()),
                                (*MPlayerTColors_71_get_mut())
                                    [(*MPlayerColorIdx_58_get_mut()) as usize],
                                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_FULLSHADOW as i32))
                                    as u16),
                                txt.as_mut_ptr(),
                                ((d_message_w) - ((70) * (factor))),
                            )
                        });
                        (unsafe { GadgetClass::Clear_Focus((&raw mut credit_edt as *mut GadgetClass)) });
                        (unsafe { GadgetClass::Flag_To_Redraw((&raw mut credit_edt as *mut GadgetClass)) });
                        if ((display as i32) < (RedrawType_2_REDRAW_MESSAGE as i32)) {
                            display = RedrawType_2_REDRAW_MESSAGE;
                        }
                        break;
                    }
                } else {
                    if ((input) == ((anon_195_BUTTON_SEND as i32) | (anon_3_KN_BUTTON as i32))) {
                        input = (anon_3_KN_RETURN as i32);
                    }
                }
                if ((unsafe {
                    MessageListClass::Manage(
                        &raw mut (*Messages_35_get_mut()),
                    )
                }) != 0)
                {
                    if ((display as i32) < (RedrawType_2_REDRAW_MESSAGE as i32)) {
                        display = RedrawType_2_REDRAW_MESSAGE;
                    }
                }
                i = (unsafe {
                    MessageListClass::Input(
                        &raw mut (*Messages_35_get_mut()),
                        &mut input,
                    )
                });
                if ((i) == (1)) {
                    (unsafe {
                        MessageListClass::Draw(
                            &raw mut (*Messages_35_get_mut()),
                        )
                    });
                } else if ((i) == (2)) {
                    if ((display as i32) < (RedrawType_2_REDRAW_MESSAGE as i32)) {
                        display = RedrawType_2_REDRAW_MESSAGE;
                    }
                } else if ((i) == (3)) {
                    let mut actual_message_size: i64 = 0_i64;
                    let mut the_string: *mut c_char = std::ptr::null_mut();
                    sent_so_far = 0;
                    magic_number = 64206_u16;
                    message_length = ((cnc_strlen(
                        (unsafe {
                            MessageListClass::Get_Edit_Buf(
                                &raw mut (*Messages_35_get_mut()),
                            )
                        })
                        .cast_const(),
                    )) as i32);
                    crc = (((unsafe {
                        Calculate_CRC_159(
                            ((unsafe {
                                MessageListClass::Get_Edit_Buf(
                                    &raw mut (*Messages_35_get_mut()),
                                )
                            }) as *mut c_void),
                            (message_length as i64),
                        )
                    }) & (65535_i64)) as u16);
                    'loop__21: while ((sent_so_far) < (message_length)) {
                        {
                            let mut byte_0 = ((&raw mut (*GPacket_47_get_mut()) as *mut GlobalPacketType)
                                as *mut c_void)
                                as *mut u8;
                            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                                *byte_0.offset(offset as isize) = 0 as u8;
                            }
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void)
                        };
                        (*GPacket_47_get_mut()).Command =
                            NetCommandType_NET_MESSAGE;
                        (unsafe {
                            cnc_strcpy(
                                (*GPacket_47_get_mut())
                                    .Name
                                    .as_mut_ptr(),
                                ((*MPlayerName_51_get_mut())
                                    .as_mut_ptr())
                                .cast_const(),
                            )
                        });
                        {
                            let mut __tmp_17 = {
                                ((unsafe {
                                    MessageListClass::Get_Edit_Buf(
                                        &raw mut (*Messages_35_get_mut()),
                                    )
                                })
                                .offset((sent_so_far) as isize)
                                    as *const c_void)
                            };
                            if (((28) - (5)) as usize) != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_17,
                                    ((*GPacket_47_get_mut())
                                        .U
                                        .Message
                                        .Buf
                                        .as_mut_ptr()
                                        as *mut c_void),
                                    (((28) - (5)) as usize),
                                )
                            }
                            ((*GPacket_47_get_mut())
                                .U
                                .Message
                                .Buf
                                .as_mut_ptr() as *mut c_void)
                        };
                        actual_message_size = (((28) - (5)) as i64);
                        the_string = (*GPacket_47_get_mut())
                            .U
                            .Message
                            .Buf
                            .as_mut_ptr();
                        'loop__22: while (((((28) - (5)) as i64) - (actual_message_size)) < (10_i64))
                            && (((*the_string.offset((actual_message_size) as isize)) as i32)
                                != ((' ' as c_char) as i32))
                        {
                            actual_message_size.prefix_dec();
                        }
                        if (((*the_string.offset((actual_message_size) as isize)) as i32)
                            == ((' ' as c_char) as i32))
                        {
                            {
                                let mut i: i32 = 0;
                                'loop__23: while ((i as i64)
                                    < ((((28) - (5)) as i64) - (actual_message_size)))
                                {
                                    'for_body: {
                                        (*the_string.offset(
                                            ((i as i64) + (actual_message_size)) as isize,
                                        )) = (0 as c_char);
                                    }
                                    i.postfix_inc();
                                }
                            }
                        } else {
                            actual_message_size = (((28) - (5)) as i64);
                        }
                        (*((*GPacket_47_get_mut())
                            .U
                            .Message
                            .Buf
                            .as_mut_ptr()
                            .offset((28) as isize)
                            .offset(-((5) as isize)))) = (0 as c_char);
                        (*(((*GPacket_47_get_mut())
                            .U
                            .Message
                            .Buf
                            .as_mut_ptr()
                            .offset((28) as isize)
                            .offset(-((4) as isize))) as *mut u16)) = magic_number;
                        (*(((*GPacket_47_get_mut())
                            .U
                            .Message
                            .Buf
                            .as_mut_ptr()
                            .offset((28) as isize)
                            .offset(-((2) as isize))) as *mut u16)) = crc;
                        (*GPacket_47_get_mut())
                            .U
                            .Message
                            .ID = ((unsafe {
                            Build_MPlayerID_24(
                                (*MPlayerColorIdx_58_get_mut()),
                                (*MPlayerHouse_60_get_mut()),
                            )
                        }) as u64);
                        (*GPacket_47_get_mut())
                            .U
                            .Message
                            .NameCRC = ((unsafe {
                            Compute_Name_CRC_177(
                                (*MPlayerGameName_52_get_mut())
                                .as_mut_ptr(),
                            )
                        }) as u32);
                        i = 0;
                        'loop__24: while ((i)
                            < (unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Count(
                                    &raw const (*Players_81_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                (unsafe {
                                    IPXManagerClass::Send_Global_Message(
                                        &raw mut (*Ipx_29_get_mut()),
                                        ((&raw mut (*GPacket_47_get_mut())
                                            as *mut GlobalPacketType)
                                            as *mut c_void),
                                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                                        1,
                                        (&mut ((*(*(unsafe {
                                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                                &raw mut (*Players_81_get_mut()),
                                                i,
                                            )
                                        })))
                                        .Address)
                                            as *mut IPXAddressClass),
                                    )
                                });
                                (unsafe {
                                    IPXManagerClass::Service(
                                        &raw mut (*Ipx_29_get_mut()),
                                    )
                                });
                            }
                            i.postfix_inc();
                        }
                        (unsafe {
                            cnc_sprintf(
                                txt.as_mut_ptr(),
                                (unsafe { Text_String_16(337) }),
                                Box::new([
                                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                                    CrtArg::Str(((*GPacket_47_get_mut()).U.Message.Buf.as_mut_ptr())),
                                ]),
                            )
                        });
                        (unsafe {
                            MessageListClass::Add_Message(
                                &raw mut (*Messages_35_get_mut()),
                                txt.as_mut_ptr(),
                                (*MPlayerTColors_71_get_mut())
                                    [(*MPlayerColorIdx_58_get_mut()) as usize],
                                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_FULLSHADOW as i32))
                                    as u16),
                                1200,
                                magic_number,
                                crc,
                            )
                        });
                        magic_number.postfix_inc();
                        sent_so_far = ((sent_so_far as i64) + actual_message_size) as i32;
                    }
                    if ((display as i32) < (RedrawType_2_REDRAW_MESSAGE as i32)) {
                        display = RedrawType_2_REDRAW_MESSAGE;
                    }
                }
            }
        });
        if ((unsafe { cnc_atoi((credbuf.as_mut_ptr()).cast_const()) }) != (old_cred)) {
            old_cred = (unsafe {
                Bound_136(
                    (unsafe { cnc_atoi((credbuf.as_mut_ptr()).cast_const()) }),
                    0,
                    9999,
                )
            });
            (*MPlayerCredits_62_get_mut()) = old_cred;
            transmit = 1;
            (unsafe {
                cnc_sprintf(
                    credbuf.as_mut_ptr(),
                    c"%d".as_ptr(),
                    Box::new([
                        (*MPlayerCredits_62_get_mut()).into(),
                    ]),
                )
            });
            (unsafe { EditClass::Set_Text(&raw mut credit_edt, credbuf.as_mut_ptr(), 5) });
        }
        whahoppa = (unsafe { Get_NewGame_Responses_198((&mut playerlist as *mut ColorListClass)) });
        if ((whahoppa as i32) == (JoinEventType_EV_NEW_PLAYER as i32)) {
            ok_timer = (unsafe {
                TimerClass::Time(
                    &raw mut (*TickCount_17_get_mut()),
                )
            });
            transmit = 1;
        } else {
            if ((whahoppa as i32) == (JoinEventType_EV_MESSAGE as i32)) {
                if ((display as i32) < (RedrawType_2_REDRAW_MESSAGE as i32)) {
                    display = RedrawType_2_REDRAW_MESSAGE;
                }
            }
        }
        if (transmit != 0) {
            i = 0;
            'loop__25: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*Players_81_get_mut()),
                    )
                }))
            {
                'for_body: {
                    {
                        let mut byte_0 =
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void) as *mut u8;
                        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void)
                    };
                    (*GPacket_47_get_mut()).Command =
                        NetCommandType_NET_GAME_OPTIONS;
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Scenario = ((*(unsafe {
                        DynamicVectorClass_int_::operator_index_3(
                            &raw mut (*MPlayerFilenum_83_get_mut()),
                            (*ScenarioIdx_39_get_mut()),
                        )
                    })) as u8);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Credits =
                        ((*MPlayerCredits_62_get_mut())
                            as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .IsBases =
                        ((*MPlayerBases_61_get_mut()) as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .IsTiberium =
                        ((*MPlayerTiberium_63_get_mut())
                            as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .IsGoodies =
                        ((*MPlayerGoodies_64_get_mut())
                            as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .IsGhosties =
                        ((*MPlayerGhosts_65_get_mut()) as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .BuildLevel =
                        ((*BuildLevel_75_get_mut()) as u8);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .UnitCount =
                        ((*MPlayerUnitCount_67_get_mut())
                            as u8);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Seed = (*Seed_76_get_mut());
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Special = (*Special_36_get_mut());
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .GameSpeed =
                        (*Options_33_get_mut()).GameSpeed;
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address) as *mut IPXAddressClass),
                        )
                    });
                }
                i.postfix_inc();
            }
            transmit = 0;
        }
        if (((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) - (ping_timer))
            > (15_i64))
        {
            {
                let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
            };
            (*GPacket_47_get_mut()).Command =
                NetCommandType_NET_PING;
            i = 0;
            'loop__26: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*Players_81_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address) as *mut IPXAddressClass),
                        )
                    });
                }
                i.postfix_inc();
            }
            ping_timer = (unsafe {
                TimerClass::Time(
                    &raw mut (*TickCount_17_get_mut()),
                )
            });
        }
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*Ipx_29_get_mut()),
            )
        });
        (unsafe { Call_Back_116() });
    }
    if (rc != 0) {
        (*MPlayerCount_56_get_mut()) = ((unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*Players_81_get_mut()),
            )
        }) + (1));
        (*MPlayerLocalID_57_get_mut()) = ((unsafe {
            Build_MPlayerID_24(
                (*MPlayerColorIdx_58_get_mut()),
                (*MPlayerHouse_60_get_mut()),
            )
        }) as u8);
        (*Scenario_38_get_mut()) = ((*(unsafe {
            DynamicVectorClass_int_::operator_index_3(
                &raw mut (*MPlayerFilenum_83_get_mut()),
                (*ScenarioIdx_39_get_mut()),
            )
        })) as u32);
        (*MPlayerMaxAhead_68_get_mut()) = (unsafe {
            MAX_171(
                ((unsafe {
                    IPXManagerClass::Global_Response_Time(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                })
                .wrapping_div(8_u64)),
                2_u64,
            )
        });
        {
            let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void)
                as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void)
        };
        (*GPacket_47_get_mut()).Command =
            NetCommandType_NET_GO;
        (*GPacket_47_get_mut())
            .U
            .ResponseTime
            .OneWay = ((*MPlayerMaxAhead_68_get_mut()) as i32);
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        1,
                        (&mut ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        })))
                        .Address) as *mut IPXAddressClass),
                    )
                });
                'loop__27: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) > (0))
                {
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    });
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }))
        {
            'for_body: {
                id = ((unsafe {
                    let _c_idx: i32 = ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .U.Player
                    .Color as i32);
                    let _htype: HousesType = (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .U.Player
                    .House;
                    Build_MPlayerID_24(_c_idx, _htype)
                }) as u8);
                tmp_id[(i) as usize] = id;
                (unsafe {
                    let _name: *mut c_char = (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr();
                    let _address: *mut IPXAddressClass = (&mut ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .Address)
                        as *mut IPXAddressClass);
                    IPXManagerClass::Create_Connection(
                        &raw mut (*Ipx_29_get_mut()),
                        (id as i32),
                        _name,
                        _address,
                    )
                });
            }
            i.postfix_inc();
        }
        tmp_id[(i) as usize] = (*MPlayerLocalID_57_get_mut());
        i = 0;
        'loop_: while ((i) < (*MPlayerCount_56_get_mut())) {
            'for_body: {
                min_index = 0;
                min_id = 255_u8;
                j = 0;
                'loop__28: while ((j)
                    < (*MPlayerCount_56_get_mut()))
                {
                    'for_body_5: {
                        if ((tmp_id[(j) as usize] as i32) < (min_id as i32)) {
                            min_id = tmp_id[(j) as usize];
                            min_index = j;
                        }
                    }
                    j.postfix_inc();
                }
                (*MPlayerID_54_get_mut())[(i) as usize] =
                    tmp_id[(min_index) as usize];
                tmp_id[(min_index) as usize] = 255_u8;
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < (*MPlayerCount_56_get_mut())) {
            'for_body: {
                if (((*MPlayerID_54_get_mut())[(i) as usize]
                    as i32)
                    == ((*MPlayerLocalID_57_get_mut()) as i32))
                {
                    (unsafe {
                        cnc_strcpy(
                            (*MPlayerNames_53_get_mut())
                                [(i) as usize]
                                .as_mut_ptr(),
                            ((*MPlayerName_51_get_mut())
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                } else {
                    (unsafe {
                        let ___dest: *mut c_char =
                            (*MPlayerNames_53_get_mut())
                                [(i) as usize]
                                .as_mut_ptr();
                        let ___src: *const c_char = (unsafe {
                            IPXManagerClass::Connection_Name(
                                &raw mut (*Ipx_29_get_mut()),
                                ((*MPlayerID_54_get_mut())
                                    [(i) as usize] as i32),
                            )
                        })
                        .cast_const();
                        cnc_strcpy(___dest, ___src)
                    });
                }
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        let _retrydelta: u64 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*Ipx_29_get_mut()),
            )
        })
        .wrapping_add(2_u64);
        let _timeout: u64 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*Ipx_29_get_mut()),
            )
        })
        .wrapping_mul(4_u64);
        IPXManagerClass::Set_Timing(
            &raw mut (*Ipx_29_get_mut()),
            _retrydelta,
            (-1_i32 as u64),
            _timeout,
        )
    });
    'loop_: while ((unsafe { ListClass::Count((&raw const scenariolist as *const ListClass)) }) != 0) {
        (unsafe {
            let _text: *const c_char =
                (unsafe { ListClass::Get_Item((&raw const scenariolist as *const ListClass), 0) });
            ListClass::Remove_Item(&raw mut scenariolist, _text)
        });
    }
    (unsafe { Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass)) });
    (unsafe { Hide_Mouse_155() });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass),
            (*Palette_22_get_mut()),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Show_Mouse_154() });
    return (rc);
}
pub type anon_195 = u32;
pub const anon_195_BUTTON_PLAYERLIST: anon_195 = 100;
pub const anon_195_BUTTON_SCENARIOLIST: anon_195 = 101;
pub const anon_195_BUTTON_REJECT: anon_195 = 102;
pub const anon_195_BUTTON_COUNT: anon_195 = 103;
pub const anon_195_BUTTON_LEVEL: anon_195 = 104;
pub const anon_195_BUTTON_CREDITS: anon_195 = 105;
pub const anon_195_BUTTON_BASES: anon_195 = 106;
pub const anon_195_BUTTON_TIBERIUM: anon_195 = 107;
pub const anon_195_BUTTON_GOODIES: anon_195 = 108;
pub const anon_195_BUTTON_GHOSTS: anon_195 = 109;
pub const anon_195_BUTTON_OK: anon_195 = 110;
pub const anon_195_BUTTON_CANCEL: anon_195 = 111;
pub const anon_195_BUTTON_SEND: anon_195 = 112;
pub type RedrawType_2 = u32;
pub const RedrawType_2_REDRAW_NONE: RedrawType_2 = 0;
pub const RedrawType_2_REDRAW_UNIT_COUNT: RedrawType_2 = 1;
pub const RedrawType_2_REDRAW_MESSAGE: RedrawType_2 = 2;
pub const RedrawType_2_REDRAW_BUTTONS: RedrawType_2 = 3;
pub const RedrawType_2_REDRAW_BACKGROUND: RedrawType_2 = 4;
pub const RedrawType_2_REDRAW_ALL: RedrawType_2 = 4;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct first_time_196_SyncCell<T>(T);
impl<T> std::ops::Deref for first_time_196_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for first_time_196_SyncCell<T> {}
unsafe impl<T> Send for first_time_196_SyncCell<T> {}

unsafe fn __static_init_first_time_196() -> first_time_196_SyncCell<i32> {
    first_time_196_SyncCell(unsafe {  1 
    })
}

/// The static, initialised exactly once.
pub static first_time_196: std::sync::OnceLock<first_time_196_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn first_time_196_get() -> &'static i32 {
    &first_time_196.get_or_init(|| unsafe { __static_init_first_time_196() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn first_time_196_get_mut() -> &'static mut i32 {
    let cell = first_time_196.get_or_init(|| unsafe { __static_init_first_time_196() });
    &mut (*(cell as *const first_time_196_SyncCell<i32> as *mut first_time_196_SyncCell<i32>)).0
}
pub unsafe fn Get_NewGame_Responses_198(mut playerlist: *mut ColorListClass) -> JoinEventType {
    let mut rc: i32 = 0_i32;
    let mut item: *mut c_char = std::ptr::null_mut();
    let mut who: *mut NodeNameType = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    let mut found: i32 = 0_i32;
    let mut retval: JoinEventType = JoinEventType_EV_NONE;
    let mut resend: i32 = 0_i32;
    let mut txt: [c_char; 80] = [(0 as c_char); 80];
    let mut color: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    rc = (unsafe {
        IPXManagerClass::Get_Global_Message(
            &raw mut (*Ipx_29_get_mut()),
            ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void),
            (&raw mut (*GPacketlen_48_get_mut()) as *mut i32),
            (&raw mut (*GAddress_49_get_mut())
                as *mut IPXAddressClass),
            (&raw mut (*GProductID_50_get_mut()) as *mut u16),
        )
    });
    if (!(rc != 0))
        || (((*GProductID_50_get_mut()) as i32)
            != (anon_84_COMMAND_AND_CONQUER as i32))
    {
        return (JoinEventType_EV_NONE);
    }
    if (((unsafe {
        Process_Global_Packet_175(
            (&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType),
            (&raw mut (*GAddress_49_get_mut())
                as *mut IPXAddressClass),
        )
    }) as i32)
        != (0))
    {
        return (JoinEventType_EV_NONE);
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_QUERY_JOIN as i32))
    {
        found = 0;
        resend = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }))
        {
            'for_body: {
                if !(cnc_strcmp(
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    ((*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0)
                {
                    if ((unsafe {
                        IPXAddressClass::operator_ne(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address,
                            &(*GAddress_49_get_mut()),
                        )
                    }) != 0)
                    {
                        found = 1;
                    } else {
                        resend = 1;
                    }
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if !(cnc_strcmp(
            ((*MPlayerName_51_get_mut()).as_mut_ptr())
                .cast_const(),
            ((*GPacket_47_get_mut())
                .Name
                .as_mut_ptr())
            .cast_const(),
        ) != 0)
        {
            found = 1;
        }
        if (found != 0)
            || (((unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }) >= ((*MPlayerMax_78_get_mut()) - (1)))
                && (!(resend != 0)))
        {
            {
                let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
            };
            (*GPacket_47_get_mut()).Command =
                NetCommandType_NET_REJECT_JOIN;
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    1,
                    (&raw mut (*GAddress_49_get_mut())
                        as *mut IPXAddressClass),
                )
            });
        } else if !(resend != 0) {
            who = {
                let mut __p: *mut NodeNameType = Box::leak(Box::new(std::mem::zeroed()));
                
                __p
            };
            (unsafe {
                cnc_strcpy(
                    (*who).Name.as_mut_ptr(),
                    ((*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*who).Address = (*GAddress_49_get_mut());
            (*who).U.Player.House =
                (*GPacket_47_get_mut())
                    .U
                    .PlayerInfo
                    .House;
            (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Add(
                    &raw mut (*Players_81_get_mut()),
                    who,
                )
            });
            if (((*ColorUsed_73_get_mut())
                [((*GPacket_47_get_mut())
                    .U
                    .PlayerInfo
                    .Color) as usize])
                == (0))
            {
                (*who).U.Player.Color =
                    ((*GPacket_47_get_mut())
                        .U
                        .PlayerInfo
                        .Color as u8);
            } else {
                i = 0;
                'loop_: while ((i) < (6)) {
                    'for_body: {
                        if (((*ColorUsed_73_get_mut())
                            [(i) as usize])
                            == (0))
                        {
                            (*who).U.Player.Color = (i as u8);
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            (*ColorUsed_73_get_mut())
                [((*who).U.Player.Color) as usize] = 1;
            item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((12) + (4)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
            if (((*GPacket_47_get_mut())
                .U
                .PlayerInfo
                .House as i32)
                == (HousesType_HOUSE_GOOD as i32))
            {
                (unsafe {
                    cnc_sprintf(
                        item,
                        c"%s\t%s".as_ptr(),
                        Box::new([
                            CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr())),
                            CrtArg::Str((unsafe { Text_String_16(241) })),
                        ]),
                    )
                });
            } else {
                (unsafe {
                    cnc_sprintf(
                        item,
                        c"%s\t%s".as_ptr(),
                        Box::new([
                            CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr())),
                            CrtArg::Str((unsafe { Text_String_16(242) })),
                        ]),
                    )
                });
            }
            (unsafe {
                ColorListClass::Add_Item_3(
                    &raw mut (*playerlist),
                    (item).cast_const(),
                    ((*MPlayerTColors_71_get_mut())
                        [((*who).U.Player.Color) as usize]
                        as c_char),
                )
            });
            {
                let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
            };
            (*GPacket_47_get_mut()).Command =
                NetCommandType_NET_CONFIRM_JOIN;
            (unsafe {
                cnc_strcpy(
                    (*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr(),
                    ((*MPlayerName_51_get_mut()).as_mut_ptr())
                        .cast_const(),
                )
            });
            (*GPacket_47_get_mut())
                .U
                .PlayerInfo
                .House = (*who).U.Player.House;
            (*GPacket_47_get_mut())
                .U
                .PlayerInfo
                .Color = ((*who).U.Player.Color as u32);
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    1,
                    (&raw mut (*GAddress_49_get_mut())
                        as *mut IPXAddressClass),
                )
            });
            retval = JoinEventType_EV_NEW_PLAYER;
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_SIGN_OFF as i32))
    {
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }))
        {
            'for_body: {
                if (!(cnc_strcmp(
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    ((*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0))
                    && ((unsafe {
                        IPXAddressClass::operator_eq(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address,
                            &(*GAddress_49_get_mut()),
                        )
                    }) != 0)
                {
                    item = ((unsafe { ListClass::Get_Item((&raw const (*playerlist) as *const ListClass), ((i) + (1))) })
                        as *mut c_char);
                    (unsafe {
                        ColorListClass::Remove_Item(&raw mut (*playerlist), (item).cast_const())
                    });
                    (unsafe { GadgetClass::Flag_To_Redraw((&raw mut (*playerlist) as *mut GadgetClass)) });
                    {
                        let mut __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<c_char>(),
                            )))
                        }
                    };
                    (*ColorUsed_73_get_mut())[((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .U.Player
                    .Color)
                        as usize] = 0;
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*Players_81_get_mut()),
                            _item,
                        )
                    });
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
    } else if (((*GPacket_47_get_mut()).Command as i32)
        == (NetCommandType_NET_MESSAGE as i32))
    {
        (unsafe {
            cnc_sprintf(
                txt.as_mut_ptr(),
                (unsafe { Text_String_16(337) }),
                Box::new([
                    CrtArg::Str(((*GPacket_47_get_mut()).Name.as_mut_ptr())),
                    CrtArg::Str(((*GPacket_47_get_mut()).U.Message.Buf.as_mut_ptr())),
                ]),
            )
        });
        magic_number = (*(((*GPacket_47_get_mut())
            .U
            .Message
            .Buf
            .as_mut_ptr()
            .offset((28) as isize)
            .offset(-((4) as isize))) as *mut u16));
        crc = (*(((*GPacket_47_get_mut())
            .U
            .Message
            .Buf
            .as_mut_ptr()
            .offset((28) as isize)
            .offset(-((2) as isize))) as *mut u16));
        color = ((unsafe {
            MPlayerID_To_ColorIndex_23(
                ((*GPacket_47_get_mut())
                    .U
                    .Message
                    .ID as u16),
            )
        }) as i32);
        (unsafe {
            MessageListClass::Add_Message(
                &raw mut (*Messages_35_get_mut()),
                txt.as_mut_ptr(),
                (*MPlayerTColors_71_get_mut())
                    [(color) as usize],
                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_FULLSHADOW as i32)) as u16),
                1200,
                magic_number,
                crc,
            )
        });
        retval = JoinEventType_EV_MESSAGE;
    }
    return (retval);
}
pub unsafe fn Compute_Name_CRC_177(mut name: *mut c_char) -> u32 {
    let mut buf: [c_char; 80] = [(0 as c_char); 80];
    let mut crc: u32 = 0_u32;
    let mut i: i32 = 0_i32;
    (unsafe { cnc_strcpy(buf.as_mut_ptr(), (name).cast_const()) });
    (unsafe { strupr_157(buf.as_mut_ptr()) });
    i = 0;
    'loop_: while ((i) < ((cnc_strlen((buf.as_mut_ptr()).cast_const())) as i32)) {
        'for_body: {
            (unsafe { Add_CRC_160((&mut crc as *mut u32), (buf[(i) as usize] as u32)) });
        }
        i.postfix_inc();
    }
    return (crc);
}
pub unsafe fn Net_Reconnect_Dialog_199(
    mut reconn: i32,
    mut fresh: i32,
    mut oldest_index: i32,
    mut timeval: u64,
) {
    let mut id: i32 = 0_i32;
    let mut buf1: [c_char; 40] = [(0 as c_char); 40];
    let mut buf2: [c_char; 40] = [(0 as c_char); 40];
    let mut buf3: *const c_char = c"".as_ptr();
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*SeenBuff_18_get_mut()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    let mut d_txt6_h: i32 = (((6) * (factor)) + (1));
    let mut d_margin: i32 = ((5) * (factor));
    if (fresh != 0) {
        (unsafe {
            Fancy_Text_Print_139(
                c"".as_ptr(),
                0_u32,
                0_u32,
                (anon_1_CC_GREEN as u32),
                (anon_0_TBLACK as u32),
                (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                    | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_NOSHADOW as i32)) as u16),
            )
        });
        if (reconn != 0) {
            id = (unsafe {
                IPXManagerClass::Connection_ID(
                    &raw mut (*Ipx_29_get_mut()),
                    oldest_index,
                )
            });
            (unsafe {
                cnc_sprintf(
                    buf1.as_mut_ptr(),
                    (unsafe { Text_String_16(666) }),
                    Box::new([CrtArg::Str(unsafe { IPXManagerClass::Connection_Name(
                            &raw mut (*Ipx_29_get_mut()),
                            id,
                        ) })]),
                )
            });
        } else {
            (unsafe {
                cnc_sprintf(
                    buf1.as_mut_ptr(),
                    (unsafe { Text_String_16(667) }),
                    Box::new([]),
                )
            });
        }
        (unsafe {
            cnc_sprintf(
                buf2.as_mut_ptr(),
                (unsafe { Text_String_16(668) }),
                Box::new([((timeval).wrapping_add(1_u64)).into()]),
            )
        });
        buf3 = (unsafe { Text_String_16(669) });
        (*w_202_get_mut()) = ((unsafe {
            let _a: u32 = (unsafe { String_Pixel_Width_145((buf1.as_mut_ptr()).cast_const()) });
            let _b: u32 = (unsafe { String_Pixel_Width_145((buf2.as_mut_ptr()).cast_const()) });
            MAX_172(_a, _b)
        }) as i32);
        (*w_202_get_mut()) = ((unsafe {
            MAX_172(
                (unsafe { String_Pixel_Width_145(buf3) }),
                ((*w_202_get_mut()) as u32),
            )
        }) as i32);
        (*w_202_get_mut()) += ((d_margin) * (4));
        (*h_203_get_mut()) =
            (((d_txt6_h) * (3)) + ((d_margin) * (6)));
        (*x_200_get_mut()) =
            (((160) * (factor)) - ((*w_202_get_mut()) / (2)));
        (*y_201_get_mut()) =
            (((100) * (factor)) - ((*h_203_get_mut()) / (2)));
        (unsafe { Hide_Mouse_155() });
        (unsafe {
            Set_Logic_Page_149(&mut (*SeenBuff_18_get_mut()))
        });
        (unsafe {
            Dialog_Box_141(
                (*x_200_get_mut()),
                (*y_201_get_mut()),
                (*w_202_get_mut()),
                (*h_203_get_mut()),
            )
        });
        (unsafe {
            Fancy_Text_Print_139(
                (buf1.as_mut_ptr()).cast_const(),
                (((160) * (factor)) as u32),
                (((*y_201_get_mut()) + ((d_margin) * (2)))
                    as u32),
                (anon_1_CC_GREEN as u32),
                (anon_0_BLACK as u32),
                (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                    | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_NOSHADOW as i32)) as u16),
            )
        });
        (unsafe {
            Fancy_Text_Print_139(
                (buf2.as_mut_ptr()).cast_const(),
                (((160) * (factor)) as u32),
                (((((*y_201_get_mut()) + ((d_margin) * (2)))
                    + (d_txt6_h))
                    + (d_margin)) as u32),
                (anon_1_CC_GREEN as u32),
                (anon_0_BLACK as u32),
                (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                    | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_NOSHADOW as i32)) as u16),
            )
        });
        (unsafe {
            Fancy_Text_Print_139(
                buf3,
                (((160) * (factor)) as u32),
                ((((*y_201_get_mut()) + ((d_margin) * (2)))
                    + (((d_txt6_h) + (d_margin)) * (2))) as u32),
                (anon_1_CC_GREEN as u32),
                (anon_0_BLACK as u32),
                (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                    | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_NOSHADOW as i32)) as u16),
            )
        });
        (unsafe { Show_Mouse_154() });
    } else {
        (unsafe { Hide_Mouse_155() });
        (unsafe {
            Set_Logic_Page_149(&mut (*SeenBuff_18_get_mut()))
        });
        (unsafe {
            cnc_sprintf(
                buf2.as_mut_ptr(),
                (unsafe { Text_String_16(668) }),
                Box::new([((timeval).wrapping_add(1_u64)).into()]),
            )
        });
        let mut pixwidth: i32 =
            ((unsafe { String_Pixel_Width_145((buf2.as_mut_ptr()).cast_const()) }) as i32);
        (unsafe {
            let _sx: i32 = ((((160) * (factor)) - ((pixwidth) / (2))) - (12));
            let _sy: i32 = ((((*y_201_get_mut())
                + ((d_margin) * (2)))
                + (d_txt6_h))
                + (d_margin));
            let _dx: i32 = ((((160) * (factor)) + ((pixwidth) / (2))) + (12));
            let _dy: i32 = ((((*y_201_get_mut())
                + ((d_margin) * (2)))
                + ((d_txt6_h) * (2)))
                + (d_margin));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*LogicPage_20_get_mut())),
                _sx,
                _sy,
                _dx,
                _dy,
                (anon_0_TBLACK as u8),
            )
        });
        (unsafe {
            Fancy_Text_Print_139(
                (buf2.as_mut_ptr()).cast_const(),
                (((160) * (factor)) as u32),
                (((((*y_201_get_mut()) + ((d_margin) * (2)))
                    + (d_txt6_h))
                    + (d_margin)) as u32),
                (anon_1_CC_GREEN as u32),
                (anon_0_BLACK as u32),
                (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                    | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_NOSHADOW as i32)) as u16),
            )
        });
        (unsafe { Show_Mouse_154() });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct x_200_SyncCell<T>(T);
impl<T> std::ops::Deref for x_200_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for x_200_SyncCell<T> {}
unsafe impl<T> Send for x_200_SyncCell<T> {}

unsafe fn __static_init_x_200() -> x_200_SyncCell<i32> {
    x_200_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static x_200: std::sync::OnceLock<x_200_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn x_200_get() -> &'static i32 {
    &x_200.get_or_init(|| unsafe { __static_init_x_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn x_200_get_mut() -> &'static mut i32 {
    let cell = x_200.get_or_init(|| unsafe { __static_init_x_200() });
    &mut (*(cell as *const x_200_SyncCell<i32> as *mut x_200_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct y_201_SyncCell<T>(T);
impl<T> std::ops::Deref for y_201_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for y_201_SyncCell<T> {}
unsafe impl<T> Send for y_201_SyncCell<T> {}

unsafe fn __static_init_y_201() -> y_201_SyncCell<i32> {
    y_201_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static y_201: std::sync::OnceLock<y_201_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn y_201_get() -> &'static i32 {
    &y_201.get_or_init(|| unsafe { __static_init_y_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn y_201_get_mut() -> &'static mut i32 {
    let cell = y_201.get_or_init(|| unsafe { __static_init_y_201() });
    &mut (*(cell as *const y_201_SyncCell<i32> as *mut y_201_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct w_202_SyncCell<T>(T);
impl<T> std::ops::Deref for w_202_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for w_202_SyncCell<T> {}
unsafe impl<T> Send for w_202_SyncCell<T> {}

unsafe fn __static_init_w_202() -> w_202_SyncCell<i32> {
    w_202_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static w_202: std::sync::OnceLock<w_202_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn w_202_get() -> &'static i32 {
    &w_202.get_or_init(|| unsafe { __static_init_w_202() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn w_202_get_mut() -> &'static mut i32 {
    let cell = w_202.get_or_init(|| unsafe { __static_init_w_202() });
    &mut (*(cell as *const w_202_SyncCell<i32> as *mut w_202_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct h_203_SyncCell<T>(T);
impl<T> std::ops::Deref for h_203_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for h_203_SyncCell<T> {}
unsafe impl<T> Send for h_203_SyncCell<T> {}

unsafe fn __static_init_h_203() -> h_203_SyncCell<i32> {
    h_203_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static h_203: std::sync::OnceLock<h_203_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn h_203_get() -> &'static i32 {
    &h_203.get_or_init(|| unsafe { __static_init_h_203() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn h_203_get_mut() -> &'static mut i32 {
    let cell = h_203.get_or_init(|| unsafe { __static_init_h_203() });
    &mut (*(cell as *const h_203_SyncCell<i32> as *mut h_203_SyncCell<i32>)).0
}
pub unsafe fn Wait_For_Focus_204() {
    let mut focus_timer: CountDownTimerClass = std::mem::zeroed();
    (unsafe {
        CountDownTimerClass::Set(&raw mut focus_timer, (((5) * (60)) as i64), (true as i32))
    });
    (unsafe {
        ShowWindow_168(
            (*MainWindow_28_get_mut()),
            3,
        )
    });
    if !(*GameInFocus_26_get_mut()) {
        (unsafe {
            CCDebugString_164((c"C&C95 - Waiting for game to come into focus.".as_ptr()).cast_mut())
        });
        let mut __do_while = true;
        'loop_: while __do_while
            || (!(*GameInFocus_26_get_mut()))
        {
            __do_while = false;
            (unsafe { CCDebugString_164((c".".as_ptr()).cast_mut()) });
            (unsafe { Keyboard::Check() });
            if !((unsafe { CountDownTimerClass::Time(&raw mut focus_timer) }) != 0) {
                (unsafe {
                    CCDebugString_164(
                        (c"C&C95 - Calling SetForgroundWindow.\n".as_ptr()).cast_mut(),
                    )
                });
                (unsafe {
                    SetForegroundWindow_169(
                        (*MainWindow_28_get_mut()),
                    )
                });
                (unsafe {
                    CCDebugString_164((c"C&C95 - Calling ShowWindow.\n".as_ptr()).cast_mut())
                });
                (unsafe {
                    ShowWindow_168(
                        (*MainWindow_28_get_mut()),
                        3,
                    )
                });
                (unsafe {
                    CountDownTimerClass::Set(
                        &raw mut focus_timer,
                        (((5) * (60)) as i64),
                        (true as i32),
                    )
                });
            }
        }
        (unsafe { CCDebugString_164((c"\n".as_ptr()).cast_mut()) });
        (*AllSurfaces_21_get_mut()).SurfacesRestored = 0;
    }
}
pub unsafe fn Net_Fake_New_Dialog_184() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*SeenBuff_18_get_mut()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    let mut d_dialog_w: i32 = ((120) * (factor));
    let mut d_dialog_h: i32 = ((80) * (factor));
    let mut d_dialog_x: i32 = ((((320) * (factor)) - (d_dialog_w)) / (2));
    let mut d_dialog_y: i32 = ((((200) * (factor)) - (d_dialog_h)) / (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_playerlist_w: i32 = ((106) * (factor));
    let mut d_playerlist_h: i32 = ((27) * (factor));
    let mut d_playerlist_x: i32 = ((500) * (factor));
    let mut d_playerlist_y: i32 = ((d_dialog_y) + (20));
    let mut d_cancel_w: i32 = ((45) * (factor));
    let mut d_cancel_h: i32 = ((9) * (factor));
    let mut d_cancel_x: i32 = ((d_dialog_cx) - ((d_cancel_w) / (2)));
    let mut d_cancel_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((20) * (factor)));
    let mut width: i32 = ((120) * (factor));
    let mut height: i32 = ((80) * (factor));
    let mut player_joined: bool = false;
    let mut join_timer: CountDownTimerClass = std::mem::zeroed();
    (unsafe {
        Fancy_Text_Print_140(
            0,
            0_u32,
            0_u32,
            (anon_0_TBLACK as u32),
            (anon_0_TBLACK as u32),
            (((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_NOSHADOW as i32)) as u16),
        )
    });
    (unsafe {
        Format_Window_String_144(
            ((unsafe { Text_String_16(728) }) as *mut c_char),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    &raw mut (*SeenBuff_18_get_mut()),
                )
            }),
            &mut width,
            &mut height,
        )
    });
    let mut display: RedrawType_3 = RedrawType_3_REDRAW_ALL;
    let mut process: bool = true;
    let mut input: i32 = 0_i32;
    let mut credbuf: [c_char; 5] = [(0 as c_char); 5];
    let mut old_cred: i32 = 0_i32;
    let mut transmit: i32 = 0_i32;
    let mut ok_timer: i64 = 0_i64;
    let mut rc: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut item: *mut c_char = std::ptr::null_mut();
    let mut tabs: [i32; 1] = [((77) * (factor))];
    let mut ping_timer: i64 = 0_i64;
    let mut tmp_id: [u8; 6] = [0_u8; 6];
    let mut min_index: i32 = 0_i32;
    let mut min_id: u8 = 0_u8;
    let mut id: u8 = 0_u8;
    let mut whahoppa: JoinEventType = 0_u32;
    let mut up_button: *const c_void = std::ptr::null();
    let mut down_button: *const c_void = std::ptr::null();
    if (*InMainLoop_27_get_mut()) {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN.SHP".as_ptr()).cast_mut()) });
    } else {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP2.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN2.SHP".as_ptr()).cast_mut()) });
    }
    let mut commands: *mut GadgetClass = std::ptr::null_mut();
    let mut playerlist: ColorListClass = std::mem::zeroed();
    ColorListClass::construct_1(&raw mut playerlist, 
            (anon_205_BUTTON_PLAYERLIST as i32),
            d_playerlist_x,
            d_playerlist_y,
            d_playerlist_w,
            d_playerlist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        );
    let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut cancelbtn, 
            (anon_205_BUTTON_CANCEL as u32),
            27,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h,
            (false as i32)
        );
    (unsafe {
        CCDebugString_164(
            (c"C&C95 - In new game dialog - initialising lists.\n".as_ptr()).cast_mut(),
        )
    });
    commands = (&mut playerlist as *mut ColorListClass as *mut GadgetClass);
    (unsafe { GadgetClass::Add_Tail((&raw mut cancelbtn as *mut GadgetClass), &mut (*commands)) });
    (unsafe { ListClass::Set_Tabs((&raw mut playerlist as *mut ListClass), (tabs.as_mut_ptr()).cast_const()) });
    (unsafe {
        cnc_sprintf(
            credbuf.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(*MPlayerCredits_62_get_mut()).into()]),
        )
    });
    old_cred = (*MPlayerCredits_62_get_mut());
    (*Special_36_get_mut()).IsTGrowth =
        ((*MPlayerTiberium_63_get_mut()) as u32);
    (*Special_36_get_mut()).IsTSpread =
        ((*MPlayerTiberium_63_get_mut()) as u32);
    transmit = 0;
    i = 0;
    'loop_: while ((i) < (6)) {
        'for_body: {
            (*ColorUsed_73_get_mut())[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    (*ColorUsed_73_get_mut())
        [(*MPlayerColorIdx_58_get_mut()) as usize] = 1;
    (unsafe {
        ColorListClass::Set_Selected_Style(
            &raw mut playerlist,
            ColorListClass_SelectEnum_SELECT_BAR,
            (anon_1_CC_GREEN_SHADOW as i32),
        )
    });
    item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((12) + (4)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
    if (((*MPlayerHouse_60_get_mut()) as i32)
        == (HousesType_HOUSE_GOOD as i32))
    {
        (unsafe {
            cnc_sprintf(
                item,
                c"%s\t%s".as_ptr(),
                Box::new([
                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                    CrtArg::Str((unsafe { Text_String_16(241) })),
                ]),
            )
        });
    } else {
        (unsafe {
            cnc_sprintf(
                item,
                c"%s\t%s".as_ptr(),
                Box::new([
                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                    CrtArg::Str((unsafe { Text_String_16(242) })),
                ]),
            )
        });
    }
    (unsafe {
        ColorListClass::Add_Item_3(
            &raw mut playerlist,
            (item).cast_const(),
            ((*MPlayerTColors_71_get_mut())
                [(*MPlayerColorIdx_58_get_mut()) as usize]
                as c_char),
        )
    });
    (unsafe { Wait_For_Focus_204() });
    (unsafe {
        CCDebugString_164((c"C&C95 - About to uncompress title page.\n".as_ptr()).cast_mut())
    });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass),
            (*Palette_22_get_mut()),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { CCDebugString_164((c"C&C95 - About to set the palette.\n".as_ptr()).cast_mut()) });
    (unsafe { Set_Palette_148((*Palette_22_get_mut())) });
    (unsafe { CCDebugString_164((c"C&C95 - Palette was set OK.\n".as_ptr()).cast_mut()) });
    if ((*LogicPage_20_get_mut())
        != (&raw mut (*SeenBuff_18_get_mut())
            as *mut GraphicViewPortClass))
        && ((*LogicPage_20_get_mut())
            != (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass))
    {
        (unsafe { CCDebugString_164((c"C&C95 - Logic page invalid".as_ptr()).cast_mut()) });
        (unsafe {
            Set_Logic_Page_149(&mut (*SeenBuff_18_get_mut()))
        });
    }
    let mut a_buffer: [c_char; 128] = [(0 as c_char); 128];
    (unsafe {
        cnc_sprintf(
            a_buffer.as_mut_ptr(),
            c"Number of players:%d".as_ptr(),
            Box::new([(unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            })
            .into()]),
        )
    });
    (unsafe { CCDebugString_164(a_buffer.as_mut_ptr()) });
    (unsafe { CCDebugString_164((c"C&C95 - About to reveal mouse\n".as_ptr()).cast_mut()) });
    'loop_: while ((unsafe { Get_Mouse_State_156() }) > (0)) {
        (unsafe { Show_Mouse_154() });
    }
    (unsafe { CCDebugString_164((c"C&C95 - Entering join dialogue loop\n".as_ptr()).cast_mut()) });
    'loop_: while process {
        if ((*AllSurfaces_21_get_mut()).SurfacesRestored != 0)
        {
            (*AllSurfaces_21_get_mut()).SurfacesRestored = 0;
            display = RedrawType_3_REDRAW_ALL;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_155() });
            if ((display as i32) >= (RedrawType_3_REDRAW_BACKGROUND as i32)) {
                (unsafe {
                    Load_Title_Screen_146(
                        (c"HTITLE.PCX".as_ptr()).cast_mut(),
                        (&raw mut (*HidPage_19_get_mut())
                            as *mut GraphicViewPortClass),
                        (*Palette_22_get_mut()),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
                (unsafe {
                    Set_Palette_148((*Palette_22_get_mut()))
                });
                (unsafe { Dialog_Box_141(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                (unsafe { Draw_Caption_142(0, d_dialog_x, d_dialog_y, d_dialog_w) });
                (unsafe {
                    Fancy_Text_Print_140(
                        728,
                        (((d_dialog_cx) - ((width) / (2))) as u32),
                        (((d_dialog_y) + ((25) * (factor))) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_NOSHADOW as i32)) as u16),
                    )
                });
            }
            if ((display as i32) >= (RedrawType_3_REDRAW_BUTTONS as i32)) {
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
            }
            (unsafe { Show_Mouse_154() });
            display = RedrawType_3_REDRAW_NONE;
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == ((anon_3_KN_ESC) as i32)
                    || __v == ((anon_205_BUTTON_CANCEL as i32) | (anon_3_KN_BUTTON as i32)) =>
                {
                    {
                        let mut byte_0 =
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void) as *mut u8;
                        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void)
                    };
                    (*GPacket_47_get_mut()).Command =
                        NetCommandType_NET_SIGN_OFF;
                    (unsafe {
                        cnc_strcpy(
                            (*GPacket_47_get_mut())
                                .Name
                                .as_mut_ptr(),
                            ((*MPlayerName_51_get_mut())
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            std::ptr::null_mut(),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            std::ptr::null_mut(),
                        )
                    });
                    'loop__29: while ((unsafe {
                        IPXManagerClass::Global_Num_Send(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    }) > (0))
                        && ((unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*Ipx_29_get_mut()),
                            )
                        }) != (0))
                    {}
                    'loop__30: while ((unsafe {
                        IPXManagerClass::Global_Num_Send(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    }) > (0))
                        && ((unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*Ipx_29_get_mut()),
                            )
                        }) != (0))
                    {}
                    i = 0;
                    'loop__31: while ((i)
                        < (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*Players_81_get_mut()),
                            )
                        }))
                    {
                        'for_body: {
                            (unsafe {
                                IPXManagerClass::Send_Global_Message(
                                    &raw mut (*Ipx_29_get_mut()),
                                    ((&raw mut (*GPacket_47_get_mut())
                                        as *mut GlobalPacketType)
                                        as *mut c_void),
                                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                                    1,
                                    (&mut ((*(*(unsafe {
                                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                            &raw mut (*Players_81_get_mut()),
                                            i,
                                        )
                                    })))
                                    .Address)
                                        as *mut IPXAddressClass),
                                )
                            });
                            (unsafe {
                                IPXManagerClass::Service(
                                    &raw mut (*Ipx_29_get_mut()),
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                    'loop__32: while ((unsafe {
                        IPXManagerClass::Global_Num_Send(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    }) > (0))
                        && ((unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*Ipx_29_get_mut()),
                            )
                        }) != (0))
                    {}
                    (*MPlayerGameName_52_get_mut())
                        [(0) as usize] = (0 as c_char);
                    process = false;
                    rc = (false as i32);
                    (unsafe {
                        Send_Data_To_DDE_Server_170(
                            (c"Hello".as_ptr()).cast_mut(),
                            ((cnc_strlen(c"Hello".as_ptr())) as i32),
                            (anon_31_DDE_CONNECTION_FAILED as i32),
                        )
                    });
                    (*GameStatisticsPacketSent_79_get_mut()) =
                        false;
                    (unsafe { Spawn_WChat_167(false) });
                    break 'switch;
                }
                _ => {
                    if ((unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*Players_81_get_mut()),
                        )
                    }) > (0))
                    {
                        if !(player_joined) {
                            player_joined = true;
                            (unsafe {
                                CountDownTimerClass::Set(
                                    &raw mut join_timer,
                                    (((3) * (60)) as i64),
                                    (true as i32),
                                )
                            });
                            break 'switch;
                        } else {
                            if ((unsafe { CountDownTimerClass::Time(&raw mut join_timer) }) != 0) {
                                break 'switch;
                            }
                        }
                        (unsafe {
                            CCDebugString_164((c"C&C95 - Join timer expired\n".as_ptr()).cast_mut())
                        });
                        i = ((unsafe {
                            MAX_171(
                                (unsafe {
                                    IPXManagerClass::Global_Response_Time(
                                        &raw mut (*Ipx_29_get_mut()),
                                    )
                                })
                                .wrapping_mul(2_u64),
                                120_u64,
                            )
                        }) as i32);
                        'loop__33: while (((unsafe {
                            TimerClass::Time(
                                &raw mut (*TickCount_17_get_mut()),
                            )
                        }) - (ok_timer))
                            < (i as i64))
                        {
                            (unsafe {
                                IPXManagerClass::Service(
                                    &raw mut (*Ipx_29_get_mut()),
                                )
                            });
                        }
                        if ((*MPlayerSolo_66_get_mut()) != 0)
                            || ((unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Count(
                                    &raw const (*Players_81_get_mut()),
                                )
                            }) > (0))
                        {
                            rc = 1;
                            process = false;
                        } else {
                            {
                                let mut __tmp_18: CCMessageBox = std::mem::zeroed();
                                (unsafe {
                                    CCMessageBox::Process_4(
                                        &mut (*{
                                            
                                            &mut __tmp_18
                                        }),
                                        291,
                                        292,
                                        std::ptr::null_mut(),
                                    )
                                })
                            };
                            display = RedrawType_3_REDRAW_ALL;
                        }
                    }
                    break 'switch;
                }
            }
        };
        whahoppa = (unsafe { Get_NewGame_Responses_198((&mut playerlist as *mut ColorListClass)) });
        if ((whahoppa as i32) == (JoinEventType_EV_NEW_PLAYER as i32)) {
            ok_timer = (unsafe {
                TimerClass::Time(
                    &raw mut (*TickCount_17_get_mut()),
                )
            });
            transmit = 1;
        } else {
            if ((whahoppa as i32) == (JoinEventType_EV_MESSAGE as i32)) {
                display = RedrawType_3_REDRAW_MESSAGE;
            }
        }
        if (transmit != 0) {
            i = 0;
            'loop__34: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*Players_81_get_mut()),
                    )
                }))
            {
                'for_body: {
                    {
                        let mut byte_0 =
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void) as *mut u8;
                        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void)
                    };
                    (*GPacket_47_get_mut()).Command =
                        NetCommandType_NET_GAME_OPTIONS;
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Scenario =
                        ((*ScenarioIdx_39_get_mut()) as u8);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Credits =
                        ((*MPlayerCredits_62_get_mut())
                            as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .IsBases =
                        ((*MPlayerBases_61_get_mut()) as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .IsTiberium =
                        ((*MPlayerTiberium_63_get_mut())
                            as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .IsGoodies =
                        ((*MPlayerGoodies_64_get_mut())
                            as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .IsGhosties =
                        ((*MPlayerGhosts_65_get_mut()) as u32);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .BuildLevel =
                        ((*BuildLevel_75_get_mut()) as u8);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .UnitCount =
                        ((*MPlayerUnitCount_67_get_mut())
                            as u8);
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Seed = (*Seed_76_get_mut());
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .Special = (*Special_36_get_mut());
                    (*GPacket_47_get_mut())
                        .U
                        .ScenarioInfo
                        .GameSpeed =
                        (*Options_33_get_mut()).GameSpeed;
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address) as *mut IPXAddressClass),
                        )
                    });
                }
                i.postfix_inc();
            }
            transmit = 0;
        }
        if (((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) - (ping_timer))
            > (15_i64))
        {
            {
                let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
            };
            (*GPacket_47_get_mut()).Command =
                NetCommandType_NET_PING;
            i = 0;
            'loop__35: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*Players_81_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address) as *mut IPXAddressClass),
                        )
                    });
                }
                i.postfix_inc();
            }
            ping_timer = (unsafe {
                TimerClass::Time(
                    &raw mut (*TickCount_17_get_mut()),
                )
            });
        }
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*Ipx_29_get_mut()),
            )
        });
        (unsafe { Call_Back_116() });
    }
    (unsafe { CCDebugString_164((c"C&C95 - Exited process loop\n".as_ptr()).cast_mut()) });
    if (rc != 0) {
        (*MPlayerCount_56_get_mut()) = ((unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*Players_81_get_mut()),
            )
        }) + (1));
        (*MPlayerLocalID_57_get_mut()) = ((unsafe {
            Build_MPlayerID_24(
                (*MPlayerColorIdx_58_get_mut()),
                (*MPlayerHouse_60_get_mut()),
            )
        }) as u8);
        (*Scenario_38_get_mut()) =
            ((*ScenarioIdx_39_get_mut()) as u32);
        (*MPlayerMaxAhead_68_get_mut()) = (unsafe {
            MAX_171(
                ((unsafe {
                    IPXManagerClass::Global_Response_Time(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                })
                .wrapping_div(8_u64)),
                2_u64,
            )
        });
        (unsafe {
            CCDebugString_164((c"C&C95 - Sending the \'GO\' packet\n".as_ptr()).cast_mut())
        });
        {
            let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void)
                as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((&raw mut (*GPacket_47_get_mut())
                as *mut GlobalPacketType) as *mut c_void)
        };
        (*GPacket_47_get_mut()).Command =
            NetCommandType_NET_GO;
        (*GPacket_47_get_mut())
            .U
            .ResponseTime
            .OneWay = ((*MPlayerMaxAhead_68_get_mut()) as i32);
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }))
        {
            'for_body: {
                let mut flopbuf: [c_char; 128] = [(0 as c_char); 128];
                (unsafe {
                    cnc_sprintf(
                        flopbuf.as_mut_ptr(),
                        c"Sending \'GO\' packet to address %d\n".as_ptr(),
                        Box::new([((*((&mut ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        })))
                        .Address) as *mut IPXAddressClass)
                            as *mut u16)) as i32)
                            .into()]),
                    )
                });
                (unsafe { CCDebugString_164(flopbuf.as_mut_ptr()) });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        1,
                        (&mut ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        })))
                        .Address) as *mut IPXAddressClass),
                    )
                });
                'loop__36: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) > (0))
                {
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    });
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            }))
        {
            'for_body: {
                id = ((unsafe {
                    let _c_idx: i32 = ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .U.Player
                    .Color as i32);
                    let _htype: HousesType = (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .U.Player
                    .House;
                    Build_MPlayerID_24(_c_idx, _htype)
                }) as u8);
                tmp_id[(i) as usize] = id;
                (unsafe {
                    let _name: *mut c_char = (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr();
                    let _address: *mut IPXAddressClass = (&mut ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*Players_81_get_mut()),
                            i,
                        )
                    })))
                    .Address)
                        as *mut IPXAddressClass);
                    IPXManagerClass::Create_Connection(
                        &raw mut (*Ipx_29_get_mut()),
                        (id as i32),
                        _name,
                        _address,
                    )
                });
            }
            i.postfix_inc();
        }
        tmp_id[(i) as usize] = (*MPlayerLocalID_57_get_mut());
        i = 0;
        'loop_: while ((i) < (*MPlayerCount_56_get_mut())) {
            'for_body: {
                min_index = 0;
                min_id = 255_u8;
                j = 0;
                'loop__37: while ((j)
                    < (*MPlayerCount_56_get_mut()))
                {
                    'for_body_6: {
                        if ((tmp_id[(j) as usize] as i32) < (min_id as i32)) {
                            min_id = tmp_id[(j) as usize];
                            min_index = j;
                        }
                    }
                    j.postfix_inc();
                }
                (*MPlayerID_54_get_mut())[(i) as usize] =
                    tmp_id[(min_index) as usize];
                tmp_id[(min_index) as usize] = 255_u8;
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < (*MPlayerCount_56_get_mut())) {
            'for_body: {
                if (((*MPlayerID_54_get_mut())[(i) as usize]
                    as i32)
                    == ((*MPlayerLocalID_57_get_mut()) as i32))
                {
                    (unsafe {
                        cnc_strcpy(
                            (*MPlayerNames_53_get_mut())
                                [(i) as usize]
                                .as_mut_ptr(),
                            ((*MPlayerName_51_get_mut())
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                } else {
                    (unsafe {
                        let ___dest: *mut c_char =
                            (*MPlayerNames_53_get_mut())
                                [(i) as usize]
                                .as_mut_ptr();
                        let ___src: *const c_char = (unsafe {
                            IPXManagerClass::Connection_Name(
                                &raw mut (*Ipx_29_get_mut()),
                                ((*MPlayerID_54_get_mut())
                                    [(i) as usize] as i32),
                            )
                        })
                        .cast_const();
                        cnc_strcpy(___dest, ___src)
                    });
                }
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        let _retrydelta: u64 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*Ipx_29_get_mut()),
            )
        })
        .wrapping_add(2_u64);
        let _timeout: u64 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*Ipx_29_get_mut()),
            )
        })
        .wrapping_mul(4_u64);
        IPXManagerClass::Set_Timing(
            &raw mut (*Ipx_29_get_mut()),
            _retrydelta,
            (-1_i32 as u64),
            _timeout,
        )
    });
    (unsafe { Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass)) });
    (unsafe { Hide_Mouse_155() });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass),
            (*Palette_22_get_mut()),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Show_Mouse_154() });
    if (rc != 0) {
        (unsafe { Wait_For_Focus_204() });
    }
    return (rc);
}
pub type anon_205 = u32;
pub const anon_205_BUTTON_CANCEL: anon_205 = 100;
pub const anon_205_BUTTON_PLAYERLIST: anon_205 = 101;
pub type RedrawType_3 = u32;
pub const RedrawType_3_REDRAW_NONE: RedrawType_3 = 0;
pub const RedrawType_3_REDRAW_MESSAGE: RedrawType_3 = 1;
pub const RedrawType_3_REDRAW_BUTTONS: RedrawType_3 = 2;
pub const RedrawType_3_REDRAW_BACKGROUND: RedrawType_3 = 3;
pub const RedrawType_3_REDRAW_ALL: RedrawType_3 = 3;
pub unsafe fn Net_Fake_Join_Dialog_186() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*SeenBuff_18_get_mut()),
        )
    }) == (320))
    {
        1
    } else {
        2
    };
    let mut d_dialog_w: i32 = ((120) * (factor));
    let mut d_dialog_h: i32 = ((80) * (factor));
    let mut d_dialog_x: i32 = ((((320) * (factor)) - (d_dialog_w)) / (2));
    let mut d_dialog_y: i32 = ((((200) * (factor)) - (d_dialog_h)) / (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_margin1: i32 = 10;
    let mut d_txt6_h: i32 = 15;
    let mut d_gamelist_w: i32 = ((160) * (factor));
    let mut d_gamelist_h: i32 = ((27) * (factor));
    let mut d_gamelist_x: i32 = ((500) * (factor));
    let mut d_gamelist_y: i32 = ((d_dialog_y) + (20));
    let mut d_playerlist_w: i32 = ((106) * (factor));
    let mut d_playerlist_h: i32 = ((27) * (factor));
    let mut d_playerlist_x: i32 = ((500) * (factor));
    let mut d_playerlist_y: i32 = ((d_gamelist_y) + (20));
    let mut d_cancel_w: i32 = ((45) * (factor));
    let mut d_cancel_h: i32 = ((9) * (factor));
    let mut d_cancel_x: i32 = ((d_dialog_cx) - ((d_cancel_w) / (2)));
    let mut d_cancel_y: i32 = (((d_dialog_y) + (d_dialog_h)) - ((20) * (factor)));
    let mut ready_to_go: bool = false;
    let mut width: i32 = ((120) * (factor));
    let mut height: i32 = ((80) * (factor));
    (unsafe {
        Fancy_Text_Print_140(
            0,
            0_u32,
            0_u32,
            (anon_0_TBLACK as u32),
            (anon_0_TBLACK as u32),
            (((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_NOSHADOW as i32)) as u16),
        )
    });
    (unsafe {
        Format_Window_String_144(
            ((unsafe { Text_String_16(728) }) as *mut c_char),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    &raw mut (*SeenBuff_18_get_mut()),
                )
            }),
            &mut width,
            &mut height,
        )
    });
    let mut display: RedrawType_4 = RedrawType_4_REDRAW_ALL;
    let mut process: bool = true;
    let mut input: i32 = 0_i32;
    let mut joinstate: JoinStateType = JoinStateType_JOIN_NOTHING;
    let mut namebuf: [c_char; 12] = [(0 as c_char); 12];
    let mut game_index: i32 = -1_i32;
    let mut join_index: i32 = -1_i32;
    let mut rc: i32 = 0;
    let mut event: JoinEventType = 0_u32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut parms_received: i32 = 0_i32;
    let mut tmp_id: [u8; 6] = [0_u8; 6];
    let mut min_index: i32 = 0_i32;
    let mut min_id: u8 = 0_u8;
    let mut id: u8 = 0_u8;
    let mut item: *mut c_char = std::ptr::null_mut();
    let mut starttime: u64 = 0_u64;
    let mut who: *mut NodeNameType = std::ptr::null_mut();
    let mut up_button: *const c_void = std::ptr::null();
    let mut down_button: *const c_void = std::ptr::null();
    if (*InMainLoop_27_get_mut()) {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN.SHP".as_ptr()).cast_mut()) });
    } else {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP2.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN2.SHP".as_ptr()).cast_mut()) });
    }
    let mut commands: *mut GadgetClass = std::ptr::null_mut();
    let mut playerlist: ColorListClass = std::mem::zeroed();
    ColorListClass::construct_1(&raw mut playerlist, 
            (anon_206_BUTTON_PLAYERLIST as i32),
            d_playerlist_x,
            d_playerlist_y,
            d_playerlist_w,
            d_playerlist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        );
    let mut gamelist: ListClass = std::mem::zeroed();
    ListClass::construct_1(&raw mut gamelist, 
            (anon_206_BUTTON_GAMELIST as i32),
            d_gamelist_x,
            d_gamelist_y,
            d_gamelist_w,
            d_gamelist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        );
    let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_2(&raw mut cancelbtn, 
            (anon_206_BUTTON_CANCEL as u32),
            27,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h,
            (false as i32)
        );
    (unsafe {
        ColorListClass::Set_Selected_Style(
            &raw mut playerlist,
            ColorListClass_SelectEnum_SELECT_NONE,
            -1_i32,
        )
    });
    (unsafe {
        Fancy_Text_Print_139(
            c"".as_ptr(),
            0_u32,
            0_u32,
            (anon_1_CC_GREEN as u32),
            (anon_0_TBLACK as u32),
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
        )
    });
    (unsafe {
        CCDebugString_164((c"C&C95 - About to call Send_Join_Queries.\n".as_ptr()).cast_mut())
    });
    (unsafe { Send_Join_Queries_188(game_index, 1, 0) });
    (unsafe { Wait_For_Focus_204() });
    (unsafe {
        CCDebugString_164((c"C&C95 - About to uncompress title page.\n".as_ptr()).cast_mut())
    });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass),
            (*Palette_22_get_mut()),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { CCDebugString_164((c"C&C95 - About to set the palette.\n".as_ptr()).cast_mut()) });
    (unsafe { Set_Palette_148((*Palette_22_get_mut())) });
    (unsafe { CCDebugString_164((c"C&C95 - Palette was set OK.\n".as_ptr()).cast_mut()) });
    if ((*LogicPage_20_get_mut())
        != (&raw mut (*SeenBuff_18_get_mut())
            as *mut GraphicViewPortClass))
        && ((*LogicPage_20_get_mut())
            != (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass))
    {
        (unsafe { CCDebugString_164((c"C&C95 - Logic page invalid\n".as_ptr()).cast_mut()) });
        (unsafe {
            Set_Logic_Page_149(&mut (*SeenBuff_18_get_mut()))
        });
    }
    let mut a_buffer: [c_char; 128] = [(0 as c_char); 128];
    (unsafe {
        cnc_sprintf(
            a_buffer.as_mut_ptr(),
            c"C&C95 - Number of players:%d\n".as_ptr(),
            Box::new([(unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            })
            .into()]),
        )
    });
    (unsafe { CCDebugString_164(a_buffer.as_mut_ptr()) });
    (unsafe { CCDebugString_164((c"C&C95 - About to reveal mouse\n".as_ptr()).cast_mut()) });
    'loop_: while ((unsafe { Get_Mouse_State_156() }) > (0)) {
        (unsafe { Show_Mouse_154() });
    }
    (unsafe { CCDebugString_164((c"C&C95 - Entering join dialogue loop\n".as_ptr()).cast_mut()) });
    'loop_: while process {
        if ((*AllSurfaces_21_get_mut()).SurfacesRestored != 0)
        {
            (*AllSurfaces_21_get_mut()).SurfacesRestored = 0;
            display = RedrawType_4_REDRAW_ALL;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_155() });
            if ((display as i32) >= (RedrawType_4_REDRAW_BACKGROUND as i32)) {
                (unsafe {
                    Load_Title_Screen_146(
                        (c"HTITLE.PCX".as_ptr()).cast_mut(),
                        (&raw mut (*HidPage_19_get_mut())
                            as *mut GraphicViewPortClass),
                        (*Palette_22_get_mut()),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
                (unsafe {
                    Set_Palette_148((*Palette_22_get_mut()))
                });
                (unsafe { Dialog_Box_141(d_dialog_x, d_dialog_y, d_dialog_w, d_dialog_h) });
                (unsafe { Draw_Caption_142(0, d_dialog_x, d_dialog_y, d_dialog_w) });
                (unsafe {
                    Fancy_Text_Print_140(
                        728,
                        (((d_dialog_cx) - ((width) / (2))) as u32),
                        (((d_dialog_y) + ((25) * (factor))) as u32),
                        (anon_1_CC_GREEN as u32),
                        (anon_0_TBLACK as u32),
                        ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                            | (anon_2_TPF_NOSHADOW as i32)) as u16),
                    )
                });
                (unsafe { GadgetClass::Zap((&raw mut cancelbtn as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut gamelist as *mut GadgetClass)) });
                (unsafe { GadgetClass::Zap((&raw mut playerlist as *mut GadgetClass)) });
                commands = (&mut cancelbtn as *mut TextButtonClass as *mut GadgetClass);
                (unsafe { GadgetClass::Add_Tail((&raw mut gamelist as *mut GadgetClass), &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail((&raw mut playerlist as *mut GadgetClass), &mut (*commands)) });
            }
            if ((display as i32) >= (RedrawType_4_REDRAW_BUTTONS as i32)) {
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
            }
            (unsafe { Show_Mouse_154() });
            display = RedrawType_4_REDRAW_NONE;
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == ((anon_3_KN_ESC) as i32)
                    || __v == ((anon_206_BUTTON_CANCEL as i32) | (anon_3_KN_BUTTON as i32)) =>
                {
                    {
                        let mut byte_0 =
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void) as *mut u8;
                        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void)
                    };
                    (*GPacket_47_get_mut()).Command =
                        NetCommandType_NET_SIGN_OFF;
                    (unsafe {
                        cnc_strcpy(
                            (*GPacket_47_get_mut())
                                .Name
                                .as_mut_ptr(),
                            ((*MPlayerName_51_get_mut())
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                        item = ((unsafe { ListClass::Get_Item((&raw const playerlist as *const ListClass), 0) })
                            as *mut c_char);
                        (unsafe {
                            ColorListClass::Remove_Item(&raw mut playerlist, (item).cast_const())
                        });
                        {
                            let mut __p = item;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                    __p,
                                    cnc_malloc_usable_size(__p as *mut c_void)
                                        / ::std::mem::size_of::<c_char>(),
                                )))
                            }
                        };
                        (unsafe { GadgetClass::Flag_To_Redraw((&raw mut playerlist as *mut GadgetClass)) });
                        who = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                0,
                            )
                        }));
                        (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                                &raw mut (*Players_81_get_mut()),
                                0,
                            )
                        });
                        {
                            let mut __p = who;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        i = 0;
                        'loop__38: while ((i)
                            < (unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Count(
                                    &raw const (*Players_81_get_mut()),
                                )
                            }))
                        {
                            'for_body: {
                                (unsafe {
                                    IPXManagerClass::Send_Global_Message(
                                        &raw mut (*Ipx_29_get_mut()),
                                        ((&raw mut (*GPacket_47_get_mut())
                                            as *mut GlobalPacketType)
                                            as *mut c_void),
                                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                                        1,
                                        (&mut ((*(*(unsafe {
                                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                                &raw mut (*Players_81_get_mut()),
                                                i,
                                            )
                                        })))
                                        .Address)
                                            as *mut IPXAddressClass),
                                    )
                                });
                                (unsafe {
                                    IPXManagerClass::Service(
                                        &raw mut (*Ipx_29_get_mut()),
                                    )
                                });
                            }
                            i.postfix_inc();
                        }
                    }
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            std::ptr::null_mut(),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            std::ptr::null_mut(),
                        )
                    });
                    if ((*IsBridge_43_get_mut()) != 0) {
                        (unsafe {
                            IPXManagerClass::Send_Global_Message(
                                &raw mut (*Ipx_29_get_mut()),
                                ((&raw mut (*GPacket_47_get_mut()) as *mut GlobalPacketType)
                                    as *mut c_void),
                                (::std::mem::size_of::<GlobalPacketType>() as i32),
                                0,
                                (&raw mut (*BridgeNet_44_get_mut()) as *mut IPXAddressClass),
                            )
                        });
                        (unsafe {
                            IPXManagerClass::Send_Global_Message(
                                &raw mut (*Ipx_29_get_mut()),
                                ((&raw mut (*GPacket_47_get_mut()) as *mut GlobalPacketType)
                                    as *mut c_void),
                                (::std::mem::size_of::<GlobalPacketType>() as i32),
                                0,
                                (&raw mut (*BridgeNet_44_get_mut()) as *mut IPXAddressClass),
                            )
                        });
                    }
                    'loop__39: while ((unsafe {
                        IPXManagerClass::Global_Num_Send(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    }) > (0))
                        && ((unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*Ipx_29_get_mut()),
                            )
                        }) != (0))
                    {}
                    (unsafe {
                        Send_Data_To_DDE_Server_170(
                            (c"Hello".as_ptr()).cast_mut(),
                            ((cnc_strlen(c"Hello".as_ptr())) as i32),
                            (anon_31_DDE_CONNECTION_FAILED as i32),
                        )
                    });
                    (*GameStatisticsPacketSent_79_get_mut()) =
                        false;
                    (unsafe { Spawn_WChat_167(false) });
                    process = false;
                    rc = -1_i32;
                    break 'switch;
                }
                _ => {
                    if ((joinstate as i32) == (JoinStateType_JOIN_NOTHING as i32))
                        && ((unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*Games_80_get_mut()),
                            )
                        }) != (0))
                    {
                        (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, 0) });
                        join_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                        parms_received = 0;
                        if ((unsafe {
                            Request_To_Join_190(
                                (*MPlayerName_51_get_mut())
                                    .as_mut_ptr(),
                                join_index,
                                (&mut playerlist as *mut ColorListClass as *mut ListClass),
                                (*MPlayerHouse_60_get_mut()),
                                (*MPlayerColorIdx_58_get_mut()),
                            )
                        }) != 0)
                        {
                            joinstate = JoinStateType_JOIN_WAIT_CONFIRM;
                        } else {
                            display = RedrawType_4_REDRAW_ALL;
                        }
                    }
                    break 'switch;
                }
            }
        };
        (unsafe { Send_Join_Queries_188(game_index, 0, 0) });
        event = (unsafe {
            Get_Join_Responses_191(
                (&mut joinstate as *mut JoinStateType),
                (&mut gamelist as *mut ListClass),
                (&mut playerlist as *mut ColorListClass),
                join_index,
            )
        });
        if ((event as i32) == (JoinEventType_EV_STATE_CHANGE as i32)) {
            display = RedrawType_4_REDRAW_ALL;
            if ((joinstate as i32) == (JoinStateType_JOIN_GAME_START as i32)) {
                (unsafe {
                    CCDebugString_164((c"C&C95 - Received \'GO\' packet\n".as_ptr()).cast_mut())
                });
                ready_to_go = true;
            } else {
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    (unsafe { Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass)) });
                    item = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((12) + (4)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
                    if (((*MPlayerHouse_60_get_mut()) as i32)
                        == (HousesType_HOUSE_GOOD as i32))
                    {
                        (unsafe {
                            cnc_sprintf(
                                item,
                                c"%s\t%s".as_ptr(),
                                Box::new([
                                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                                    CrtArg::Str((unsafe { Text_String_16(241) })),
                                ]),
                            )
                        });
                    } else {
                        (unsafe {
                            cnc_sprintf(
                                item,
                                c"%s\t%s".as_ptr(),
                                Box::new([
                                    CrtArg::Str(((*MPlayerName_51_get_mut()).as_mut_ptr())),
                                    CrtArg::Str((unsafe { Text_String_16(242) })),
                                ]),
                            )
                        });
                    }
                    (unsafe {
                        ColorListClass::Add_Item_3(
                            &raw mut playerlist,
                            (item).cast_const(),
                            ((*MPlayerTColors_71_get_mut())
                                [(*MPlayerColorIdx_58_get_mut()) as usize] as c_char),
                        )
                    });
                    who = {
                        let mut __p: *mut NodeNameType =
                            Box::leak(Box::new(std::mem::zeroed()));
                        
                        __p
                    };
                    (unsafe {
                        cnc_strcpy(
                            (*who).Name.as_mut_ptr(),
                            ((*MPlayerName_51_get_mut())
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    (*who).Address = {
                        let mut __v: IPXAddressClass = std::mem::zeroed();
                        
                        __v
                    };
                    (*who).U.Player.House =
                        (*MPlayerHouse_60_get_mut());
                    (*who).U.Player.Color =
                        ((*MPlayerColorIdx_58_get_mut())
                            as u8);
                    (unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Add(
                            &raw mut (*Players_81_get_mut()),
                            who,
                        )
                    });
                    (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
                } else {
                    if ((joinstate as i32) == (JoinStateType_JOIN_REJECTED as i32)) {
                        item = ((unsafe { ListClass::Get_Item((&raw const playerlist as *const ListClass), 0) })
                            as *mut c_char);
                        if !(item).is_null() {
                            (unsafe {
                                ColorListClass::Remove_Item(
                                    &raw mut playerlist,
                                    (item).cast_const(),
                                )
                            });
                            {
                                let mut __p = item;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(
                                        ::std::slice::from_raw_parts_mut(
                                            __p,
                                            cnc_malloc_usable_size(
                                                __p as *mut c_void,
                                            ) / ::std::mem::size_of::<c_char>(),
                                        ),
                                    ))
                                }
                            };
                            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut playerlist as *mut GadgetClass)) });
                        }
                        if ((unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*Players_81_get_mut()),
                            )
                        }) != 0)
                        {
                            who = (*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    0,
                                )
                            }));
                            (unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                                    &raw mut (*Players_81_get_mut()),
                                    0,
                                )
                            });
                            {
                                let mut __p = who;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                }
            }
        } else if ((event as i32) == (JoinEventType_EV_NEW_GAME as i32))
            && ((unsafe { ListClass::Count((&raw const gamelist as *const ListClass)) }) == (1))
        {
            (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, 0) });
            game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
            (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
        } else if ((event as i32) == (JoinEventType_EV_GAME_OPTIONS as i32)) {
            parms_received = 1;
            display = RedrawType_4_REDRAW_MESSAGE;
        } else if ((event as i32) == (JoinEventType_EV_MESSAGE as i32)) {
            display = RedrawType_4_REDRAW_MESSAGE;
        } else if ((event as i32) == (JoinEventType_EV_GAME_SIGNOFF as i32)) {
            if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                game_index.postfix_dec();
                join_index.postfix_dec();
                (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, join_index) });
            } else {
                (unsafe { GadgetClass::Flag_To_Redraw((&raw mut gamelist as *mut GadgetClass)) });
                (unsafe { Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass)) });
                game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
            }
        }
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*Ipx_29_get_mut()),
            )
        });
        i = 0;
        'loop__40: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Games_80_get_mut()),
                )
            }))
        {
            'for_body: {
                if ((((unsafe {
                    TimerClass::Time(
                        &raw mut (*TickCount_17_get_mut()),
                    )
                }) as u64)
                    .wrapping_sub(
                        (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Games_80_get_mut()),
                                i,
                            )
                        })))
                        .U.Game
                        .LastTime,
                    ))
                    > (400_u64))
                {
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Games_80_get_mut()),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*Games_80_get_mut()),
                            _item,
                        )
                    });
                    item = ((unsafe { ListClass::Get_Item((&raw const gamelist as *const ListClass), i) })
                        as *mut c_char);
                    (unsafe { ListClass::Remove_Item(&raw mut gamelist, (item).cast_const()) });
                    {
                        let mut __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                cnc_malloc_usable_size(__p as *mut c_void)
                                    / ::std::mem::size_of::<c_char>(),
                            )))
                        }
                    };
                    if ((i) <= (game_index)) {
                        (unsafe { GadgetClass::Flag_To_Redraw((&raw mut gamelist as *mut GadgetClass)) });
                        (unsafe {
                            Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass))
                        });
                        game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                        (unsafe { Send_Join_Queries_188(game_index, 0, 1) });
                    }
                }
            }
            i.postfix_inc();
        }
        if ready_to_go {
            rc = 0;
            process = false;
        }
        (unsafe { Call_Back_116() });
    }
    if ((rc) == (0)) {
        if ((*ScenarioIdx_39_get_mut()) == (-1_i32)) {
            {
                let mut __tmp_19: CCMessageBox = std::mem::zeroed();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            
                            &mut __tmp_19
                        }),
                        271,
                    )
                })
            };
            item =
                ((unsafe { ListClass::Get_Item((&raw const playerlist as *const ListClass), 0) }) as *mut c_char);
            (unsafe { ColorListClass::Remove_Item(&raw mut playerlist, (item).cast_const()) });
            {
                let mut __p = item;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<c_char>(),
                    )))
                }
            };
            (unsafe { GadgetClass::Flag_To_Redraw((&raw mut playerlist as *mut GadgetClass)) });
            who = (*(unsafe {
                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                    &raw mut (*Players_81_get_mut()),
                    0,
                )
            }));
            (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                    &raw mut (*Players_81_get_mut()),
                    0,
                )
            });
            {
                let mut __p = who;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            {
                let mut byte_0 = ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*GPacket_47_get_mut())
                    as *mut GlobalPacketType) as *mut c_void)
            };
            (*GPacket_47_get_mut()).Command =
                NetCommandType_NET_SIGN_OFF;
            (unsafe {
                cnc_strcpy(
                    (*GPacket_47_get_mut())
                        .Name
                        .as_mut_ptr(),
                    ((*MPlayerName_51_get_mut()).as_mut_ptr())
                        .cast_const(),
                )
            });
            i = 0;
            'loop__41: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*Players_81_get_mut()),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*Ipx_29_get_mut()),
                            ((&raw mut (*GPacket_47_get_mut())
                                as *mut GlobalPacketType)
                                as *mut c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address) as *mut IPXAddressClass),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*Ipx_29_get_mut()),
                        )
                    });
                }
                i.postfix_inc();
            }
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*Ipx_29_get_mut()),
                    ((&raw mut (*GPacket_47_get_mut())
                        as *mut GlobalPacketType) as *mut c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            if ((*IsBridge_43_get_mut()) != 0) {
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*BridgeNet_44_get_mut())
                            as *mut IPXAddressClass),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*Ipx_29_get_mut()),
                        ((&raw mut (*GPacket_47_get_mut())
                            as *mut GlobalPacketType)
                            as *mut c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*BridgeNet_44_get_mut())
                            as *mut IPXAddressClass),
                    )
                });
            }
            'loop_: while ((unsafe {
                IPXManagerClass::Global_Num_Send(
                    &raw mut (*Ipx_29_get_mut()),
                )
            }) > (0))
                && ((unsafe {
                    IPXManagerClass::Service(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                }) != (0))
            {}
            rc = -1_i32;
        } else {
            (*MPlayerCount_56_get_mut()) = (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*Players_81_get_mut()),
                )
            });
            (*MPlayerLocalID_57_get_mut()) = ((unsafe {
                Build_MPlayerID_24(
                    (*MPlayerColorIdx_58_get_mut()),
                    (*MPlayerHouse_60_get_mut()),
                )
            })
                as u8);
            (*Scenario_38_get_mut()) =
                ((*ScenarioIdx_39_get_mut()) as u32);
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*Players_81_get_mut()),
                    )
                }))
            {
                'for_body: {
                    if (cnc_strcmp(
                        ((*MPlayerName_51_get_mut())
                            .as_mut_ptr())
                        .cast_const(),
                        ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*Players_81_get_mut()),
                                i,
                            )
                        })))
                        .Name
                        .as_mut_ptr())
                        .cast_const(),
                    ) != 0)
                    {
                        id = ((unsafe {
                            let _c_idx: i32 = ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .U.Player
                            .Color as i32);
                            let _htype: HousesType = (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .U.Player
                            .House;
                            Build_MPlayerID_24(_c_idx, _htype)
                        }) as u8);
                        tmp_id[(i) as usize] = id;
                        (unsafe {
                            let _name: *mut c_char = (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr();
                            let _address: *mut IPXAddressClass = (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*Players_81_get_mut()),
                                    i,
                                )
                            })))
                            .Address)
                                as *mut IPXAddressClass);
                            IPXManagerClass::Create_Connection(
                                &raw mut (*Ipx_29_get_mut()),
                                (id as i32),
                                _name,
                                _address,
                            )
                        });
                    } else {
                        tmp_id[(i) as usize] =
                            (*MPlayerLocalID_57_get_mut());
                    }
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*MPlayerCount_56_get_mut()))
            {
                'for_body: {
                    min_index = 0;
                    min_id = 255_u8;
                    j = 0;
                    'loop__42: while ((j)
                        < (*MPlayerCount_56_get_mut()))
                    {
                        'for_body_7: {
                            if ((tmp_id[(j) as usize] as i32) < (min_id as i32)) {
                                min_id = tmp_id[(j) as usize];
                                min_index = j;
                            }
                        }
                        j.postfix_inc();
                    }
                    (*MPlayerID_54_get_mut())[(i) as usize] =
                        tmp_id[(min_index) as usize];
                    tmp_id[(min_index) as usize] = 255_u8;
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*MPlayerCount_56_get_mut()))
            {
                'for_body: {
                    if (((*MPlayerID_54_get_mut())
                        [(i) as usize] as i32)
                        == ((*MPlayerLocalID_57_get_mut())
                            as i32))
                    {
                        (unsafe {
                            cnc_strcpy(
                                (*MPlayerNames_53_get_mut())
                                    [(i) as usize]
                                    .as_mut_ptr(),
                                ((*MPlayerName_51_get_mut())
                                    .as_mut_ptr())
                                .cast_const(),
                            )
                        });
                    } else {
                        (unsafe {
                            let ___dest: *mut c_char =
                                (*MPlayerNames_53_get_mut())
                                    [(i) as usize]
                                    .as_mut_ptr();
                            let ___src: *const c_char = (unsafe {
                                IPXManagerClass::Connection_Name(
                                    &raw mut (*Ipx_29_get_mut()),
                                    ((*MPlayerID_54_get_mut())
                                        [(i) as usize] as i32),
                                )
                            })
                            .cast_const();
                            cnc_strcpy(___dest, ___src)
                        });
                    }
                }
                i.postfix_inc();
            }
        }
        i = ((unsafe {
            MAX_171(
                (unsafe {
                    IPXManagerClass::Global_Response_Time(
                        &raw mut (*Ipx_29_get_mut()),
                    )
                })
                .wrapping_mul(2_u64),
                120_u64,
            )
        }) as i32);
        starttime = ((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) as u64);
        'loop_: while ((((unsafe {
            TimerClass::Time(
                &raw mut (*TickCount_17_get_mut()),
            )
        }) as u64)
            .wrapping_sub(starttime))
            < ((i as u32) as u64))
        {
            (unsafe {
                IPXManagerClass::Service(
                    &raw mut (*Ipx_29_get_mut()),
                )
            });
        }
    }
    (unsafe {
        let _retrydelta: u64 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*Ipx_29_get_mut()),
            )
        })
        .wrapping_add(2_u64);
        let _timeout: u64 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*Ipx_29_get_mut()),
            )
        })
        .wrapping_mul(4_u64);
        IPXManagerClass::Set_Timing(
            &raw mut (*Ipx_29_get_mut()),
            _retrydelta,
            (-1_i32 as u64),
            _timeout,
        )
    });
    (unsafe { Clear_Game_List_192((&mut gamelist as *mut ListClass)) });
    (unsafe { Clear_Player_List_189((&mut playerlist as *mut ColorListClass as *mut ListClass)) });
    (unsafe { Hide_Mouse_155() });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*HidPage_19_get_mut())
                as *mut GraphicViewPortClass),
            (*Palette_22_get_mut()),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Show_Mouse_154() });
    if ((rc) != (-1_i32)) {
        (unsafe { Wait_For_Focus_204() });
    }
    return (rc);
}
pub type anon_206 = u32;
pub const anon_206_BUTTON_CANCEL: anon_206 = 100;
pub const anon_206_BUTTON_GAMELIST: anon_206 = 101;
pub const anon_206_BUTTON_PLAYERLIST: anon_206 = 102;
pub type RedrawType_4 = u32;
pub const RedrawType_4_REDRAW_NONE: RedrawType_4 = 0;
pub const RedrawType_4_REDRAW_MESSAGE: RedrawType_4 = 1;
pub const RedrawType_4_REDRAW_COLORS: RedrawType_4 = 2;
pub const RedrawType_4_REDRAW_BUTTONS: RedrawType_4 = 3;
pub const RedrawType_4_REDRAW_BACKGROUND: RedrawType_4 = 4;
pub const RedrawType_4_REDRAW_ALL: RedrawType_4 = 4;
pub unsafe fn __cpp2rust_init_globals() {
    *Stub_CallBackCalls_85_get();
    *InputQueue_117_get();
    *InputHead_118_get();
    *InputTail_119_get();
    *GlobalQueue_122_get();
    *GlobalAddrQueue_123_get();
    *GlobalHead_124_get();
    *GlobalTail_125_get();
    *Stub_VersionValue_86_get();
    *Stub_ReadSettingsCalls_87_get();
    *Stub_WriteSettingsCalls_88_get();
    *Stub_SpawnWChatResult_89_get();
    *Stub_SendDDECalls_90_get();
    *Stub_SendDDEResult_91_get();
    *Stub_MessageBoxCalls_92_get();
    *Stub_LastMessageBoxText_93_get();
    *Stub_LastMessageBoxCaption_94_get();
    *Stub_DebugStringCalls_95_get();
    *Stub_LastDebugString_96_get();
    *Stub_TextPrintCalls_97_get();
    *Stub_LastPrintText_98_get();
    *Stub_LastPrintX_99_get();
    *Stub_LastPrintY_100_get();
    *Stub_LastPrintFore_101_get();
    *Stub_LastPrintBack_102_get();
    *Stub_LastPrintFlags_103_get();
    *Stub_DialogBoxCalls_104_get();
    *Stub_DrawBoxCalls_105_get();
    *Stub_LoadTitleCalls_106_get();
    *Stub_SetPaletteCalls_107_get();
    *Stub_BlitCalls_108_get();
    *Stub_MouseState_109_get();
    *Stub_ShowMouseCalls_110_get();
    *Stub_HideMouseCalls_111_get();
    *Stub_FocusChecks_112_get();
    *Stub_FocusAfterChecks_113_get();
    *Stub_ShowWindowCalls_114_get();
    *TheirProcessTime_74_get();
    *BuildLevel_75_get();
    *Seed_76_get();
    *CustomSeed_77_get();
    *MPlayerMax_78_get();
    *GameStatisticsPacketSent_79_get();
    *Stub_SetForegroundCalls_115_get();
    *PaletteStorage_129_get();
    *Ipx_29_get();
    *Winsock_30_get();
    *DDEServer_32_get();
    *TickCount_17_get();
    *Special_36_get();
    *Options_33_get();
    *Map_34_get();
    *Messages_35_get();
    *SeenBuff_18_get();
    *HidPage_19_get();
    *LogicPage_20_get();
    *AllSurfaces_21_get();
    *Palette_22_get();
    *KeyboardStorage_130_get();
    *_Kbd_25_get();
    *GameInFocus_26_get();
    *InMainLoop_27_get();
    *MainWindow_28_get();
    *GameToPlay_37_get();
    *Scenario_38_get();
    *ScenarioIdx_39_get();
    *IsV107_40_get();
    *NetOpen_41_get();
    *NetStealth_42_get();
    *IsBridge_43_get();
    *BridgeNet_44_get();
    *MetaPacket_45_get();
    *MetaSize_46_get();
    *GPacket_47_get();
    *GPacketlen_48_get();
    *GAddress_49_get();
    *GProductID_50_get();
    *MPlayerName_51_get();
    *MPlayerGameName_52_get();
    *MPlayerNames_53_get();
    *MPlayerID_54_get();
    *MPlayerHouses_55_get();
    *MPlayerCount_56_get();
    *MPlayerLocalID_57_get();
    *MPlayerColorIdx_58_get();
    *MPlayerPrefColor_59_get();
    *MPlayerHouse_60_get();
    *MPlayerBases_61_get();
    *MPlayerCredits_62_get();
    *MPlayerTiberium_63_get();
    *MPlayerGoodies_64_get();
    *MPlayerGhosts_65_get();
    *MPlayerSolo_66_get();
    *MPlayerUnitCount_67_get();
    *MPlayerMaxAhead_68_get();
    *MPlayerCountMin_69_get();
    *MPlayerCountMax_70_get();
    *MPlayerGColors_72_get();
    *MPlayerTColors_71_get();
    *ColorUsed_73_get();
    *Games_80_get();
    *Players_81_get();
    *MPlayerScenarios_82_get();
    *MPlayerFilenum_83_get();
    *HousePool_131_get();
}
