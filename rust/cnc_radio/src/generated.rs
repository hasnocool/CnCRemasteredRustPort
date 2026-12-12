use std::ffi::{c_char};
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
#[derive(Copy, Clone)]
pub struct MissionClass {
    pub Strength: i16,
    pub IsInLimbo: u32,
    pub IsToDisplay: u32,
    pub MarkCalls: u32,
}
impl Default for MissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MissionClass = std::mem::zeroed();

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
pub unsafe fn Limbo(this: *mut Self) -> bool {
        if (*(&mut *&raw mut GameActive_0))
            && (!((*this).IsInLimbo != 0))
        {
            (unsafe { MissionClass::Mark(this, MarkType_MARK_UP) });
            (*this).IsInLimbo = (true as u32);
            (*this).IsToDisplay = (false as u32);
            return (true);
        }
        return (false);
    }
pub unsafe fn Mark(this: *mut Self, mut _a0: MarkType) -> bool {
        (*this).MarkCalls.postfix_inc();
        return (true);
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct RadioClass {
    pub Strength: i16,
    pub IsInLimbo: u32,
    pub IsToDisplay: u32,
    pub MarkCalls: u32,

    pub Old: [RadioMessageType; 3],
    pub Radio: *mut RadioClass,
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
pub unsafe fn Receive_Message(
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
                MissionClass::Receive_Message((self as *mut RadioClass) as *mut MissionClass, from, message, param)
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
            MissionClass::Receive_Message((self as *mut RadioClass) as *mut MissionClass, from, message, param)
        });
    }
pub unsafe fn Transmit_Message_7(
        &mut self,
        message: RadioMessageType,
        param: *mut i32,
        mut to: *mut RadioClass,
    ) -> RadioMessageType {
        ();
        if (to).is_null() {
            to = (unsafe { RadioClass::Contact_With_Whom((self as *mut RadioClass).cast_const()) }) as *mut RadioClass;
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
                    &mut (*&raw mut LParam_1),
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
pub unsafe fn Limbo(&mut self) -> bool {
        ();
        if !(self.IsInLimbo != 0) {
            (unsafe {
                self.Transmit_Message_7(
                    RadioMessageType_RADIO_OVER_OUT,
                    &mut (*&raw mut LParam_1),
                    std::ptr::null_mut(),
                )
            });
        }
        return (unsafe { MissionClass::Limbo((self as *mut RadioClass) as *mut MissionClass) });
    }
pub unsafe fn Transmit_Message_8(
        &mut self,
        message: RadioMessageType,
        mut to: *mut RadioClass,
    ) -> RadioMessageType {
        ();
        return (unsafe {
            self.Transmit_Message_7(
                message,
                &mut (*&raw mut LParam_1),
                to,
            )
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Messages_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Messages_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Messages_2_SyncCell<T> {}
unsafe impl<T> Send for Messages_2_SyncCell<T> {}

unsafe fn __static_init_Messages_2() -> Messages_2_SyncCell<[*const c_char; 34]> {
    Messages_2_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static Messages_2: std::sync::OnceLock<Messages_2_SyncCell<[*const c_char; 34]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Messages_2_get() -> &'static [*const c_char; 34] {
    &Messages_2.get_or_init(|| unsafe { __static_init_Messages_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Messages_2_get_mut() -> &'static mut [*const c_char; 34] {
    let cell = Messages_2.get_or_init(|| unsafe { __static_init_Messages_2() });
    &mut (*(cell as *const Messages_2_SyncCell<[*const c_char; 34]> as *mut Messages_2_SyncCell<[*const c_char; 34]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *Messages_2_get();
}

// `RadioClass(void)` from the shipped header: no radio contact and the
// three-deep history at `RADIO_STATIC`. The flattened `MissionClass` fields are
// the zeroing constructor's -- `Strength` 0, both flags clear, no `Mark` calls.
impl RadioClass {
    pub unsafe fn construct(this: *mut Self) {
        (*this).Old = [RadioMessageType_RADIO_STATIC; 3];
        (*this).Radio = std::ptr::null_mut();
    }
}

// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
// ---------------------------------------------------------------------------

/// `FUNCTION.H:275`'s `GameActive`, which gates the flattened
/// `ObjectClass::Limbo` guard.
pub static mut GameActive_0: bool = false;

/// `FUNCTION.H:276`'s `LParam`, the default argument of the second
/// `Transmit_Message` overload. The shipped Win32 `long` is four bytes and the
/// host's is eight; nothing in the reached bodies writes it -- it is forwarded
/// by reference and the receiver ignores it -- so the width is not observable.
pub static mut LParam_1: i32 = 0;
