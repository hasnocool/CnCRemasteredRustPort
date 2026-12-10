extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Straw {
    pub Data: *const u8,
    pub Len: i32,
    pub Pos: i32,
}
impl Straw {
    pub unsafe fn construct_1(this: *mut Self, mut data: *const u8, mut len: i32) {
        (&raw mut (*this).Data).write(data);
        (&raw mut (*this).Len).write(len);
        (&raw mut (*this).Pos).write(0);
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null());
        (&raw mut (*this).Len).write(0);
        (&raw mut (*this).Pos).write(0);
    }
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = <Straw>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Pipe {
    pub Data: *mut u8,
    pub Cap: i32,
    pub Len: i32,
}
impl Pipe {
    pub unsafe fn construct_1(this: *mut Self, mut data: *mut u8, mut cap: i32) {
        (&raw mut (*this).Data).write(data);
        (&raw mut (*this).Cap).write(cap);
        (&raw mut (*this).Len).write(0);
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).Cap).write(0);
        (&raw mut (*this).Len).write(0);
    }
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = <Pipe>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Id: i32,
    pub Next: *mut ObjectClass,
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MissionClass {}
impl DefaultConstructibleUnsafe for MissionClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for MissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionClass = <MissionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RadioClass {
    pub Radio: *mut RadioClass,
}
impl DefaultConstructibleUnsafe for RadioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Radio).write(std::ptr::null_mut());
    }
}
impl Default for RadioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RadioClass = <RadioClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CargoClass {
    pub CargoHold: *mut FootClass,
}
impl DefaultConstructibleUnsafe for CargoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CargoHold).write(std::ptr::null_mut());
    }
}
impl Default for CargoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CargoClass = <CargoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = <TechnoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FootClass {
    pub Member: *mut FootClass,
    pub IsActive: bool,
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).IsActive).write(false);
    }
}
impl Default for FootClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FootClass = <FootClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletClass {
    pub Payback: *mut TechnoClass,
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Payback).write(std::ptr::null_mut());
    }
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = <BulletClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub Member: *mut FootClass,
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Member).write(std::ptr::null_mut());
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = <TeamClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub Id: i32,
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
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
pub struct TeamMemberClass {
    pub Class: *mut TechnoTypeClass,
    pub Quantity: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub ClassCount: i32,
    pub Members: [TeamMemberClass; 5],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ClassCount).write(0);
        (&raw mut (*this).Members).write([<TeamMemberClass>::default(); 5]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (5)) {
                'for_body: {
                    (*this).Members[(i) as usize].Class = std::ptr::null_mut();
                    (*this).Members[(i) as usize].Quantity = 0;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TActionClass {
    pub CodeCalls: i32,
    pub DecodeCalls: i32,
}
impl DefaultConstructibleUnsafe for TActionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CodeCalls).write(0);
        (&raw mut (*this).DecodeCalls).write(0);
    }
}
impl Default for TActionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TActionClass = <TActionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {
    pub Action1: TActionClass,
    pub Action2: TActionClass,
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Action1);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Action2);
    }
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = <TriggerTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: i32,
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(0);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
    pub ActLike: i32,
    pub RemapColor: i32,
    pub Credits: i32,
    pub InitCalls: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write(0);
        (&raw mut (*this).RemapColor).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).InitCalls).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FactoryClass {
    pub Object: *mut TechnoClass,
    pub House: *mut HouseClass,
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Object).write(std::ptr::null_mut());
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TimerStub {
    pub StopCalls: i32,
    pub StartCalls: i32,
}
impl DefaultConstructibleUnsafe for TimerStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StopCalls).write(0);
        (&raw mut (*this).StartCalls).write(0);
    }
}
impl Default for TimerStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerStub = <TimerStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScoreClass {
    pub RealTime: TimerStub,
}
impl DefaultConstructibleUnsafe for ScoreClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RealTime);
    }
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = <ScoreClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LayerClass {
    pub Items: [*mut ObjectClass; 64],
    pub ItemCount: i32,
}
impl DefaultConstructibleUnsafe for LayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ItemCount).write(0);
        (unsafe { LayerClass::Clear(this) });
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = <LayerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut RegObjects_0: std::cell::LazyCell<[*mut ObjectClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegTechnos_1: std::cell::LazyCell<[*mut TechnoClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegTypes_2: std::cell::LazyCell<[*mut TechnoTypeClass; 128]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 128] });
pub static mut RegHouses_3: std::cell::LazyCell<[*mut HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 16] });
impl Straw {}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut buf: *mut ::libc::c_void, mut len: i32) -> i32 {
        if ((((*this).Pos) + (len)) > ((*this).Len)) {
            return 0;
        }
        {
            let mut __tmp_0 =
                { ((*this).Data.offset(((*this).Pos) as isize) as *const ::libc::c_void) };
            let mut __tmp_1 = { (len as usize) };
            if __tmp_1 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_0, buf, __tmp_1)
            }
            buf
        };
        (*this).Pos += len;
        return len;
    }
}
impl Pipe {}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut buf: *const ::libc::c_void, mut len: i32) -> i32 {
        if ((((*this).Len) + (len)) > ((*this).Cap)) {
            return 0;
        }
        {
            let mut __tmp_2 =
                { ((*this).Data.offset(((*this).Len) as isize) as *mut ::libc::c_void) };
            let mut __tmp_3 = { (len as usize) };
            if __tmp_3 != 0 {
                ::std::ptr::copy_nonoverlapping(buf, __tmp_2, __tmp_3)
            }
            __tmp_2
        };
        (*this).Len += len;
        return len;
    }
}
impl ObjectClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl TechnoTypeClass {
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Id as i32);
    }
}
impl TActionClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (*this).CodeCalls.postfix_inc();
    }
}
impl TActionClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (*this).DecodeCalls.postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn Init_Data(this: *mut Self, mut color: i32, mut house: i32, mut credits: i32) {
        (*this).RemapColor = color;
        (*this).ActLike = house;
        (*this).Credits = credits;
        (*this).InitCalls.postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegHouses_3))
            [((house) & (15)) as usize];
    }
}
impl TimerStub {
    pub unsafe fn Stop(this: *mut Self) {
        (*this).StopCalls.postfix_inc();
    }
}
impl TimerStub {
    pub unsafe fn Start(this: *mut Self) {
        (*this).StartCalls.postfix_inc();
    }
}
impl LayerClass {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ItemCount;
    }
}
impl LayerClass {
    pub unsafe fn operator_index_3(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut (*this).Items[(index) as usize];
    }
}
impl LayerClass {
    pub unsafe fn operator_index_4(this: *const Self, mut index: i32) -> *mut ObjectClass {
        return (*this).Items[(index) as usize];
    }
}
impl LayerClass {
    pub unsafe fn Add(this: *mut Self, mut ptr: *mut ObjectClass) {
        if (((*this).ItemCount) < (64)) {
            (*this).Items[((*this).ItemCount.postfix_inc()) as usize] = ptr;
        }
    }
}
impl LayerClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ItemCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn As_Techno_4(mut target: i32, mut _a1: bool) -> *mut TechnoClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTechnos_1))
        [((target) & (127)) as usize];
}
pub unsafe fn As_Object_5(mut target: i32, mut _a1: bool) -> *mut ObjectClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegObjects_0))
        [((target) & (127)) as usize];
}
pub unsafe fn As_TechnoType_6(mut target: i32) -> *mut TechnoTypeClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTypes_2))
        [((target) & (127)) as usize];
}
pub unsafe fn CNC_IOObj_RegisterObject_7(mut ptr: *mut ObjectClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegObjects_0))
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterTechno_8(mut ptr: *mut TechnoClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegObjects_0))
            [(((*ptr).Id) & (127)) as usize] = ptr;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTechnos_1))
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterFoot_9(mut ptr: *mut FootClass) {
    if !(ptr).is_null() {
        (unsafe { CNC_IOObj_RegisterTechno_8(ptr) });
    }
}
pub unsafe fn CNC_IOObj_RegisterTechnoType_10(mut ptr: *mut TechnoTypeClass) {
    if !(ptr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RegTypes_2))
            [(((*ptr).Id) & (127)) as usize] = ptr;
    }
}
pub unsafe fn CNC_IOObj_RegisterHouse_11(mut index: i32, mut ptr: *mut HouseClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RegHouses_3))[((index) & (15)) as usize] = ptr;
}
pub unsafe fn CNC_IOObj_HouseIndex_12(mut ptr: *mut HouseClass) -> i32 {
    if !(!(ptr).is_null()) {
        return -1_i32;
    }
    let mut v: usize = (ptr as usize);
    if ((v) < (16_usize)) {
        return (v as i32);
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RegHouses_3))[(i) as usize])
                    == (ptr))
                {
                    return i;
                }
            }
            i.postfix_inc();
        }
    }
    return -2_i32;
}
impl TeamTypeClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (*this).Members[(i) as usize].Class = ((unsafe {
                        TechnoTypeClass::As_Target(
                            &raw const (*((*this).Members[(i) as usize].Class).cast_const()),
                        )
                    })
                        as *mut TechnoTypeClass);
                    assert!(!(((*this).Members[(i) as usize].Class).is_null()));
                }
                i.postfix_inc();
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (*this).Members[(i) as usize].Class =
                        (unsafe { As_TechnoType_6(((*this).Members[(i) as usize].Class as i32)) });
                    assert!(!(((*this).Members[(i) as usize].Class).is_null()));
                }
                i.postfix_inc();
            }
        }
    }
}
impl TeamClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Member).is_null() {
            (*this).Member = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Member)) })
                as *mut FootClass);
        }
    }
}
impl TeamClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Member).is_null() {
            (*this).Member =
                ((unsafe { As_Techno_4(((*this).Member as i32), false) }) as *mut FootClass);
            assert!(!(((*this).Member).is_null()));
        }
    }
}
impl TriggerTypeClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { TActionClass::Code_Pointers(&raw mut (*this).Action1) });
        (unsafe { TActionClass::Code_Pointers(&raw mut (*this).Action2) });
    }
}
impl TriggerTypeClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { TActionClass::Decode_Pointers(&raw mut (*this).Action1) });
        (unsafe { TActionClass::Decode_Pointers(&raw mut (*this).Action2) });
    }
}
impl BulletClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Payback).is_null() {
            (*this).Payback = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Payback)) })
                as *mut TechnoClass);
        }
        (unsafe { ObjectClass::Code_Pointers(this) });
    }
}
impl BulletClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Payback).is_null() {
            (*this).Payback = (unsafe { As_Techno_4(((*this).Payback as i32), false) });
            assert!(!(((*this).Payback).is_null()));
        }
        (unsafe { ObjectClass::Decode_Pointers(this) });
    }
}
impl FactoryClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Object).is_null() {
            (*this).Object = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Object)) })
                as *mut TechnoClass);
        }
        ((*this).House) = ((*(*(*this).House).Class).House as *mut HouseClass);
    }
}
impl FactoryClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Object).is_null() {
            (*this).Object = (unsafe { As_Techno_4(((*this).Object as i32), false) });
            assert!(!(((*this).Object).is_null()));
        }
        let mut house_ptr_val: u32 = (*((&mut (*this).House as *mut *mut HouseClass) as *mut u32));
        ((*this).House) = (unsafe { HouseClass::As_Pointer((house_ptr_val as i32)) });
        assert!(!(((*this).House).is_null()));
    }
}
impl LayerClass {
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        let mut count: i32 = 0_i32;
        if (((unsafe {
            let _buf: *mut ::libc::c_void = ((&mut count as *mut i32) as *mut ::libc::c_void);
            let _len: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _buf, _len)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        (unsafe { LayerClass::Clear(this) });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    let mut ptr: *mut ObjectClass = std::ptr::null_mut();
                    if (((unsafe {
                        Straw::Get(
                            &raw mut (*file),
                            ((&mut ptr as *mut *mut ObjectClass) as *mut ::libc::c_void),
                            (::std::mem::size_of::<*mut ObjectClass>() as i32),
                        )
                    }) as usize)
                        != (::std::mem::size_of::<*mut ObjectClass>()))
                    {
                        return (false);
                    }
                    (unsafe { LayerClass::Add(this, ptr) });
                }
                index.postfix_inc();
            }
        }
        return (true);
    }
}
impl LayerClass {
    pub unsafe fn Save(this: *const Self, file: *mut Pipe) -> bool {
        let mut count: i32 = (unsafe { LayerClass::Count(this) });
        (unsafe {
            let _buf: *const ::libc::c_void = ((&mut count as *mut i32) as *const ::libc::c_void);
            let _len: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _buf, _len)
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (count)) {
                'for_body: {
                    let mut ptr: *mut ObjectClass =
                        (unsafe { LayerClass::operator_index_4(&raw const (*this), index) });
                    (unsafe {
                        Pipe::Put(
                            &raw mut (*file),
                            ((&mut ptr as *mut *mut ObjectClass) as *const ::libc::c_void),
                            (::std::mem::size_of::<*mut ObjectClass>() as i32),
                        )
                    });
                }
                index.postfix_inc();
            }
        }
        return (true);
    }
}
impl LayerClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (unsafe { LayerClass::Count((this).cast_const()) })) {
                'for_body: {
                    let mut obj: *mut ObjectClass =
                        (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index) }));
                    assert!(!((obj).is_null()));
                    (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index) })) =
                        ((unsafe { ObjectClass::As_Target(&raw const (*(obj).cast_const())) })
                            as *mut ObjectClass);
                }
                index.postfix_inc();
            }
        }
    }
}
impl LayerClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (unsafe { LayerClass::Count((this).cast_const()) })) {
                'for_body: {
                    let mut target: i32 =
                        ((*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index) }))
                            as i32);
                    (*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index) })) =
                        (unsafe { As_Object_5(target, false) });
                    assert!(
                        !((*(unsafe { LayerClass::operator_index_3(&raw mut (*this), index,) }))
                            .is_null())
                    );
                }
                index.postfix_inc();
            }
        }
    }
}
impl HouseClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {}
}
impl HouseClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe {
            let _color: i32 = (*this).RemapColor;
            let _house: i32 = (*this).ActLike;
            let _credits: i32 = (*this).Credits;
            HouseClass::Init_Data(this, _color, _house, _credits)
        });
    }
}
impl ScoreClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { TimerStub::Stop(&raw mut (*this).RealTime) });
    }
}
impl ScoreClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { TimerStub::Start(&raw mut (*this).RealTime) });
    }
}
impl FootClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if (!(((*this).Member).is_null())) && ((*(*this).Member).IsActive) {
            (*this).Member = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Member)) })
                as *mut FootClass);
        } else {
            (*this).Member = std::ptr::null_mut();
        }
        (unsafe { TechnoClass::Code_Pointers(this) });
    }
}
impl FootClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if (((*this).Member as i32) != (0)) {
            (*this).Member =
                ((unsafe { As_Techno_4(((*this).Member as i32), false) }) as *mut FootClass);
            assert!(!(((*this).Member).is_null()));
        }
        (unsafe { TechnoClass::Decode_Pointers(this) });
    }
}
impl RadioClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Radio).is_null() {
            (*this).Radio = ((unsafe { ObjectClass::As_Target(&raw const (*(*this).Radio)) })
                as *mut RadioClass);
        }
        (unsafe { ObjectClass::Code_Pointers(this) });
    }
}
impl RadioClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Radio).is_null() {
            (*this).Radio = (unsafe { As_Techno_4(((*this).Radio as i32), false) });
            assert!(!(((*this).Radio).is_null()));
        }
        (unsafe { ObjectClass::Decode_Pointers(this) });
    }
}
impl TechnoClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        (unsafe { CargoClass::Code_Pointers(this) });
        (unsafe { RadioClass::Code_Pointers(this) });
    }
}
impl TechnoClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        (unsafe { CargoClass::Decode_Pointers(this) });
        (unsafe { RadioClass::Decode_Pointers(this) });
    }
}
impl CargoClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).CargoHold).is_null() {
            (*this).CargoHold =
                ((unsafe { ObjectClass::As_Target(&raw const (*(*this).CargoHold)) })
                    as *mut FootClass);
        }
    }
}
impl CargoClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).CargoHold).is_null() {
            (*this).CargoHold =
                ((unsafe { As_Techno_4(((*this).CargoHold as i32), false) }) as *mut FootClass);
            assert!(!(((*this).CargoHold).is_null()));
        }
    }
}
impl ObjectClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).Next).is_null() {
            (*this).Next =
                ((unsafe { ObjectClass::As_Target(&raw const (*((*this).Next).cast_const())) })
                    as *mut ObjectClass);
        }
    }
}
impl ObjectClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if !((*this).Next).is_null() {
            (*this).Next = (unsafe { As_Object_5(((*this).Next as i32), false) });
            assert!(!(((*this).Next).is_null()));
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const RegObjects_0);
    std::cell::LazyCell::force(&*&raw const RegTechnos_1);
    std::cell::LazyCell::force(&*&raw const RegTypes_2);
    std::cell::LazyCell::force(&*&raw const RegHouses_3);
}
