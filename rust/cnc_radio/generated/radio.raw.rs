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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub const RadioMessageType_RADIO_CANT: RadioMessageType = 30;
pub const RadioMessageType_RADIO_ALL_DONE: RadioMessageType = 31;
pub const RadioMessageType_RADIO_NEED_REPAIR: RadioMessageType = 32;
pub const RadioMessageType_RADIO_ON_DEPOT: RadioMessageType = 33;
pub const RadioMessageType_RADIO_COUNT: RadioMessageType = 34;
pub type MarkType = u8;
pub const MarkType_MARK_UP: MarkType = 0;
pub const MarkType_MARK_DOWN: MarkType = 1;
pub const MarkType_MARK_CHANGE: MarkType = 2;
pub const MarkType_MARK_OVERLAP_DOWN: MarkType = 3;
pub const MarkType_MARK_OVERLAP_UP: MarkType = 4;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MissionClass {
    pub Strength: i16,
    pub IsInLimbo: u32,
    pub IsToDisplay: u32,
    pub MarkCalls: u32,
}
impl DefaultConstructibleUnsafe for MissionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Strength).write(0_i16);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsToDisplay).write(0_u32);
        (&raw mut (*this).MarkCalls).write(0_u32);
        (*this).Strength = 0_i16;
        (*this).IsInLimbo = (false as u32);
        (*this).IsToDisplay = (false as u32);
        (*this).MarkCalls = 0_u32;
    }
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
impl MissionClass {
    pub unsafe fn Receive_Message(
        this: *mut Self,
        mut _a0: *mut RadioClass,
        mut message: RadioMessageType,
        _a2: *mut i32,
    ) -> RadioMessageType {
        'switch: {
            match { (message as i32) } {
                __v if __v == (RadioMessageType_RADIO_REDRAW as i32) => {
                    (unsafe { MissionClass::Mark(this, MarkType_MARK_CHANGE) });
                    return (RadioMessageType_RADIO_ROGER);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return (RadioMessageType_RADIO_STATIC);
    }
}
impl MissionClass {
    pub unsafe fn Limbo(this: *mut Self) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_0))
            && (!((*this).IsInLimbo != 0))
        {
            (unsafe { MissionClass::Mark(this, MarkType_MARK_UP) });
            (*this).IsInLimbo = (true as u32);
            (*this).IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
}
impl MissionClass {
    pub unsafe fn Mark(this: *mut Self, mut _a0: MarkType) -> bool {
        (*this).MarkCalls.postfix_inc();
        return (true);
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct RadioClass {
    Old: [RadioMessageType; 3],
    Radio: *mut RadioClass,
}
impl RadioClass {
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return (!(((*this).Radio).is_null()));
    }
    pub unsafe fn Radio_Off(this: *mut Self) {
        (*this).Radio = std::ptr::null_mut();
    }
    pub unsafe fn Contact_With_Whom(this: *const Self) -> *mut TechnoClass {
        return ((*this).Radio as *mut TechnoClass);
    }
}
impl DefaultConstructibleUnsafe for RadioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Old).write([0_u8; 3]);
        (&raw mut (*this).Radio).write(std::ptr::null_mut());
        (*this).Radio = std::ptr::null_mut();
        (*this).Old[(0) as usize] = {
            (*this).Old[(1) as usize] = {
                (*this).Old[(2) as usize] = RadioMessageType_RADIO_STATIC;
                (*this).Old[(2) as usize]
            };
            (*this).Old[(1) as usize]
        };
    }
}
impl DestructibleUnsafe for RadioClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).Radio = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TechnoClass {}
static mut Messages_2: std::cell::LazyCell<[*const libc::c_char; 34]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"static (no message)".as_ptr(),
            c"Roger.".as_ptr(),
            c"Come in.".as_ptr(),
            c"Over and out.".as_ptr(),
            c"Requesting transport.".as_ptr(),
            c"Attach to transport.".as_ptr(),
            c"I\'ve got a delivery for you.".as_ptr(),
            c"I\'m performing load/unload maneuver. Be careful.".as_ptr(),
            c"I\'m clear.".as_ptr(),
            c"You are clear to unload. Driving away now.".as_ptr(),
            c"Am unable to comply.".as_ptr(),
            c"I\'m starting construction now... act busy.".as_ptr(),
            c"I\'ve finished construction. You are free.".as_ptr(),
            c"We bumped, redraw yourself please.".as_ptr(),
            c"I\'m trying to load up now.".as_ptr(),
            c"May I become a passenger?".as_ptr(),
            c"Are you ready to receive shipment?".as_ptr(),
            c"Are you trying to become a passenger?".as_ptr(),
            c"Move to location X.".as_ptr(),
            c"Do you need to move?".as_ptr(),
            c"All right already. Now what?".as_ptr(),
            c"I\'m a passenger now.".as_ptr(),
            c"Backup into refinery now.".as_ptr(),
            c"Run away!".as_ptr(),
            c"Tether established.".as_ptr(),
            c"Tether broken.".as_ptr(),
            c"Repair one step.".as_ptr(),
            c"Are you prepared to fight?".as_ptr(),
            c"Attack this target please.".as_ptr(),
            c"Reload one step.".as_ptr(),
            c"Circumstances prevent success.".as_ptr(),
            c"All done with the request.".as_ptr(),
            c"Do you need service depot work?".as_ptr(),
            c"Are you sitting on service depot?".as_ptr(),
        ]
    });
impl RadioClass {
    unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        ();
        if ((message as i32) != (self.Old[(0) as usize] as i32)) {
            self.Old[(2) as usize] = self.Old[(1) as usize];
            self.Old[(1) as usize] = self.Old[(0) as usize];
            self.Old[(0) as usize] = message;
        }
        if ((from) == (self.Radio))
            && ((message as i32) == (RadioMessageType_RADIO_OVER_OUT as i32))
        {
            (unsafe {
                MissionClass::Receive_Message((self as *mut RadioClass), from, message, param)
            });
            (unsafe { RadioClass::Radio_Off((self as *mut RadioClass)) });
            return (RadioMessageType_RADIO_ROGER);
        }
        if ((message as i32) == (RadioMessageType_RADIO_HELLO as i32)) && (self.Strength != 0) {
            if ((self.Radio) == (from)) || ((self.Radio).is_null()) {
                self.Radio = from;
                return (RadioMessageType_RADIO_ROGER);
            }
            return (RadioMessageType_RADIO_NEGATIVE);
        }
        return (unsafe {
            MissionClass::Receive_Message((self as *mut RadioClass), from, message, param)
        });
    }
}
impl RadioClass {
    unsafe fn Transmit_Message_7(
        &mut self,
        message: RadioMessageType,
        param: *mut i32,
        to: *mut RadioClass,
    ) -> RadioMessageType {
        ();
        if (to).is_null() {
            to = (unsafe { RadioClass::Contact_With_Whom((self as *mut RadioClass).cast_const()) });
        }
        if (to).is_null() {
            return (RadioMessageType_RADIO_STATIC);
        }
        if ((to) == (self.Radio)) && ((message as i32) == (RadioMessageType_RADIO_OVER_OUT as i32))
        {
            self.Radio = std::ptr::null_mut();
        }
        if ((message as i32) == (RadioMessageType_RADIO_HELLO as i32)) {
            (unsafe {
                self.Transmit_Message_7(
                    RadioMessageType_RADIO_OVER_OUT,
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LParam_1)),
                    std::ptr::null_mut(),
                )
            });
            if (((unsafe { (*to).Receive_Message((self as *mut RadioClass), message, param) })
                as i32)
                == (RadioMessageType_RADIO_ROGER as i32))
            {
                self.Radio = to;
                return (RadioMessageType_RADIO_ROGER);
            }
            return (RadioMessageType_RADIO_NEGATIVE);
        }
        return (unsafe { (*to).Receive_Message((self as *mut RadioClass), message, param) });
    }
}
impl RadioClass {
    unsafe fn Limbo(&mut self) -> bool {
        ();
        if !(self.IsInLimbo != 0) {
            (unsafe {
                self.Transmit_Message_7(
                    RadioMessageType_RADIO_OVER_OUT,
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LParam_1)),
                    std::ptr::null_mut(),
                )
            });
        }
        return (unsafe { MissionClass::Limbo((self as *mut RadioClass)) });
    }
}
impl RadioClass {
    unsafe fn Transmit_Message_8(
        &mut self,
        message: RadioMessageType,
        to: *mut RadioClass,
    ) -> RadioMessageType {
        ();
        return (unsafe {
            self.Transmit_Message_7(
                message,
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LParam_1)),
                to,
            )
        });
    }
}
unsafe impl MissionClass for RadioClass {
    unsafe fn Receive_Message(
        &mut self,
        from: *mut RadioClass,
        message: RadioMessageType,
        param: *mut i32,
    ) -> RadioMessageType {
        ();
        if ((message as i32) != (self.Old[(0) as usize] as i32)) {
            self.Old[(2) as usize] = self.Old[(1) as usize];
            self.Old[(1) as usize] = self.Old[(0) as usize];
            self.Old[(0) as usize] = message;
        }
        if ((from) == (self.Radio))
            && ((message as i32) == (RadioMessageType_RADIO_OVER_OUT as i32))
        {
            (unsafe {
                MissionClass::Receive_Message((self as *mut RadioClass), from, message, param)
            });
            (unsafe { RadioClass::Radio_Off((self as *mut RadioClass)) });
            return (RadioMessageType_RADIO_ROGER);
        }
        if ((message as i32) == (RadioMessageType_RADIO_HELLO as i32)) && (self.Strength != 0) {
            if ((self.Radio) == (from)) || ((self.Radio).is_null()) {
                self.Radio = from;
                return (RadioMessageType_RADIO_ROGER);
            }
            return (RadioMessageType_RADIO_NEGATIVE);
        }
        return (unsafe {
            MissionClass::Receive_Message((self as *mut RadioClass), from, message, param)
        });
    }
    unsafe fn Transmit_Message_7(
        &mut self,
        message: RadioMessageType,
        param: *mut i32,
        to: *mut RadioClass,
    ) -> RadioMessageType {
        ();
        if (to).is_null() {
            to = (unsafe { RadioClass::Contact_With_Whom((self as *mut RadioClass).cast_const()) });
        }
        if (to).is_null() {
            return (RadioMessageType_RADIO_STATIC);
        }
        if ((to) == (self.Radio)) && ((message as i32) == (RadioMessageType_RADIO_OVER_OUT as i32))
        {
            self.Radio = std::ptr::null_mut();
        }
        if ((message as i32) == (RadioMessageType_RADIO_HELLO as i32)) {
            (unsafe {
                self.Transmit_Message_7(
                    RadioMessageType_RADIO_OVER_OUT,
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LParam_1)),
                    std::ptr::null_mut(),
                )
            });
            if (((unsafe { (*to).Receive_Message((self as *mut RadioClass), message, param) })
                as i32)
                == (RadioMessageType_RADIO_ROGER as i32))
            {
                self.Radio = to;
                return (RadioMessageType_RADIO_ROGER);
            }
            return (RadioMessageType_RADIO_NEGATIVE);
        }
        return (unsafe { (*to).Receive_Message((self as *mut RadioClass), message, param) });
    }
    unsafe fn Transmit_Message_8(
        &mut self,
        message: RadioMessageType,
        to: *mut RadioClass,
    ) -> RadioMessageType {
        ();
        return (unsafe {
            self.Transmit_Message_7(
                message,
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LParam_1)),
                to,
            )
        });
    }
    unsafe fn Limbo(&mut self) -> bool {
        ();
        if !(self.IsInLimbo != 0) {
            (unsafe {
                self.Transmit_Message_7(
                    RadioMessageType_RADIO_OVER_OUT,
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LParam_1)),
                    std::ptr::null_mut(),
                )
            });
        }
        return (unsafe { MissionClass::Limbo((self as *mut RadioClass)) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Messages_2);
}
