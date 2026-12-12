extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub type HousesType = libc::c_char;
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
pub type PlayerColorType = libc::c_char;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct IPXAddressClass {
    pub NetworkNumber: [u8; 4],
    pub NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn construct_1(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        (&raw mut (*this).NetworkNumber).write([0_u8; 4]);
        (&raw mut (*this).NodeAddress).write([0_u8; 6]);
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_1 = { (net as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 4_usize)
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_3 = { (node as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 6_usize)
            }
            __tmp_2
        };
    }
    pub unsafe fn operator_eq(this: *const Self, addr: *const IPXAddressClass) -> i32 {
        return (((!({
            let sa = core::slice::from_raw_parts(
                ((*this).NetworkNumber.as_ptr() as *const ::libc::c_void) as *const u8,
                4_usize,
            );
            let sb = core::slice::from_raw_parts(
                ((*addr).NetworkNumber.as_ptr() as *const ::libc::c_void) as *const u8,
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
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_ptr() as *const ::libc::c_void) as *const u8,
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
}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NetworkNumber).write([0_u8; 4]);
        (&raw mut (*this).NodeAddress).write([0_u8; 6]);
        {
            let mut __tmp_4 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
        {
            let mut __tmp_5 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_5 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 6]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_5
        };
    }
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SpecialClass {
    pub IsCaptureTheFlag: u32,
    pub IsTGrowth: u32,
    pub IsTSpread: u32,
}
impl DefaultConstructibleUnsafe for SpecialClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsCaptureTheFlag).write(0_u32);
        (&raw mut (*this).IsTGrowth).write(0_u32);
        (&raw mut (*this).IsTSpread).write(0_u32);
    }
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = <SpecialClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_5 {
    pub IsOpen: u32,
    pub Version: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_6 {
    pub House: HousesType,
    pub Color: u32,
    pub NameCRC: u32,
    pub MinVersion: u32,
    pub MaxVersion: u32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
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
    pub Version: u32,
}
impl DefaultConstructibleUnsafe for anon_7 {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Scenario).write(0_u8);
        (&raw mut (*this).Credits).write(0_u32);
        (&raw mut (*this).IsBases).write(0_u32);
        (&raw mut (*this).IsTiberium).write(0_u32);
        (&raw mut (*this).IsGoodies).write(0_u32);
        (&raw mut (*this).IsGhosties).write(0_u32);
        (&raw mut (*this).BuildLevel).write(0_u8);
        (&raw mut (*this).UnitCount).write(0_u8);
        (&raw mut (*this).Seed).write(0_i32);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Special);
        (&raw mut (*this).GameSpeed).write(0_u32);
        (&raw mut (*this).Version).write(0_u32);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_8 {
    pub Buf: [libc::c_char; 28],
    pub Color: u8,
    pub NameCRC: u32,
    pub ID: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_9 {
    pub OneWay: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_10 {
    pub Why: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_11 {
    pub ID: u32,
    pub Color: u8,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_4 {
    pub GameInfo: anon_5,
    pub PlayerInfo: anon_6,
    pub ScenarioInfo: anon_7,
    pub Message: anon_8,
    pub ResponseTime: anon_9,
    pub Reject: anon_10,
    pub Chat: anon_11,
}
impl Default for anon_4 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GlobalPacketType {
    pub Command: NetCommandType,
    pub Name: [libc::c_char; 12],
    pub anon_4: anon_4,
}
impl DefaultConstructibleUnsafe for GlobalPacketType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Command).write(0_u32);
        (&raw mut (*this).Name).write([(0 as libc::c_char); 12]);
        (&raw mut (*this).anon_4).write(<anon_4>::default());
    }
}
impl Default for GlobalPacketType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GlobalPacketType = <GlobalPacketType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_13 {
    pub IsOpen: u8,
    pub LastTime: u32,
    pub Version: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_14 {
    pub House: HousesType,
    pub Color: u8,
    pub ID: HousesType,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_15 {
    pub LastTime: u32,
    pub LastChance: u8,
    pub Color: u8,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_12 {
    pub Game: anon_13,
    pub Player: anon_14,
    pub Chat: anon_15,
}
impl Default for anon_12 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NodeNameType {
    pub Name: [libc::c_char; 12],
    pub Address: IPXAddressClass,
    pub anon_12: anon_12,
}
impl DefaultConstructibleUnsafe for NodeNameType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 12]);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Address);
        (&raw mut (*this).anon_12).write(<anon_12>::default());
        {
            let mut __tmp_6 = { ((*this).Name.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_6 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 12]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_6
        };
        {
            let mut __tmp_7 =
                { ((&mut (*this).Address as *mut IPXAddressClass) as *mut ::libc::c_void) };
            let byte_0 = __tmp_7 as *mut u8;
            for offset in 0..::std::mem::size_of::<IPXAddressClass>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_7
        };
        {
            let mut __tmp_8 =
                { ((&mut (*this).anon_12.Game as *mut anon_13) as *mut ::libc::c_void) };
            let byte_0 = __tmp_8 as *mut u8;
            for offset in 0..::std::mem::size_of::<anon_13>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_8
        };
        {
            let mut __tmp_9 =
                { ((&mut (*this).anon_12.Player as *mut anon_14) as *mut ::libc::c_void) };
            let byte_0 = __tmp_9 as *mut u8;
            for offset in 0..::std::mem::size_of::<anon_14>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_9
        };
        {
            let mut __tmp_10 =
                { ((&mut (*this).anon_12.Chat as *mut anon_15) as *mut ::libc::c_void) };
            let byte_0 = __tmp_10 as *mut u8;
            for offset in 0..::std::mem::size_of::<anon_15>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_10
        };
    }
}
impl Default for NodeNameType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NodeNameType = <NodeNameType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_char_ {
    pub Items: [libc::c_char; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_char_ {
    pub unsafe fn Add(this: *mut Self, mut item: libc::c_char) {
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
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_char_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).ItemCount).write(0);
    }
}
impl Default for DynamicVectorClass_char_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ = <DynamicVectorClass_char_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_NodeNameType_ptr_ {
    pub Items: [*mut NodeNameType; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_NodeNameType_ptr_ {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_NodeNameType_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ItemCount).write(0);
    }
}
impl Default for DynamicVectorClass_NodeNameType_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                    <DynamicVectorClass_NodeNameType_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_char_ptr_ {
    pub Items: [*mut libc::c_char; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ItemCount).write(0);
    }
}
impl Default for DynamicVectorClass_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_char_ptr_ =
                    <DynamicVectorClass_char_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_int_ {
    pub Items: [i32; 64],
    pub ItemCount: i32,
}
impl DynamicVectorClass_int_ {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_int_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([0_i32; 64]);
        (&raw mut (*this).ItemCount).write(0);
    }
}
impl Default for DynamicVectorClass_int_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_int_ = <DynamicVectorClass_int_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0);
        (&raw mut (*this).CNC_DrawAllCalls).write(0);
        (&raw mut (*this).CNC_FlagRedrawCalls).write(0);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ControlClass {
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
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
    pub unsafe fn Get_ID(this: *const Self) -> u32 {
        return (*this).ID;
    }
}
impl DefaultConstructibleUnsafe for ControlClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = <ControlClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ToggleClass {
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
        (&raw mut (*this).IsPressed).write(0_u32);
        (&raw mut (*this).IsOn).write(0_u32);
    }
}
impl DefaultConstructibleUnsafe for ToggleClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsPressed).write(0_u32);
        (&raw mut (*this).IsOn).write(0_u32);
    }
}
impl Default for ToggleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ToggleClass = <ToggleClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TextButtonClass {
    pub TextID: i32,
    pub String: *const libc::c_char,
    pub PrintFlags: u16,
    pub IsBlackBorder: u32,
}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: u32,
        mut text: *const libc::c_char,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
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
        (&raw mut (*this).TextID).write(text);
        (&raw mut (*this).String).write((unsafe { Text_String_16(text) }));
        (&raw mut (*this).PrintFlags).write(style);
        (&raw mut (*this).IsBlackBorder).write((if (blackborder != 0) { 1 } else { 0 } as u32));
    }
    pub unsafe fn Set_Style(this: *mut Self, mut style: u16) {
        (*this).PrintFlags = style;
    }
}
impl DefaultConstructibleUnsafe for TextButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TextID).write(0);
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (&raw mut (*this).IsBlackBorder).write(0_u32);
    }
}
impl Default for TextButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextButtonClass = <TextButtonClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EditClass {
    pub String: *mut libc::c_char,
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
        mut text: *mut libc::c_char,
        mut max_len: i32,
        mut flags: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut style: EditClass_EditStyle,
    ) {
        (&raw mut (*this).String).write(text);
        (&raw mut (*this).MaxLength).write(max_len);
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).Color).write(0);
        (&raw mut (*this).TextFlags).write(flags);
        (&raw mut (*this).EditFlags).write(style);
        (&raw mut (*this).IsReadOnly).write(0);
        if !((*this).String).is_null() {
            (*this).Length = ((libc::strlen(((*this).String).cast_const())) as i32);
            if (((*this).Length) > ((*this).MaxLength)) {
                (*this).Length = (*this).MaxLength;
            }
        }
    }
    pub unsafe fn Set_Color(this: *mut Self, mut color: i32) {
        (*this).Color = color;
    }
}
impl DefaultConstructibleUnsafe for EditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).String).write(std::ptr::null_mut());
        (&raw mut (*this).MaxLength).write(0);
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).Color).write(0);
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).EditFlags).write(EditClass_EditStyle_ALPHANUMERIC);
        (&raw mut (*this).IsReadOnly).write(0);
    }
}
impl Default for EditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EditClass = <EditClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ListClass {
    pub Items: [*const libc::c_char; 64],
    pub ItemCount: i32,
    pub SelectedIndex: i32,
    pub Tabs: *const i32,
    pub TextFlags: u16,
    pub UpShape: *const ::libc::c_void,
    pub DownShape: *const ::libc::c_void,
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
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).ItemCount).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        (&raw mut (*this).TextFlags).write(flags);
        (&raw mut (*this).UpShape).write(up);
        (&raw mut (*this).DownShape).write(down);
        {
            let mut __tmp_11 = { ((*this).Items.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_11 as *mut u8;
            for offset in 0..::std::mem::size_of::<[*const libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_11
        };
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
}
impl DefaultConstructibleUnsafe for ListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null(); 64]);
        (&raw mut (*this).ItemCount).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).UpShape).write(std::ptr::null());
        (&raw mut (*this).DownShape).write(std::ptr::null());
        {
            let mut __tmp_12 = { ((*this).Items.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_12 as *mut u8;
            for offset in 0..::std::mem::size_of::<[*const libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_12
        };
    }
}
impl Default for ListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ListClass = <ListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ColorListClass {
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
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Colors);
        (&raw mut (*this).Style).write(ColorListClass_SelectEnum_SELECT_NONE);
        (&raw mut (*this).SelectColor).write(-1_i32);
    }
}
impl DefaultConstructibleUnsafe for ColorListClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Colors);
        (&raw mut (*this).Style).write(ColorListClass_SelectEnum_SELECT_NONE);
        (&raw mut (*this).SelectColor).write(-1_i32);
    }
}
impl Default for ColorListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ColorListClass = <ColorListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GaugeClass {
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
        (&raw mut (*this).MaxValue).write(255);
        (&raw mut (*this).CurValue).write(0);
        (&raw mut (*this).IsColorized).write(0_u32);
    }
    pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return (*this).CurValue;
    }
}
impl DefaultConstructibleUnsafe for GaugeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MaxValue).write(0);
        (&raw mut (*this).CurValue).write(0);
        (&raw mut (*this).IsColorized).write(0_u32);
    }
}
impl Default for GaugeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GaugeClass = <GaugeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TimerClass {
    pub Now: i32,
}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Now).write(0);
    }
}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = <TimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CountDownTimerClass {
    pub DelayTime: i32,
    pub Started: i32,
    pub ActiveFlag: i32,
}
impl CountDownTimerClass {
    pub unsafe fn construct_1(this: *mut Self, mut timer: i32, mut set: i32, mut on: i32) {
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).Started)
            .write((*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)).Now);
        (&raw mut (*this).ActiveFlag).write(if (on != 0) { 1 } else { 0 });
    }
}
impl DefaultConstructibleUnsafe for CountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).DelayTime).write(0);
        (&raw mut (*this).Started).write(0);
        (&raw mut (*this).ActiveFlag).write(0);
    }
}
impl Default for CountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CountDownTimerClass = <CountDownTimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(320);
        (&raw mut (*this).Height).write(200);
        (&raw mut (*this).FillCalls).write(0);
        (&raw mut (*this).FillX0).write(0);
        (&raw mut (*this).FillY0).write(0);
        (&raw mut (*this).FillX1).write(0);
        (&raw mut (*this).FillY1).write(0);
        (&raw mut (*this).FillColor).write(0);
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AllSurfacesClass {
    pub SurfacesRestored: i32,
}
impl DefaultConstructibleUnsafe for AllSurfacesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(0);
    }
}
impl Default for AllSurfacesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WWKeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl DefaultConstructibleUnsafe for WWKeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MouseQX).write(0);
        (&raw mut (*this).MouseQY).write(0);
    }
}
impl Default for WWKeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWKeyboardClass = <WWKeyboardClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
    pub ResponseTimeScript: u32,
    pub CreateResult: bool,
    pub CreateCalls: i32,
    pub LastCreateID: i32,
    pub LastCreateName: [libc::c_char; 64],
    pub DeleteCalls: i32,
    pub LastDeleteID: i32,
    pub ConnNameBuf: [libc::c_char; 64],
    pub GetCalls: i32,
}
impl DefaultConstructibleUnsafe for IPXManagerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).InitResult).write(1);
        (&raw mut (*this).ServiceCalls).write(0);
        (&raw mut (*this).SendCalls).write(0);
        (&raw mut (*this).LastAck).write(0);
        (&raw mut (*this).LastLen).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).LastSent);
        (&raw mut (*this).TimingRetry).write(0);
        (&raw mut (*this).TimingMaxRetries).write(0);
        (&raw mut (*this).TimingTimeout).write(0);
        (&raw mut (*this).BridgeNetNum).write([0_u8; 4]);
        (&raw mut (*this).NumSendScript).write(0);
        (&raw mut (*this).ResponseTimeScript).write(0_u32);
        (&raw mut (*this).CreateResult).write(true);
        (&raw mut (*this).CreateCalls).write(0);
        (&raw mut (*this).LastCreateID).write(0);
        (&raw mut (*this).LastCreateName).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).DeleteCalls).write(0);
        (&raw mut (*this).LastDeleteID).write(0);
        (&raw mut (*this).ConnNameBuf).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).GetCalls).write(0);
        {
            let mut __tmp_13 = { ((*this).BridgeNetNum.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_13 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 4]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_13
        };
        {
            let mut __tmp_14 =
                { ((&mut (*this).LastSent as *mut GlobalPacketType) as *mut ::libc::c_void) };
            let byte_0 = __tmp_14 as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_14
        };
        (*this).LastCreateName[(0) as usize] = (0 as libc::c_char);
        (*this).ConnNameBuf[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for IPXManagerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXManagerClass = <IPXManagerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TcpipManagerClass {
    pub Connected: i32,
}
impl DefaultConstructibleUnsafe for TcpipManagerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Connected).write(0);
    }
}
impl Default for TcpipManagerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TcpipManagerClass = <TcpipManagerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DDEServerClass {
    pub GameInfo: *mut libc::c_char,
    pub GameInfoLength: i32,
}
impl DefaultConstructibleUnsafe for DDEServerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GameInfo).write(std::ptr::null_mut());
        (&raw mut (*this).GameInfoLength).write(0);
    }
}
impl Default for DDEServerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DDEServerClass = <DDEServerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub IsHuman: u32,
    pub IsStarted: u32,
    pub HouseID: HousesType,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsHuman).write(0_u32);
        (&raw mut (*this).IsStarted).write(0_u32);
        (&raw mut (*this).HouseID).write(HousesType_HOUSE_NONE);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct EventClass {
    pub Opaque: [libc::c_char; 64],
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            EventClass {
                Opaque: [(0 as libc::c_char); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GameOptionsClass {
    pub GameSpeed: u32,
}
impl DefaultConstructibleUnsafe for GameOptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GameSpeed).write(0_u32);
    }
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub FlagRedrawCalls: i32,
    pub LastForced: i32,
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FlagRedrawCalls).write(0);
        (&raw mut (*this).LastForced).write(0);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TextLabelClass {
    pub Text: [libc::c_char; 256],
    pub UserData: i32,
}
impl DefaultConstructibleUnsafe for TextLabelClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Text).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).UserData).write(0);
        {
            let mut __tmp_15 = { ((*this).Text.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_15 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 256]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_15
        };
    }
}
impl Default for TextLabelClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TextLabelClass = <TextLabelClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MessageListClass {
    pub InitCalls: i32,
    pub InitX: i32,
    pub InitY: i32,
    pub InitMaxMsg: i32,
    pub InitMaxChars: i32,
    pub InitHeight: i32,
    pub AddMessageCalls: i32,
    pub LastMessage: [libc::c_char; 256],
    pub LastColor: i32,
    pub LastTimeout: i32,
    pub LastMagic: u16,
    pub LastCRC: u16,
    pub AddEditCalls: i32,
    pub ManageCalls: i32,
    pub InputCalls: i32,
    pub DrawCalls: i32,
    pub EditStorage: [libc::c_char; 256],
    pub EditInitPos: i32,
    pub EditCurPos: i32,
    pub Editing: i32,
    pub PendingRemove: i32,
    pub MaxChars: i32,
}
impl DefaultConstructibleUnsafe for MessageListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).InitCalls).write(0);
        (&raw mut (*this).InitX).write(0);
        (&raw mut (*this).InitY).write(0);
        (&raw mut (*this).InitMaxMsg).write(0);
        (&raw mut (*this).InitMaxChars).write(0);
        (&raw mut (*this).InitHeight).write(0);
        (&raw mut (*this).AddMessageCalls).write(0);
        (&raw mut (*this).LastMessage).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).LastColor).write(0);
        (&raw mut (*this).LastTimeout).write(0);
        (&raw mut (*this).LastMagic).write(0_u16);
        (&raw mut (*this).LastCRC).write(0_u16);
        (&raw mut (*this).AddEditCalls).write(0);
        (&raw mut (*this).ManageCalls).write(0);
        (&raw mut (*this).InputCalls).write(0);
        (&raw mut (*this).DrawCalls).write(0);
        (&raw mut (*this).EditStorage).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).EditInitPos).write(0);
        (&raw mut (*this).EditCurPos).write(0);
        (&raw mut (*this).Editing).write(0);
        (&raw mut (*this).PendingRemove).write(0);
        (&raw mut (*this).MaxChars).write(0);
        (*this).LastMessage[(0) as usize] = (0 as libc::c_char);
        (*this).EditStorage[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for MessageListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MessageListClass = <MessageListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCMessageBox {}
impl DefaultConstructibleUnsafe for CCMessageBox {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = <CCMessageBox>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_84 = u32;
pub const anon_84_COMMAND_AND_CONQUER: anon_84 = 43521;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct IPXGlobalConnClass {}
pub static mut Stub_CallBackCalls_85: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Call_Back_116() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CallBackCalls_85)).postfix_inc();
}
pub static mut InputQueue_117: std::cell::LazyCell<[i32; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 256] });
pub static mut InputHead_118: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut InputTail_119: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Stub_PushKey_120(mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_117))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_119)) % (256)) as usize] = key;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_119)).postfix_inc();
}
pub unsafe fn Stub_ClearKeys_121() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_118)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_119)) = 0;
}
pub static mut GlobalQueue_122: std::cell::LazyCell<[GlobalPacketType; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: GlobalPacketType = <GlobalPacketType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut GlobalAddrQueue_123: std::cell::LazyCell<[IPXAddressClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut GlobalHead_124: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut GlobalTail_125: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Stub_PushGlobalPacket_126(
    packet: *const GlobalPacketType,
    address: *const IPXAddressClass,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalQueue_122))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalTail_125)) % (64)) as usize] =
        (*packet);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalAddrQueue_123))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalTail_125)) % (64)) as usize] =
        (*address);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalTail_125)).postfix_inc();
}
pub unsafe fn Stub_ClearGlobalPackets_127() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalHead_124)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalTail_125)) = 0;
}
pub unsafe fn Stub_PendingGlobalPackets_128() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalTail_125))
        - (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalHead_124)));
}
pub static mut Stub_VersionValue_86: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut Stub_ReadSettingsCalls_87: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_WriteSettingsCalls_88: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_SpawnWChatResult_89: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_SendDDECalls_90: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_SendDDEResult_91: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut Stub_MessageBoxCalls_92: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LastMessageBoxText_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LastMessageBoxCaption_94: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_DebugStringCalls_95: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LastDebugString_96: std::cell::LazyCell<[libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 256] });
pub static mut Stub_TextPrintCalls_97: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LastPrintText_98: std::cell::LazyCell<[libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 256] });
pub static mut Stub_LastPrintX_99: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LastPrintY_100: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LastPrintFore_101: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LastPrintBack_102: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LastPrintFlags_103: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { 0_u16 });
pub static mut Stub_DialogBoxCalls_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_DrawBoxCalls_105: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_LoadTitleCalls_106: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_SetPaletteCalls_107: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_BlitCalls_108: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_MouseState_109: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_ShowMouseCalls_110: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_HideMouseCalls_111: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_FocusChecks_112: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_FocusAfterChecks_113: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut Stub_ShowWindowCalls_114: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut TheirProcessTime_74: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 5] });
pub static mut BuildLevel_75: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Seed_76: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut CustomSeed_77: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerMax_78: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 6 });
pub static mut GameStatisticsPacketSent_79: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Stub_SetForegroundCalls_115: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut PaletteStorage_129: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
pub static mut Ipx_29: std::cell::LazyCell<IPXManagerClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: IPXManagerClass = <IPXManagerClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Winsock_30: std::cell::LazyCell<TcpipManagerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TcpipManagerClass = <TcpipManagerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut DDEServer_32: std::cell::LazyCell<DDEServerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DDEServerClass = <DDEServerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TickCount_17: std::cell::LazyCell<TimerClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TimerClass = <TimerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Special_36: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SpecialClass = <SpecialClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Options_33: std::cell::LazyCell<GameOptionsClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GameOptionsClass = <GameOptionsClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_34: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Messages_35: std::cell::LazyCell<MessageListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: MessageListClass = <MessageListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_18: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_19: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPage_20: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18))
            as *mut GraphicViewPortClass)
    });
pub static mut AllSurfaces_21: std::cell::LazyCell<AllSurfacesClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: AllSurfacesClass = <AllSurfacesClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Palette_22: std::cell::LazyCell<*mut u8> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteStorage_129)).as_mut_ptr()
});
pub static mut KeyboardStorage_130: std::cell::LazyCell<WWKeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: WWKeyboardClass = <WWKeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut _Kbd_25: std::cell::LazyCell<*mut WWKeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardStorage_130))
            as *mut WWKeyboardClass)
    });
pub static mut GameInFocus_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut InMainLoop_27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut MainWindow_28: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GameToPlay_37: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Scenario_38: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ScenarioIdx_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut IsV107_40: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
pub static mut NetOpen_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut NetStealth_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut IsBridge_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut BridgeNet_44: std::cell::LazyCell<IPXAddressClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MetaPacket_45: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut MetaSize_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut GPacket_47: std::cell::LazyCell<GlobalPacketType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GlobalPacketType = <GlobalPacketType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GPacketlen_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut GAddress_49: std::cell::LazyCell<IPXAddressClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GProductID_50: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { 0_u16 });
pub static mut MPlayerName_51: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 12] });
pub static mut MPlayerGameName_52: std::cell::LazyCell<[libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 12] });
pub static mut MPlayerNames_53: std::cell::LazyCell<[[libc::c_char; 12]; 6]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 12]; 6] });
pub static mut MPlayerID_54: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 6] });
pub static mut MPlayerHouses_55: std::cell::LazyCell<[HousesType; 6]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 6] });
pub static mut MPlayerCount_56: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerLocalID_57: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 0_u8 });
pub static mut MPlayerColorIdx_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerPrefColor_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerHouse_60: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_GOOD });
pub static mut MPlayerBases_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerCredits_62: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerTiberium_63: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerGoodies_64: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerGhosts_65: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerSolo_66: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut MPlayerUnitCount_67: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 10 });
pub static mut MPlayerMaxAhead_68: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 3_u32 });
pub static mut MPlayerCountMin_69: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [1, 0] });
pub static mut MPlayerCountMax_70: std::cell::LazyCell<[i32; 2]> =
    std::cell::LazyCell::new(|| unsafe { [50, 12] });
pub static mut MPlayerGColors_72: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [5, 127, 135, 26, 4, 202] });
pub static mut MPlayerTColors_71: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (anon_1_CC_GDI_COLOR as i32),
            (anon_1_CC_NOD_COLOR as i32),
            (anon_1_CC_BLUE_GREEN as i32),
            (anon_1_CC_ORANGE as i32),
            (anon_1_CC_GREEN as i32),
            (anon_1_CC_BLUE_GREY as i32),
        ]
    });
pub static mut ColorUsed_73: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 6] });
pub static mut Games_80: std::cell::LazyCell<DynamicVectorClass_NodeNameType_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                <DynamicVectorClass_NodeNameType_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Players_81: std::cell::LazyCell<DynamicVectorClass_NodeNameType_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_NodeNameType_ptr_ =
                <DynamicVectorClass_NodeNameType_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MPlayerScenarios_82: std::cell::LazyCell<DynamicVectorClass_char_ptr_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_char_ptr_ = <DynamicVectorClass_char_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut MPlayerFilenum_83: std::cell::LazyCell<DynamicVectorClass_int_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DynamicVectorClass_int_ = <DynamicVectorClass_int_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HousePool_131: std::cell::LazyCell<[HouseClass; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub unsafe fn Stub_SetTick_132(mut now: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)).Now = now;
}
pub unsafe fn Stub_SetMouseState_133(mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseState_109)) = count;
}
pub unsafe fn Stub_SetFocusAfterChecks_134(mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FocusAfterChecks_113)) = count;
}
pub unsafe fn Stub_ResetAll_135() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_118)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_119)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalHead_124)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalTail_125)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadSettingsCalls_87)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_WriteSettingsCalls_88)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SpawnWChatResult_89)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SendDDECalls_90)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SendDDEResult_91)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MessageBoxCalls_92)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastMessageBoxText_93)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastMessageBoxCaption_94)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DebugStringCalls_95)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastDebugString_96))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TextPrintCalls_97)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintText_98))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintX_99)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintY_100)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintFore_101)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintBack_102)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintFlags_103)) = 0_u16;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DialogBoxCalls_104)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawBoxCalls_105)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LoadTitleCalls_106)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetPaletteCalls_107)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_BlitCalls_108)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseState_109)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShowMouseCalls_110)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_HideMouseCalls_111)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FocusChecks_112)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FocusAfterChecks_113)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CallBackCalls_85)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShowWindowCalls_114)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetForegroundCalls_115)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)).Now = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).InitResult = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).ServiceCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).SendCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).LastAck = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).LastLen = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).TimingRetry = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).TimingMaxRetries = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).TimingTimeout = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).NumSendScript = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).ResponseTimeScript = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).CreateResult = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).CreateCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).LastCreateID = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).LastCreateName[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).DeleteCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).LastDeleteID = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)).GetCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_30)).Connected = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_26)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_27)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_37)) = GameEnum_GAME_NORMAL;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_38)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_40)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetaPacket_45)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetaSize_46)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_50)) = 0_u16;
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            as *mut GlobalPacketType) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            as *mut GlobalPacketType) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49))
            as *mut IPXAddressClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<IPXAddressClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49))
            as *mut IPXAddressClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
            as *mut IPXAddressClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<IPXAddressClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
            as *mut IPXAddressClass) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))[(0) as usize] =
        (0 as libc::c_char);
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[libc::c_char; 12]; 6]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 6]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_55))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HousesType; 6]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_55)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57)) = 0_u8;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerPrefColor_59)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) = HousesType_HOUSE_GOOD;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerSolo_66)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67)) = 10;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_68)) = 3_u32;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 6]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_74))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 5]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_74)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_76)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CustomSeed_77)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_78)) = 6;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_79)) = false;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HousePool_131)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 10]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HousePool_131)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePool_131))[(i) as usize]
                    .HouseID = ((i) as HousesType);
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_33)).GameSpeed = 0_u32;
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36))
            as *mut SpecialClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SpecialClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36))
            as *mut SpecialClass) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_34)).FlagRedrawCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_34)).LastForced = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)) = {
        let mut __v: MessageListClass = <MessageListClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    (unsafe {
        DynamicVectorClass_NodeNameType_ptr_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
        )
    });
    (unsafe {
        DynamicVectorClass_NodeNameType_ptr_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
        )
    });
    (unsafe {
        DynamicVectorClass_char_ptr_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScenarios_82)),
        )
    });
    (unsafe {
        DynamicVectorClass_int_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerFilenum_83)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18))
            as *mut GraphicViewPortClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored = 0;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_25))).MouseQX = 0;
    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_25))).MouseQY = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_VersionValue_86)) = 2;
}
impl IPXAddressClass {}
impl IPXAddressClass {
    pub unsafe fn Set_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_16 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_17 = { (net as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_17, __tmp_16, 4_usize)
            }
            __tmp_16
        };
        {
            let mut __tmp_18 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_19 = { (node as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, 6_usize)
            }
            __tmp_18
        };
    }
}
impl IPXAddressClass {
    pub unsafe fn Get_Address(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_20 = { (net as *mut ::libc::c_void) };
            let mut __tmp_21 = { ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_21, __tmp_20, 4_usize)
            }
            __tmp_20
        };
        {
            let mut __tmp_22 = { (node as *mut ::libc::c_void) };
            let mut __tmp_23 = { ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_23, __tmp_22, 6_usize)
            }
            __tmp_22
        };
    }
}
impl IPXAddressClass {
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
impl IPXAddressClass {
    pub unsafe fn operator_eq(this: *const Self, addr: *const IPXAddressClass) -> i32 {
        return (((!({
            let sa = core::slice::from_raw_parts(
                ((*this).NetworkNumber.as_ptr() as *const ::libc::c_void) as *const u8,
                4_usize,
            );
            let sb = core::slice::from_raw_parts(
                ((*addr).NetworkNumber.as_ptr() as *const ::libc::c_void) as *const u8,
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
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_ptr() as *const ::libc::c_void) as *const u8,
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
}
impl IPXAddressClass {
    pub unsafe fn operator_ne(this: *const Self, addr: *const IPXAddressClass) -> i32 {
        return (!((unsafe { IPXAddressClass::operator_eq(&raw const (*this), addr) }) != 0)
            as i32);
    }
}
impl GadgetClass {}
impl GadgetClass {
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
}
impl GadgetClass {
    pub unsafe fn Add_Head(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        (*object).Next = this;
        (*object).Prev = std::ptr::null_mut();
        if !((*this).Prev).is_null() {
            (*(*this).Prev).Next = (object);
        }
        (*this).Prev = (object);
        return object;
    }
}
impl GadgetClass {
    pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
}
impl GadgetClass {
    pub unsafe fn Get_Prev(this: *const Self) -> *mut GadgetClass {
        return (*this).Prev;
    }
}
impl GadgetClass {
    pub unsafe fn Zap(this: *mut Self) {
        (unsafe { GadgetClass::Remove(this) });
    }
}
impl GadgetClass {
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
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_118))
            >= (*std::cell::LazyCell::force_mut(&mut *&raw mut InputTail_119)))
        {
            return (anon_3_KN_NONE as i32);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut InputQueue_117))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut InputHead_118)).postfix_inc())
                as usize] as i32);
    }
}
impl GadgetClass {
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
}
impl GadgetClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        (*this).IsToRepaint = 0_u32;
        return 0;
    }
}
impl GadgetClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = 1_u32;
        (*this).CNC_FlagRedrawCalls.postfix_inc();
    }
}
impl GadgetClass {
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
}
impl GadgetClass {
    pub unsafe fn Clear_Focus(this: *mut Self) {}
}
impl GadgetClass {
    pub unsafe fn Set_Focus(this: *mut Self) {}
}
impl GadgetClass {
    pub unsafe fn Has_Focus(this: *mut Self) -> bool {
        return false;
    }
}
impl GadgetClass {
    pub unsafe fn Disable(this: *mut Self) {
        (*this).IsDisabled = 1_u32;
    }
}
impl GadgetClass {
    pub unsafe fn Enable(this: *mut Self) {
        (*this).IsDisabled = 0_u32;
    }
}
impl ControlClass {}
impl ToggleClass {}
impl ToggleClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = 1_u32;
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = 0_u32;
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text_4(this: *mut Self, mut text: *const libc::c_char, mut resize: bool) {
        (*this).String = text;
        (*this).TextID = 0;
    }
}
impl TextButtonClass {
    pub unsafe fn Set_Text_5(this: *mut Self, mut text: i32, mut resize: bool) {
        (*this).TextID = text;
        (*this).String = (unsafe { Text_String_16(text) });
    }
}
impl EditClass {}
impl EditClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: *mut libc::c_char, mut max_len: i32) {
        (*this).String = text;
        (*this).MaxLength = max_len;
        (*this).Length = if !((*this).String).is_null() {
            ((libc::strlen(((*this).String).cast_const())) as i32)
        } else {
            0
        };
        if (((*this).Length) > ((*this).MaxLength)) {
            (*this).Length = (*this).MaxLength;
        }
    }
}
impl ListClass {}
impl ListClass {
    pub unsafe fn Add_Item_3(this: *mut Self, mut text: *const libc::c_char) -> i32 {
        if !(!(text).is_null()) {
            return (((*this).ItemCount) - (1));
        }
        if (((*this).ItemCount) >= (64)) {
            return (((*this).ItemCount) - (1));
        }
        (*this).Items[((*this).ItemCount) as usize] = text;
        (*this).ItemCount.postfix_inc();
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        return (((*this).ItemCount) - (1));
    }
}
impl ListClass {
    pub unsafe fn Add_Item_4(this: *mut Self, mut text: i32) -> i32 {
        return (unsafe { ListClass::Add_Item_3(this, (unsafe { Text_String_16(text) })) });
    }
}
impl ListClass {
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        return (*this).SelectedIndex;
    }
}
impl ListClass {
    pub unsafe fn Current_Item(this: *mut Self) -> *const libc::c_char {
        if (((*this).SelectedIndex) < (0)) || (((*this).SelectedIndex) >= ((*this).ItemCount)) {
            return std::ptr::null();
        }
        return (*this).Items[((*this).SelectedIndex) as usize];
    }
}
impl ListClass {
    pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const libc::c_char {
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
}
impl ListClass {
    pub unsafe fn Remove_Item(this: *mut Self, mut text: *const libc::c_char) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ItemCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (text)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while (((j) + (1)) < ((*this).ItemCount)) {
                                'for_body: {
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
}
impl ListClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        if ((index) < ((*this).ItemCount)) {
            (*this).SelectedIndex = index;
        }
    }
}
impl ListClass {
    pub unsafe fn Set_Tabs(this: *mut Self, mut tabs: *const i32) {
        (*this).Tabs = tabs;
    }
}
impl ListClass {
    pub unsafe fn Set_View_Index(this: *mut Self, mut index: i32) -> i32 {
        return (*this).SelectedIndex;
    }
}
impl ColorListClass {}
impl ColorListClass {
    pub unsafe fn Add_Item_3(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut color: libc::c_char,
    ) -> i32 {
        let mut index: i32 = (unsafe { ListClass::Add_Item_3(this, text) });
        if ((index) >= (0)) {
            (unsafe { DynamicVectorClass_char_::Add(&raw mut (*this).Colors, color) });
        }
        return index;
    }
}
impl ColorListClass {
    pub unsafe fn Add_Item_4(this: *mut Self, mut text: i32, mut color: libc::c_char) -> i32 {
        return (unsafe {
            ColorListClass::Add_Item_3(this, (unsafe { Text_String_16(text) }), color)
        });
    }
}
impl ColorListClass {
    pub unsafe fn Remove_Item(this: *mut Self, mut text: *const libc::c_char) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ItemCount)) {
                'for_body: {
                    if (((*this).Items[(i) as usize]) == (text)) {
                        (unsafe { DynamicVectorClass_char_::Delete_6(&raw mut (*this).Colors, i) });
                        (unsafe { ListClass::Remove_Item(this, text) });
                        return;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl ColorListClass {
    pub unsafe fn Set_Selected_Style(
        this: *mut Self,
        mut style: ColorListClass_SelectEnum,
        mut color: i32,
    ) {
        (*this).Style = style;
        (*this).SelectColor = color;
    }
}
impl GaugeClass {}
impl GaugeClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        let mut old: i32 = (*this).MaxValue;
        (*this).MaxValue = value;
        if (((*this).CurValue) > ((*this).MaxValue)) {
            (*this).CurValue = (*this).MaxValue;
        }
        return old;
    }
}
impl GaugeClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        let mut old: i32 = (*this).CurValue;
        (*this).CurValue = (unsafe { Bound_136(value, 0, (*this).MaxValue) });
        return old;
    }
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        return (*this).Now;
    }
}
impl TimerClass {
    pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).Now = value;
        return (*this).Now;
    }
}
impl CountDownTimerClass {}
impl CountDownTimerClass {
    pub unsafe fn Set(this: *mut Self, mut set: i32, mut start: i32) -> i32 {
        (*this).DelayTime = set;
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)).Now;
        (*this).ActiveFlag = 1;
        return (*this).DelayTime;
    }
}
impl CountDownTimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - (((*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)).Now)
                - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return remain;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
}
impl GraphicViewPortClass {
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
    mut text: *const libc::c_char,
    mut x: u32,
    mut y: u32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TextPrintCalls_97)).postfix_inc();
    (unsafe {
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintText_98)).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize);
        strncpy_138(
            ___dest,
            if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            },
            ___n,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintText_98))
        [((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintX_99)) = (x as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintY_100)) = (y as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintFore_101)) = (fore as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintBack_102)) = (back as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastPrintFlags_103)) = flag;
}
pub unsafe fn Fancy_Text_Print_139(
    mut text: *const libc::c_char,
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DialogBoxCalls_104)).postfix_inc();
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawBoxCalls_105)).postfix_inc();
}
pub unsafe fn Format_Window_String_144(
    mut string: *mut libc::c_char,
    mut maxlinelen: i32,
    width: *mut i32,
    height: *mut i32,
) -> i32 {
    (*width) = ((unsafe { String_Pixel_Width_145((string).cast_const()) }) as i32);
    (*height) = 6;
    return 0;
}
pub unsafe fn Load_Title_Screen_146(
    mut name: *mut libc::c_char,
    mut video_page: *mut GraphicViewPortClass,
    mut palette: *mut u8,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LoadTitleCalls_106)).postfix_inc();
}
pub unsafe fn Blit_Hid_Page_To_Seen_Buff_147() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_BlitCalls_108)).postfix_inc();
}
pub unsafe fn Set_Palette_148(mut palette: *mut u8) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetPaletteCalls_107)).postfix_inc();
}
pub unsafe fn Set_Logic_Page_149(page: *mut GraphicViewPortClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20)) = (page);
}
pub unsafe fn Hires_Retrieve_150(mut name: *mut libc::c_char) -> *const ::libc::c_void {
    let mut slot: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut storage_151))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut next_152)) % (16)) as usize]
        .as_mut_ptr();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut next_152)).postfix_inc();
    (unsafe {
        strncpy_138(
            slot,
            if !(name).is_null() {
                (name).cast_const()
            } else {
                c"".as_ptr()
            },
            (::std::mem::size_of::<[libc::c_char; 32]>() as usize).wrapping_sub(1_usize),
        )
    });
    (*slot.offset(
        ((::std::mem::size_of::<[libc::c_char; 32]>() as usize).wrapping_sub(1_usize)) as isize,
    )) = (0 as libc::c_char);
    return (slot as *const ::libc::c_void);
}
static mut storage_151: std::cell::LazyCell<[[libc::c_char; 32]; 16]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 32]; 16] });
static mut next_152: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn String_Pixel_Width_145(mut string: *const libc::c_char) -> u32 {
    return if !(string).is_null() {
        ((libc::strlen(string)) as u32).wrapping_mul((6_u32 as u32))
    } else {
        0_u32
    };
}
pub unsafe fn Text_String_16(mut string: i32) -> *const libc::c_char {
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
                    libc::snprintf(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut buf_153)).as_mut_ptr()
                            as *mut libc::c_char,
                        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                        c"TXT%d".as_ptr() as *const libc::c_char,
                        (string),
                    )
                });
                return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buf_153)).as_mut_ptr())
                    .cast_const();
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
static mut buf_153: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub unsafe fn Show_Mouse_154() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShowMouseCalls_110)).postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseState_109)) > (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseState_109)).postfix_dec();
    }
}
pub unsafe fn Hide_Mouse_155() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_HideMouseCalls_111)).postfix_inc();
}
pub unsafe fn Get_Mouse_State_156() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MouseState_109));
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
pub unsafe fn strupr_157(mut str: *mut libc::c_char) -> *mut libc::c_char {
    {
        let mut p: *mut libc::c_char = str;
        'loop_: while (!(p).is_null()) && ((*p) != 0) {
            'for_body: {
                if (((*p) as i32) >= (('a' as libc::c_char) as i32))
                    && (((*p) as i32) <= (('z' as libc::c_char) as i32))
                {
                    (*p) = (((((*p) as i32) - (('a' as libc::c_char) as i32))
                        + (('A' as libc::c_char) as i32))
                        as libc::c_char);
                }
            }
            p.postfix_inc();
        }
    }
    return str;
}
pub unsafe fn stricmp_158(mut first: *const libc::c_char, mut second: *const libc::c_char) -> i32 {
    if (!(!(first).is_null())) || (!(!(second).is_null())) {
        return if ((first) == (second)) { 0 } else { -1_i32 };
    }
    'loop_: while ((*first) != 0) && ((*second) != 0) {
        let mut a: libc::c_char = (*first);
        let mut b: libc::c_char = (*second);
        if ((a as i32) >= (('a' as libc::c_char) as i32))
            && ((a as i32) <= (('z' as libc::c_char) as i32))
        {
            a = ((((a as i32) - (('a' as libc::c_char) as i32)) + (('A' as libc::c_char) as i32))
                as libc::c_char);
        }
        if ((b as i32) >= (('a' as libc::c_char) as i32))
            && ((b as i32) <= (('z' as libc::c_char) as i32))
        {
            b = ((((b as i32) - (('a' as libc::c_char) as i32)) + (('A' as libc::c_char) as i32))
                as libc::c_char);
        }
        if ((a as i32) != (b as i32)) {
            return ((a as i32) - (b as i32));
        }
        first.postfix_inc();
        second.postfix_inc();
    }
    return (((*first) as i32) - ((*second) as i32));
}
pub unsafe fn Calculate_CRC_159(mut buffer: *mut ::libc::c_void, mut length: i32) -> i32 {
    let mut crc: u32 = 0_u32;
    let mut p: *const u8 = (buffer as *const u8);
    let mut words: i32 = ((length) / (4));
    {
        let mut i: i32 = 0;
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
    let mut rest: i32 = ((length) & (3));
    if (rest != 0) {
        let mut word: u32 = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (rest)) {
                'for_body: {
                    word |= (((*p.offset((i) as isize)) as u32) << ((8) * (i)));
                }
                i.postfix_inc();
            }
        }
        crc = (((crc) << (1)) | ((crc) >> (31)));
        crc = (crc).wrapping_add(word);
    }
    return (crc as i32);
}
pub unsafe fn Add_CRC_160(mut crc: *mut u32, mut val: u32) {
    let mut hibit: i32 = 0_i32;
    if ((((*crc) as u64) & (2147483648_u64)) != 0) {
        hibit = 1;
    } else {
        hibit = 0;
    }
    (*crc) = ((((((*crc).wrapping_mul(2_u32)).wrapping_add(val)).wrapping_add((hibit as u32)))
        as u32) as u32);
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
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_VersionValue_86));
}
pub unsafe fn CCDebugString_164(mut string: *mut libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DebugStringCalls_95)).postfix_inc();
    (unsafe {
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastDebugString_96)).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize);
        strncpy_138(
            ___dest,
            if !(string).is_null() {
                (string).cast_const()
            } else {
                c"".as_ptr()
            },
            ___n,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastDebugString_96))
        [((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
        (0 as libc::c_char);
}
pub unsafe fn Read_MultiPlayer_Settings_165() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadSettingsCalls_87)).postfix_inc();
}
pub unsafe fn Write_MultiPlayer_Settings_166() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_WriteSettingsCalls_88)).postfix_inc();
}
pub unsafe fn Spawn_WChat_167(mut can_launch: bool) -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SpawnWChatResult_89)) != (0));
}
impl Keyboard {
    pub unsafe fn Check() -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FocusChecks_112)).postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FocusAfterChecks_113)) > (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FocusAfterChecks_113))
                .postfix_dec();
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FocusAfterChecks_113)) == (0))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_26)) = true;
            }
        }
        return (anon_3_KN_NONE as i32);
    }
}
impl Keyboard {
    pub unsafe fn Get() -> i32 {
        return (anon_3_KN_NONE as i32);
    }
}
impl Keyboard {
    pub unsafe fn Clear() {}
}
pub unsafe fn ShowWindow_168(mut hwnd: *mut ::libc::c_void, mut cmd: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ShowWindowCalls_114)).postfix_inc();
    return 1;
}
pub unsafe fn SetForegroundWindow_169(mut hwnd: *mut ::libc::c_void) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetForegroundCalls_115)).postfix_inc();
    return 1;
}
impl IPXManagerClass {
    pub unsafe fn Init(this: *mut Self) -> i32 {
        return (*this).InitResult;
    }
}
impl IPXManagerClass {
    pub unsafe fn Is_IPX(this: *mut Self) -> i32 {
        return (*this).InitResult;
    }
}
impl IPXManagerClass {
    pub unsafe fn Set_Timing(
        this: *mut Self,
        mut retrydelta: u32,
        mut maxretries: u32,
        mut timeout: u32,
    ) {
        (*this).TimingRetry = (retrydelta as i32);
        (*this).TimingMaxRetries = (maxretries as i32);
        (*this).TimingTimeout = (timeout as i32);
    }
}
impl IPXManagerClass {
    pub unsafe fn Set_Bridge(this: *mut Self, mut bridge: *mut u8) {
        {
            let mut __tmp_24 = { ((*this).BridgeNetNum.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_25 = { (bridge as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_25, __tmp_24, 4_usize)
            }
            __tmp_24
        };
    }
}
impl IPXManagerClass {
    pub unsafe fn Create_Connection(
        this: *mut Self,
        mut id: i32,
        mut name: *mut libc::c_char,
        mut address: *mut IPXAddressClass,
    ) -> bool {
        (*this).CreateCalls.postfix_inc();
        (*this).LastCreateID = id;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).LastCreateName.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
            strncpy_138(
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
            [((::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            (0 as libc::c_char);
        return (*this).CreateResult;
    }
}
impl IPXManagerClass {
    pub unsafe fn Delete_Connection(this: *mut Self, mut id: i32) -> bool {
        (*this).DeleteCalls.postfix_inc();
        (*this).LastDeleteID = id;
        return true;
    }
}
impl IPXManagerClass {
    pub unsafe fn Num_Connections(this: *mut Self) -> i32 {
        return 0;
    }
}
impl IPXManagerClass {
    pub unsafe fn Connection_ID(this: *mut Self, mut index: i32) -> i32 {
        return index;
    }
}
impl IPXManagerClass {
    pub unsafe fn Connection_Name(this: *mut Self, mut id: i32) -> *mut libc::c_char {
        (unsafe {
            libc::snprintf(
                (*this).ConnNameBuf.as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
                c"CONN%d".as_ptr() as *const libc::c_char,
                (id),
            )
        });
        return (*this).ConnNameBuf.as_mut_ptr();
    }
}
impl IPXManagerClass {
    pub unsafe fn Connection_Address(this: *mut Self, mut id: i32) -> *mut IPXAddressClass {
        return std::ptr::null_mut();
    }
}
impl IPXManagerClass {
    pub unsafe fn Connection_Index(this: *mut Self, mut id: i32) -> i32 {
        return id;
    }
}
impl IPXManagerClass {
    pub unsafe fn Send_Global_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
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
                    { ((&mut (*this).LastSent as *mut GlobalPacketType) as *mut ::libc::c_void) };
                let byte_0 = __tmp_26 as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_26
            };
            if (!(buf).is_null()) && ((buflen) > (0)) {
                {
                    let mut __tmp_27 = {
                        ((&mut (*this).LastSent as *mut GlobalPacketType) as *mut ::libc::c_void)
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
}
impl IPXManagerClass {
    pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut address: *mut IPXAddressClass,
        mut product_id: *mut u16,
    ) -> i32 {
        (*this).GetCalls.postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalHead_124))
            >= (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalTail_125)))
        {
            return 0;
        }
        let mut packet: GlobalPacketType =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalQueue_122))
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalHead_124)) % (64))
                    as usize];
        let mut addr: IPXAddressClass =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalAddrQueue_123))
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalHead_124)) % (64))
                    as usize];
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GlobalHead_124)).postfix_inc();
        if !(buf).is_null() {
            {
                let mut __tmp_30 =
                    { ((&mut packet as *mut GlobalPacketType) as *const ::libc::c_void) };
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
}
impl IPXManagerClass {
    pub unsafe fn Service(this: *mut Self) -> i32 {
        (*this).ServiceCalls.postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17))
            .Now
            .postfix_inc();
        return 0;
    }
}
impl IPXManagerClass {
    pub unsafe fn Global_Num_Send(this: *mut Self) -> i32 {
        return (*this).NumSendScript;
    }
}
impl IPXManagerClass {
    pub unsafe fn Global_Num_Receive(this: *mut Self) -> i32 {
        return (unsafe { Stub_PendingGlobalPackets_128() });
    }
}
impl IPXManagerClass {
    pub unsafe fn Global_Response_Time(this: *mut Self) -> u32 {
        return (*this).ResponseTimeScript;
    }
}
impl IPXManagerClass {
    pub unsafe fn Configure_Debug(
        this: *mut Self,
        mut index: i32,
        mut offset: i32,
        mut size: i32,
        mut names: *mut *mut libc::c_char,
        mut maxnames: i32,
    ) {
    }
}
impl IPXManagerClass {
    pub unsafe fn Mono_Debug_Print(this: *mut Self, mut index: i32, mut refresh: i32) {}
}
impl TcpipManagerClass {
    pub unsafe fn Get_Connected(this: *mut Self) -> i32 {
        return (*this).Connected;
    }
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> *mut libc::c_char {
        return (*this).GameInfo;
    }
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info_Length(this: *mut Self) -> i32 {
        return (*this).GameInfoLength;
    }
}
pub unsafe fn Send_Data_To_DDE_Server_170(
    mut data: *mut libc::c_char,
    mut length: i32,
    mut packet_type: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SendDDECalls_90)).postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SendDDEResult_91)) as i32);
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        if ((house as i32) < (HousesType_HOUSE_GOOD as i32))
            || ((house as i32) >= (HousesType_HOUSE_COUNT as i32))
        {
            return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePool_131))
                [(0) as usize] as *mut HouseClass);
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HousePool_131))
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
        (*this).EditStorage[(0) as usize] = (0 as libc::c_char);
        (*this).EditInitPos = 0;
        (*this).EditCurPos = 0;
    }
}
impl MessageListClass {
    pub unsafe fn Add_Message(
        this: *mut Self,
        mut txt: *mut libc::c_char,
        mut color: i32,
        mut style: u16,
        mut timeout: i32,
        mut magic_number: u16,
        mut crc: u16,
    ) -> *mut TextLabelClass {
        (*this).AddMessageCalls.postfix_inc();
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).LastMessage.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize);
            strncpy_138(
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
            [((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            (0 as libc::c_char);
        (*this).LastColor = color;
        (*this).LastTimeout = timeout;
        (*this).LastMagic = magic_number;
        (*this).LastCRC = crc;
        return std::ptr::null_mut();
    }
}
impl MessageListClass {
    pub unsafe fn Add_Edit(
        this: *mut Self,
        mut color: i32,
        mut style: u16,
        mut to: *mut libc::c_char,
        mut width: i32,
    ) -> *mut TextLabelClass {
        (*this).AddEditCalls.postfix_inc();
        if ((*this).Editing != 0) {
            return std::ptr::null_mut();
        }
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).EditStorage.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize);
            strncpy_138(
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
            [((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize))] =
            (0 as libc::c_char);
        (*this).EditInitPos =
            ((libc::strlen(((*this).EditStorage.as_mut_ptr()).cast_const())) as i32);
        (*this).EditCurPos = (*this).EditInitPos;
        (*this).Editing = 1;
        (*this).PendingRemove = 0;
        return std::ptr::null_mut();
    }
}
impl MessageListClass {
    pub unsafe fn Get_Edit_Buf(this: *mut Self) -> *mut libc::c_char {
        if !((*this).Editing != 0) {
            return std::ptr::null_mut();
        }
        return (*this)
            .EditStorage
            .as_mut_ptr()
            .offset(((*this).EditInitPos) as isize);
    }
}
impl MessageListClass {
    pub unsafe fn Manage(this: *mut Self) -> i32 {
        (*this).ManageCalls.postfix_inc();
        if ((*this).PendingRemove != 0) {
            (*this).Editing = 0;
            (*this).PendingRemove = 0;
            return 1;
        }
        return 0;
    }
}
impl MessageListClass {
    pub unsafe fn Input(this: *mut Self, input: *mut i32) -> i32 {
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
                (*this).EditStorage[((*this).EditCurPos) as usize] = (0 as libc::c_char);
                (*input) = (anon_3_KN_NONE as i32);
                return 2;
            }
            (*input) = (anon_3_KN_NONE as i32);
            return 0;
        }
        if (((!(((*input) & (4096)) != 0)) && (!(((*input) & (anon_3_KN_BUTTON as i32)) != 0)))
            && ((ascii) >= ((' ' as libc::c_char) as i32)))
            && ((ascii) <= (127))
        {
            if ((((*this).EditCurPos) - ((*this).EditInitPos)) < (((*this).MaxChars) - (1)))
                && (((*this).EditCurPos)
                    < ((::std::mem::size_of::<[libc::c_char; 256]>() as i32) - (1)))
            {
                (*this).EditStorage[((*this).EditCurPos.postfix_inc()) as usize] =
                    (ascii as libc::c_char);
                (*this).EditStorage[((*this).EditCurPos) as usize] = (0 as libc::c_char);
                (*input) = (anon_3_KN_NONE as i32);
                return 1;
            }
        }
        (*input) = (anon_3_KN_NONE as i32);
        return 0;
    }
}
impl MessageListClass {
    pub unsafe fn Draw(this: *mut Self) {
        (*this).DrawCalls.postfix_inc();
    }
}
impl MessageListClass {
    pub unsafe fn Num_Messages(this: *mut Self) -> i32 {
        return (*this).AddMessageCalls;
    }
}
impl MessageListClass {
    pub unsafe fn Set_Width(this: *mut Self, mut width: i32) {}
}
impl CCMessageBox {
    pub unsafe fn Process_2(this: *mut Self, mut text: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MessageBoxCalls_92)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastMessageBoxText_93)) = text;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastMessageBoxCaption_94)) = 0;
        return 0;
    }
}
impl CCMessageBox {
    pub unsafe fn Process_3(this: *mut Self, mut text: i32, mut caption: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MessageBoxCalls_92)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastMessageBoxText_93)) = text;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_LastMessageBoxCaption_94)) = caption;
        return 0;
    }
}
impl CCMessageBox {
    pub unsafe fn Process_4(
        this: *mut Self,
        mut text: i32,
        mut caption: i32,
        mut unused: *mut ::libc::c_void,
    ) -> i32 {
        return (unsafe { CCMessageBox::Process_3(this, text, caption) });
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
impl DynamicVectorClass_char_ {
    pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut libc::c_char {
        return &mut (*this).Items[(index) as usize];
    }
}
impl DynamicVectorClass_NodeNameType_ptr_ {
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
impl DynamicVectorClass_char_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut *mut libc::c_char {
        return &mut (*this).Items[(index) as usize];
    }
}
impl DynamicVectorClass_int_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut i32 {
        return &mut (*this).Items[(index) as usize];
    }
}
pub unsafe fn MAX_171(mut a: u32, mut b: u32) -> u32 {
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
pub unsafe fn Init_Network_172() -> bool {
    let mut net: [u8; 4] = <[u8; 4]>::default();
    let mut node: [u8; 6] = <[u8; 6]>::default();
    if !((unsafe {
        IPXManagerClass::Init(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)))
    }) != 0)
    {
        return (false);
    }
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut MetaPacket_45)).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MetaPacket_45)) = Box::leak(
            (0..(::std::mem::size_of::<EventClass>() as usize).wrapping_mul(256_usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
    }
    if !(((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_37)) as i32)
        == (GameEnum_GAME_INTERNET as i32))
    {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
            (unsafe {
                IPXAddressClass::Get_Address(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44)),
                    net.as_mut_ptr(),
                    node.as_mut_ptr(),
                )
            });
            (unsafe {
                IPXManagerClass::Set_Bridge(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    net.as_mut_ptr(),
                )
            });
        }
    }
    return (true);
}
pub unsafe fn Shutdown_Network_173() {
    {
        let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut MetaPacket_45));
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MetaPacket_45)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))[(0) as usize] =
        (0 as libc::c_char);
}
pub unsafe fn Process_Global_Packet_174(
    mut packet: *mut GlobalPacketType,
    mut address: *mut IPXAddressClass,
) -> bool {
    object_unsafe!(mypacket, GlobalPacketType);
    if (((*packet).Command as i32) == (NetCommandType_NET_QUERY_GAME as i32))
        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) as i32) == (0))
    {
        if (((libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                .cast_const(),
        )) > (0_usize))
            && ((libc::strlen(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52)).as_mut_ptr())
                    .cast_const(),
            )) > (0_usize)))
            && ((!(*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41))
                    && (!(libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                            .as_mut_ptr())
                        .cast_const(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))
                            .as_mut_ptr())
                        .cast_const(),
                    ) != 0))))
        {
            {
                let mut __tmp_0 = { (packet as *mut ::libc::c_void) };
                let byte_0 = __tmp_0 as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
            mypacket.Command = NetCommandType_NET_ANSWER_GAME;
            (unsafe {
                strcpy_175(
                    mypacket.Name.as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_40)) {
                mypacket.anon_4.GameInfo.Version = 1_u32;
            } else {
                mypacket.anon_4.GameInfo.Version = 2_u32;
            }
            mypacket.anon_4.GameInfo.IsOpen =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) as u32);
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&mut mypacket as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    1,
                    address,
                )
            });
        }
        return (true);
    } else {
        if (((((*packet).Command as i32) == (NetCommandType_NET_QUERY_PLAYER as i32))
            && (!(libc::strcmp(
                ((*packet).Name.as_mut_ptr()).cast_const(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52)).as_mut_ptr())
                    .cast_const(),
            ) != 0)))
            && ((libc::strlen(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52)).as_mut_ptr())
                    .cast_const(),
            )) > (0_usize)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) as i32) == (0))
        {
            {
                let mut __tmp_1 = { (packet as *mut ::libc::c_void) };
                let byte_0 = __tmp_1 as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_1
            };
            mypacket.Command = NetCommandType_NET_ANSWER_PLAYER;
            (unsafe {
                strcpy_175(
                    mypacket.Name.as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .cast_const(),
                )
            });
            mypacket.anon_4.PlayerInfo.House =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60));
            mypacket.anon_4.PlayerInfo.Color =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) as u32);
            mypacket.anon_4.PlayerInfo.NameCRC = (unsafe {
                Compute_Name_CRC_176(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))
                        .as_mut_ptr(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&mut mypacket as *mut GlobalPacketType) as *mut ::libc::c_void),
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
pub unsafe fn Destroy_Connection_177(mut id: i32, mut error: i32) {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut house: HousesType = (0 as libc::c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
    txt[(0) as usize] = ('\0' as libc::c_char);
    if ((error) == (1)) {
        (unsafe {
            sprintf_178(
                txt.as_mut_ptr(),
                (unsafe { Text_String_16(296) }),
                Box::new([(unsafe {
                    IPXManagerClass::Connection_Name(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        id,
                    )
                })
                .into()]),
            )
        });
    } else if ((error) == (0)) {
        (unsafe {
            sprintf_178(
                txt.as_mut_ptr(),
                (unsafe { Text_String_16(297) }),
                Box::new([(unsafe {
                    IPXManagerClass::Connection_Name(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        id,
                    )
                })
                .into()]),
            )
        });
    }
    if (libc::strlen((txt.as_mut_ptr()).cast_const()) != 0) {
        (unsafe {
            MessageListClass::Add_Message(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                txt.as_mut_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_34)),
                false,
            )
        });
    }
    (unsafe {
        IPXManagerClass::Delete_Connection(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            id,
        )
    });
    i = 0;
    'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56))) {
        'for_body: {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))[(i) as usize]
                as i32)
                == ((id as u8) as i32))
            {
                house = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_55))
                    [(i) as usize];
                housep = (unsafe { HouseClass::As_Pointer(house) });
                (*housep).IsHuman = (false as u32);
                (*housep).IsStarted = (true as u32);
                j = i;
                'loop_: while ((j)
                    < ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)) - (1)))
                {
                    'for_body: {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))
                            [(j) as usize] =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))
                                [((j) + (1)) as usize];
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_55))
                            [(j) as usize] =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouses_55))
                                [((j) + (1)) as usize];
                        (unsafe {
                            let ___dest: *mut libc::c_char =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                    [(j) as usize]
                                    .as_mut_ptr();
                            let ___src: *const libc::c_char =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                    [((j) + (1)) as usize]
                                    .as_mut_ptr())
                                .cast_const();
                            strcpy_175(___dest, ___src)
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_74))
                            [(j) as usize] =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_74))
                                [((j) + (1)) as usize];
                    }
                    j.postfix_inc();
                }
            }
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)).postfix_dec();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)) == (1)) {
        (unsafe {
            sprintf_178(
                txt.as_mut_ptr(),
                c"%s".as_ptr(),
                Box::new([(unsafe { Text_String_16(670) }).into()]),
            )
        });
        (unsafe {
            MessageListClass::Add_Message(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                txt.as_mut_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_34)),
                false,
            )
        });
    }
}
pub unsafe fn Remote_Connect_179() -> bool {
    let mut rc: i32 = 0_i32;
    let mut stealth: i32 = 0_i32;
    (unsafe {
        IPXManagerClass::Set_Timing(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            30_u32,
            (-1_i32 as u32),
            600_u32,
        )
    });
    stealth = ((*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = true;
    (unsafe { Read_MultiPlayer_Settings_165() });
    'loop_: while true {
        rc = (unsafe { Net_Join_Dialog_180() });
        if ((rc) == (-1_i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) = (stealth != 0);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = false;
            return (false);
        } else {
            if ((rc) == (0)) {
                (unsafe { Write_MultiPlayer_Settings_166() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) = (stealth != 0);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = false;
                return (true);
            } else {
                if ((rc) == (1)) {
                    if ((unsafe { Net_New_Dialog_181() }) != 0) {
                        (unsafe { Write_MultiPlayer_Settings_166() });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = false;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) =
                            (stealth != 0);
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = false;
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
pub unsafe fn Server_Remote_Connect_182() -> bool {
    let mut stealth: i32 = 0_i32;
    (unsafe {
        IPXManagerClass::Set_Timing(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            30_u32,
            (-1_i32 as u32),
            600_u32,
        )
    });
    stealth = ((*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = true;
    (unsafe { Read_MultiPlayer_Settings_165() });
    if !((unsafe { Net_Fake_New_Dialog_183() }) != 0) {
        (unsafe { Write_MultiPlayer_Settings_166() });
        return (false);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) = (stealth != 0);
    (unsafe { Write_MultiPlayer_Settings_166() });
    return (true);
}
pub unsafe fn Client_Remote_Connect_184() -> bool {
    let mut rc: i32 = 0_i32;
    let mut stealth: i32 = 0_i32;
    (unsafe {
        IPXManagerClass::Set_Timing(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            30_u32,
            (-1_i32 as u32),
            600_u32,
        )
    });
    stealth = ((*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = true;
    (unsafe { Read_MultiPlayer_Settings_165() });
    rc = (unsafe { Net_Fake_Join_Dialog_185() });
    (unsafe { Write_MultiPlayer_Settings_166() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetStealth_42)) = (stealth != 0);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NetOpen_41)) = false;
    if ((rc) == (-1_i32)) {
        return (false);
    } else {
        return (true);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Net_Join_Dialog_180() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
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
    let mut namebuf: [libc::c_char; 12] = [(0 as libc::c_char); 12];
    let mut tabs: [i32; 1] = [((77) * (factor))];
    let mut game_index: i32 = -1_i32;
    let mut join_index: i32 = -1_i32;
    let mut rc: i32 = 0;
    let mut event: JoinEventType = 0_u32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
    let mut p: *const libc::c_char = std::ptr::null();
    let mut parms_received: i32 = 0_i32;
    let mut found: i32 = 0_i32;
    let mut tmp_id: [u8; 6] = [0_u8; 6];
    let mut min_index: i32 = 0_i32;
    let mut min_id: u8 = 0_u8;
    let mut id: u8 = 0_u8;
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    let mut starttime: u32 = 0_u32;
    let mut who: *mut NodeNameType = std::ptr::null_mut();
    let mut message_length: i32 = 0_i32;
    let mut sent_so_far: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    let mut up_button: *const ::libc::c_void = std::ptr::null();
    let mut down_button: *const ::libc::c_void = std::ptr::null();
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_27)) {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN.SHP".as_ptr()).cast_mut()) });
    } else {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP2.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN2.SHP".as_ptr()).cast_mut()) });
    }
    let mut commands: *mut GadgetClass = std::ptr::null_mut();
    object_unsafe!(
        name_edt,
        EditClass::construct_1(
            (anon_186_BUTTON_NAME as i32),
            namebuf.as_mut_ptr(),
            12,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_name_x,
            d_name_y,
            d_name_w,
            d_name_h,
            EditClass_EditStyle_ALPHANUMERIC
        )
    );
    object_unsafe!(
        gdibtn,
        TextButtonClass::construct_2(
            (anon_186_BUTTON_GDI as u32),
            241,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_gdi_x,
            d_gdi_y,
            d_gdi_w,
            d_gdi_h,
            (false as i32)
        )
    );
    object_unsafe!(
        nodbtn,
        TextButtonClass::construct_2(
            (anon_186_BUTTON_NOD as u32),
            242,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_nod_x,
            d_nod_y,
            d_nod_w,
            d_nod_h,
            (false as i32)
        )
    );
    object_unsafe!(
        gamelist,
        ListClass::construct_1(
            (anon_186_BUTTON_GAMELIST as i32),
            d_gamelist_x,
            d_gamelist_y,
            d_gamelist_w,
            d_gamelist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        )
    );
    object_unsafe!(
        playerlist,
        ColorListClass::construct_1(
            (anon_186_BUTTON_PLAYERLIST as i32),
            d_playerlist_x,
            d_playerlist_y,
            d_playerlist_w,
            d_playerlist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        )
    );
    object_unsafe!(
        joinbtn,
        TextButtonClass::construct_2(
            (anon_186_BUTTON_JOIN as u32),
            256,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_join_x,
            d_join_y,
            d_join_w,
            d_join_h,
            (false as i32)
        )
    );
    object_unsafe!(
        cancelbtn,
        TextButtonClass::construct_2(
            (anon_186_BUTTON_CANCEL as u32),
            27,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h,
            (false as i32)
        )
    );
    object_unsafe!(
        newbtn,
        TextButtonClass::construct_2(
            (anon_186_BUTTON_NEW as u32),
            255,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_new_x,
            d_new_y,
            d_new_w,
            d_new_h,
            (false as i32)
        )
    );
    object_unsafe!(
        sendbtn,
        TextButtonClass::construct_2(
            (anon_186_BUTTON_SEND as u32),
            257,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_send_x,
            d_send_y,
            d_send_w,
            d_send_h,
            (false as i32)
        )
    );
    (unsafe { ListClass::Set_Tabs(&raw mut playerlist, (tabs.as_mut_ptr()).cast_const()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerPrefColor_59));
    (unsafe {
        strcpy_175(
            namebuf.as_mut_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                .cast_const(),
        )
    });
    (unsafe { EditClass::Set_Text(&raw mut name_edt, namebuf.as_mut_ptr(), 12) });
    (unsafe {
        EditClass::Set_Color(
            &raw mut name_edt,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) as usize],
        )
    });
    (unsafe {
        ColorListClass::Set_Selected_Style(
            &raw mut playerlist,
            ColorListClass_SelectEnum_SELECT_NONE,
            -1_i32,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) as i32)
        == (HousesType_HOUSE_GOOD as i32))
    {
        (unsafe { ToggleClass::Turn_On(&raw mut gdibtn) });
    } else {
        (unsafe { ToggleClass::Turn_On(&raw mut nodbtn) });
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
            ((d_message_x) + (2)),
            ((d_message_y) + (2)),
            4,
            ((28) * (3)),
            d_txt6_h,
        )
    });
    (unsafe { Send_Join_Queries_187(game_index, 1, 0) });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Set_Palette_148((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22))) });
    'loop_: while ((unsafe { Get_Mouse_State_156() }) > (0)) {
        (unsafe { Show_Mouse_154() });
    }
    'loop_: while process {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored = 0;
            display = RedrawType_REDRAW_ALL;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_155() });
            if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                (unsafe {
                    Load_Title_Screen_146(
                        (c"HTITLE.PCX".as_ptr()).cast_mut(),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                            as *mut GraphicViewPortClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
                (unsafe {
                    Set_Palette_148((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)))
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
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) as i32)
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
                (unsafe { GadgetClass::Zap(&raw mut cancelbtn) });
                (unsafe { GadgetClass::Zap(&raw mut gamelist) });
                (unsafe { GadgetClass::Zap(&raw mut playerlist) });
                (unsafe { GadgetClass::Zap(&raw mut gdibtn) });
                (unsafe { GadgetClass::Zap(&raw mut nodbtn) });
                (unsafe { GadgetClass::Zap(&raw mut name_edt) });
                (unsafe { GadgetClass::Zap(&raw mut joinbtn) });
                (unsafe { GadgetClass::Zap(&raw mut newbtn) });
                (unsafe { GadgetClass::Zap(&raw mut sendbtn) });
                commands = (&mut cancelbtn as *mut TextButtonClass);
                (unsafe { GadgetClass::Add_Tail(&raw mut gamelist, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut playerlist, &mut (*commands)) });
                if ((joinstate as i32) <= (JoinStateType_JOIN_NOTHING as i32)) {
                    (unsafe { GadgetClass::Add_Tail(&raw mut gdibtn, &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail(&raw mut nodbtn, &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail(&raw mut name_edt, &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail(&raw mut joinbtn, &mut (*commands)) });
                    (unsafe { GadgetClass::Add_Tail(&raw mut newbtn, &mut (*commands)) });
                }
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    (unsafe { GadgetClass::Add_Tail(&raw mut sendbtn, &mut (*commands)) });
                }
            }
            if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
            }
            if ((display as i32) >= (RedrawType_REDRAW_COLORS as i32)) {
                i = 0;
                'loop_: while ((i) < (6)) {
                    'for_body: {
                        (unsafe {
                            let _sx: i32 = ((cbox_x[(i) as usize]) + (1));
                            let _sy: i32 = ((d_color_y) + (1));
                            let _dx: i32 = ((((cbox_x[(i) as usize]) + (1)) + (d_color_w)) - (2));
                            let _dy: i32 = ((((d_color_y) + (1)) + (d_color_h)) - (2));
                            let _color: u8 = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerGColors_72,
                            ))[(i) as usize] as u8);
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_20,
                                ))),
                                _sx,
                                _sy,
                                _dx,
                                _dy,
                                _color,
                            )
                        });
                        if ((i)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)))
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                    )
                });
                (unsafe {
                    let _sx: i32 = ((d_dialog_x) + (2));
                    let _dx: i32 = (((d_dialog_x) + (d_dialog_w)) - (4));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))),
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
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39))
                        != (-1_i32))
                    {
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([
                                    (p).into(),
                                    (*(unsafe {
                                        DynamicVectorClass_char_ptr_::operator_index_3(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut MPlayerScenarios_82,
                                            )),
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut ScenarioIdx_39,
                                            )),
                                        )
                                    }))
                                    .into(),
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
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([(p).into(), (unsafe { Text_String_16(264) }).into()]),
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
                        sprintf_178(
                            txt.as_mut_ptr(),
                            c"%s %d".as_ptr(),
                            Box::new([
                                (p).into(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62))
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
                        sprintf_178(
                            txt.as_mut_ptr(),
                            c"%s %d".as_ptr(),
                            Box::new([
                                (p).into(),
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerUnitCount_67,
                                ))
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
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) <= (7_u32))
                    {
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %d".as_ptr(),
                                Box::new([
                                    (p).into(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75))
                                        .into(),
                                ]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_178(txt.as_mut_ptr(), c"%s **".as_ptr(), Box::new([(p).into()]))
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
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) != 0) {
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([(p).into(), (unsafe { Text_String_16(189) }).into()]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([(p).into(), (unsafe { Text_String_16(190) }).into()]),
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
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) != 0) {
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([(p).into(), (unsafe { Text_String_16(189) }).into()]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([(p).into(), (unsafe { Text_String_16(190) }).into()]),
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
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64)) != 0) {
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([(p).into(), (unsafe { Text_String_16(189) }).into()]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([(p).into(), (unsafe { Text_String_16(190) }).into()]),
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
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36))
                        .IsCaptureTheFlag
                        != 0)
                    {
                        p = (unsafe { Text_String_16(671) });
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                c"%s %s".as_ptr(),
                                Box::new([(p).into(), (unsafe { Text_String_16(189) }).into()]),
                            )
                        });
                    } else {
                        p = (unsafe { Text_String_16(269) });
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) != 0)
                        {
                            (unsafe {
                                sprintf_178(
                                    txt.as_mut_ptr(),
                                    c"%s %s".as_ptr(),
                                    Box::new([(p).into(), (unsafe { Text_String_16(189) }).into()]),
                                )
                            });
                        } else {
                            (unsafe {
                                sprintf_178(
                                    txt.as_mut_ptr(),
                                    c"%s %s".as_ptr(),
                                    Box::new([(p).into(), (unsafe { Text_String_16(190) }).into()]),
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
                if (((((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_25))).MouseQX)
                    > (cbox_x[(0) as usize]))
                    && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_25))).MouseQX)
                        < ((cbox_x[((6) - (1)) as usize]) + (d_color_w))))
                    && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_25))).MouseQY)
                        > (d_color_y)))
                    && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_25))).MouseQY)
                        < ((d_color_y) + (d_color_h)))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerPrefColor_59)) =
                        ((((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_25))).MouseQX)
                            - (cbox_x[(0) as usize]))
                            / (d_color_w));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerPrefColor_59));
                    (unsafe {
                        EditClass::Set_Color(
                            &raw mut name_edt,
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                                [(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerColorIdx_58,
                                )) as usize],
                        )
                    });
                    (unsafe { GadgetClass::Flag_To_Redraw(&raw mut name_edt) });
                    display = RedrawType_REDRAW_COLORS;
                }
                break;
            }
            __v if __v == ((anon_186_BUTTON_GAMELIST as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, game_index) });
                } else {
                    if ((unsafe { ListClass::Current_Index(&raw mut gamelist) }) != (game_index)) {
                        (unsafe {
                            Clear_Player_List_188((&mut playerlist as *mut ColorListClass))
                        });
                        game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                        (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
                    }
                }
                break;
            }
            __v if __v == ((anon_186_BUTTON_GDI as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) =
                    HousesType_HOUSE_GOOD;
                (unsafe { ToggleClass::Turn_On(&raw mut gdibtn) });
                (unsafe { ToggleClass::Turn_Off(&raw mut nodbtn) });
                break;
            }
            __v if __v == ((anon_186_BUTTON_NOD as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) =
                    HousesType_HOUSE_BAD;
                (unsafe { ToggleClass::Turn_Off(&raw mut gdibtn) });
                (unsafe { ToggleClass::Turn_On(&raw mut nodbtn) });
                break;
            }
            __v if __v == ((anon_186_BUTTON_JOIN as i32) | (anon_3_KN_BUTTON as i32)) => {
                (unsafe { GadgetClass::Clear_Focus(&raw mut name_edt) });
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut name_edt) });
                join_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                parms_received = 0;
                if ((unsafe {
                    Request_To_Join_189(
                        namebuf.as_mut_ptr(),
                        join_index,
                        (&mut playerlist as *mut ColorListClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)),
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                    )
                })
                .is_null())
                {
                    (unsafe {
                        MessageListClass::Input(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                            &mut input,
                        )
                    });
                    display = RedrawType_REDRAW_MESSAGE;
                    break;
                }
            }
            __v if __v == ((anon_186_BUTTON_CANCEL as i32) | (anon_3_KN_BUTTON as i32)) => {
                {
                    let byte_0 =
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void) as *mut u8;
                    for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void)
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                    NetCommandType_NET_SIGN_OFF;
                (unsafe {
                    strcpy_175(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .Name
                            .as_mut_ptr(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                            .as_mut_ptr())
                        .cast_const(),
                    )
                });
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    if ((unsafe { ListClass::Count(&raw const playerlist) }) != 0) {
                        item = ((unsafe { ListClass::Get_Item(&raw const playerlist, 0) })
                            as *mut libc::c_char);
                        (unsafe {
                            ColorListClass::Remove_Item(&raw mut playerlist, (item).cast_const())
                        });
                        {
                            let __p = item;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                    __p,
                                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                        / ::std::mem::size_of::<libc::c_char>(),
                                )))
                            }
                        };
                        (unsafe { GadgetClass::Flag_To_Redraw(&raw mut playerlist) });
                    }
                    if ((unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                        )
                    }) != 0)
                    {
                        who = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                0,
                            )
                        }));
                        (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                0,
                            )
                        });
                        {
                            let __p = who;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                    i = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            (unsafe {
                                IPXManagerClass::Send_Global_Message(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_29,
                                    )),
                                    ((&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GPacket_47,
                                    ))
                                        as *mut GlobalPacketType)
                                        as *mut ::libc::c_void),
                                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                                    1,
                                    (&mut ((*(*(unsafe {
                                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Players_81,
                                            )),
                                            i,
                                        )
                                    })))
                                    .Address)
                                        as *mut IPXAddressClass),
                                )
                            });
                            (unsafe {
                                IPXManagerClass::Service(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_29,
                                    )),
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        std::ptr::null_mut(),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        std::ptr::null_mut(),
                    )
                });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                                as *mut IPXAddressClass),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                                as *mut IPXAddressClass),
                        )
                    });
                }
                'loop_: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) > (0))
                    && ((unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    }) != (0))
                {}
                if ((joinstate as i32) != (JoinStateType_JOIN_CONFIRMED as i32)) {
                    process = false;
                    rc = -1_i32;
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))
                        [(0) as usize] = (0 as libc::c_char);
                    joinstate = JoinStateType_JOIN_NOTHING;
                    display = RedrawType_REDRAW_ALL;
                }
                break;
            }
            __v if __v == ((anon_186_BUTTON_NEW as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((libc::strlen((namebuf.as_mut_ptr()).cast_const())) == (0_usize)) {
                    {
                        let mut __tmp_2: CCMessageBox = <CCMessageBox>::zero_init();
                        (unsafe {
                            CCMessageBox::Process_2(
                                &mut (*{
                                    DefaultConstructibleUnsafe::default_constructor(
                                        &raw mut __tmp_2,
                                    );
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
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                        )
                    }))
                {
                    'for_body: {
                        if !((unsafe {
                            stricmp_158(
                                ((*(*(unsafe {
                                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Games_80,
                                        )),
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
                                let mut __tmp_3: CCMessageBox = <CCMessageBox>::zero_init();
                                (unsafe {
                                    CCMessageBox::Process_2(
                                        &mut (*{
                                            DefaultConstructibleUnsafe::default_constructor(
                                                &raw mut __tmp_3,
                                            );
                                            &mut __tmp_3
                                        }),
                                        663,
                                    )
                                })
                            };
                            display = RedrawType_REDRAW_ALL;
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
                if (found != 0) {
                    break;
                }
                (unsafe {
                    strcpy_175(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                            .as_mut_ptr(),
                        (namebuf.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe {
                    strcpy_175(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))
                            .as_mut_ptr(),
                        (namebuf.as_mut_ptr()).cast_const(),
                    )
                });
                (unsafe { GadgetClass::Clear_Focus(&raw mut name_edt) });
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut name_edt) });
                rc = 1;
                process = false;
                break;
            }
            _ => {
                if (unsafe {
                    MessageListClass::Get_Edit_Buf(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                    )
                })
                .is_null()
                {
                    if ((((input) == (anon_3_KN_M as i32))
                        && ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)))
                        || ((input) == ((anon_186_BUTTON_SEND as i32) | (anon_3_KN_BUTTON as i32))))
                        || ((input) == (anon_3_KN_F4 as i32))
                    {
                        {
                            let mut __tmp_4 = { (txt.as_mut_ptr() as *mut ::libc::c_void) };
                            let byte_0 = __tmp_4 as *mut u8;
                            for offset in 0..80_usize {
                                *byte_0.offset(offset as isize) = 0 as u8;
                            }
                            __tmp_4
                        };
                        (unsafe { strcpy_175(txt.as_mut_ptr(), (unsafe { Text_String_16(294) })) });
                        (unsafe {
                            MessageListClass::Add_Edit(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Messages_35,
                                )),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                                    [(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerColorIdx_58,
                                    )) as usize],
                                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_FULLSHADOW as i32))
                                    as u16),
                                txt.as_mut_ptr(),
                                ((d_message_w) - ((70) * (factor))),
                            )
                        });
                        if ((joinstate as i32) <= (JoinStateType_JOIN_NOTHING as i32)) {
                            (unsafe { GadgetClass::Clear_Focus(&raw mut name_edt) });
                            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut name_edt) });
                        }
                        display = RedrawType_REDRAW_MESSAGE;
                        break;
                    }
                } else if ((input) == ((anon_186_BUTTON_SEND as i32) | (anon_3_KN_BUTTON as i32))) {
                    input = (anon_3_KN_RETURN as i32);
                }
                if ((unsafe {
                    MessageListClass::Manage(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                    )
                }) != 0)
                {
                    display = RedrawType_REDRAW_MESSAGE;
                }
                i = (unsafe {
                    MessageListClass::Input(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                        &mut input,
                    )
                });
                if ((i) == (1)) {
                    (unsafe {
                        MessageListClass::Draw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                        )
                    });
                } else {
                    if ((i) == (2)) {
                        display = RedrawType_REDRAW_MESSAGE;
                    } else {
                        if ((i) == (3)) {
                            let mut actual_message_size: i32 = 0_i32;
                            let mut the_string: *mut libc::c_char = std::ptr::null_mut();
                            sent_so_far = 0;
                            magic_number = 64206_u16;
                            message_length = ((libc::strlen(
                                (unsafe {
                                    MessageListClass::Get_Edit_Buf(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Messages_35,
                                        )),
                                    )
                                })
                                .cast_const(),
                            )) as i32);
                            crc = (((unsafe {
                                Calculate_CRC_159(
                                    ((unsafe {
                                        MessageListClass::Get_Edit_Buf(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Messages_35,
                                            )),
                                        )
                                    }) as *mut ::libc::c_void),
                                    message_length,
                                )
                            }) & (65535)) as u16);
                            'loop_: while ((sent_so_far) < (message_length)) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                    .Command = NetCommandType_NET_MESSAGE;
                                (unsafe {
                                    strcpy_175(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GPacket_47,
                                        ))
                                        .Name
                                        .as_mut_ptr(),
                                        (namebuf.as_mut_ptr()).cast_const(),
                                    )
                                });
                                {
                                    let mut __tmp_5 = {
                                        ((unsafe {
                                            MessageListClass::Get_Edit_Buf(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Messages_35,
                                                )),
                                            )
                                        })
                                        .offset((sent_so_far) as isize)
                                            as *const ::libc::c_void)
                                    };
                                    if (((28) - (5)) as usize) != 0 {
                                        ::std::ptr::copy_nonoverlapping(
                                            __tmp_5,
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut GPacket_47,
                                            ))
                                            .anon_4
                                            .Message
                                            .Buf
                                            .as_mut_ptr()
                                                as *mut ::libc::c_void),
                                            (((28) - (5)) as usize),
                                        )
                                    }
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                        .anon_4
                                        .Message
                                        .Buf
                                        .as_mut_ptr()
                                        as *mut ::libc::c_void)
                                };
                                actual_message_size = ((28) - (5));
                                the_string =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                        .anon_4
                                        .Message
                                        .Buf
                                        .as_mut_ptr();
                                'loop_: while ((((28) - (5)) - (actual_message_size)) < (10))
                                    && (((*the_string.offset((actual_message_size) as isize))
                                        as i32)
                                        != ((' ' as libc::c_char) as i32))
                                {
                                    actual_message_size.prefix_dec();
                                }
                                if (((*the_string.offset((actual_message_size) as isize)) as i32)
                                    == ((' ' as libc::c_char) as i32))
                                {
                                    {
                                        let mut i: i32 = 0;
                                        'loop_: while ((i) < (((28) - (5)) - (actual_message_size)))
                                        {
                                            'for_body: {
                                                (*the_string.offset(
                                                    ((i) + (actual_message_size)) as isize,
                                                )) = (0 as libc::c_char);
                                            }
                                            i.postfix_inc();
                                        }
                                    }
                                } else {
                                    actual_message_size = ((28) - (5));
                                }
                                (*((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                    .anon_4
                                    .Message
                                    .Buf
                                    .as_mut_ptr()
                                    .offset((28) as isize)
                                    .offset(-((5) as isize)))) = (0 as libc::c_char);
                                (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                    .anon_4
                                    .Message
                                    .Buf
                                    .as_mut_ptr()
                                    .offset((28) as isize)
                                    .offset(-((4) as isize)))
                                    as *mut u16)) = magic_number;
                                (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                    .anon_4
                                    .Message
                                    .Buf
                                    .as_mut_ptr()
                                    .offset((28) as isize)
                                    .offset(-((2) as isize)))
                                    as *mut u16)) = crc;
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                    .anon_4
                                    .Message
                                    .ID = ((unsafe {
                                    Build_MPlayerID_24(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerColorIdx_58,
                                        )),
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerHouse_60,
                                        )),
                                    )
                                }) as u32);
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                    .anon_4
                                    .Message
                                    .NameCRC = (unsafe {
                                    Compute_Name_CRC_176(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut MPlayerGameName_52,
                                        ))
                                        .as_mut_ptr(),
                                    )
                                });
                                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                                    i = 1;
                                    'loop_: while ((i)
                                        < (unsafe {
                                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Players_81,
                                                )),
                                            )
                                        }))
                                    {
                                        'for_body: {
                                            (unsafe {
                                                IPXManagerClass :: Send_Global_Message ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)) , ( ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)) as *mut GlobalPacketType ) as *mut ::libc::c_void ) , ( ::std::mem::size_of::<GlobalPacketType>() as i32 ) , 1 , ( & mut ( ( * ( * ( unsafe { DynamicVectorClass_NodeNameType_ptr_ :: operator_index_3 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)) , i , ) } ) ) ) . Address ) as *mut IPXAddressClass ) , )
                                            });
                                            (unsafe {
                                                IPXManagerClass::Service(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Ipx_29,
                                                    )),
                                                )
                                            });
                                        }
                                        i.postfix_inc();
                                    }
                                    (unsafe {
                                        sprintf_178(
                                            txt.as_mut_ptr(),
                                            (unsafe { Text_String_16(337) }),
                                            Box::new([
                                                ((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut MPlayerName_51,
                                                ))
                                                .as_mut_ptr())
                                                .into(),
                                                ((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut GPacket_47,
                                                ))
                                                .anon_4
                                                .Message
                                                .Buf
                                                .as_mut_ptr())
                                                .into(),
                                            ]),
                                        )
                                    });
                                    (unsafe {
                                        MessageListClass::Add_Message(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Messages_35,
                                            )),
                                            txt.as_mut_ptr(),
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut MPlayerTColors_71,
                                            ))
                                                [(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut MPlayerColorIdx_58,
                                                ))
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
                                    'loop_: while ((i)
                                        < (unsafe {
                                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Players_81,
                                                )),
                                            )
                                        }))
                                    {
                                        'for_body: {
                                            (unsafe {
                                                IPXManagerClass :: Send_Global_Message ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)) , ( ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)) as *mut GlobalPacketType ) as *mut ::libc::c_void ) , ( ::std::mem::size_of::<GlobalPacketType>() as i32 ) , 1 , ( & mut ( ( * ( * ( unsafe { DynamicVectorClass_NodeNameType_ptr_ :: operator_index_3 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)) , i , ) } ) ) ) . Address ) as *mut IPXAddressClass ) , )
                                            });
                                            (unsafe {
                                                IPXManagerClass::Service(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Ipx_29,
                                                    )),
                                                )
                                            });
                                        }
                                        i.postfix_inc();
                                    }
                                }
                                magic_number.postfix_inc();
                                sent_so_far += actual_message_size;
                            }
                        }
                    }
                }
                break;
            }
        });
        (unsafe { Send_Join_Queries_187(game_index, 0, 0) });
        event = (unsafe {
            Get_Join_Responses_190(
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
                    (unsafe { Clear_Player_List_188((&mut playerlist as *mut ColorListClass)) });
                    item = Box::leak(
                        (0..(((12) + (4)) as usize))
                            .map(|_| (0 as libc::c_char))
                            .collect::<Box<[libc::c_char]>>(),
                    );
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) as i32)
                        == (HousesType_HOUSE_GOOD as i32))
                    {
                        (unsafe {
                            sprintf_178(
                                item,
                                c"%s\t%s".as_ptr(),
                                Box::new([
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerName_51,
                                    ))
                                    .as_mut_ptr())
                                    .into(),
                                    (unsafe { Text_String_16(241) }).into(),
                                ]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_178(
                                item,
                                c"%s\t%s".as_ptr(),
                                Box::new([
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerName_51,
                                    ))
                                    .as_mut_ptr())
                                    .into(),
                                    (unsafe { Text_String_16(242) }).into(),
                                ]),
                            )
                        });
                    }
                    (unsafe {
                        ColorListClass::Add_Item_3(
                            &raw mut playerlist,
                            (item).cast_const(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                                [(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerColorIdx_58,
                                )) as usize] as libc::c_char),
                        )
                    });
                    who = {
                        let __p: *mut NodeNameType =
                            Box::leak(Box::new(<NodeNameType>::zero_init()));
                        DefaultConstructibleUnsafe::default_constructor(__p);
                        __p
                    };
                    (unsafe {
                        strcpy_175(
                            (*who).Name.as_mut_ptr(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    (*who).Address = {
                        let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                        __v
                    };
                    (*who).anon_12.Player.House =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60));
                    (*who).anon_12.Player.Color =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58))
                            as u8);
                    (unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Add(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            who,
                        )
                    });
                    (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
                } else {
                    if ((joinstate as i32) == (JoinStateType_JOIN_REJECTED as i32)) {
                        if ((unsafe { ListClass::Count(&raw const playerlist) }) != 0) {
                            item = ((unsafe { ListClass::Get_Item(&raw const playerlist, 0) })
                                as *mut libc::c_char);
                            if !(item).is_null() {
                                (unsafe {
                                    ColorListClass::Remove_Item(
                                        &raw mut playerlist,
                                        (item).cast_const(),
                                    )
                                });
                                {
                                    let __p = item;
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(
                                            ::std::slice::from_raw_parts_mut(
                                                __p,
                                                libcc2rs::malloc_usable_size(
                                                    __p as *mut ::libc::c_void,
                                                ) / ::std::mem::size_of::<libc::c_char>(),
                                            ),
                                        ))
                                    }
                                };
                                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut playerlist) });
                            }
                        }
                        if ((unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                            )
                        }) != 0)
                        {
                            who = (*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    0,
                                )
                            }));
                            (unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    0,
                                )
                            });
                            {
                                let __p = who;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                        (unsafe {
                            MessageListClass::Init(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Messages_35,
                                )),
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
            && ((unsafe { ListClass::Count(&raw const gamelist) }) == (1))
        {
            (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, 0) });
            game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
            (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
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
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut gamelist) });
                (unsafe { Clear_Player_List_188((&mut playerlist as *mut ColorListClass)) });
                game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
            }
        }
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                )
            }))
        {
            'for_body: {
                if ((((unsafe {
                    TimerClass::Time(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                    )
                }) as u32)
                    .wrapping_sub(
                        (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                                i,
                            )
                        })))
                        .anon_12
                        .Game
                        .LastTime,
                    ))
                    > (400_u32))
                {
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                            _item,
                        )
                    });
                    item = ((unsafe { ListClass::Get_Item(&raw const gamelist, i) })
                        as *mut libc::c_char);
                    (unsafe { ListClass::Remove_Item(&raw mut gamelist, (item).cast_const()) });
                    {
                        let __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<libc::c_char>(),
                            )))
                        }
                    };
                    if ((i) <= (game_index)) {
                        (unsafe { GadgetClass::Flag_To_Redraw(&raw mut gamelist) });
                        (unsafe {
                            Clear_Player_List_188((&mut playerlist as *mut ColorListClass))
                        });
                        game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                        (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
                    }
                }
            }
            i.postfix_inc();
        }
        (unsafe { Call_Back_116() });
    }
    if ((rc) == (0)) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) == (-1_i32)) {
            {
                let mut __tmp_6: CCMessageBox = <CCMessageBox>::zero_init();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_6);
                            &mut __tmp_6
                        }),
                        271,
                    )
                })
            };
            if ((unsafe { ListClass::Count(&raw const playerlist) }) != 0) {
                item = ((unsafe { ListClass::Get_Item(&raw const playerlist, 0) })
                    as *mut libc::c_char);
                (unsafe { ColorListClass::Remove_Item(&raw mut playerlist, (item).cast_const()) });
                {
                    let __p = item;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
                        )))
                    }
                };
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut playerlist) });
            }
            if ((unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }) != 0)
            {
                who = (*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                        0,
                    )
                }));
                (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                        0,
                    )
                });
                {
                    let __p = who;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            {
                let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                NetCommandType_NET_SIGN_OFF;
            (unsafe {
                strcpy_175(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .cast_const(),
                )
            });
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Address) as *mut IPXAddressClass),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    });
                }
                i.postfix_inc();
            }
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                            as *mut IPXAddressClass),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                            as *mut IPXAddressClass),
                    )
                });
            }
            'loop_: while ((unsafe {
                IPXManagerClass::Global_Num_Send(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                )
            }) > (0))
                && ((unsafe {
                    IPXManagerClass::Service(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) != (0))
            {}
            rc = -1_i32;
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)) = (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57)) = ((unsafe {
                Build_MPlayerID_24(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)),
                )
            })
                as u8);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_38)) = ((*(unsafe {
                DynamicVectorClass_int_::operator_index_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerFilenum_83)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)),
                )
            }))
                as u32);
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    )
                }))
            {
                'for_body: {
                    if (libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                            .as_mut_ptr())
                        .cast_const(),
                        ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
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
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .anon_12
                            .Player
                            .Color as i32);
                            let _htype: HousesType = (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .anon_12
                            .Player
                            .House;
                            Build_MPlayerID_24(_c_idx, _htype)
                        }) as u8);
                        tmp_id[(i) as usize] = id;
                        (unsafe {
                            let _name: *mut libc::c_char = (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr();
                            let _address: *mut IPXAddressClass = (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Address)
                                as *mut IPXAddressClass);
                            IPXManagerClass::Create_Connection(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                                (id as i32),
                                _name,
                                _address,
                            )
                        });
                    } else {
                        tmp_id[(i) as usize] =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57));
                    }
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)))
            {
                'for_body: {
                    min_index = 0;
                    min_id = 255_u8;
                    j = 0;
                    'loop_: while ((j)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)))
                    {
                        'for_body: {
                            if ((tmp_id[(j) as usize] as i32) < (min_id as i32)) {
                                min_id = tmp_id[(j) as usize];
                                min_index = j;
                            }
                        }
                        j.postfix_inc();
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))[(i) as usize] =
                        tmp_id[(min_index) as usize];
                    tmp_id[(min_index) as usize] = 255_u8;
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)))
            {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))
                        [(i) as usize] as i32)
                        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57))
                            as i32))
                    {
                        (unsafe {
                            strcpy_175(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                    [(i) as usize]
                                    .as_mut_ptr(),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                    .as_mut_ptr())
                                .cast_const(),
                            )
                        });
                    } else {
                        (unsafe {
                            let ___dest: *mut libc::c_char =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                    [(i) as usize]
                                    .as_mut_ptr();
                            let ___src: *const libc::c_char = (unsafe {
                                IPXManagerClass::Connection_Name(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_29,
                                    )),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))
                                        [(i) as usize] as i32),
                                )
                            })
                            .cast_const();
                            strcpy_175(___dest, ___src)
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                })
                .wrapping_mul(2_u32),
                60_u32,
            )
        }) as i32);
        starttime = ((unsafe {
            TimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        }) as u32);
        'loop_: while ((((unsafe {
            TimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        }) as u32)
            .wrapping_sub(starttime))
            < (i as u32))
        {
            (unsafe {
                IPXManagerClass::Service(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                )
            });
        }
    }
    (unsafe {
        let _retrydelta: u32 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        })
        .wrapping_add(2_u32);
        let _timeout: u32 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        })
        .wrapping_mul(4_u32);
        IPXManagerClass::Set_Timing(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            _retrydelta,
            (-1_i32 as u32),
            _timeout,
        )
    });
    (unsafe { Clear_Game_List_191((&mut gamelist as *mut ListClass)) });
    (unsafe { Clear_Player_List_188((&mut playerlist as *mut ColorListClass)) });
    (unsafe { Hide_Mouse_155() });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Show_Mouse_154() });
    return (rc);
}
pub type anon_186 = u32;
pub const anon_186_BUTTON_NAME: anon_186 = 100;
pub const anon_186_BUTTON_GDI: anon_186 = 101;
pub const anon_186_BUTTON_NOD: anon_186 = 102;
pub const anon_186_BUTTON_GAMELIST: anon_186 = 103;
pub const anon_186_BUTTON_PLAYERLIST: anon_186 = 104;
pub const anon_186_BUTTON_JOIN: anon_186 = 105;
pub const anon_186_BUTTON_CANCEL: anon_186 = 106;
pub const anon_186_BUTTON_NEW: anon_186 = 107;
pub const anon_186_BUTTON_SEND: anon_186 = 108;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_MESSAGE: RedrawType = 1;
pub const RedrawType_REDRAW_COLORS: RedrawType = 2;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 3;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 4;
pub const RedrawType_REDRAW_ALL: RedrawType = 4;
pub unsafe fn Clear_Game_List_191(mut gamelist: *mut ListClass) {
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    'loop_: while ((unsafe { ListClass::Count(&raw const (*(gamelist).cast_const())) }) != 0) {
        item = ((unsafe { ListClass::Get_Item(&raw const (*(gamelist).cast_const()), 0) })
            as *mut libc::c_char);
        (unsafe { ListClass::Remove_Item(&raw mut (*gamelist), (item).cast_const()) });
        {
            let __p = item;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    }
    (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*gamelist)) });
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
            )
        }))
    {
        'for_body: {
            {
                let __p = (*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
        )
    });
}
pub unsafe fn Clear_Player_List_188(mut playerlist: *mut ListClass) {
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    'loop_: while ((unsafe { ListClass::Count(&raw const (*(playerlist).cast_const())) }) != 0) {
        item = ((unsafe { ListClass::Get_Item(&raw const (*(playerlist).cast_const()), 0) })
            as *mut libc::c_char);
        (unsafe { ListClass::Remove_Item(&raw mut (*playerlist), (item).cast_const()) });
        {
            let __p = item;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
    }
    (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*playerlist)) });
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
            )
        }))
    {
        'for_body: {
            {
                let __p = (*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
        )
    });
}
pub unsafe fn Request_To_Join_189(
    mut playername: *mut libc::c_char,
    mut join_index: i32,
    mut playerlist: *mut ListClass,
    mut house: HousesType,
    mut color: i32,
) -> i32 {
    let mut i: i32 = 0_i32;
    playerlist = playerlist;
    if (((unsafe {
        DynamicVectorClass_NodeNameType_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
        )
    }) == (0))
        || ((join_index)
            > (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                )
            })))
        || ((join_index) < (0))
    {
        {
            let mut __tmp_7: CCMessageBox = <CCMessageBox>::zero_init();
            (unsafe {
                CCMessageBox::Process_2(
                    &mut (*{
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_7);
                        &mut __tmp_7
                    }),
                    272,
                )
            })
        };
        return ((false) as i32);
    }
    if ((libc::strlen((playername).cast_const())) == (0_usize)) {
        {
            let mut __tmp_8: CCMessageBox = <CCMessageBox>::zero_init();
            (unsafe {
                CCMessageBox::Process_2(
                    &mut (*{
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_8);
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
            join_index,
        )
    })))
    .anon_12
    .Game
    .IsOpen
        != 0)
    {
        {
            let mut __tmp_9: CCMessageBox = <CCMessageBox>::zero_init();
            (unsafe {
                CCMessageBox::Process_2(
                    &mut (*{
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_9);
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
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
            )
        }))
    {
        'for_body: {
            if !((unsafe {
                stricmp_158(
                    (playername).cast_const(),
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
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
                    let mut __tmp_10: CCMessageBox = <CCMessageBox>::zero_init();
                    (unsafe {
                        CCMessageBox::Process_2(
                            &mut (*{
                                DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_10);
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
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsV107_40)) {
        v = 1;
    } else {
        v = 2;
    }
    if (((*(*(unsafe {
        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
            join_index,
        )
    })))
    .anon_12
    .Game
    .Version)
        > (v as u32))
    {
        {
            let mut __tmp_11: CCMessageBox = <CCMessageBox>::zero_init();
            (unsafe {
                CCMessageBox::Process_2(
                    &mut (*{
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_11);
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                join_index,
            )
        })))
        .anon_12
        .Game
        .Version)
            < (v as u32))
        {
            {
                let mut __tmp_12: CCMessageBox = <CCMessageBox>::zero_init();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_12);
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
        strcpy_175(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr(),
            (playername).cast_const(),
        )
    });
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            as *mut GlobalPacketType) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            as *mut GlobalPacketType) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
        NetCommandType_NET_QUERY_JOIN;
    (unsafe {
        strcpy_175(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                .Name
                .as_mut_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                .cast_const(),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
        .anon_4
        .PlayerInfo
        .House = house;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
        .anon_4
        .PlayerInfo
        .Color = (color as u32);
    (unsafe {
        IPXManagerClass::Send_Global_Message(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void),
            (::std::mem::size_of::<GlobalPacketType>() as i32),
            1,
            (&mut ((*(*(unsafe {
                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                    join_index,
                )
            })))
            .Address) as *mut IPXAddressClass),
        )
    });
    return ((true) as i32);
}
pub unsafe fn Send_Join_Queries_187(mut curgame: i32, mut gamenow: i32, mut playernow: i32) {
    if (((unsafe {
        TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)))
    }) - (*std::cell::LazyCell::force_mut(&mut *&raw mut lasttime1_192)))
        > (120))
        || (gamenow != 0)
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut lasttime1_192)) = (unsafe {
            TimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        });
        {
            let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void)
                as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
            NetCommandType_NET_QUERY_GAME;
        (unsafe {
            IPXManagerClass::Send_Global_Message(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void),
                (::std::mem::size_of::<GlobalPacketType>() as i32),
                0,
                std::ptr::null_mut(),
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                        as *mut IPXAddressClass),
                )
            });
        }
    }
    if (((curgame) != (-1_i32))
        && ((curgame)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                )
            })))
        && ((((unsafe {
            TimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        }) - (*std::cell::LazyCell::force_mut(&mut *&raw mut lasttime2_193)))
            > (35))
            || (playernow != 0))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut lasttime2_193)) = (unsafe {
            TimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        });
        {
            let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void)
                as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
            NetCommandType_NET_QUERY_PLAYER;
        (unsafe {
            strcpy_175(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .Name
                    .as_mut_ptr(),
                ((*(*(unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void),
                (::std::mem::size_of::<GlobalPacketType>() as i32),
                0,
                std::ptr::null_mut(),
            )
        });
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                        as *mut IPXAddressClass),
                )
            });
        }
    }
}
static mut lasttime1_192: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut lasttime2_193: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Get_Join_Responses_190(
    mut joinstate: *mut JoinStateType,
    mut gamelist: *mut ListClass,
    mut playerlist: *mut ColorListClass,
    mut join_index: i32,
) -> JoinEventType {
    let mut rc: i32 = 0_i32;
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    let mut who: *mut NodeNameType = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    let mut found: i32 = 0_i32;
    let mut retcode: JoinEventType = JoinEventType_EV_NONE;
    let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
    let mut color: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    rc = (unsafe {
        IPXManagerClass::Get_Global_Message(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacketlen_48)) as *mut i32),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49))
                as *mut IPXAddressClass),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_50)) as *mut u16),
        )
    });
    if (!(rc != 0))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_50)) as i32)
            != (anon_84_COMMAND_AND_CONQUER as i32))
    {
        return (JoinEventType_EV_NONE);
    }
    if (((*joinstate) as i32) == (JoinStateType_JOIN_CONFIRMED as i32))
        && (((unsafe {
            Process_Global_Packet_174(
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType),
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49))
                    as *mut IPXAddressClass),
            )
        }) as i32)
            != (0))
    {
        return (JoinEventType_EV_NONE);
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_ANSWER_GAME as i32))
    {
        retcode = JoinEventType_EV_NONE;
        found = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                )
            }))
        {
            'for_body: {
                if !(libc::strcmp(
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0)
                {
                    found = 1;
                    (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                            i,
                        )
                    })))
                    .anon_12
                    .Game
                    .LastTime = ((unsafe {
                        TimerClass::Time(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                        )
                    }) as u32);
                    if (((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                            i,
                        )
                    })))
                    .anon_12
                    .Game
                    .IsOpen as u32)
                        != ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .GameInfo
                            .IsOpen))
                    {
                        item = ((unsafe {
                            ListClass::Get_Item(&raw const (*(gamelist).cast_const()), i)
                        }) as *mut libc::c_char);
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .GameInfo
                            .IsOpen
                            != 0)
                        {
                            (unsafe {
                                sprintf_178(
                                    item,
                                    (unsafe { Text_String_16(277) }),
                                    Box::new([((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GPacket_47,
                                    ))
                                    .Name
                                    .as_mut_ptr())
                                    .into()]),
                                )
                            });
                        } else {
                            (unsafe {
                                sprintf_178(
                                    item,
                                    (unsafe { Text_String_16(278) }),
                                    Box::new([((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GPacket_47,
                                    ))
                                    .Name
                                    .as_mut_ptr())
                                    .into()]),
                                )
                            });
                        }
                        (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                                i,
                            )
                        })))
                        .anon_12
                        .Game
                        .IsOpen = ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .GameInfo
                            .IsOpen as u8);
                        (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*gamelist)) });
                        if ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                                i,
                            )
                        })))
                        .anon_12
                        .Game
                        .IsOpen
                            != 0)
                        {
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Games_80,
                                    )),
                                    i,
                                )
                            })))
                            .Address =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49));
                        }
                    }
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        if ((found) == (0)) {
            who = {
                let __p: *mut NodeNameType = Box::leak(Box::new(<NodeNameType>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe {
                strcpy_175(
                    (*who).Name.as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*who).Address = (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49));
            (*who).anon_12.Game.Version =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .GameInfo
                    .Version;
            (*who).anon_12.Game.IsOpen =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .GameInfo
                    .IsOpen as u8);
            (*who).anon_12.Game.LastTime = ((unsafe {
                TimerClass::Time(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                )
            }) as u32);
            (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                    who,
                )
            });
            item = Box::leak(
                (0..(((12) + (9)) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                .anon_4
                .GameInfo
                .IsOpen
                != 0)
            {
                (unsafe {
                    sprintf_178(
                        item,
                        (unsafe { Text_String_16(277) }),
                        Box::new([
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr())
                            .into(),
                        ]),
                    )
                });
            } else {
                (unsafe {
                    sprintf_178(
                        item,
                        (unsafe { Text_String_16(278) }),
                        Box::new([
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr())
                            .into(),
                        ]),
                    )
                });
            }
            (unsafe { ListClass::Add_Item_3(&raw mut (*gamelist), (item).cast_const()) });
            retcode = JoinEventType_EV_NEW_GAME;
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_ANSWER_PLAYER as i32))
    {
        retcode = JoinEventType_EV_NONE;
        found = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }))
        {
            'for_body: {
                if ((unsafe {
                    IPXAddressClass::operator_eq(
                        &raw const (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                i,
                            )
                        })))
                        .Address,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49)),
                    )
                }) != 0)
                {
                    (unsafe {
                        strcpy_175(
                            (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .anon_12
                    .Player
                    .House = (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .PlayerInfo
                        .House;
                    (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .anon_12
                    .Player
                    .Color = ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .PlayerInfo
                        .Color as u8);
                    (*(unsafe {
                        DynamicVectorClass_char_::operator_index_3(&raw mut (*playerlist).Colors, i)
                    })) = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                        [((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .PlayerInfo
                            .Color) as usize] as libc::c_char);
                    found = 1;
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
        i = (unsafe { ListClass::Current_Index(&raw mut (*gamelist)) });
        if ((unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
            )
        }) != 0)
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                .anon_4
                .PlayerInfo
                .NameCRC)
                != (unsafe {
                    Compute_Name_CRC_176(
                        (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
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
        if !(libc::strcmp(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                .Name
                .as_mut_ptr())
            .cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                .cast_const(),
        ) != 0)
        {
            found = 1;
        }
        if ((found) == (0)) {
            who = {
                let __p: *mut NodeNameType = Box::leak(Box::new(<NodeNameType>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe {
                strcpy_175(
                    (*who).Name.as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*who).Address = (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49));
            (*who).anon_12.Player.House =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .PlayerInfo
                    .House;
            (*who).anon_12.Player.Color =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .PlayerInfo
                    .Color as u8);
            (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    who,
                )
            });
            item = Box::leak(
                (0..(((12) + (4)) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                .anon_4
                .PlayerInfo
                .House as i32)
                == (HousesType_HOUSE_GOOD as i32))
            {
                (unsafe {
                    sprintf_178(
                        item,
                        c"%s\t%s".as_ptr(),
                        Box::new([
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr())
                            .into(),
                            (unsafe { Text_String_16(241) }).into(),
                        ]),
                    )
                });
            } else {
                (unsafe {
                    sprintf_178(
                        item,
                        c"%s\t%s".as_ptr(),
                        Box::new([
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr())
                            .into(),
                            (unsafe { Text_String_16(242) }).into(),
                        ]),
                    )
                });
            }
            (unsafe {
                ColorListClass::Add_Item_3(
                    &raw mut (*playerlist),
                    (item).cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                        [((*who).anon_12.Player.Color) as usize]
                        as libc::c_char),
                )
            });
            retcode = JoinEventType_EV_NEW_PLAYER;
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_CONFIRM_JOIN as i32))
    {
        if (((*joinstate) as i32) != (JoinStateType_JOIN_CONFIRMED as i32)) {
            (unsafe {
                strcpy_175(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))
                        .as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .PlayerInfo
                    .House;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .PlayerInfo
                    .Color as i32);
            (*joinstate) = JoinStateType_JOIN_CONFIRMED;
            retcode = JoinEventType_EV_STATE_CHANGE;
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_REJECT_JOIN as i32))
    {
        if (((*joinstate) as i32) != (JoinStateType_JOIN_REJECTED as i32)) {
            {
                let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                NetCommandType_NET_SIGN_OFF;
            (unsafe {
                strcpy_175(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .cast_const(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                            as *mut IPXAddressClass),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                            as *mut IPXAddressClass),
                    )
                });
            }
            'loop_: while ((unsafe {
                IPXManagerClass::Global_Num_Send(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                )
            }) > (0))
                && ((unsafe {
                    IPXManagerClass::Service(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) != (0))
            {}
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))[(0) as usize] =
                (0 as libc::c_char);
            (*joinstate) = JoinStateType_JOIN_REJECTED;
            retcode = JoinEventType_EV_STATE_CHANGE;
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_GAME_OPTIONS as i32))
    {
        if (((*joinstate) as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .Credits as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .IsBases as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .IsTiberium as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .IsGoodies as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .IsGhosties as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .BuildLevel as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .UnitCount as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_76)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .Seed;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .Special;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_33)).GameSpeed =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ScenarioInfo
                    .GameSpeed;
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTGrowth = 1_u32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTSpread = 1_u32;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTGrowth = 0_u32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTSpread = 0_u32;
            }
            if ((unsafe {
                TcpipManagerClass::Get_Connected(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Winsock_30)),
                )
            }) != 0)
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Scenario as i32);
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) = -1_i32;
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorClass_int_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerFilenum_83,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .ScenarioInfo
                            .Scenario as i32)
                            == (*(unsafe {
                                DynamicVectorClass_int_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerFilenum_83,
                                    )),
                                    i,
                                )
                            })))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) = i;
                        }
                    }
                    i.postfix_inc();
                }
            }
            retcode = JoinEventType_EV_GAME_OPTIONS;
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_SIGN_OFF as i32))
    {
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                )
            }))
        {
            'for_body: {
                if (!(libc::strcmp(
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0))
                    && ((unsafe {
                        IPXAddressClass::operator_eq(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Games_80,
                                    )),
                                    i,
                                )
                            })))
                            .Address,
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49)),
                        )
                    }) != 0)
                {
                    if ((i) == (unsafe { ListClass::Current_Index(&raw mut (*gamelist)) })) {
                        (unsafe { Clear_Player_List_188(playerlist) });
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
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                            _item,
                        )
                    });
                    item =
                        ((unsafe { ListClass::Get_Item(&raw const (*(gamelist).cast_const()), i) })
                            as *mut libc::c_char);
                    (unsafe { ListClass::Remove_Item(&raw mut (*gamelist), (item).cast_const()) });
                    {
                        let __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<libc::c_char>(),
                            )))
                        }
                    };
                    (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*gamelist)) });
                }
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }))
        {
            'for_body: {
                if ((unsafe {
                    IPXAddressClass::operator_eq(
                        &raw const (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                i,
                            )
                        })))
                        .Address,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49)),
                    )
                }) != 0)
                {
                    item = ((unsafe { ListClass::Get_Item(&raw const (*playerlist), i) })
                        as *mut libc::c_char);
                    (unsafe {
                        ColorListClass::Remove_Item(&raw mut (*playerlist), (item).cast_const())
                    });
                    {
                        let __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<libc::c_char>(),
                            )))
                        }
                    };
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            _item,
                        )
                    });
                    (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*playerlist)) });
                    if ((retcode as i32) == (JoinEventType_EV_NONE as i32)) {
                        retcode = JoinEventType_EV_PLAYER_SIGNOFF;
                    }
                }
            }
            i.postfix_inc();
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_GO as i32))
    {
        if (((*joinstate) as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_68)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .ResponseTime
                    .OneWay as u32);
            (*joinstate) = JoinStateType_JOIN_GAME_START;
            retcode = JoinEventType_EV_STATE_CHANGE;
            (unsafe {
                CCDebugString_164((c"C&C95 - Received the \'GO\' packet\n".as_ptr()).cast_mut())
            });
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_MESSAGE as i32))
    {
        (unsafe {
            sprintf_178(
                txt.as_mut_ptr(),
                (unsafe { Text_String_16(337) }),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .into(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .Message
                        .Buf
                        .as_mut_ptr())
                    .into(),
                ]),
            )
        });
        magic_number = (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            .anon_4
            .Message
            .Buf
            .as_mut_ptr()
            .offset((28) as isize)
            .offset(-((4) as isize))) as *mut u16));
        crc = (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            .anon_4
            .Message
            .Buf
            .as_mut_ptr()
            .offset((28) as isize)
            .offset(-((2) as isize))) as *mut u16));
        color = ((unsafe {
            MPlayerID_To_ColorIndex_23(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .Message
                    .ID as u16),
            )
        }) as i32);
        (unsafe {
            MessageListClass::Add_Message(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                txt.as_mut_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                    [(color) as usize],
                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                    | (anon_2_TPF_FULLSHADOW as i32)) as u16),
                1200,
                magic_number,
                crc,
            )
        });
        retcode = JoinEventType_EV_MESSAGE;
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_PING as i32))
    {
        retcode = JoinEventType_EV_NONE;
    } else {
        retcode = JoinEventType_EV_NONE;
    }
    return (retcode);
}
pub unsafe fn Net_New_Dialog_181() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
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
    let mut display: RedrawType = RedrawType_REDRAW_ALL;
    let mut process: bool = true;
    let mut input: i32 = 0_i32;
    let mut credbuf: [libc::c_char; 5] = [(0 as libc::c_char); 5];
    let mut old_cred: i32 = 0_i32;
    let mut transmit: i32 = 0_i32;
    let mut ok_timer: i32 = 0;
    let mut index: i32 = 0_i32;
    let mut rc: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    let mut tabs: [i32; 1] = [((77) * (factor))];
    let mut ping_timer: i32 = 0;
    let mut tmp_id: [u8; 6] = [0_u8; 6];
    let mut min_index: i32 = 0_i32;
    let mut min_id: u8 = 0_u8;
    let mut id: u8 = 0_u8;
    let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
    let mut whahoppa: JoinEventType = 0_u32;
    let mut message_length: i32 = 0_i32;
    let mut sent_so_far: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    let mut commands: *mut GadgetClass = std::ptr::null_mut();
    let mut up_button: *const ::libc::c_void = std::ptr::null();
    let mut down_button: *const ::libc::c_void = std::ptr::null();
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_27)) {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN.SHP".as_ptr()).cast_mut()) });
    } else {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP2.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN2.SHP".as_ptr()).cast_mut()) });
    }
    object_unsafe!(
        playerlist,
        ColorListClass::construct_1(
            (anon_194_BUTTON_PLAYERLIST as i32),
            d_playerlist_x,
            d_playerlist_y,
            d_playerlist_w,
            d_playerlist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        )
    );
    object_unsafe!(
        scenariolist,
        ListClass::construct_1(
            (anon_194_BUTTON_SCENARIOLIST as i32),
            d_scenariolist_x,
            d_scenariolist_y,
            d_scenariolist_w,
            d_scenariolist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        )
    );
    object_unsafe!(
        credit_edt,
        EditClass::construct_1(
            (anon_194_BUTTON_CREDITS as i32),
            credbuf.as_mut_ptr(),
            5,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_credits_x,
            d_credits_y,
            d_credits_w,
            d_credits_h,
            EditClass_EditStyle_ALPHANUMERIC
        )
    );
    object_unsafe!(
        rejectbtn,
        TextButtonClass::construct_2(
            (anon_194_BUTTON_REJECT as u32),
            280,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_reject_x,
            d_reject_y,
            d_reject_w,
            d_reject_h,
            (false as i32)
        )
    );
    object_unsafe!(
        countgauge,
        GaugeClass::construct_1(
            (anon_194_BUTTON_COUNT as u32),
            d_count_x,
            d_count_y,
            d_count_w,
            d_count_h
        )
    );
    object_unsafe!(
        levelgauge,
        GaugeClass::construct_1(
            (anon_194_BUTTON_LEVEL as u32),
            d_level_x,
            d_level_y,
            d_level_w,
            d_level_h
        )
    );
    object_unsafe!(
        basesbtn,
        TextButtonClass::construct_2(
            (anon_194_BUTTON_BASES as u32),
            284,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_bases_x,
            d_bases_y,
            d_bases_w,
            d_bases_h,
            (false as i32)
        )
    );
    object_unsafe!(
        tiberiumbtn,
        TextButtonClass::construct_2(
            (anon_194_BUTTON_TIBERIUM as u32),
            68,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_tiberium_x,
            d_tiberium_y,
            d_tiberium_w,
            d_tiberium_h,
            (false as i32)
        )
    );
    object_unsafe!(
        goodiesbtn,
        TextButtonClass::construct_2(
            (anon_194_BUTTON_GOODIES as u32),
            286,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_goodies_x,
            d_goodies_y,
            d_goodies_w,
            d_goodies_h,
            (false as i32)
        )
    );
    object_unsafe!(
        ghostsbtn,
        TextButtonClass::construct_2(
            (anon_194_BUTTON_GHOSTS as u32),
            288,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_ghosts_x,
            d_ghosts_y,
            d_ghosts_w,
            d_ghosts_h,
            (false as i32)
        )
    );
    object_unsafe!(
        okbtn,
        TextButtonClass::construct_2(
            (anon_194_BUTTON_OK as u32),
            37,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_ok_x,
            d_ok_y,
            d_ok_w,
            d_ok_h,
            (false as i32)
        )
    );
    object_unsafe!(
        cancelbtn,
        TextButtonClass::construct_2(
            (anon_194_BUTTON_CANCEL as u32),
            27,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h,
            (false as i32)
        )
    );
    object_unsafe!(
        sendbtn,
        TextButtonClass::construct_2(
            (anon_194_BUTTON_SEND as u32),
            257,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_send_x,
            d_send_y,
            d_send_w,
            d_send_h,
            (false as i32)
        )
    );
    commands = (&mut playerlist as *mut ColorListClass);
    (unsafe { GadgetClass::Add_Tail(&raw mut scenariolist, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut credit_edt, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut rejectbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut countgauge, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut levelgauge, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut basesbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut tiberiumbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut goodiesbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut ghostsbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut okbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
    (unsafe { GadgetClass::Add_Tail(&raw mut sendbtn, &mut (*commands)) });
    (unsafe { ListClass::Set_Tabs(&raw mut playerlist, (tabs.as_mut_ptr()).cast_const()) });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut first_time_195)) != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) = 3000;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) = 1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsCaptureTheFlag = 0_u32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67)) =
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMax_70))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) as usize])
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMin_69))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) as usize]))
                / (2));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut first_time_195)) = 0;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) != 0) {
        (unsafe { ToggleClass::Turn_On(&raw mut basesbtn) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut basesbtn, 283, false) });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) != 0) {
        (unsafe { ToggleClass::Turn_On(&raw mut tiberiumbtn) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut tiberiumbtn, 67, false) });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64)) != 0) {
        (unsafe { ToggleClass::Turn_On(&raw mut goodiesbtn) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut goodiesbtn, 285, false) });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) != 0) {
        (unsafe { ToggleClass::Turn_On(&raw mut ghostsbtn) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 287, false) });
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsCaptureTheFlag != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) = 0;
        (unsafe { ToggleClass::Turn_On(&raw mut ghostsbtn) });
        (unsafe { TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 644, false) });
    }
    (unsafe {
        sprintf_178(
            credbuf.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)).into()]),
        )
    });
    (unsafe { EditClass::Set_Text(&raw mut credit_edt, credbuf.as_mut_ptr(), 5) });
    old_cred = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62));
    (unsafe { GaugeClass::Set_Maximum(&raw mut levelgauge, ((7) - (1))) });
    (unsafe {
        GaugeClass::Set_Value(
            &raw mut levelgauge,
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)).wrapping_sub(1_u32))
                as i32),
        )
    });
    (unsafe {
        GaugeClass::Set_Maximum(
            &raw mut countgauge,
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMax_70))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) as usize])
                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMin_69))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) as usize])),
        )
    });
    (unsafe {
        GaugeClass::Set_Value(
            &raw mut countgauge,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67))
                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMin_69))
                    [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) as usize])),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTGrowth =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTSpread =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) as u32);
    transmit = 0;
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_char_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerScenarios_82)),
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
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerScenarios_82,
                                    )),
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) = 0;
    i = 0;
    'loop_: while ((i) < (6)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73))[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) as usize] = 1;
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
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
            _x,
            _y,
            4,
            ((28) * (3)),
            d_txt6_h,
        )
    });
    item = Box::leak(
        (0..(((12) + (4)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    );
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) as i32)
        == (HousesType_HOUSE_GOOD as i32))
    {
        (unsafe {
            sprintf_178(
                item,
                c"%s\t%s".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .into(),
                    (unsafe { Text_String_16(241) }).into(),
                ]),
            )
        });
    } else {
        (unsafe {
            sprintf_178(
                item,
                c"%s\t%s".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .into(),
                    (unsafe { Text_String_16(242) }).into(),
                ]),
            )
        });
    }
    (unsafe {
        ColorListClass::Add_Item_3(
            &raw mut playerlist,
            (item).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) as usize]
                as libc::c_char),
        )
    });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Set_Palette_148((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22))) });
    'loop_: while ((unsafe { Get_Mouse_State_156() }) > (0)) {
        (unsafe { Show_Mouse_154() });
    }
    'loop_: while process {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored = 0;
            display = RedrawType_REDRAW_ALL;
        }
        if ((display as i32) == (RedrawType_REDRAW_UNIT_COUNT as i32)) {
            (unsafe {
                let _sx: i32 = (((d_count_x) + (d_count_w)) + ((2) * (factor)));
                let _sy: i32 = d_count_y;
                let _dx: i32 = ((((d_count_x) + (d_count_w)) + ((2) * (factor))) + (20));
                let _dy: i32 = ((d_count_y) + (12));
                GraphicViewPortClass::Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    0_u8,
                )
            });
            (unsafe {
                sprintf_178(
                    txt.as_mut_ptr(),
                    c"%d".as_ptr(),
                    Box::new([(*std::cell::LazyCell::force_mut(
                        &mut *&raw mut MPlayerUnitCount_67,
                    ))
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
            display = RedrawType_REDRAW_NONE;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_155() });
            if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                (unsafe {
                    Load_Title_Screen_146(
                        (c"HTITLE.PCX".as_ptr()).cast_mut(),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                            as *mut GraphicViewPortClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
                (unsafe {
                    Set_Palette_148((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)))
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
                    sprintf_178(
                        txt.as_mut_ptr(),
                        c"%d".as_ptr(),
                        Box::new([(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MPlayerUnitCount_67,
                        ))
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
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) <= (7_u32)) {
                    (unsafe {
                        sprintf_178(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut BuildLevel_75,
                            ))
                            .into()]),
                        )
                    });
                } else {
                    (unsafe { sprintf_178(txt.as_mut_ptr(), c"**".as_ptr(), Box::new([])) });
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
            if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                    )
                });
            }
            (unsafe { Show_Mouse_154() });
            display = RedrawType_REDRAW_NONE;
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        switch!(match input {
            __v if __v == ((anon_194_BUTTON_SCENARIOLIST as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((unsafe { ListClass::Current_Index(&raw mut scenariolist) })
                    != (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) =
                        (unsafe { ListClass::Current_Index(&raw mut scenariolist) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) =
                        (unsafe { atoi_196((credbuf.as_mut_ptr()).cast_const()) });
                    transmit = 1;
                }
                break;
            }
            __v if __v == ((anon_194_BUTTON_REJECT as i32) | (anon_3_KN_BUTTON as i32)) => {
                index = (unsafe { ListClass::Current_Index(&raw mut playerlist) });
                if ((index) == (0)) {
                    {
                        let mut __tmp_13: CCMessageBox = <CCMessageBox>::zero_init();
                        (unsafe {
                            CCMessageBox::Process_3(
                                &mut (*{
                                    DefaultConstructibleUnsafe::default_constructor(
                                        &raw mut __tmp_13,
                                    );
                                    &mut __tmp_13
                                }),
                                281,
                                292,
                            )
                        })
                    };
                    display = RedrawType_REDRAW_ALL;
                    break;
                } else {
                    if ((index) < (0))
                        || ((index) >= (unsafe { ListClass::Count(&raw const playerlist) }))
                    {
                        {
                            let mut __tmp_14: CCMessageBox = <CCMessageBox>::zero_init();
                            (unsafe {
                                CCMessageBox::Process_3(
                                    &mut (*{
                                        DefaultConstructibleUnsafe::default_constructor(
                                            &raw mut __tmp_14,
                                        );
                                        &mut __tmp_14
                                    }),
                                    282,
                                    292,
                                )
                            })
                        };
                        display = RedrawType_REDRAW_ALL;
                        break;
                    }
                }
                {
                    let byte_0 =
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void) as *mut u8;
                    for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void)
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                    NetCommandType_NET_REJECT_JOIN;
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        1,
                        (&mut ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                ((index) - (1)),
                            )
                        })))
                        .Address) as *mut IPXAddressClass),
                    )
                });
                break;
            }
            __v if __v == ((anon_194_BUTTON_COUNT as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67)) =
                    ((unsafe { GaugeClass::Get_Value(&raw const countgauge) })
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMin_69))
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61))
                                as usize]));
                (unsafe { Hide_Mouse_155() });
                (unsafe {
                    let _sx: i32 = (((d_count_x) + (d_count_w)) + ((2) * (factor)));
                    let _sy: i32 = d_count_y;
                    let _dx: i32 = (((d_count_x) + (d_count_w)) + ((14) * (factor)));
                    let _dy: i32 = ((d_count_y) + ((6) * (factor)));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        (anon_0_BLACK as u8),
                    )
                });
                (unsafe {
                    sprintf_178(
                        txt.as_mut_ptr(),
                        c"%d".as_ptr(),
                        Box::new([(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MPlayerUnitCount_67,
                        ))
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
            __v if __v == ((anon_194_BUTTON_LEVEL as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) =
                    (((unsafe { GaugeClass::Get_Value(&raw const levelgauge) }) + (1)) as u32);
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) > (7_u32)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) = 7_u32;
                }
                (unsafe { Hide_Mouse_155() });
                (unsafe {
                    let _sx: i32 = (((d_level_x) + (d_level_w)) + ((2) * (factor)));
                    let _sy: i32 = d_level_y;
                    let _dx: i32 = (((d_level_x) + (d_level_w)) + ((14) * (factor)));
                    let _dy: i32 = ((d_level_y) + ((6) * (factor)));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        (anon_0_BLACK as u8),
                    )
                });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) <= (7_u32)) {
                    (unsafe {
                        sprintf_178(
                            txt.as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut BuildLevel_75,
                            ))
                            .into()]),
                        )
                    });
                } else {
                    (unsafe { sprintf_178(txt.as_mut_ptr(), c"**".as_ptr(), Box::new([])) });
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
            __v if __v == ((anon_194_BUTTON_CREDITS as i32) | (anon_3_KN_BUTTON as i32)) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) =
                    (unsafe { atoi_196((credbuf.as_mut_ptr()).cast_const()) });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_194_BUTTON_BASES as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) != 0) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) = 0;
                    (unsafe { ToggleClass::Turn_Off(&raw mut basesbtn) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut basesbtn, 284, false) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67)) =
                        (((unsafe {
                            let _base: u32 = ((((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerCountMax_70,
                            ))[(0) as usize])
                                - ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerCountMin_69,
                                ))[(0) as usize]))
                                as u32);
                            let _fixed: u32 = (unsafe {
                                let _base: u32 = ((((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerCountMax_70,
                                ))[(1) as usize])
                                    - ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerCountMin_69,
                                    ))[(1) as usize]))
                                    as u32);
                                let _cardinal: u32 = (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerUnitCount_67,
                                )) - ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerCountMin_69,
                                ))[(1) as usize]))
                                    as u32);
                                Cardinal_To_Fixed_161(_base, _cardinal)
                            });
                            Fixed_To_Cardinal_162(_base, _fixed)
                        })
                        .wrapping_add(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMin_69))
                                [(0) as usize] as u32),
                        )) as i32);
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) = 1;
                    (unsafe { ToggleClass::Turn_On(&raw mut basesbtn) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut basesbtn, 283, false) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67)) =
                        (((unsafe {
                            let _base: u32 = ((((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerCountMax_70,
                            ))[(1) as usize])
                                - ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerCountMin_69,
                                ))[(1) as usize]))
                                as u32);
                            let _fixed: u32 = (unsafe {
                                let _base: u32 = ((((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerCountMax_70,
                                ))[(0) as usize])
                                    - ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerCountMin_69,
                                    ))[(0) as usize]))
                                    as u32);
                                let _cardinal: u32 = (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerUnitCount_67,
                                )) - ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerCountMin_69,
                                ))[(0) as usize]))
                                    as u32);
                                Cardinal_To_Fixed_161(_base, _cardinal)
                            });
                            Fixed_To_Cardinal_162(_base, _fixed)
                        })
                        .wrapping_add(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMin_69))
                                [(1) as usize] as u32),
                        )) as i32);
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) =
                    (unsafe { atoi_196((credbuf.as_mut_ptr()).cast_const()) });
                (unsafe {
                    GaugeClass::Set_Maximum(
                        &raw mut countgauge,
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCountMax_70))
                            [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61))
                                as usize])
                            - ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerCountMin_69,
                            ))[(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerBases_61,
                            )) as usize])),
                    )
                });
                (unsafe {
                    GaugeClass::Set_Value(
                        &raw mut countgauge,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67))
                            - ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerCountMin_69,
                            ))[(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerBases_61,
                            )) as usize])),
                    )
                });
                transmit = 1;
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut countgauge) });
                display = RedrawType_REDRAW_UNIT_COUNT;
                break;
            }
            __v if __v == ((anon_194_BUTTON_TIBERIUM as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) != 0) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTGrowth = 0_u32;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTSpread = 0_u32;
                    (unsafe { ToggleClass::Turn_Off(&raw mut tiberiumbtn) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut tiberiumbtn, 68, false) });
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) = 1;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTGrowth = 1_u32;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTSpread = 1_u32;
                    (unsafe { ToggleClass::Turn_On(&raw mut tiberiumbtn) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut tiberiumbtn, 67, false) });
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) =
                    (unsafe { atoi_196((credbuf.as_mut_ptr()).cast_const()) });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_194_BUTTON_GOODIES as i32) | (anon_3_KN_BUTTON as i32)) => {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64)) != 0) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64)) = 0;
                    (unsafe { ToggleClass::Turn_Off(&raw mut goodiesbtn) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut goodiesbtn, 286, false) });
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64)) = 1;
                    (unsafe { ToggleClass::Turn_On(&raw mut goodiesbtn) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut goodiesbtn, 285, false) });
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) =
                    (unsafe { atoi_196((credbuf.as_mut_ptr()).cast_const()) });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_194_BUTTON_GHOSTS as i32) | (anon_3_KN_BUTTON as i32)) => {
                if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) != 0))
                    && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36))
                        .IsCaptureTheFlag
                        != 0))
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) = 1;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsCaptureTheFlag =
                        0_u32;
                    (unsafe { ToggleClass::Turn_On(&raw mut ghostsbtn) });
                    (unsafe { TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 287, false) });
                } else {
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) != 0) {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36))
                            .IsCaptureTheFlag = 1_u32;
                        (unsafe { ToggleClass::Turn_On(&raw mut ghostsbtn) });
                        (unsafe { TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 644, false) });
                    } else {
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36))
                            .IsCaptureTheFlag
                            != 0)
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) = 0;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36))
                                .IsCaptureTheFlag = 0_u32;
                            (unsafe { ToggleClass::Turn_Off(&raw mut ghostsbtn) });
                            (unsafe {
                                TextButtonClass::Set_Text_5(&raw mut ghostsbtn, 288, false)
                            });
                        }
                    }
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) =
                    (unsafe { atoi_196((credbuf.as_mut_ptr()).cast_const()) });
                transmit = 1;
                break;
            }
            __v if __v == ((anon_194_BUTTON_OK as i32) | (anon_3_KN_BUTTON as i32)) => {
                i = ((unsafe {
                    MAX_171(
                        (unsafe {
                            IPXManagerClass::Global_Response_Time(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            )
                        })
                        .wrapping_mul(2_u32),
                        60_u32,
                    )
                }) as i32);
                'loop_: while (((unsafe {
                    TimerClass::Time(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                    )
                }) - (ok_timer))
                    < (i))
                {
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    });
                }
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerSolo_66)) != 0)
                    || ((unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                        )
                    }) > (0))
                {
                    rc = 1;
                    process = false;
                } else {
                    {
                        let mut __tmp_15: CCMessageBox = <CCMessageBox>::zero_init();
                        (unsafe {
                            CCMessageBox::Process_4(
                                &mut (*{
                                    DefaultConstructibleUnsafe::default_constructor(
                                        &raw mut __tmp_15,
                                    );
                                    &mut __tmp_15
                                }),
                                291,
                                292,
                                std::ptr::null_mut(),
                            )
                        })
                    };
                    display = RedrawType_REDRAW_ALL;
                }
                break;
            }
            __v if __v == ((anon_3_KN_ESC) as i32) => {
                if !((unsafe {
                    MessageListClass::Get_Edit_Buf(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                    )
                })
                .is_null())
                {
                    (unsafe {
                        MessageListClass::Input(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                            &mut input,
                        )
                    });
                    if ((display as i32) < (RedrawType_REDRAW_MESSAGE as i32)) {
                        display = RedrawType_REDRAW_MESSAGE;
                    }
                    break;
                }
            }
            __v if __v == ((anon_194_BUTTON_CANCEL as i32) | (anon_3_KN_BUTTON as i32)) => {
                {
                    let byte_0 =
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void) as *mut u8;
                    for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                        *byte_0.offset(offset as isize) = 0 as u8;
                    }
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void)
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                    NetCommandType_NET_SIGN_OFF;
                (unsafe {
                    strcpy_175(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .Name
                            .as_mut_ptr(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                            .as_mut_ptr())
                        .cast_const(),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        std::ptr::null_mut(),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        std::ptr::null_mut(),
                    )
                });
                'loop_: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) > (0))
                    && ((unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    }) != (0))
                {}
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                                as *mut IPXAddressClass),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                                as *mut IPXAddressClass),
                        )
                    });
                }
                'loop_: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) > (0))
                    && ((unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    }) != (0))
                {}
                i = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                        )
                    }))
                {
                    'for_body: {
                        (unsafe {
                            IPXManagerClass::Send_Global_Message(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                                ((&raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GPacket_47,
                                )) as *mut GlobalPacketType)
                                    as *mut ::libc::c_void),
                                (::std::mem::size_of::<GlobalPacketType>() as i32),
                                1,
                                (&mut ((*(*(unsafe {
                                    DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Players_81,
                                        )),
                                        i,
                                    )
                                })))
                                .Address) as *mut IPXAddressClass),
                            )
                        });
                        (unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            )
                        });
                    }
                    i.postfix_inc();
                }
                'loop_: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) > (0))
                    && ((unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    }) != (0))
                {}
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))
                    [(0) as usize] = (0 as libc::c_char);
                process = false;
                rc = (false as i32);
                break;
            }
            _ => {
                if (unsafe {
                    MessageListClass::Get_Edit_Buf(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                    )
                })
                .is_null()
                {
                    if (((input) == (anon_3_KN_M as i32))
                        || ((input) == ((anon_194_BUTTON_SEND as i32) | (anon_3_KN_BUTTON as i32))))
                        || ((input) == (anon_3_KN_F4 as i32))
                    {
                        {
                            let mut __tmp_16 = { (txt.as_mut_ptr() as *mut ::libc::c_void) };
                            let byte_0 = __tmp_16 as *mut u8;
                            for offset in 0..80_usize {
                                *byte_0.offset(offset as isize) = 0 as u8;
                            }
                            __tmp_16
                        };
                        (unsafe { strcpy_175(txt.as_mut_ptr(), (unsafe { Text_String_16(294) })) });
                        (unsafe {
                            MessageListClass::Add_Edit(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Messages_35,
                                )),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                                    [(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerColorIdx_58,
                                    )) as usize],
                                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_FULLSHADOW as i32))
                                    as u16),
                                txt.as_mut_ptr(),
                                ((d_message_w) - ((70) * (factor))),
                            )
                        });
                        (unsafe { GadgetClass::Clear_Focus(&raw mut credit_edt) });
                        (unsafe { GadgetClass::Flag_To_Redraw(&raw mut credit_edt) });
                        if ((display as i32) < (RedrawType_REDRAW_MESSAGE as i32)) {
                            display = RedrawType_REDRAW_MESSAGE;
                        }
                        break;
                    }
                } else {
                    if ((input) == ((anon_194_BUTTON_SEND as i32) | (anon_3_KN_BUTTON as i32))) {
                        input = (anon_3_KN_RETURN as i32);
                    }
                }
                if ((unsafe {
                    MessageListClass::Manage(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                    )
                }) != 0)
                {
                    if ((display as i32) < (RedrawType_REDRAW_MESSAGE as i32)) {
                        display = RedrawType_REDRAW_MESSAGE;
                    }
                }
                i = (unsafe {
                    MessageListClass::Input(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                        &mut input,
                    )
                });
                if ((i) == (1)) {
                    (unsafe {
                        MessageListClass::Draw(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                        )
                    });
                } else if ((i) == (2)) {
                    if ((display as i32) < (RedrawType_REDRAW_MESSAGE as i32)) {
                        display = RedrawType_REDRAW_MESSAGE;
                    }
                } else if ((i) == (3)) {
                    let mut actual_message_size: i32 = 0_i32;
                    let mut the_string: *mut libc::c_char = std::ptr::null_mut();
                    sent_so_far = 0;
                    magic_number = 64206_u16;
                    message_length = ((libc::strlen(
                        (unsafe {
                            MessageListClass::Get_Edit_Buf(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Messages_35,
                                )),
                            )
                        })
                        .cast_const(),
                    )) as i32);
                    crc = (((unsafe {
                        Calculate_CRC_159(
                            ((unsafe {
                                MessageListClass::Get_Edit_Buf(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Messages_35,
                                    )),
                                )
                            }) as *mut ::libc::c_void),
                            message_length,
                        )
                    }) & (65535)) as u16);
                    'loop_: while ((sent_so_far) < (message_length)) {
                        {
                            let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut GPacket_47,
                            )) as *mut GlobalPacketType)
                                as *mut ::libc::c_void)
                                as *mut u8;
                            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                                *byte_0.offset(offset as isize) = 0 as u8;
                            }
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void)
                        };
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                            NetCommandType_NET_MESSAGE;
                        (unsafe {
                            strcpy_175(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                    .Name
                                    .as_mut_ptr(),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                    .as_mut_ptr())
                                .cast_const(),
                            )
                        });
                        {
                            let mut __tmp_17 = {
                                ((unsafe {
                                    MessageListClass::Get_Edit_Buf(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Messages_35,
                                        )),
                                    )
                                })
                                .offset((sent_so_far) as isize)
                                    as *const ::libc::c_void)
                            };
                            if (((28) - (5)) as usize) != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_17,
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                        .anon_4
                                        .Message
                                        .Buf
                                        .as_mut_ptr()
                                        as *mut ::libc::c_void),
                                    (((28) - (5)) as usize),
                                )
                            }
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .anon_4
                                .Message
                                .Buf
                                .as_mut_ptr() as *mut ::libc::c_void)
                        };
                        actual_message_size = ((28) - (5));
                        the_string = (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .Message
                            .Buf
                            .as_mut_ptr();
                        'loop_: while ((((28) - (5)) - (actual_message_size)) < (10))
                            && (((*the_string.offset((actual_message_size) as isize)) as i32)
                                != ((' ' as libc::c_char) as i32))
                        {
                            actual_message_size.prefix_dec();
                        }
                        if (((*the_string.offset((actual_message_size) as isize)) as i32)
                            == ((' ' as libc::c_char) as i32))
                        {
                            {
                                let mut i: i32 = 0;
                                'loop_: while ((i) < (((28) - (5)) - (actual_message_size))) {
                                    'for_body: {
                                        (*the_string
                                            .offset(((i) + (actual_message_size)) as isize)) =
                                            (0 as libc::c_char);
                                    }
                                    i.postfix_inc();
                                }
                            }
                        } else {
                            actual_message_size = ((28) - (5));
                        }
                        (*((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .Message
                            .Buf
                            .as_mut_ptr()
                            .offset((28) as isize)
                            .offset(-((5) as isize)))) = (0 as libc::c_char);
                        (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .Message
                            .Buf
                            .as_mut_ptr()
                            .offset((28) as isize)
                            .offset(-((4) as isize))) as *mut u16)) = magic_number;
                        (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .Message
                            .Buf
                            .as_mut_ptr()
                            .offset((28) as isize)
                            .offset(-((2) as isize))) as *mut u16)) = crc;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .Message
                            .ID = ((unsafe {
                            Build_MPlayerID_24(
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerColorIdx_58,
                                )),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)),
                            )
                        }) as u32);
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            .anon_4
                            .Message
                            .NameCRC = (unsafe {
                            Compute_Name_CRC_176(
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerGameName_52,
                                ))
                                .as_mut_ptr(),
                            )
                        });
                        i = 0;
                        'loop_: while ((i)
                            < (unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                (unsafe {
                                    IPXManagerClass::Send_Global_Message(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_29,
                                        )),
                                        ((&raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GPacket_47,
                                        ))
                                            as *mut GlobalPacketType)
                                            as *mut ::libc::c_void),
                                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                                        1,
                                        (&mut ((*(*(unsafe {
                                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Players_81,
                                                )),
                                                i,
                                            )
                                        })))
                                        .Address)
                                            as *mut IPXAddressClass),
                                    )
                                });
                                (unsafe {
                                    IPXManagerClass::Service(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_29,
                                        )),
                                    )
                                });
                            }
                            i.postfix_inc();
                        }
                        (unsafe {
                            sprintf_178(
                                txt.as_mut_ptr(),
                                (unsafe { Text_String_16(337) }),
                                Box::new([
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerName_51,
                                    ))
                                    .as_mut_ptr())
                                    .into(),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                        .anon_4
                                        .Message
                                        .Buf
                                        .as_mut_ptr())
                                    .into(),
                                ]),
                            )
                        });
                        (unsafe {
                            MessageListClass::Add_Message(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Messages_35,
                                )),
                                txt.as_mut_ptr(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                                    [(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerColorIdx_58,
                                    )) as usize],
                                ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                                    | (anon_2_TPF_FULLSHADOW as i32))
                                    as u16),
                                1200,
                                magic_number,
                                crc,
                            )
                        });
                        magic_number.postfix_inc();
                        sent_so_far += actual_message_size;
                    }
                    if ((display as i32) < (RedrawType_REDRAW_MESSAGE as i32)) {
                        display = RedrawType_REDRAW_MESSAGE;
                    }
                }
            }
        });
        if ((unsafe { atoi_196((credbuf.as_mut_ptr()).cast_const()) }) != (old_cred)) {
            old_cred = (unsafe {
                Bound_136(
                    (unsafe { atoi_196((credbuf.as_mut_ptr()).cast_const()) }),
                    0,
                    9999,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)) = old_cred;
            transmit = 1;
            (unsafe {
                sprintf_178(
                    credbuf.as_mut_ptr(),
                    c"%d".as_ptr(),
                    Box::new([
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)).into(),
                    ]),
                )
            });
            (unsafe { EditClass::Set_Text(&raw mut credit_edt, credbuf.as_mut_ptr(), 5) });
        }
        whahoppa = (unsafe { Get_NewGame_Responses_197((&mut playerlist as *mut ColorListClass)) });
        if ((whahoppa as i32) == (JoinEventType_EV_NEW_PLAYER as i32)) {
            ok_timer = (unsafe {
                TimerClass::Time(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                )
            });
            transmit = 1;
        } else {
            if ((whahoppa as i32) == (JoinEventType_EV_MESSAGE as i32)) {
                if ((display as i32) < (RedrawType_REDRAW_MESSAGE as i32)) {
                    display = RedrawType_REDRAW_MESSAGE;
                }
            }
        }
        if (transmit != 0) {
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    )
                }))
            {
                'for_body: {
                    {
                        let byte_0 =
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void) as *mut u8;
                        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void)
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                        NetCommandType_NET_GAME_OPTIONS;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Scenario = ((*(unsafe {
                        DynamicVectorClass_int_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut MPlayerFilenum_83,
                            )),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)),
                        )
                    })) as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Credits =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62))
                            as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .IsBases =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .IsTiberium =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63))
                            as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .IsGoodies =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64))
                            as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .IsGhosties =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .BuildLevel =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .UnitCount =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67))
                            as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Seed = (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_76));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Special = (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .GameSpeed =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_33)).GameSpeed;
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        }) - (ping_timer))
            > (15))
        {
            {
                let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                NetCommandType_NET_PING;
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                )
            });
        }
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        });
        (unsafe { Call_Back_116() });
    }
    if (rc != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)) = ((unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
            )
        }) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57)) = ((unsafe {
            Build_MPlayerID_24(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)),
            )
        }) as u8);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_38)) = ((*(unsafe {
            DynamicVectorClass_int_::operator_index_3(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerFilenum_83)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)),
            )
        })) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_68)) = (unsafe {
            MAX_171(
                ((unsafe {
                    IPXManagerClass::Global_Response_Time(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                })
                .wrapping_div(8_u32)),
                2_u32,
            )
        });
        {
            let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void)
                as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
            NetCommandType_NET_GO;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            .anon_4
            .ResponseTime
            .OneWay = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_68)) as i32);
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        1,
                        (&mut ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                i,
                            )
                        })))
                        .Address) as *mut IPXAddressClass),
                    )
                });
                'loop_: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) > (0))
                {
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }))
        {
            'for_body: {
                id = ((unsafe {
                    let _c_idx: i32 = ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .anon_12
                    .Player
                    .Color as i32);
                    let _htype: HousesType = (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .anon_12
                    .Player
                    .House;
                    Build_MPlayerID_24(_c_idx, _htype)
                }) as u8);
                tmp_id[(i) as usize] = id;
                (unsafe {
                    let _name: *mut libc::c_char = (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr();
                    let _address: *mut IPXAddressClass = (&mut ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .Address)
                        as *mut IPXAddressClass);
                    IPXManagerClass::Create_Connection(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        (id as i32),
                        _name,
                        _address,
                    )
                });
            }
            i.postfix_inc();
        }
        tmp_id[(i) as usize] = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57));
        i = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56))) {
            'for_body: {
                min_index = 0;
                min_id = 255_u8;
                j = 0;
                'loop_: while ((j)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)))
                {
                    'for_body: {
                        if ((tmp_id[(j) as usize] as i32) < (min_id as i32)) {
                            min_id = tmp_id[(j) as usize];
                            min_index = j;
                        }
                    }
                    j.postfix_inc();
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))[(i) as usize] =
                    tmp_id[(min_index) as usize];
                tmp_id[(min_index) as usize] = 255_u8;
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56))) {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))[(i) as usize]
                    as i32)
                    == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57)) as i32))
                {
                    (unsafe {
                        strcpy_175(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                [(i) as usize]
                                .as_mut_ptr(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                } else {
                    (unsafe {
                        let ___dest: *mut libc::c_char =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                [(i) as usize]
                                .as_mut_ptr();
                        let ___src: *const libc::c_char = (unsafe {
                            IPXManagerClass::Connection_Name(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))
                                    [(i) as usize] as i32),
                            )
                        })
                        .cast_const();
                        strcpy_175(___dest, ___src)
                    });
                }
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        let _retrydelta: u32 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        })
        .wrapping_add(2_u32);
        let _timeout: u32 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        })
        .wrapping_mul(4_u32);
        IPXManagerClass::Set_Timing(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            _retrydelta,
            (-1_i32 as u32),
            _timeout,
        )
    });
    'loop_: while ((unsafe { ListClass::Count(&raw const scenariolist) }) != 0) {
        (unsafe {
            let _text: *const libc::c_char =
                (unsafe { ListClass::Get_Item(&raw const scenariolist, 0) });
            ListClass::Remove_Item(&raw mut scenariolist, _text)
        });
    }
    (unsafe { Clear_Player_List_188((&mut playerlist as *mut ColorListClass)) });
    (unsafe { Hide_Mouse_155() });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Show_Mouse_154() });
    return (rc);
}
pub type anon_194 = u32;
pub const anon_194_BUTTON_PLAYERLIST: anon_194 = 100;
pub const anon_194_BUTTON_SCENARIOLIST: anon_194 = 101;
pub const anon_194_BUTTON_REJECT: anon_194 = 102;
pub const anon_194_BUTTON_COUNT: anon_194 = 103;
pub const anon_194_BUTTON_LEVEL: anon_194 = 104;
pub const anon_194_BUTTON_CREDITS: anon_194 = 105;
pub const anon_194_BUTTON_BASES: anon_194 = 106;
pub const anon_194_BUTTON_TIBERIUM: anon_194 = 107;
pub const anon_194_BUTTON_GOODIES: anon_194 = 108;
pub const anon_194_BUTTON_GHOSTS: anon_194 = 109;
pub const anon_194_BUTTON_OK: anon_194 = 110;
pub const anon_194_BUTTON_CANCEL: anon_194 = 111;
pub const anon_194_BUTTON_SEND: anon_194 = 112;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_UNIT_COUNT: RedrawType = 1;
pub const RedrawType_REDRAW_MESSAGE: RedrawType = 2;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 3;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 4;
pub const RedrawType_REDRAW_ALL: RedrawType = 4;
static mut first_time_195: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub unsafe fn Get_NewGame_Responses_197(mut playerlist: *mut ColorListClass) -> JoinEventType {
    let mut rc: i32 = 0_i32;
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    let mut who: *mut NodeNameType = std::ptr::null_mut();
    let mut i: i32 = 0_i32;
    let mut found: i32 = 0_i32;
    let mut retval: JoinEventType = JoinEventType_EV_NONE;
    let mut resend: i32 = 0_i32;
    let mut txt: [libc::c_char; 80] = [(0 as libc::c_char); 80];
    let mut color: i32 = 0_i32;
    let mut magic_number: u16 = 0_u16;
    let mut crc: u16 = 0_u16;
    rc = (unsafe {
        IPXManagerClass::Get_Global_Message(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacketlen_48)) as *mut i32),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49))
                as *mut IPXAddressClass),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_50)) as *mut u16),
        )
    });
    if (!(rc != 0))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GProductID_50)) as i32)
            != (anon_84_COMMAND_AND_CONQUER as i32))
    {
        return (JoinEventType_EV_NONE);
    }
    if (((unsafe {
        Process_Global_Packet_174(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49))
                as *mut IPXAddressClass),
        )
    }) as i32)
        != (0))
    {
        return (JoinEventType_EV_NONE);
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_QUERY_JOIN as i32))
    {
        found = 0;
        resend = 0;
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }))
        {
            'for_body: {
                if !(libc::strcmp(
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0)
                {
                    if ((unsafe {
                        IPXAddressClass::operator_ne(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Address,
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49)),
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
        if !(libc::strcmp(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                .cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }) >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMax_78)) - (1)))
                && (!(resend != 0)))
        {
            {
                let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                NetCommandType_NET_REJECT_JOIN;
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    1,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49))
                        as *mut IPXAddressClass),
                )
            });
        } else if !(resend != 0) {
            who = {
                let __p: *mut NodeNameType = Box::leak(Box::new(<NodeNameType>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe {
                strcpy_175(
                    (*who).Name.as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                )
            });
            (*who).Address = (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49));
            (*who).anon_12.Player.House =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .PlayerInfo
                    .House;
            (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    who,
                )
            });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73))
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .PlayerInfo
                    .Color) as usize])
                == (0))
            {
                (*who).anon_12.Player.Color =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .PlayerInfo
                        .Color as u8);
            } else {
                i = 0;
                'loop_: while ((i) < (6)) {
                    'for_body: {
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73))
                            [(i) as usize])
                            == (0))
                        {
                            (*who).anon_12.Player.Color = (i as u8);
                            break 'loop_;
                        }
                    }
                    i.postfix_inc();
                }
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73))
                [((*who).anon_12.Player.Color) as usize] = 1;
            item = Box::leak(
                (0..(((12) + (4)) as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            );
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                .anon_4
                .PlayerInfo
                .House as i32)
                == (HousesType_HOUSE_GOOD as i32))
            {
                (unsafe {
                    sprintf_178(
                        item,
                        c"%s\t%s".as_ptr(),
                        Box::new([
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr())
                            .into(),
                            (unsafe { Text_String_16(241) }).into(),
                        ]),
                    )
                });
            } else {
                (unsafe {
                    sprintf_178(
                        item,
                        c"%s\t%s".as_ptr(),
                        Box::new([
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr())
                            .into(),
                            (unsafe { Text_String_16(242) }).into(),
                        ]),
                    )
                });
            }
            (unsafe {
                ColorListClass::Add_Item_3(
                    &raw mut (*playerlist),
                    (item).cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                        [((*who).anon_12.Player.Color) as usize]
                        as libc::c_char),
                )
            });
            {
                let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                NetCommandType_NET_CONFIRM_JOIN;
            (unsafe {
                strcpy_175(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .cast_const(),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                .anon_4
                .PlayerInfo
                .House = (*who).anon_12.Player.House;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                .anon_4
                .PlayerInfo
                .Color = ((*who).anon_12.Player.Color as u32);
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    1,
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49))
                        as *mut IPXAddressClass),
                )
            });
            retval = JoinEventType_EV_NEW_PLAYER;
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_SIGN_OFF as i32))
    {
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }))
        {
            'for_body: {
                if (!(libc::strcmp(
                    ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr())
                    .cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .cast_const(),
                ) != 0))
                    && ((unsafe {
                        IPXAddressClass::operator_eq(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Address,
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut GAddress_49)),
                        )
                    }) != 0)
                {
                    item = ((unsafe { ListClass::Get_Item(&raw const (*playerlist), ((i) + (1))) })
                        as *mut libc::c_char);
                    (unsafe {
                        ColorListClass::Remove_Item(&raw mut (*playerlist), (item).cast_const())
                    });
                    (unsafe { GadgetClass::Flag_To_Redraw(&raw mut (*playerlist)) });
                    {
                        let __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<libc::c_char>(),
                            )))
                        }
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73))[((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .anon_12
                    .Player
                    .Color)
                        as usize] = 0;
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            _item,
                        )
                    });
                    break 'loop_;
                }
            }
            i.postfix_inc();
        }
    } else if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command as i32)
        == (NetCommandType_NET_MESSAGE as i32))
    {
        (unsafe {
            sprintf_178(
                txt.as_mut_ptr(),
                (unsafe { Text_String_16(337) }),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr())
                    .into(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .Message
                        .Buf
                        .as_mut_ptr())
                    .into(),
                ]),
            )
        });
        magic_number = (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            .anon_4
            .Message
            .Buf
            .as_mut_ptr()
            .offset((28) as isize)
            .offset(-((4) as isize))) as *mut u16));
        crc = (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            .anon_4
            .Message
            .Buf
            .as_mut_ptr()
            .offset((28) as isize)
            .offset(-((2) as isize))) as *mut u16));
        color = ((unsafe {
            MPlayerID_To_ColorIndex_23(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    .anon_4
                    .Message
                    .ID as u16),
            )
        }) as i32);
        (unsafe {
            MessageListClass::Add_Message(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_35)),
                txt.as_mut_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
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
pub unsafe fn Compute_Name_CRC_176(mut name: *mut libc::c_char) -> u32 {
    let mut buf: [libc::c_char; 80] = [(0 as libc::c_char); 80];
    let mut crc: u32 = 0_u32;
    let mut i: i32 = 0_i32;
    (unsafe { strcpy_175(buf.as_mut_ptr(), (name).cast_const()) });
    (unsafe { strupr_157(buf.as_mut_ptr()) });
    i = 0;
    'loop_: while ((i) < ((libc::strlen((buf.as_mut_ptr()).cast_const())) as i32)) {
        'for_body: {
            (unsafe { Add_CRC_160((&mut crc as *mut u32), (buf[(i) as usize] as u32)) });
        }
        i.postfix_inc();
    }
    return (crc);
}
pub unsafe fn Net_Reconnect_Dialog_198(
    mut reconn: i32,
    mut fresh: i32,
    mut oldest_index: i32,
    mut timeval: u32,
) {
    let mut id: i32 = 0_i32;
    let mut buf1: [libc::c_char; 40] = [(0 as libc::c_char); 40];
    let mut buf2: [libc::c_char; 40] = [(0 as libc::c_char); 40];
    let mut buf3: *const libc::c_char = c"".as_ptr();
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    oldest_index,
                )
            });
            (unsafe {
                sprintf_178(
                    buf1.as_mut_ptr(),
                    (unsafe { Text_String_16(666) }),
                    Box::new([(unsafe {
                        IPXManagerClass::Connection_Name(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            id,
                        )
                    })
                    .into()]),
                )
            });
        } else {
            (unsafe {
                sprintf_178(
                    buf1.as_mut_ptr(),
                    (unsafe { Text_String_16(667) }),
                    Box::new([]),
                )
            });
        }
        (unsafe {
            sprintf_178(
                buf2.as_mut_ptr(),
                (unsafe { Text_String_16(668) }),
                Box::new([((timeval).wrapping_add(1_u32)).into()]),
            )
        });
        buf3 = (unsafe { Text_String_16(669) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut w_201)) = ((unsafe {
            let _a: u32 = (unsafe { String_Pixel_Width_145((buf1.as_mut_ptr()).cast_const()) });
            let _b: u32 = (unsafe { String_Pixel_Width_145((buf2.as_mut_ptr()).cast_const()) });
            MAX_171(_a, _b)
        }) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut w_201)) = ((unsafe {
            MAX_171(
                (unsafe { String_Pixel_Width_145(buf3) }),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut w_201)) as u32),
            )
        }) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut w_201)) += ((d_margin) * (4));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut h_202)) =
            (((d_txt6_h) * (3)) + ((d_margin) * (6)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut x_199)) =
            (((160) * (factor)) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut w_201)) / (2)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut y_200)) =
            (((100) * (factor)) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut h_202)) / (2)));
        (unsafe { Hide_Mouse_155() });
        (unsafe {
            Set_Logic_Page_149(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)))
        });
        (unsafe {
            Dialog_Box_141(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut x_199)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut y_200)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut w_201)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut h_202)),
            )
        });
        (unsafe {
            Fancy_Text_Print_139(
                (buf1.as_mut_ptr()).cast_const(),
                (((160) * (factor)) as u32),
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut y_200)) + ((d_margin) * (2)))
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
                (((((*std::cell::LazyCell::force_mut(&mut *&raw mut y_200)) + ((d_margin) * (2)))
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
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut y_200)) + ((d_margin) * (2)))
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
            Set_Logic_Page_149(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)))
        });
        (unsafe {
            sprintf_178(
                buf2.as_mut_ptr(),
                (unsafe { Text_String_16(668) }),
                Box::new([((timeval).wrapping_add(1_u32)).into()]),
            )
        });
        let mut pixwidth: i32 =
            ((unsafe { String_Pixel_Width_145((buf2.as_mut_ptr()).cast_const()) }) as i32);
        (unsafe {
            let _sx: i32 = ((((160) * (factor)) - ((pixwidth) / (2))) - (12));
            let _sy: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut y_200))
                + ((d_margin) * (2)))
                + (d_txt6_h))
                + (d_margin));
            let _dx: i32 = ((((160) * (factor)) + ((pixwidth) / (2))) + (12));
            let _dy: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut y_200))
                + ((d_margin) * (2)))
                + ((d_txt6_h) * (2)))
                + (d_margin));
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))),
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
                (((((*std::cell::LazyCell::force_mut(&mut *&raw mut y_200)) + ((d_margin) * (2)))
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
static mut x_199: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut y_200: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut w_201: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
static mut h_202: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Wait_For_Focus_203() {
    object_unsafe!(focus_timer, CountDownTimerClass);
    (unsafe { CountDownTimerClass::Set(&raw mut focus_timer, ((5) * (60)), (true as i32)) });
    (unsafe {
        ShowWindow_168(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_28)),
            3,
        )
    });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_26)) {
        (unsafe {
            CCDebugString_164((c"C&C95 - Waiting for game to come into focus.".as_ptr()).cast_mut())
        });
        let mut __do_while = true;
        'loop_: while __do_while
            || (!(*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_26)))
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
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_28)),
                    )
                });
                (unsafe {
                    CCDebugString_164((c"C&C95 - Calling ShowWindow.\n".as_ptr()).cast_mut())
                });
                (unsafe {
                    ShowWindow_168(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_28)),
                        3,
                    )
                });
                (unsafe {
                    CountDownTimerClass::Set(&raw mut focus_timer, ((5) * (60)), (true as i32))
                });
            }
        }
        (unsafe { CCDebugString_164((c"\n".as_ptr()).cast_mut()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored = 0;
    }
}
pub unsafe fn Net_Fake_New_Dialog_183() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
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
    object_unsafe!(join_timer, CountDownTimerClass);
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
            ((unsafe { Text_String_16(728) }) as *mut libc::c_char),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
                )
            }),
            &mut width,
            &mut height,
        )
    });
    let mut display: RedrawType = RedrawType_REDRAW_ALL;
    let mut process: bool = true;
    let mut input: i32 = 0_i32;
    let mut credbuf: [libc::c_char; 5] = [(0 as libc::c_char); 5];
    let mut old_cred: i32 = 0_i32;
    let mut transmit: i32 = 0_i32;
    let mut ok_timer: i32 = 0;
    let mut rc: i32 = 0_i32;
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    let mut tabs: [i32; 1] = [((77) * (factor))];
    let mut ping_timer: i32 = 0;
    let mut tmp_id: [u8; 6] = [0_u8; 6];
    let mut min_index: i32 = 0_i32;
    let mut min_id: u8 = 0_u8;
    let mut id: u8 = 0_u8;
    let mut whahoppa: JoinEventType = 0_u32;
    let mut up_button: *const ::libc::c_void = std::ptr::null();
    let mut down_button: *const ::libc::c_void = std::ptr::null();
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_27)) {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN.SHP".as_ptr()).cast_mut()) });
    } else {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP2.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN2.SHP".as_ptr()).cast_mut()) });
    }
    let mut commands: *mut GadgetClass = std::ptr::null_mut();
    object_unsafe!(
        playerlist,
        ColorListClass::construct_1(
            (anon_204_BUTTON_PLAYERLIST as i32),
            d_playerlist_x,
            d_playerlist_y,
            d_playerlist_w,
            d_playerlist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        )
    );
    object_unsafe!(
        cancelbtn,
        TextButtonClass::construct_2(
            (anon_204_BUTTON_CANCEL as u32),
            27,
            (((((anon_2_TPF_CENTER as i32) | (anon_2_TPF_6PT_GRAD as i32))
                | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            d_cancel_x,
            d_cancel_y,
            d_cancel_w,
            d_cancel_h,
            (false as i32)
        )
    );
    (unsafe {
        CCDebugString_164(
            (c"C&C95 - In new game dialog - initialising lists.\n".as_ptr()).cast_mut(),
        )
    });
    commands = (&mut playerlist as *mut ColorListClass);
    (unsafe { GadgetClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
    (unsafe { ListClass::Set_Tabs(&raw mut playerlist, (tabs.as_mut_ptr()).cast_const()) });
    (unsafe {
        sprintf_178(
            credbuf.as_mut_ptr(),
            c"%d".as_ptr(),
            Box::new([(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62)).into()]),
        )
    });
    old_cred = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTGrowth =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36)).IsTSpread =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63)) as u32);
    transmit = 0;
    i = 0;
    'loop_: while ((i) < (6)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73))[(i) as usize] = 0;
        }
        i.postfix_inc();
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorUsed_73))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) as usize] = 1;
    (unsafe {
        ColorListClass::Set_Selected_Style(
            &raw mut playerlist,
            ColorListClass_SelectEnum_SELECT_BAR,
            (anon_1_CC_GREEN_SHADOW as i32),
        )
    });
    item = Box::leak(
        (0..(((12) + (4)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    );
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) as i32)
        == (HousesType_HOUSE_GOOD as i32))
    {
        (unsafe {
            sprintf_178(
                item,
                c"%s\t%s".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .into(),
                    (unsafe { Text_String_16(241) }).into(),
                ]),
            )
        });
    } else {
        (unsafe {
            sprintf_178(
                item,
                c"%s\t%s".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .into(),
                    (unsafe { Text_String_16(242) }).into(),
                ]),
            )
        });
    }
    (unsafe {
        ColorListClass::Add_Item_3(
            &raw mut playerlist,
            (item).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)) as usize]
                as libc::c_char),
        )
    });
    (unsafe { Wait_For_Focus_203() });
    (unsafe {
        CCDebugString_164((c"C&C95 - About to uncompress title page.\n".as_ptr()).cast_mut())
    });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { CCDebugString_164((c"C&C95 - About to set the palette.\n".as_ptr()).cast_mut()) });
    (unsafe { Set_Palette_148((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22))) });
    (unsafe { CCDebugString_164((c"C&C95 - Palette was set OK.\n".as_ptr()).cast_mut()) });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))
        != (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18))
            as *mut GraphicViewPortClass))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))
            != (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass))
    {
        (unsafe { CCDebugString_164((c"C&C95 - Logic page invalid".as_ptr()).cast_mut()) });
        (unsafe {
            Set_Logic_Page_149(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)))
        });
    }
    let mut a_buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    (unsafe {
        sprintf_178(
            a_buffer.as_mut_ptr(),
            c"Number of players:%d".as_ptr(),
            Box::new([(unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored = 0;
            display = RedrawType_REDRAW_ALL;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_155() });
            if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                (unsafe {
                    Load_Title_Screen_146(
                        (c"HTITLE.PCX".as_ptr()).cast_mut(),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                            as *mut GraphicViewPortClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
                (unsafe {
                    Set_Palette_148((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)))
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
            if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
            }
            (unsafe { Show_Mouse_154() });
            display = RedrawType_REDRAW_NONE;
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == ((anon_3_KN_ESC) as i32)
                    || __v == ((anon_204_BUTTON_CANCEL as i32) | (anon_3_KN_BUTTON as i32)) =>
                {
                    {
                        let byte_0 =
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void) as *mut u8;
                        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void)
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                        NetCommandType_NET_SIGN_OFF;
                    (unsafe {
                        strcpy_175(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            std::ptr::null_mut(),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            std::ptr::null_mut(),
                        )
                    });
                    'loop_: while ((unsafe {
                        IPXManagerClass::Global_Num_Send(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    }) > (0))
                        && ((unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            )
                        }) != (0))
                    {}
                    'loop_: while ((unsafe {
                        IPXManagerClass::Global_Num_Send(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    }) > (0))
                        && ((unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            )
                        }) != (0))
                    {}
                    i = 0;
                    'loop_: while ((i)
                        < (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            (unsafe {
                                IPXManagerClass::Send_Global_Message(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_29,
                                    )),
                                    ((&raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut GPacket_47,
                                    ))
                                        as *mut GlobalPacketType)
                                        as *mut ::libc::c_void),
                                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                                    1,
                                    (&mut ((*(*(unsafe {
                                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Players_81,
                                            )),
                                            i,
                                        )
                                    })))
                                    .Address)
                                        as *mut IPXAddressClass),
                                )
                            });
                            (unsafe {
                                IPXManagerClass::Service(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_29,
                                    )),
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                    'loop_: while ((unsafe {
                        IPXManagerClass::Global_Num_Send(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    }) > (0))
                        && ((unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            )
                        }) != (0))
                    {}
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGameName_52))
                        [(0) as usize] = (0 as libc::c_char);
                    process = false;
                    rc = (false as i32);
                    (unsafe {
                        Send_Data_To_DDE_Server_170(
                            (c"Hello".as_ptr()).cast_mut(),
                            ((libc::strlen(c"Hello".as_ptr())) as i32),
                            (anon_31_DDE_CONNECTION_FAILED as i32),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_79)) =
                        false;
                    (unsafe { Spawn_WChat_167(false) });
                    break 'switch;
                }
                _ => {
                    if ((unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                        )
                    }) > (0))
                    {
                        if !(player_joined) {
                            player_joined = true;
                            (unsafe {
                                CountDownTimerClass::Set(
                                    &raw mut join_timer,
                                    ((3) * (60)),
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
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_29,
                                        )),
                                    )
                                })
                                .wrapping_mul(2_u32),
                                120_u32,
                            )
                        }) as i32);
                        'loop_: while (((unsafe {
                            TimerClass::Time(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TickCount_17,
                                )),
                            )
                        }) - (ok_timer))
                            < (i))
                        {
                            (unsafe {
                                IPXManagerClass::Service(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_29,
                                    )),
                                )
                            });
                        }
                        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerSolo_66)) != 0)
                            || ((unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                )
                            }) > (0))
                        {
                            rc = 1;
                            process = false;
                        } else {
                            {
                                let mut __tmp_18: CCMessageBox = <CCMessageBox>::zero_init();
                                (unsafe {
                                    CCMessageBox::Process_4(
                                        &mut (*{
                                            DefaultConstructibleUnsafe::default_constructor(
                                                &raw mut __tmp_18,
                                            );
                                            &mut __tmp_18
                                        }),
                                        291,
                                        292,
                                        std::ptr::null_mut(),
                                    )
                                })
                            };
                            display = RedrawType_REDRAW_ALL;
                        }
                    }
                    break 'switch;
                }
            }
        };
        whahoppa = (unsafe { Get_NewGame_Responses_197((&mut playerlist as *mut ColorListClass)) });
        if ((whahoppa as i32) == (JoinEventType_EV_NEW_PLAYER as i32)) {
            ok_timer = (unsafe {
                TimerClass::Time(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                )
            });
            transmit = 1;
        } else {
            if ((whahoppa as i32) == (JoinEventType_EV_MESSAGE as i32)) {
                display = RedrawType_REDRAW_MESSAGE;
            }
        }
        if (transmit != 0) {
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    )
                }))
            {
                'for_body: {
                    {
                        let byte_0 =
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void) as *mut u8;
                        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void)
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                        NetCommandType_NET_GAME_OPTIONS;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Scenario =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Credits =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCredits_62))
                            as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .IsBases =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerBases_61)) as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .IsTiberium =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTiberium_63))
                            as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .IsGoodies =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGoodies_64))
                            as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .IsGhosties =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerGhosts_65)) as u32);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .BuildLevel =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_75)) as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .UnitCount =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerUnitCount_67))
                            as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Seed = (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_76));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .Special = (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_36));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .anon_4
                        .ScenarioInfo
                        .GameSpeed =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_33)).GameSpeed;
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        }) - (ping_timer))
            > (15))
        {
            {
                let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                NetCommandType_NET_PING;
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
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
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                )
            });
        }
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        });
        (unsafe { Call_Back_116() });
    }
    (unsafe { CCDebugString_164((c"C&C95 - Exited process loop\n".as_ptr()).cast_mut()) });
    if (rc != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)) = ((unsafe {
            DynamicVectorClass_NodeNameType_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
            )
        }) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57)) = ((unsafe {
            Build_MPlayerID_24(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)),
            )
        }) as u8);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_38)) =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_68)) = (unsafe {
            MAX_171(
                ((unsafe {
                    IPXManagerClass::Global_Response_Time(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                })
                .wrapping_div(8_u32)),
                2_u32,
            )
        });
        (unsafe {
            CCDebugString_164((c"C&C95 - Sending the \'GO\' packet\n".as_ptr()).cast_mut())
        });
        {
            let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void)
                as *mut u8;
            for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                as *mut GlobalPacketType) as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
            NetCommandType_NET_GO;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
            .anon_4
            .ResponseTime
            .OneWay = ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_68)) as i32);
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }))
        {
            'for_body: {
                let mut flopbuf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                (unsafe {
                    sprintf_178(
                        flopbuf.as_mut_ptr(),
                        c"Sending \'GO\' packet to address %d\n".as_ptr(),
                        Box::new([((*((&mut ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        1,
                        (&mut ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                i,
                            )
                        })))
                        .Address) as *mut IPXAddressClass),
                    )
                });
                'loop_: while ((unsafe {
                    IPXManagerClass::Global_Num_Send(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) > (0))
                {
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            }))
        {
            'for_body: {
                id = ((unsafe {
                    let _c_idx: i32 = ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .anon_12
                    .Player
                    .Color as i32);
                    let _htype: HousesType = (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .anon_12
                    .Player
                    .House;
                    Build_MPlayerID_24(_c_idx, _htype)
                }) as u8);
                tmp_id[(i) as usize] = id;
                (unsafe {
                    let _name: *mut libc::c_char = (*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .Name
                    .as_mut_ptr();
                    let _address: *mut IPXAddressClass = (&mut ((*(*(unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            i,
                        )
                    })))
                    .Address)
                        as *mut IPXAddressClass);
                    IPXManagerClass::Create_Connection(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        (id as i32),
                        _name,
                        _address,
                    )
                });
            }
            i.postfix_inc();
        }
        tmp_id[(i) as usize] = (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57));
        i = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56))) {
            'for_body: {
                min_index = 0;
                min_id = 255_u8;
                j = 0;
                'loop_: while ((j)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)))
                {
                    'for_body: {
                        if ((tmp_id[(j) as usize] as i32) < (min_id as i32)) {
                            min_id = tmp_id[(j) as usize];
                            min_index = j;
                        }
                    }
                    j.postfix_inc();
                }
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))[(i) as usize] =
                    tmp_id[(min_index) as usize];
                tmp_id[(min_index) as usize] = 255_u8;
            }
            i.postfix_inc();
        }
        i = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56))) {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))[(i) as usize]
                    as i32)
                    == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57)) as i32))
                {
                    (unsafe {
                        strcpy_175(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                [(i) as usize]
                                .as_mut_ptr(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                } else {
                    (unsafe {
                        let ___dest: *mut libc::c_char =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                [(i) as usize]
                                .as_mut_ptr();
                        let ___src: *const libc::c_char = (unsafe {
                            IPXManagerClass::Connection_Name(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))
                                    [(i) as usize] as i32),
                            )
                        })
                        .cast_const();
                        strcpy_175(___dest, ___src)
                    });
                }
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        let _retrydelta: u32 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        })
        .wrapping_add(2_u32);
        let _timeout: u32 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        })
        .wrapping_mul(4_u32);
        IPXManagerClass::Set_Timing(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            _retrydelta,
            (-1_i32 as u32),
            _timeout,
        )
    });
    (unsafe { Clear_Player_List_188((&mut playerlist as *mut ColorListClass)) });
    (unsafe { Hide_Mouse_155() });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Show_Mouse_154() });
    if (rc != 0) {
        (unsafe { Wait_For_Focus_203() });
    }
    return (rc);
}
pub type anon_204 = u32;
pub const anon_204_BUTTON_CANCEL: anon_204 = 100;
pub const anon_204_BUTTON_PLAYERLIST: anon_204 = 101;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_MESSAGE: RedrawType = 1;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 2;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 3;
pub const RedrawType_REDRAW_ALL: RedrawType = 3;
pub unsafe fn Net_Fake_Join_Dialog_185() -> i32 {
    let mut factor: i32 = if ((unsafe {
        GraphicViewPortClass::Get_Width(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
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
            ((unsafe { Text_String_16(728) }) as *mut libc::c_char),
            (unsafe {
                GraphicViewPortClass::Get_Height(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)),
                )
            }),
            &mut width,
            &mut height,
        )
    });
    let mut display: RedrawType = RedrawType_REDRAW_ALL;
    let mut process: bool = true;
    let mut input: i32 = 0_i32;
    let mut joinstate: JoinStateType = JoinStateType_JOIN_NOTHING;
    let mut namebuf: [libc::c_char; 12] = [(0 as libc::c_char); 12];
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
    let mut item: *mut libc::c_char = std::ptr::null_mut();
    let mut starttime: u32 = 0_u32;
    let mut who: *mut NodeNameType = std::ptr::null_mut();
    let mut up_button: *const ::libc::c_void = std::ptr::null();
    let mut down_button: *const ::libc::c_void = std::ptr::null();
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut InMainLoop_27)) {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN.SHP".as_ptr()).cast_mut()) });
    } else {
        up_button = (unsafe { Hires_Retrieve_150((c"BTN-UP2.SHP".as_ptr()).cast_mut()) });
        down_button = (unsafe { Hires_Retrieve_150((c"BTN-DN2.SHP".as_ptr()).cast_mut()) });
    }
    let mut commands: *mut GadgetClass = std::ptr::null_mut();
    object_unsafe!(
        playerlist,
        ColorListClass::construct_1(
            (anon_205_BUTTON_PLAYERLIST as i32),
            d_playerlist_x,
            d_playerlist_y,
            d_playerlist_w,
            d_playerlist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        )
    );
    object_unsafe!(
        gamelist,
        ListClass::construct_1(
            (anon_205_BUTTON_GAMELIST as i32),
            d_gamelist_x,
            d_gamelist_y,
            d_gamelist_w,
            d_gamelist_h,
            ((((anon_2_TPF_6PT_GRAD as i32) | (anon_2_TPF_USE_GRAD_PAL as i32))
                | (anon_2_TPF_NOSHADOW as i32)) as u16),
            up_button,
            down_button
        )
    );
    object_unsafe!(
        cancelbtn,
        TextButtonClass::construct_2(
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
        )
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
    (unsafe { Send_Join_Queries_187(game_index, 1, 0) });
    (unsafe { Wait_For_Focus_203() });
    (unsafe {
        CCDebugString_164((c"C&C95 - About to uncompress title page.\n".as_ptr()).cast_mut())
    });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { CCDebugString_164((c"C&C95 - About to set the palette.\n".as_ptr()).cast_mut()) });
    (unsafe { Set_Palette_148((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22))) });
    (unsafe { CCDebugString_164((c"C&C95 - Palette was set OK.\n".as_ptr()).cast_mut()) });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))
        != (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18))
            as *mut GraphicViewPortClass))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_20))
            != (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass))
    {
        (unsafe { CCDebugString_164((c"C&C95 - Logic page invalid\n".as_ptr()).cast_mut()) });
        (unsafe {
            Set_Logic_Page_149(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_18)))
        });
    }
    let mut a_buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    (unsafe {
        sprintf_178(
            a_buffer.as_mut_ptr(),
            c"C&C95 - Number of players:%d\n".as_ptr(),
            Box::new([(unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_21)).SurfacesRestored = 0;
            display = RedrawType_REDRAW_ALL;
        }
        if (display != 0) {
            (unsafe { Hide_Mouse_155() });
            if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                (unsafe {
                    Load_Title_Screen_146(
                        (c"HTITLE.PCX".as_ptr()).cast_mut(),
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                            as *mut GraphicViewPortClass),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
                    )
                });
                (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
                (unsafe {
                    Set_Palette_148((*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)))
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
                (unsafe { GadgetClass::Zap(&raw mut cancelbtn) });
                (unsafe { GadgetClass::Zap(&raw mut gamelist) });
                (unsafe { GadgetClass::Zap(&raw mut playerlist) });
                commands = (&mut cancelbtn as *mut TextButtonClass);
                (unsafe { GadgetClass::Add_Tail(&raw mut gamelist, &mut (*commands)) });
                (unsafe { GadgetClass::Add_Tail(&raw mut playerlist, &mut (*commands)) });
            }
            if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                (unsafe { GadgetClass::Draw_All(&raw mut (*commands), true) });
            }
            (unsafe { Show_Mouse_154() });
            display = RedrawType_REDRAW_NONE;
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands)) });
        'switch: {
            match { input } {
                __v if __v == ((anon_3_KN_ESC) as i32)
                    || __v == ((anon_205_BUTTON_CANCEL as i32) | (anon_3_KN_BUTTON as i32)) =>
                {
                    {
                        let byte_0 =
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void) as *mut u8;
                        for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                            *byte_0.offset(offset as isize) = 0 as u8;
                        }
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void)
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                        NetCommandType_NET_SIGN_OFF;
                    (unsafe {
                        strcpy_175(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                .Name
                                .as_mut_ptr(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                        item = ((unsafe { ListClass::Get_Item(&raw const playerlist, 0) })
                            as *mut libc::c_char);
                        (unsafe {
                            ColorListClass::Remove_Item(&raw mut playerlist, (item).cast_const())
                        });
                        {
                            let __p = item;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                    __p,
                                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                        / ::std::mem::size_of::<libc::c_char>(),
                                )))
                            }
                        };
                        (unsafe { GadgetClass::Flag_To_Redraw(&raw mut playerlist) });
                        who = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                0,
                            )
                        }));
                        (unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                                0,
                            )
                        });
                        {
                            let __p = who;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        i = 0;
                        'loop_: while ((i)
                            < (unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Count(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                )
                            }))
                        {
                            'for_body: {
                                (unsafe {
                                    IPXManagerClass::Send_Global_Message(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_29,
                                        )),
                                        ((&raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GPacket_47,
                                        ))
                                            as *mut GlobalPacketType)
                                            as *mut ::libc::c_void),
                                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                                        1,
                                        (&mut ((*(*(unsafe {
                                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Players_81,
                                                )),
                                                i,
                                            )
                                        })))
                                        .Address)
                                            as *mut IPXAddressClass),
                                    )
                                });
                                (unsafe {
                                    IPXManagerClass::Service(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Ipx_29,
                                        )),
                                    )
                                });
                            }
                            i.postfix_inc();
                        }
                    }
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            std::ptr::null_mut(),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            0,
                            std::ptr::null_mut(),
                        )
                    });
                    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
                        (unsafe {
                            IPXManagerClass::Send_Global_Message(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                                ((&raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GPacket_47,
                                )) as *mut GlobalPacketType)
                                    as *mut ::libc::c_void),
                                (::std::mem::size_of::<GlobalPacketType>() as i32),
                                0,
                                (&raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut BridgeNet_44,
                                )) as *mut IPXAddressClass),
                            )
                        });
                        (unsafe {
                            IPXManagerClass::Send_Global_Message(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                                ((&raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GPacket_47,
                                )) as *mut GlobalPacketType)
                                    as *mut ::libc::c_void),
                                (::std::mem::size_of::<GlobalPacketType>() as i32),
                                0,
                                (&raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut BridgeNet_44,
                                )) as *mut IPXAddressClass),
                            )
                        });
                    }
                    'loop_: while ((unsafe {
                        IPXManagerClass::Global_Num_Send(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    }) > (0))
                        && ((unsafe {
                            IPXManagerClass::Service(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            )
                        }) != (0))
                    {}
                    (unsafe {
                        Send_Data_To_DDE_Server_170(
                            (c"Hello".as_ptr()).cast_mut(),
                            ((libc::strlen(c"Hello".as_ptr())) as i32),
                            (anon_31_DDE_CONNECTION_FAILED as i32),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameStatisticsPacketSent_79)) =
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
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Games_80,
                                )),
                            )
                        }) != (0))
                    {
                        (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, 0) });
                        join_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                        parms_received = 0;
                        if ((unsafe {
                            Request_To_Join_189(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                    .as_mut_ptr(),
                                join_index,
                                (&mut playerlist as *mut ColorListClass),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)),
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerColorIdx_58,
                                )),
                            )
                        }) != 0)
                        {
                            joinstate = JoinStateType_JOIN_WAIT_CONFIRM;
                        } else {
                            display = RedrawType_REDRAW_ALL;
                        }
                    }
                    break 'switch;
                }
            }
        };
        (unsafe { Send_Join_Queries_187(game_index, 0, 0) });
        event = (unsafe {
            Get_Join_Responses_190(
                (&mut joinstate as *mut JoinStateType),
                (&mut gamelist as *mut ListClass),
                (&mut playerlist as *mut ColorListClass),
                join_index,
            )
        });
        if ((event as i32) == (JoinEventType_EV_STATE_CHANGE as i32)) {
            display = RedrawType_REDRAW_ALL;
            if ((joinstate as i32) == (JoinStateType_JOIN_GAME_START as i32)) {
                (unsafe {
                    CCDebugString_164((c"C&C95 - Received \'GO\' packet\n".as_ptr()).cast_mut())
                });
                ready_to_go = true;
            } else {
                if ((joinstate as i32) == (JoinStateType_JOIN_CONFIRMED as i32)) {
                    (unsafe { Clear_Player_List_188((&mut playerlist as *mut ColorListClass)) });
                    item = Box::leak(
                        (0..(((12) + (4)) as usize))
                            .map(|_| (0 as libc::c_char))
                            .collect::<Box<[libc::c_char]>>(),
                    );
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)) as i32)
                        == (HousesType_HOUSE_GOOD as i32))
                    {
                        (unsafe {
                            sprintf_178(
                                item,
                                c"%s\t%s".as_ptr(),
                                Box::new([
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerName_51,
                                    ))
                                    .as_mut_ptr())
                                    .into(),
                                    (unsafe { Text_String_16(241) }).into(),
                                ]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_178(
                                item,
                                c"%s\t%s".as_ptr(),
                                Box::new([
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MPlayerName_51,
                                    ))
                                    .as_mut_ptr())
                                    .into(),
                                    (unsafe { Text_String_16(242) }).into(),
                                ]),
                            )
                        });
                    }
                    (unsafe {
                        ColorListClass::Add_Item_3(
                            &raw mut playerlist,
                            (item).cast_const(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_71))
                                [(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MPlayerColorIdx_58,
                                )) as usize] as libc::c_char),
                        )
                    });
                    who = {
                        let __p: *mut NodeNameType =
                            Box::leak(Box::new(<NodeNameType>::zero_init()));
                        DefaultConstructibleUnsafe::default_constructor(__p);
                        __p
                    };
                    (unsafe {
                        strcpy_175(
                            (*who).Name.as_mut_ptr(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                    (*who).Address = {
                        let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                        __v
                    };
                    (*who).anon_12.Player.House =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60));
                    (*who).anon_12.Player.Color =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58))
                            as u8);
                    (unsafe {
                        DynamicVectorClass_NodeNameType_ptr_::Add(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                            who,
                        )
                    });
                    (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
                } else {
                    if ((joinstate as i32) == (JoinStateType_JOIN_REJECTED as i32)) {
                        item = ((unsafe { ListClass::Get_Item(&raw const playerlist, 0) })
                            as *mut libc::c_char);
                        if !(item).is_null() {
                            (unsafe {
                                ColorListClass::Remove_Item(
                                    &raw mut playerlist,
                                    (item).cast_const(),
                                )
                            });
                            {
                                let __p = item;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(
                                        ::std::slice::from_raw_parts_mut(
                                            __p,
                                            libcc2rs::malloc_usable_size(
                                                __p as *mut ::libc::c_void,
                                            ) / ::std::mem::size_of::<libc::c_char>(),
                                        ),
                                    ))
                                }
                            };
                            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut playerlist) });
                        }
                        if ((unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
                            )
                        }) != 0)
                        {
                            who = (*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    0,
                                )
                            }));
                            (unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    0,
                                )
                            });
                            {
                                let __p = who;
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                        }
                    }
                }
            }
        } else if ((event as i32) == (JoinEventType_EV_NEW_GAME as i32))
            && ((unsafe { ListClass::Count(&raw const gamelist) }) == (1))
        {
            (unsafe { ListClass::Set_Selected_Index(&raw mut gamelist, 0) });
            game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
            (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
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
                (unsafe { GadgetClass::Flag_To_Redraw(&raw mut gamelist) });
                (unsafe { Clear_Player_List_188((&mut playerlist as *mut ColorListClass)) });
                game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
            }
        }
        (unsafe {
            IPXManagerClass::Service(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        });
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                )
            }))
        {
            'for_body: {
                if ((((unsafe {
                    TimerClass::Time(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
                    )
                }) as u32)
                    .wrapping_sub(
                        (*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                                i,
                            )
                        })))
                        .anon_12
                        .Game
                        .LastTime,
                    ))
                    > (400_u32))
                {
                    (unsafe {
                        let _item: *mut NodeNameType = (*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                                i,
                            )
                        }));
                        DynamicVectorClass_NodeNameType_ptr_::Delete_7(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Games_80)),
                            _item,
                        )
                    });
                    item = ((unsafe { ListClass::Get_Item(&raw const gamelist, i) })
                        as *mut libc::c_char);
                    (unsafe { ListClass::Remove_Item(&raw mut gamelist, (item).cast_const()) });
                    {
                        let __p = item;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                                __p,
                                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                    / ::std::mem::size_of::<libc::c_char>(),
                            )))
                        }
                    };
                    if ((i) <= (game_index)) {
                        (unsafe { GadgetClass::Flag_To_Redraw(&raw mut gamelist) });
                        (unsafe {
                            Clear_Player_List_188((&mut playerlist as *mut ColorListClass))
                        });
                        game_index = (unsafe { ListClass::Current_Index(&raw mut gamelist) });
                        (unsafe { Send_Join_Queries_187(game_index, 0, 1) });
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) == (-1_i32)) {
            {
                let mut __tmp_19: CCMessageBox = <CCMessageBox>::zero_init();
                (unsafe {
                    CCMessageBox::Process_2(
                        &mut (*{
                            DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_19);
                            &mut __tmp_19
                        }),
                        271,
                    )
                })
            };
            item =
                ((unsafe { ListClass::Get_Item(&raw const playerlist, 0) }) as *mut libc::c_char);
            (unsafe { ColorListClass::Remove_Item(&raw mut playerlist, (item).cast_const()) });
            {
                let __p = item;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
            (unsafe { GadgetClass::Flag_To_Redraw(&raw mut playerlist) });
            who = (*(unsafe {
                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    0,
                )
            }));
            (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Delete_6(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    0,
                )
            });
            {
                let __p = who;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            {
                let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
                    as *mut u8;
                for offset in 0..::std::mem::size_of::<GlobalPacketType>() {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                    as *mut GlobalPacketType) as *mut ::libc::c_void)
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47)).Command =
                NetCommandType_NET_SIGN_OFF;
            (unsafe {
                strcpy_175(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        .Name
                        .as_mut_ptr(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51)).as_mut_ptr())
                        .cast_const(),
                )
            });
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    )
                }))
            {
                'for_body: {
                    (unsafe {
                        IPXManagerClass::Send_Global_Message(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                                as *mut GlobalPacketType)
                                as *mut ::libc::c_void),
                            (::std::mem::size_of::<GlobalPacketType>() as i32),
                            1,
                            (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Address) as *mut IPXAddressClass),
                        )
                    });
                    (unsafe {
                        IPXManagerClass::Service(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        )
                    });
                }
                i.postfix_inc();
            }
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            (unsafe {
                IPXManagerClass::Send_Global_Message(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                        as *mut GlobalPacketType) as *mut ::libc::c_void),
                    (::std::mem::size_of::<GlobalPacketType>() as i32),
                    0,
                    std::ptr::null_mut(),
                )
            });
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsBridge_43)) != 0) {
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                            as *mut IPXAddressClass),
                    )
                });
                (unsafe {
                    IPXManagerClass::Send_Global_Message(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GPacket_47))
                            as *mut GlobalPacketType)
                            as *mut ::libc::c_void),
                        (::std::mem::size_of::<GlobalPacketType>() as i32),
                        0,
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BridgeNet_44))
                            as *mut IPXAddressClass),
                    )
                });
            }
            'loop_: while ((unsafe {
                IPXManagerClass::Global_Num_Send(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                )
            }) > (0))
                && ((unsafe {
                    IPXManagerClass::Service(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                }) != (0))
            {}
            rc = -1_i32;
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)) = (unsafe {
                DynamicVectorClass_NodeNameType_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57)) = ((unsafe {
                Build_MPlayerID_24(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerColorIdx_58)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerHouse_60)),
                )
            })
                as u8);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_38)) =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioIdx_39)) as u32);
            i = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_NodeNameType_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Players_81)),
                    )
                }))
            {
                'for_body: {
                    if (libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                            .as_mut_ptr())
                        .cast_const(),
                        ((*(*(unsafe {
                            DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Players_81,
                                )),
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
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .anon_12
                            .Player
                            .Color as i32);
                            let _htype: HousesType = (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .anon_12
                            .Player
                            .House;
                            Build_MPlayerID_24(_c_idx, _htype)
                        }) as u8);
                        tmp_id[(i) as usize] = id;
                        (unsafe {
                            let _name: *mut libc::c_char = (*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr();
                            let _address: *mut IPXAddressClass = (&mut ((*(*(unsafe {
                                DynamicVectorClass_NodeNameType_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Players_81,
                                    )),
                                    i,
                                )
                            })))
                            .Address)
                                as *mut IPXAddressClass);
                            IPXManagerClass::Create_Connection(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                                (id as i32),
                                _name,
                                _address,
                            )
                        });
                    } else {
                        tmp_id[(i) as usize] =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57));
                    }
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)))
            {
                'for_body: {
                    min_index = 0;
                    min_id = 255_u8;
                    j = 0;
                    'loop_: while ((j)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)))
                    {
                        'for_body: {
                            if ((tmp_id[(j) as usize] as i32) < (min_id as i32)) {
                                min_id = tmp_id[(j) as usize];
                                min_index = j;
                            }
                        }
                        j.postfix_inc();
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))[(i) as usize] =
                        tmp_id[(min_index) as usize];
                    tmp_id[(min_index) as usize] = 255_u8;
                }
                i.postfix_inc();
            }
            i = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_56)))
            {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))
                        [(i) as usize] as i32)
                        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerLocalID_57))
                            as i32))
                    {
                        (unsafe {
                            strcpy_175(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                    [(i) as usize]
                                    .as_mut_ptr(),
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerName_51))
                                    .as_mut_ptr())
                                .cast_const(),
                            )
                        });
                    } else {
                        (unsafe {
                            let ___dest: *mut libc::c_char =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerNames_53))
                                    [(i) as usize]
                                    .as_mut_ptr();
                            let ___src: *const libc::c_char = (unsafe {
                                IPXManagerClass::Connection_Name(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Ipx_29,
                                    )),
                                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_54))
                                        [(i) as usize] as i32),
                                )
                            })
                            .cast_const();
                            strcpy_175(___dest, ___src)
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                    )
                })
                .wrapping_mul(2_u32),
                120_u32,
            )
        }) as i32);
        starttime = ((unsafe {
            TimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        }) as u32);
        'loop_: while ((((unsafe {
            TimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_17)),
            )
        }) as u32)
            .wrapping_sub(starttime))
            < (i as u32))
        {
            (unsafe {
                IPXManagerClass::Service(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
                )
            });
        }
    }
    (unsafe {
        let _retrydelta: u32 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        })
        .wrapping_add(2_u32);
        let _timeout: u32 = (unsafe {
            IPXManagerClass::Global_Response_Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            )
        })
        .wrapping_mul(4_u32);
        IPXManagerClass::Set_Timing(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Ipx_29)),
            _retrydelta,
            (-1_i32 as u32),
            _timeout,
        )
    });
    (unsafe { Clear_Game_List_191((&mut gamelist as *mut ListClass)) });
    (unsafe { Clear_Player_List_188((&mut playerlist as *mut ColorListClass)) });
    (unsafe { Hide_Mouse_155() });
    (unsafe {
        Load_Title_Screen_146(
            (c"HTITLE.PCX".as_ptr()).cast_mut(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_19))
                as *mut GraphicViewPortClass),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Palette_22)),
        )
    });
    (unsafe { Blit_Hid_Page_To_Seen_Buff_147() });
    (unsafe { Show_Mouse_154() });
    if ((rc) != (-1_i32)) {
        (unsafe { Wait_For_Focus_203() });
    }
    return (rc);
}
pub type anon_205 = u32;
pub const anon_205_BUTTON_CANCEL: anon_205 = 100;
pub const anon_205_BUTTON_GAMELIST: anon_205 = 101;
pub const anon_205_BUTTON_PLAYERLIST: anon_205 = 102;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_MESSAGE: RedrawType = 1;
pub const RedrawType_REDRAW_COLORS: RedrawType = 2;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 3;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 4;
pub const RedrawType_REDRAW_ALL: RedrawType = 4;
impl WeaklyEqualityComparableWithUnsafe for IPXAddressClass {
    unsafe fn not_equal(this: *const Self, addr: *const Self) -> bool {
        ((IPXAddressClass::operator_ne(this, addr)) != 0)
    }
    unsafe fn equal(this: *const Self, addr: *const Self) -> bool {
        ((IPXAddressClass::operator_eq(this, addr)) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Stub_CallBackCalls_85);
    std::cell::LazyCell::force(&*&raw const InputQueue_117);
    std::cell::LazyCell::force(&*&raw const InputHead_118);
    std::cell::LazyCell::force(&*&raw const InputTail_119);
    std::cell::LazyCell::force(&*&raw const GlobalQueue_122);
    std::cell::LazyCell::force(&*&raw const GlobalAddrQueue_123);
    std::cell::LazyCell::force(&*&raw const GlobalHead_124);
    std::cell::LazyCell::force(&*&raw const GlobalTail_125);
    std::cell::LazyCell::force(&*&raw const Stub_VersionValue_86);
    std::cell::LazyCell::force(&*&raw const Stub_ReadSettingsCalls_87);
    std::cell::LazyCell::force(&*&raw const Stub_WriteSettingsCalls_88);
    std::cell::LazyCell::force(&*&raw const Stub_SpawnWChatResult_89);
    std::cell::LazyCell::force(&*&raw const Stub_SendDDECalls_90);
    std::cell::LazyCell::force(&*&raw const Stub_SendDDEResult_91);
    std::cell::LazyCell::force(&*&raw const Stub_MessageBoxCalls_92);
    std::cell::LazyCell::force(&*&raw const Stub_LastMessageBoxText_93);
    std::cell::LazyCell::force(&*&raw const Stub_LastMessageBoxCaption_94);
    std::cell::LazyCell::force(&*&raw const Stub_DebugStringCalls_95);
    std::cell::LazyCell::force(&*&raw const Stub_LastDebugString_96);
    std::cell::LazyCell::force(&*&raw const Stub_TextPrintCalls_97);
    std::cell::LazyCell::force(&*&raw const Stub_LastPrintText_98);
    std::cell::LazyCell::force(&*&raw const Stub_LastPrintX_99);
    std::cell::LazyCell::force(&*&raw const Stub_LastPrintY_100);
    std::cell::LazyCell::force(&*&raw const Stub_LastPrintFore_101);
    std::cell::LazyCell::force(&*&raw const Stub_LastPrintBack_102);
    std::cell::LazyCell::force(&*&raw const Stub_LastPrintFlags_103);
    std::cell::LazyCell::force(&*&raw const Stub_DialogBoxCalls_104);
    std::cell::LazyCell::force(&*&raw const Stub_DrawBoxCalls_105);
    std::cell::LazyCell::force(&*&raw const Stub_LoadTitleCalls_106);
    std::cell::LazyCell::force(&*&raw const Stub_SetPaletteCalls_107);
    std::cell::LazyCell::force(&*&raw const Stub_BlitCalls_108);
    std::cell::LazyCell::force(&*&raw const Stub_MouseState_109);
    std::cell::LazyCell::force(&*&raw const Stub_ShowMouseCalls_110);
    std::cell::LazyCell::force(&*&raw const Stub_HideMouseCalls_111);
    std::cell::LazyCell::force(&*&raw const Stub_FocusChecks_112);
    std::cell::LazyCell::force(&*&raw const Stub_FocusAfterChecks_113);
    std::cell::LazyCell::force(&*&raw const Stub_ShowWindowCalls_114);
    std::cell::LazyCell::force(&*&raw const TheirProcessTime_74);
    std::cell::LazyCell::force(&*&raw const BuildLevel_75);
    std::cell::LazyCell::force(&*&raw const Seed_76);
    std::cell::LazyCell::force(&*&raw const CustomSeed_77);
    std::cell::LazyCell::force(&*&raw const MPlayerMax_78);
    std::cell::LazyCell::force(&*&raw const GameStatisticsPacketSent_79);
    std::cell::LazyCell::force(&*&raw const Stub_SetForegroundCalls_115);
    std::cell::LazyCell::force(&*&raw const PaletteStorage_129);
    std::cell::LazyCell::force(&*&raw const Ipx_29);
    std::cell::LazyCell::force(&*&raw const Winsock_30);
    std::cell::LazyCell::force(&*&raw const DDEServer_32);
    std::cell::LazyCell::force(&*&raw const TickCount_17);
    std::cell::LazyCell::force(&*&raw const Special_36);
    std::cell::LazyCell::force(&*&raw const Options_33);
    std::cell::LazyCell::force(&*&raw const Map_34);
    std::cell::LazyCell::force(&*&raw const Messages_35);
    std::cell::LazyCell::force(&*&raw const SeenBuff_18);
    std::cell::LazyCell::force(&*&raw const HidPage_19);
    std::cell::LazyCell::force(&*&raw const LogicPage_20);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_21);
    std::cell::LazyCell::force(&*&raw const Palette_22);
    std::cell::LazyCell::force(&*&raw const KeyboardStorage_130);
    std::cell::LazyCell::force(&*&raw const _Kbd_25);
    std::cell::LazyCell::force(&*&raw const GameInFocus_26);
    std::cell::LazyCell::force(&*&raw const InMainLoop_27);
    std::cell::LazyCell::force(&*&raw const MainWindow_28);
    std::cell::LazyCell::force(&*&raw const GameToPlay_37);
    std::cell::LazyCell::force(&*&raw const Scenario_38);
    std::cell::LazyCell::force(&*&raw const ScenarioIdx_39);
    std::cell::LazyCell::force(&*&raw const IsV107_40);
    std::cell::LazyCell::force(&*&raw const NetOpen_41);
    std::cell::LazyCell::force(&*&raw const NetStealth_42);
    std::cell::LazyCell::force(&*&raw const IsBridge_43);
    std::cell::LazyCell::force(&*&raw const BridgeNet_44);
    std::cell::LazyCell::force(&*&raw const MetaPacket_45);
    std::cell::LazyCell::force(&*&raw const MetaSize_46);
    std::cell::LazyCell::force(&*&raw const GPacket_47);
    std::cell::LazyCell::force(&*&raw const GPacketlen_48);
    std::cell::LazyCell::force(&*&raw const GAddress_49);
    std::cell::LazyCell::force(&*&raw const GProductID_50);
    std::cell::LazyCell::force(&*&raw const MPlayerName_51);
    std::cell::LazyCell::force(&*&raw const MPlayerGameName_52);
    std::cell::LazyCell::force(&*&raw const MPlayerNames_53);
    std::cell::LazyCell::force(&*&raw const MPlayerID_54);
    std::cell::LazyCell::force(&*&raw const MPlayerHouses_55);
    std::cell::LazyCell::force(&*&raw const MPlayerCount_56);
    std::cell::LazyCell::force(&*&raw const MPlayerLocalID_57);
    std::cell::LazyCell::force(&*&raw const MPlayerColorIdx_58);
    std::cell::LazyCell::force(&*&raw const MPlayerPrefColor_59);
    std::cell::LazyCell::force(&*&raw const MPlayerHouse_60);
    std::cell::LazyCell::force(&*&raw const MPlayerBases_61);
    std::cell::LazyCell::force(&*&raw const MPlayerCredits_62);
    std::cell::LazyCell::force(&*&raw const MPlayerTiberium_63);
    std::cell::LazyCell::force(&*&raw const MPlayerGoodies_64);
    std::cell::LazyCell::force(&*&raw const MPlayerGhosts_65);
    std::cell::LazyCell::force(&*&raw const MPlayerSolo_66);
    std::cell::LazyCell::force(&*&raw const MPlayerUnitCount_67);
    std::cell::LazyCell::force(&*&raw const MPlayerMaxAhead_68);
    std::cell::LazyCell::force(&*&raw const MPlayerCountMin_69);
    std::cell::LazyCell::force(&*&raw const MPlayerCountMax_70);
    std::cell::LazyCell::force(&*&raw const MPlayerGColors_72);
    std::cell::LazyCell::force(&*&raw const MPlayerTColors_71);
    std::cell::LazyCell::force(&*&raw const ColorUsed_73);
    std::cell::LazyCell::force(&*&raw const Games_80);
    std::cell::LazyCell::force(&*&raw const Players_81);
    std::cell::LazyCell::force(&*&raw const MPlayerScenarios_82);
    std::cell::LazyCell::force(&*&raw const MPlayerFilenum_83);
    std::cell::LazyCell::force(&*&raw const HousePool_131);
}
