use std::ffi::{c_char};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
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
pub struct CDTimerClass_FrameTimerClass_ {
    pub Timer: FrameTimerClass,
    pub Started: u32,
    pub DelayTime: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started)
            .write(((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32));
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).Started).write(0_u32);
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
                    .wrapping_sub((*this).Started);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            }
            return ((0) as u32);
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
    pub unsafe fn Stop(this: *mut Self) {
        if (((*this).Started) != (4294967295_u32)) {
            (*this).DelayTime =
                (unsafe { CDTimerClass_FrameTimerClass_::Value((this).cast_const()) });
            (*this).Started = 4294967295_u32;
        }
    }
    pub unsafe fn Start(this: *mut Self) {
        (*this).WasStarted = true;
        if (((*this).Started) == (4294967295_u32)) {
            (*this).Started =
                ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32);
        }
    }
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (((*this).Started) != (4294967295_u32));
    }
}
pub type VoxType = c_char;
pub const VoxType_VOX_NONE: VoxType = -1;
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_1_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_1_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_1_SyncCell<T> {}

unsafe fn __static_init_PRECISION_1() -> PRECISION_1_SyncCell<u32> {
    PRECISION_1_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_1: std::sync::OnceLock<PRECISION_1_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_1_get() -> &'static u32 {
    &PRECISION_1.get_or_init(|| unsafe { __static_init_PRECISION_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_1_get_mut() -> &'static mut u32 {
    let cell = PRECISION_1.get_or_init(|| unsafe { __static_init_PRECISION_1() });
    &mut (*(cell as *const PRECISION_1_SyncCell<u32> as *mut PRECISION_1_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_2(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(unsafe {
                    fixed::operator_mul(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_0, lvalue);
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                }),
            )
        }) as i32)
    };
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write((((value as u16) as u32) << (16)));
    }
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(if ((denominator) == (0)) {
            0_u32
        } else {
            ((((numerator as u64).wrapping_mul(
                ((*PRECISION_1_get_mut()) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32)
        });
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*PRECISION_1_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_1_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*PRECISION_1_get_mut()) as u64)))
            as u32);
        return &mut (*this);
    }
    /// `fixed(*this) *= rvalue`, on a copy: the shipped friend returns the
    /// copy's value and leaves `*this` untouched. cpp2rust's lowering wrote
    /// through the `*const` it was handed, which would mutate the argument.
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut copy: fixed = *this;
        fixed::operator_mul_assign(&mut copy, rvalue);
        return copy;
    }
}
pub unsafe fn min_3(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub type anon_4 = u32;
pub const anon_4_ANIMATION_STAGES: anon_4 = 54;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SuperClass {
    pub IsPowered: u32,
    pub IsPresent: u32,
    pub IsOneTime: u32,
    pub IsReady: u32,
    pub Control: CDTimerClass_FrameTimerClass_,
    pub OldStage: i32,
    pub VoxRecharge: VoxType,
    pub VoxCharging: VoxType,
    pub VoxImpatient: VoxType,
    pub VoxSuspend: VoxType,
    pub RechargeTime: i32,
}
impl SuperClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsPowered).write(0_u32);
        (&raw mut (*this).IsPresent).write(0_u32);
        (&raw mut (*this).IsOneTime).write(0_u32);
        (&raw mut (*this).IsReady).write(0_u32);
        CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Control, x);
        (&raw mut (*this).OldStage).write(0_i32);
        (&raw mut (*this).VoxRecharge).write((0 as c_char));
        (&raw mut (*this).VoxCharging).write((0 as c_char));
        (&raw mut (*this).VoxImpatient).write((0 as c_char));
        (&raw mut (*this).VoxSuspend).write((0 as c_char));
        (&raw mut (*this).RechargeTime).write(0_i32);
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut recharge: i32,
        mut powered: bool,
        mut charging: VoxType,
        mut ready: VoxType,
        mut impatient: VoxType,
        mut suspend: VoxType,
    ) {
        (&raw mut (*this).IsPowered).write((powered as u32));
        (&raw mut (*this).IsPresent).write((false as u32));
        (&raw mut (*this).IsOneTime).write((false as u32));
        (&raw mut (*this).IsReady).write((false as u32));
        CDTimerClass_FrameTimerClass_::construct_1(&raw mut (*this).Control, 0_u32);
        (&raw mut (*this).OldStage).write(-1_i32);
        (&raw mut (*this).VoxRecharge).write(ready);
        (&raw mut (*this).VoxCharging).write(charging);
        (&raw mut (*this).VoxImpatient).write(impatient);
        (&raw mut (*this).VoxSuspend).write(suspend);
        (&raw mut (*this).RechargeTime).write(recharge);
    }
pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return (((*this).IsReady) != 0);
    }
pub unsafe fn Is_Present(this: *const Self) -> bool {
        return (((*this).IsPresent) != 0);
    }
pub unsafe fn Is_One_Time(this: *const Self) -> bool {
        return (((*this).IsOneTime != 0) && ((*this).IsPresent != 0));
    }
pub unsafe fn Is_Powered(this: *const Self) -> bool {
        return (((*this).IsPowered) != 0);
    }
pub unsafe fn Get_Recharge_Time(this: *const Self) -> i32 {
        return ((*this).RechargeTime);
    }
pub unsafe fn Suspend(this: *mut Self, mut on: bool) -> bool {
        if ((((*this).IsPresent != 0) && (!((*this).IsReady != 0))) && (!((*this).IsOneTime != 0)))
            && ((on as i32)
                == ((unsafe {
                    CDTimerClass_FrameTimerClass_::Is_Active(&raw const (*this).Control)
                }) as i32))
        {
            if !(on) {
                (unsafe { CDTimerClass_FrameTimerClass_::Start(&raw mut (*this).Control) });
            } else {
                (unsafe { CDTimerClass_FrameTimerClass_::Stop(&raw mut (*this).Control) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Enable(
        this: *mut Self,
        mut onetime: bool,
        mut player: bool,
        mut quiet: bool,
    ) -> bool {
        if !((*this).IsPresent != 0) {
            (*this).IsPresent = (true as u32);
            (*this).IsOneTime = (onetime as u32);
            let mut retval: bool = (unsafe { SuperClass::Recharge(this, (player) && (!(quiet))) });
            if quiet {
                (unsafe { SuperClass::Suspend(this, true) });
            }
            return (retval);
        }
        return (false);
    }
pub unsafe fn Remove(this: *mut Self, mut forced: bool) -> bool {
        if ((*this).IsPresent != 0) && ((!((*this).IsOneTime != 0)) || (forced)) {
            (*this).IsReady = (false as u32);
            (*this).IsPresent = (false as u32);
            return (true);
        }
        return (false);
    }
pub unsafe fn Recharge(this: *mut Self, mut player: bool) -> bool {
        if ((*this).IsPresent != 0) && (!((*this).IsReady != 0)) {
            (*this).OldStage = -1_i32;
            (unsafe { CDTimerClass_FrameTimerClass_::Start(&raw mut (*this).Control) });
            (*this).Control = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_FrameTimerClass_::construct_1(
                    &raw mut __v,
                    ((*this).RechargeTime as u32),
                );
                __v
            };
            if player {
                (unsafe { Speak_5((*this).VoxCharging) });
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Discharged(this: *mut Self, mut player: bool) -> bool {
        if ((unsafe { CDTimerClass_FrameTimerClass_::Is_Active(&raw const (*this).Control) })
            && ((*this).IsPresent != 0))
            && ((*this).IsReady != 0)
        {
            (*this).IsReady = (false as u32);
            if ((*this).IsOneTime != 0) {
                (*this).IsOneTime = (false as u32);
                return (unsafe { SuperClass::Remove(this, false) });
            } else {
                (unsafe { SuperClass::Recharge(this, player) });
            }
        }
        return (false);
    }
pub unsafe fn AI(this: *mut Self, mut player: bool) -> bool {
        if ((*this).IsPresent != 0) && (!((*this).IsReady != 0)) {
            if !(unsafe { CDTimerClass_FrameTimerClass_::Is_Active(&raw const (*this).Control) }) {
                if (((*this).OldStage) != (-1_i32)) {
                    (*this).OldStage = -1_i32;
                    return (true);
                }
            } else {
                if ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Control) })
                    == (0_u32))
                {
                    (*this).IsReady = (true as u32);
                    if player {
                        (unsafe { Speak_5((*this).VoxRecharge) });
                    }
                    return (true);
                } else {
                    if ((unsafe { SuperClass::Anim_Stage((this).cast_const()) })
                        != ((*this).OldStage))
                    {
                        (*this).OldStage = (unsafe { SuperClass::Anim_Stage((this).cast_const()) });
                        return (true);
                    }
                }
            }
        }
        return (false);
    }
pub unsafe fn Anim_Stage(this: *const Self) -> i32 {
        if ((*this).IsPresent != 0) {
            if ((*this).IsReady != 0) {
                return ((anon_4_ANIMATION_STAGES) as i32);
            }
            let mut stage: i32 = (unsafe {
                let mut _rvalue: fixed = std::mem::zeroed();
                fixed::construct_2(
                    &raw mut _rvalue,
                    ((((*this).RechargeTime as u32).wrapping_sub(
                        (unsafe {
                            CDTimerClass_FrameTimerClass_::Value(&raw const (*this).Control)
                        }),
                    )) as i32),
                    (*this).RechargeTime,
                );
                operator_mul_2((anon_4_ANIMATION_STAGES as i32), &mut _rvalue)
            });
            stage = (unsafe { min_3(stage, ((anon_4_ANIMATION_STAGES as i32) - (1))) });
            return (stage);
        }
        return (0);
    }
pub unsafe fn Impatient_Click(this: *const Self) {
        if !(unsafe { CDTimerClass_FrameTimerClass_::Is_Active(&raw const (*this).Control) }) {
            (unsafe { Speak_5((*this).VoxSuspend) });
        } else {
            (unsafe { Speak_5((*this).VoxImpatient) });
        }
    }
pub unsafe fn Forced_Charge(this: *mut Self, mut player: bool) {
        if ((*this).IsPresent != 0) {
            (*this).IsReady = (true as u32);
            (unsafe { CDTimerClass_FrameTimerClass_::Start(&raw mut (*this).Control) });
            (*this).Control = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_FrameTimerClass_::construct_1(&raw mut __v, 0_u32);
                __v
            };
            if player {
                (unsafe { Speak_5((*this).VoxRecharge) });
            }
        }
    }
}
impl Default for SuperClass {
    /// The header's `SuperClass(void) : Control(NoInitClass()) {}`.
    ///
    /// The shipped spelling runs the no-initialisation constructor of the
    /// countdown timer and leaves the flag fields alone. `superstub.h`'s
    /// no-init constructor is deterministic (it zeroes the timer's storage),
    /// so the writer's state here is the state the stub defines -- which is
    /// exactly what `construct_1` writes.
    fn default() -> Self {
        unsafe {
            let mut value: SuperClass = std::mem::zeroed();
            SuperClass::construct_1(&raw mut value, &NoInitClass::default());
            value
        }
    }
}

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
/// The EVA voice the unit spoke. `crate::speak` is the Rust half's
/// recorder; the shipped `Speak` hands the voice to the audio system.
pub unsafe fn Speak_5(mut voice: VoxType) {
    crate::speak(voice);
}
pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_1_get();
    *Frame_0_get();
}
