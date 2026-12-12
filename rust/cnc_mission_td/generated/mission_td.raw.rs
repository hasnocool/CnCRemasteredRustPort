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
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct, value)]
#[cpp_into(i32, to_i32)]
pub struct TCountDownTimerClass {
    Started: i32,
    DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0));
        (*this).DelayTime = set;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Started = -1_i32;
        (*this).DelayTime = 0;
    }
    pub unsafe fn Get_Start(this: *const Self) -> i32 {
        return ((*this).Started);
    }
    pub unsafe fn Get_Delay(this: *const Self) -> i32 {
        return ((*this).DelayTime);
    }
    pub unsafe fn Active(this: *const Self) -> bool {
        return (((*this).Started) != (-1_i32));
    }
    pub unsafe fn Expired(this: *const Self) -> i32 {
        return (((unsafe { TCountDownTimerClass::Time(this) }) == (0)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_0)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return (remain);
    }
    pub unsafe fn operator_assign_11(this: *mut Self, mut set: i32) -> *mut TCountDownTimerClass {
        (unsafe { TCountDownTimerClass::Set(this, set) });
        return &mut (*this);
    }
}
impl DestructibleUnsafe for TCountDownTimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TCountDownTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TCountDownTimerClass::construct(this, 0);
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Strength: i16,
    pub AICalls: i32,
}
impl ObjectClass {
    pub unsafe fn AI(this: *mut Self) {
        (*this).AICalls.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).AICalls).write(0);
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
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct MissionClass {
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: libc::c_char,
    Timer: TCountDownTimerClass,
}
impl DefaultConstructibleUnsafe for MissionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(0_i8);
        (&raw mut (*this).SuspendedMission).write(0_i8);
        (&raw mut (*this).MissionQueue).write(0_i8);
        (&raw mut (*this).Status).write((0 as libc::c_char));
        TCountDownTimerClass::construct(&raw mut (*this).Timer, 0);
        (*this).Status = (0 as libc::c_char);
        (unsafe { TCountDownTimerClass::operator_assign_11(&raw mut (*this).Timer, 0) });
        (*this).Mission = MissionType_MISSION_NONE;
        (*this).SuspendedMission = MissionType_MISSION_NONE;
        (*this).MissionQueue = MissionType_MISSION_NONE;
    }
}
impl DestructibleUnsafe for MissionClass {
    unsafe fn destroy(this: *mut Self) {
        DestructibleUnsafe::destroy(&raw mut (*this).Timer);
    }
}
impl MissionClass {
    unsafe fn Mission_Sleep(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Ambush(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Attack(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Capture(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Guard(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Hunt(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Timed_Hunt(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Move(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Retreat(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Return(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Stop(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Unload(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Enter(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Construction(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Repair(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Mission_Missile(&mut self) -> i32 {
        return ((15) * (30));
    }
}
impl MissionClass {
    unsafe fn Set_Mission(&mut self, mission: MissionType) {
        self.Mission = mission;
        self.MissionQueue = MissionType_MISSION_NONE;
    }
}
impl MissionClass {
    unsafe fn Get_Mission(&self) -> MissionType {
        return (if ((self.Mission as i32) == (MissionType_MISSION_NONE as i32)) {
            self.MissionQueue
        } else {
            self.Mission
        });
    }
}
impl MissionClass {
    unsafe fn AI(&mut self) {
        (unsafe { ObjectClass::AI((self as *mut MissionClass)) });
        if ((unsafe { TCountDownTimerClass::Expired(&raw const self.Timer) }) != 0)
            && ((self.Strength as i32) > (0))
        {
            'switch: {
                match { (self.Mission as i32) } {
                    __v if __v == (MissionType_MISSION_GUARD as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Guard() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ENTER as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Enter() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CONSTRUCTION as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Construction() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_DECONSTRUCTION as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Deconstruction() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CAPTURE as i32)
                        || __v == (MissionType_MISSION_SABOTAGE as i32) =>
                    {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Capture() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_MOVE as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Move() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ATTACK as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Attack() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETREAT as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Retreat() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HARVEST as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Harvest() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_GUARD_AREA as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Guard_Area() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETURN as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Return() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_STOP as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Stop() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_AMBUSH as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Ambush() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HUNT as i32)
                        || __v == (MissionType_MISSION_RESCUE as i32) =>
                    {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Hunt() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_TIMED_HUNT as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Timed_Hunt() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_UNLOAD as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Unload() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_REPAIR as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Repair() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_MISSILE as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Missile() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Sleep() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                }
            };
        }
    }
}
impl MissionClass {
    unsafe fn Commence(&mut self) -> bool {
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.Mission = self.MissionQueue;
            self.MissionQueue = MissionType_MISSION_NONE;
            (unsafe { TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, 0) });
            self.Status = (0 as libc::c_char);
            return (true);
        }
        return (false);
    }
}
impl MissionClass {
    unsafe fn Assign_Mission(&mut self, order: MissionType) {
        if ((order as i32) == (MissionType_MISSION_NONE as i32))
            || ((self.Mission as i32) == (order as i32))
        {
            return;
        }
        self.MissionQueue = order;
    }
}
impl MissionClass {
    pub unsafe fn Mission_From_Name(mut name: *const libc::c_char) -> MissionType {
        let mut order: MissionType = 0_i8;
        if !(name).is_null() {
            order = MissionType_MISSION_FIRST;
            'loop_: while ((order as i32) < (MissionType_MISSION_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_2(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Missions_1))
                                [(order) as usize],
                            name,
                        )
                    }) == (0))
                    {
                        return (order);
                    }
                }
                order = (((order as i32) + (1)) as MissionType);
            }
        }
        return (MissionType_MISSION_NONE);
    }
}
impl MissionClass {
    pub unsafe fn Mission_Name(mut mission: MissionType) -> *const libc::c_char {
        return (if ((mission as i32) == (MissionType_MISSION_NONE as i32)) {
            c"None".as_ptr()
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Missions_1))[(mission) as usize]
        });
    }
}
impl MissionClass {
    unsafe fn Override_Mission(&mut self, mission: MissionType, _a1: u16, _a2: u16) {
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.SuspendedMission = self.MissionQueue;
        } else {
            self.SuspendedMission = self.Mission;
        }
        (unsafe { self.Assign_Mission(mission) });
    }
}
impl MissionClass {
    unsafe fn Restore_Mission(&mut self) -> bool {
        if ((self.SuspendedMission as i32) != (MissionType_MISSION_NONE as i32)) {
            (unsafe {
                let _order: MissionType = self.SuspendedMission;
                self.Assign_Mission(_order)
            });
            self.SuspendedMission = MissionType_MISSION_NONE;
            return (true);
        }
        return (false);
    }
}
static mut Missions_1: std::cell::LazyCell<[*const libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Sleep".as_ptr(),
            c"Attack".as_ptr(),
            c"Move".as_ptr(),
            c"Retreat".as_ptr(),
            c"Guard".as_ptr(),
            c"Sticky".as_ptr(),
            c"Enter".as_ptr(),
            c"Capture".as_ptr(),
            c"Harvest".as_ptr(),
            c"Area Guard".as_ptr(),
            c"Return".as_ptr(),
            c"Stop".as_ptr(),
            c"Ambush".as_ptr(),
            c"Hunt".as_ptr(),
            c"Timed Hunt".as_ptr(),
            c"Unload".as_ptr(),
            c"Sabotage".as_ptr(),
            c"Construction".as_ptr(),
            c"Selling".as_ptr(),
            c"Repair".as_ptr(),
            c"Rescue".as_ptr(),
            c"Missile".as_ptr(),
        ]
    });
unsafe impl ObjectClass for MissionClass {
    unsafe fn Get_Mission(&self) -> MissionType {
        return (if ((self.Mission as i32) == (MissionType_MISSION_NONE as i32)) {
            self.MissionQueue
        } else {
            self.Mission
        });
    }
    unsafe fn Assign_Mission(&mut self, order: MissionType) {
        if ((order as i32) == (MissionType_MISSION_NONE as i32))
            || ((self.Mission as i32) == (order as i32))
        {
            return;
        }
        self.MissionQueue = order;
    }
    unsafe fn Commence(&mut self) -> bool {
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.Mission = self.MissionQueue;
            self.MissionQueue = MissionType_MISSION_NONE;
            (unsafe { TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, 0) });
            self.Status = (0 as libc::c_char);
            return (true);
        }
        return (false);
    }
    unsafe fn AI(&mut self) {
        (unsafe { ObjectClass::AI((self as *mut MissionClass)) });
        if ((unsafe { TCountDownTimerClass::Expired(&raw const self.Timer) }) != 0)
            && ((self.Strength as i32) > (0))
        {
            'switch: {
                match { (self.Mission as i32) } {
                    __v if __v == (MissionType_MISSION_GUARD as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Guard() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ENTER as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Enter() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CONSTRUCTION as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Construction() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_DECONSTRUCTION as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Deconstruction() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_CAPTURE as i32)
                        || __v == (MissionType_MISSION_SABOTAGE as i32) =>
                    {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Capture() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_MOVE as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Move() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_ATTACK as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Attack() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETREAT as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Retreat() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HARVEST as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Harvest() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_GUARD_AREA as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Guard_Area() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_RETURN as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Return() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_STOP as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Stop() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_AMBUSH as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Ambush() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_HUNT as i32)
                        || __v == (MissionType_MISSION_RESCUE as i32) =>
                    {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Hunt() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_TIMED_HUNT as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Timed_Hunt() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_UNLOAD as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Unload() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_REPAIR as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Repair() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    __v if __v == (MissionType_MISSION_MISSILE as i32) => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Missile() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                    _ => {
                        (unsafe {
                            let _set: i32 = (unsafe { self.Mission_Sleep() });
                            TCountDownTimerClass::operator_assign_11(&raw mut self.Timer, _set)
                        });
                        break 'switch;
                    }
                }
            };
        }
    }
    unsafe fn Mission_Sleep(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Ambush(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Attack(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Capture(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Guard(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Guard_Area(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Harvest(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Hunt(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Timed_Hunt(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Move(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Retreat(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Return(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Stop(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Unload(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Enter(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Construction(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Deconstruction(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Repair(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Mission_Missile(&mut self) -> i32 {
        return ((15) * (30));
    }
    unsafe fn Set_Mission(&mut self, mission: MissionType) {
        self.Mission = mission;
        self.MissionQueue = MissionType_MISSION_NONE;
    }
    unsafe fn Override_Mission(&mut self, mission: MissionType, _a1: u16, _a2: u16) {
        if ((self.MissionQueue as i32) != (MissionType_MISSION_NONE as i32)) {
            self.SuspendedMission = self.MissionQueue;
        } else {
            self.SuspendedMission = self.Mission;
        }
        (unsafe { self.Assign_Mission(mission) });
    }
    unsafe fn Restore_Mission(&mut self) -> bool {
        if ((self.SuspendedMission as i32) != (MissionType_MISSION_NONE as i32)) {
            (unsafe {
                let _order: MissionType = self.SuspendedMission;
                self.Assign_Mission(_order)
            });
            self.SuspendedMission = MissionType_MISSION_NONE;
            return (true);
        }
        return (false);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Missions_1);
}
