const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (*Frame_0_get_mut());
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*Frame_0_get_mut());
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Clone)]
pub struct BasicTimerClass_FrameTimerClass_ {
    pub Timer: FrameTimerClass,
    pub Started: u32,
}
impl BasicTimerClass_FrameTimerClass_ {
    pub unsafe fn Value(this: *const Self) -> u32 {
        return (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
            .wrapping_sub((*this).Started));
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct CDTimerClass_FrameTimerClass_ {
    pub Timer: FrameTimerClass,
    pub Started: u32,

    pub DelayTime: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                (unsafe { BasicTimerClass_FrameTimerClass_::Value((this).cast()) });
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
}
impl BasicTimerClass_FrameTimerClass_ {
    /// `BasicTimerClass<T>(unsigned long set)` — the shipped spelling.
    ///
    /// Starts counting from `Frame - set`, which is what makes a timer whose
    /// value was captured earlier still read correctly.
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(Default::default());
        (&raw mut (*this).Started).write(
            ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
                .wrapping_sub(set));
    }

    /// `BasicTimerClass<T>(NoInitClass const &)` — the shipped spelling.
    ///
    /// Leaves the object uninitialised, which is how an array of timers is
    /// built without paying for the clock read on every element.
    pub unsafe fn construct_2(this: *mut Self, _x: *const NoInitClass) {
        (&raw mut (*this).Timer).write(Default::default());
    }

    /// `~BasicTimerClass<T>()` — does nothing.
    pub unsafe fn destruct(this: *mut Self) {}
}

impl CDTimerClass_FrameTimerClass_ {
    /// `CDTimerClass<T>(unsigned long set)` — the shipped spelling.
    ///
    /// The base is constructed with 0 (so it counts from now), the remaining
    /// ticks are `set`, and the timer has not been started.
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        BasicTimerClass_FrameTimerClass_::construct_1(this.cast(), 0_u32);
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }

    /// `CDTimerClass<T>(NoInitClass const &)` — the shipped spelling.
    ///
    /// The base is left uninitialised, and the timer has not been started.
    pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        BasicTimerClass_FrameTimerClass_::construct_2(this.cast(), x);
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
    }

    /// `~CDTimerClass<T>()` — does nothing.
    pub unsafe fn destruct(this: *mut Self) {}

    /// `CDTimerClass<T>::operator () ()` — the remaining ticks.
    ///
    /// A running timer has counted `Frame - Started` ticks since it was set,
    /// and what is left is the difference; once it has run past the end the
    /// answer is zero, and a stopped timer still holds exactly what `Stop()`
    /// stored in it.
    pub unsafe fn operator_call(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((unsafe { BasicTimerClass_FrameTimerClass_::Value((this).cast()) }))
            != (0))
        {
            let mut value: u32 = unsafe {
                BasicTimerClass_FrameTimerClass_::Value((this).cast())
            };
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return (0);
            }
        }
        return (remain);
    }

    /// `CDTimerClass<T>::Stop()` — pause the countdown.
    ///
    /// The ticks that are left are folded into `DelayTime` and the base is
    /// marked stopped, so a subsequent read answers with what is left rather
    /// than counting the pause.
    pub unsafe fn Stop(this: *mut Self) {
        if (((unsafe { BasicTimerClass_FrameTimerClass_::Value((this).cast()) })) != (0)) {
            (*this).DelayTime = unsafe { CDTimerClass_FrameTimerClass_::operator_call((this).cast_const()) };
            unsafe { (&raw mut (*(this as *mut BasicTimerClass_FrameTimerClass_)).Started).write(4294967295_u32) };
        }
    }

    /// `CDTimerClass<T>::Start()` — resume a paused countdown.
    ///
    /// Remembering that the timer *was* started is what separates a timer that
    /// has never run from one that was stopped.
    pub unsafe fn Start(this: *mut Self) {
        (*this).WasStarted = true;
        let started = unsafe { (*this.cast::<BasicTimerClass_FrameTimerClass_>()).Started };
        if (started == (4294967295_u32)) {
            unsafe {
                (*this.cast::<BasicTimerClass_FrameTimerClass_>()).Started =
                    ((unsafe { FrameTimerClass::operator_call(&raw const (*this.cast::<BasicTimerClass_FrameTimerClass_>()).Timer) }) as u32);
            }
        }
    }

    /// `CDTimerClass<T>::Is_Active()` — is the countdown running?
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (unsafe { (*this.cast::<BasicTimerClass_FrameTimerClass_>()).Started } != (4294967295_u32));
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct StageClass {
    pub Stage: u32,
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, x);
        (&raw mut (*this).Rate).write(0_i32);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return (((*this).Stage) as i32);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = (stage as u32);
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (*this).Timer = {
            let mut __v: CDTimerClass_FrameTimerClass_ =
                std::mem::zeroed();
            CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, (rate as u32));
            __v
        };
        (*this).Rate = rate;
    }
    pub unsafe fn AI(this: *mut Self) {}
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return (((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Timer) })
            == (0_u32))
            && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
            (*this).Stage.postfix_inc();
            (*this).Timer = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, ((*this).Rate as u32));
                __v
            };
            return (true);
        }
        return (false);
    }
}
pub type anon_1 = u32;
pub const anon_1_IS_CLOSED: anon_1 = 0;
pub const anon_1_IS_OPENING: anon_1 = 1;
pub const anon_1_IS_OPEN: anon_1 = 2;
pub const anon_1_IS_CLOSING: anon_1 = 3;
impl DoorClass {
    /// `DoorClass::DoorClass(void)` -- the shipped spelling, transcribed.
    ///
    /// cpp2rust emitted this body inside `DefaultConstructibleUnsafe`, and the
    /// normaliser drops that trait's impls, so the constructor the module is
    /// *actually* constructed with was missing. It is restored here from the
    /// shipped source, and it is not a formality: `DoorClass(NoInitClass
    /// const &)` leaves `State`, `Stages` and `IsToRedraw` **uninitialised**
    /// (its member-init list names only `Control`), and a door whose state is
    /// uninitialised neither opens nor answers a stage. `Door::new()` calls
    /// this constructor, not the no-init one.
    pub unsafe fn construct_0(this: *mut Self) {
        // `StageClass(void) : Stage(0), Timer(0), Rate(0) {}` -- the shipped
        // spelling, transcribed: the stage driver starts at zero, with a fresh
        // rate-zero countdown timer.
        let __c = &mut *(&raw mut (*this).Control);
        let mut __t: CDTimerClass_FrameTimerClass_ = std::mem::zeroed();
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut __t, 0_u32);
        __c.Stage = 0_u32;
        __c.Timer = __t;
        __c.Rate = 0_i32;
        (*this).State = anon_1_IS_CLOSED;
        (*this).IsToRedraw = (false as u32);
        (*this).Stages = 0_u8;
    }
}

#[repr(C)]
#[derive(Clone)]
pub struct DoorClass {
    pub Control: StageClass,
    pub Stages: u8,
    pub State: anon_1,
    pub IsToRedraw: u32,
}
impl DoorClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        StageClass::construct_1(&raw mut (*this).Control, x);
        (&raw mut (*this).Stages).write(0_u8);
        (&raw mut (*this).State).write(0_u32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
    }
pub unsafe fn Time_To_Redraw(this: *mut Self) -> bool {
        return (((*this).IsToRedraw) != 0);
    }
pub unsafe fn Clear_Redraw_Flag(this: *mut Self) {
        (*this).IsToRedraw = (false as u32);
    }
pub unsafe fn Is_Door_Opening(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_1_IS_OPENING as i32));
    }
pub unsafe fn Is_Door_Closing(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_1_IS_CLOSING as i32));
    }
pub unsafe fn Is_Door_Open(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_1_IS_OPEN as i32));
    }
pub unsafe fn Is_Door_Closed(this: *const Self) -> bool {
        return (((*this).State as i32) == (anon_1_IS_CLOSED as i32));
    }
pub unsafe fn AI(this: *mut Self) {
        if (unsafe { StageClass::Graphic_Logic(&raw mut (*this).Control) }) {
            if ((unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) })
                >= ((*this).Stages as i32))
            {
                (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, 0) });
                'switch: {
                    match { ((*this).State as i32) } {
                        __v if __v == (anon_1_IS_OPENING as i32) => {
                            (*this).State = anon_1_IS_OPEN;
                            break 'switch;
                        }
                        __v if __v == (anon_1_IS_CLOSING as i32) => {
                            (*this).State = anon_1_IS_CLOSED;
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
            (*this).IsToRedraw = (true as u32);
        }
    }
pub unsafe fn Open_Door(this: *mut Self, mut rate: i32, mut stages: i32) -> bool {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_1_IS_CLOSED as i32) || __v == (anon_1_IS_CLOSING as i32) => {
                    (*this).State = anon_1_IS_OPENING;
                    (*this).Stages = (((stages) - (1)) as u8);
                    (unsafe { StageClass::Set_Stage(&raw mut (*this).Control, 0) });
                    (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, rate) });
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
pub unsafe fn Close_Door(this: *mut Self, mut rate: i32, mut stages: i32) -> bool {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_1_IS_OPEN as i32) || __v == (anon_1_IS_OPENING as i32) => {
                    (*this).State = anon_1_IS_CLOSING;
                    (*this).Stages = (((stages) - (1)) as u8);
                    (unsafe { StageClass::Set_Stage(&raw mut (*this).Control, 0) });
                    (unsafe { StageClass::Set_Rate(&raw mut (*this).Control, rate) });
                    return (true);
                }
                _ => {}
            }
        };
        return (false);
    }
pub unsafe fn Door_Stage(this: *const Self) -> i32 {
        'switch: {
            match { ((*this).State as i32) } {
                __v if __v == (anon_1_IS_CLOSING as i32) => {
                    return ((((*this).Stages as i32) - (1))
                        - (unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) }));
                }
                __v if __v == (anon_1_IS_CLOSED as i32) => {
                    return (0);
                }
                __v if __v == (anon_1_IS_OPENING as i32) => {
                    return (unsafe { StageClass::Fetch_Stage(&raw const (*this).Control) });
                }
                __v if __v == (anon_1_IS_OPEN as i32) => {
                    return (((*this).Stages as i32) - (1));
                }
                _ => {}
            }
        };
        return (0);
    }
}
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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_0_SyncCell<T> {}
unsafe impl<T> Send for Frame_0_SyncCell<T> {}

unsafe fn __static_init_Frame_0() -> Frame_0_SyncCell<i32> {
    Frame_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Frame_0: std::sync::OnceLock<Frame_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_0_get() -> &'static i32 {
    &Frame_0.get_or_init(|| unsafe { __static_init_Frame_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_0_get_mut() -> &'static mut i32 {
    let cell = Frame_0.get_or_init(|| unsafe { __static_init_Frame_0() });
    &mut (*(cell as *const Frame_0_SyncCell<i32> as *mut Frame_0_SyncCell<i32>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *Frame_0_get();
}
