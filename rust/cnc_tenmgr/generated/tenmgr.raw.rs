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
pub struct GlobalPacketType {
    pub Type: u8,
    pub Data: [u8; 127],
}
impl Default for GlobalPacketType {
    fn default() -> Self {
        unsafe {
            GlobalPacketType {
                Type: 0_u8,
                Data: [0_u8; 127],
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct CommBufferClass {
    pub QueueId: i32,
    pub CtorA: i32,
    pub CtorB: i32,
    pub CtorC: i32,
    pub CtorD: i32,
}
impl CommBufferClass {
    pub unsafe fn construct(this: *mut Self, mut a: i32, mut b: i32, mut c: i32, mut d: i32) {
        (&raw mut (*this).QueueId)
            .write((*std::cell::LazyCell::force_mut(&mut *&raw mut nextQueueId_0)).postfix_inc());
        (&raw mut (*this).CtorA).write(a);
        (&raw mut (*this).CtorB).write(b);
        (&raw mut (*this).CtorC).write(c);
        (&raw mut (*this).CtorD).write(d);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
            .CommBufferCtorCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastCtorQueueId =
            (*this).QueueId;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastCtorA = a;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastCtorB = b;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastCtorC = c;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastCtorD = d;
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ConnManClass {}
impl DestructibleUnsafe for ConnManClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for ConnManClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub TenSize: i32,
    pub NetResponseTime: i32,
    pub TenPlayerID: i32,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TenSize).write(0);
        (&raw mut (*this).NetResponseTime).write(0);
        (&raw mut (*this).TenPlayerID).write(0);
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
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
pub struct MonoClass {}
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
pub struct WWMessageBoxClass {}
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
pub struct TenmgrStubRecord {
    pub TenInitResult: i32,
    pub InitArenaCalls: i32,
    pub LastArenaName: [libc::c_char; 64],
    pub IdleCalls: i32,
    pub IdleSawIgnore: [i32; 8],
    pub IdleIgnoreCount: i32,
    pub GlobalNumReceive: i32,
    pub PrivateNumReceive: i32,
    pub GlobalDrainPerIdle: i32,
    pub PrivateDrainPerIdle: i32,
    pub GlobalContent: [u8; 256],
    pub GlobalContentLen: i32,
    pub GlobalAddr: i32,
    pub PrivateContent: [u8; 256],
    pub PrivateContentLen: i32,
    pub PrivateAddr: i32,
    pub AddrLen: i32,
    pub QueueReceiveCalls: i32,
    pub LastQueueId: i32,
    pub LastQueueAddr: i32,
    pub LastQueueSize: i32,
    pub LastQueueResult: i32,
    pub UnQueueCalls: i32,
    pub LastUnQueueId: i32,
    pub InitQueueCalls: [i32; 2],
    pub CommBufferCtorCalls: i32,
    pub LastCtorQueueId: i32,
    pub LastCtorA: i32,
    pub LastCtorB: i32,
    pub LastCtorC: i32,
    pub LastCtorD: i32,
    pub CommBufferDeleteCalls: i32,
    pub SendToOthersCalls: i32,
    pub UnreliableSendToOthersCalls: i32,
    pub SendToPlayerCalls: i32,
    pub LastSendPid: i32,
    pub UnreliableSendToPlayerCalls: i32,
    pub LastUnreliablePid: i32,
    pub SetOptionCalls: i32,
    pub LastOption: i32,
    pub LastOptionValue: i32,
    pub ReturnGameOptionsCalls: i32,
    pub ReturnPlayerOptionsCalls: i32,
    pub ExitArenaCalls: i32,
    pub VerifyCalls: i32,
    pub LastVerifyResult: i32,
    pub VerifyNoErrCalls: i32,
    pub LastVerifyNoErrRc: i32,
    pub RoutineExitSet: i32,
    pub RoutineDebugSet: i32,
    pub RoutineAlertSet: i32,
    pub RoutinePregameSet: i32,
    pub RoutineIncomingSet: i32,
    pub RoutinePlayerEnteredSet: i32,
    pub ExitRoutine: Option<unsafe fn()>,
    pub DebugRoutine: Option<unsafe fn(i32, *mut libc::c_char)>,
    pub AlertRoutine: Option<unsafe fn(i32, i32, *mut libc::c_char)>,
    pub PregameRoutine: Option<
        unsafe fn(
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
        ),
    >,
    pub IncomingRoutine: Option<unsafe fn(i32, *mut ::libc::c_void, usize)>,
    pub PlayerEnteredRoutine: Option<
        unsafe fn(
            i32,
            i32,
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
            i32,
            *mut libc::c_char,
        ),
    >,
    pub MonoEnabled: i32,
    pub MonoPrintCalls: i32,
    pub LastMonoText: [libc::c_char; 256],
    pub MessageBoxCalls: i32,
    pub LastMessage: [libc::c_char; 256],
    pub ProgEndCalls: i32,
    pub DprintfCalls: i32,
    pub LastDprintf: [libc::c_char; 128],
}
impl Default for TenmgrStubRecord {
    fn default() -> Self {
        unsafe {
            TenmgrStubRecord {
                TenInitResult: 0_i32,
                InitArenaCalls: 0_i32,
                LastArenaName: [(0 as libc::c_char); 64],
                IdleCalls: 0_i32,
                IdleSawIgnore: [0_i32; 8],
                IdleIgnoreCount: 0_i32,
                GlobalNumReceive: 0_i32,
                PrivateNumReceive: 0_i32,
                GlobalDrainPerIdle: 0_i32,
                PrivateDrainPerIdle: 0_i32,
                GlobalContent: [0_u8; 256],
                GlobalContentLen: 0_i32,
                GlobalAddr: 0_i32,
                PrivateContent: [0_u8; 256],
                PrivateContentLen: 0_i32,
                PrivateAddr: 0_i32,
                AddrLen: 0_i32,
                QueueReceiveCalls: 0_i32,
                LastQueueId: 0_i32,
                LastQueueAddr: 0_i32,
                LastQueueSize: 0_i32,
                LastQueueResult: 0_i32,
                UnQueueCalls: 0_i32,
                LastUnQueueId: 0_i32,
                InitQueueCalls: [0_i32; 2],
                CommBufferCtorCalls: 0_i32,
                LastCtorQueueId: 0_i32,
                LastCtorA: 0_i32,
                LastCtorB: 0_i32,
                LastCtorC: 0_i32,
                LastCtorD: 0_i32,
                CommBufferDeleteCalls: 0_i32,
                SendToOthersCalls: 0_i32,
                UnreliableSendToOthersCalls: 0_i32,
                SendToPlayerCalls: 0_i32,
                LastSendPid: 0_i32,
                UnreliableSendToPlayerCalls: 0_i32,
                LastUnreliablePid: 0_i32,
                SetOptionCalls: 0_i32,
                LastOption: 0_i32,
                LastOptionValue: 0_i32,
                ReturnGameOptionsCalls: 0_i32,
                ReturnPlayerOptionsCalls: 0_i32,
                ExitArenaCalls: 0_i32,
                VerifyCalls: 0_i32,
                LastVerifyResult: 0_i32,
                VerifyNoErrCalls: 0_i32,
                LastVerifyNoErrRc: 0_i32,
                RoutineExitSet: 0_i32,
                RoutineDebugSet: 0_i32,
                RoutineAlertSet: 0_i32,
                RoutinePregameSet: 0_i32,
                RoutineIncomingSet: 0_i32,
                RoutinePlayerEnteredSet: 0_i32,
                ExitRoutine: None,
                DebugRoutine: None,
                AlertRoutine: None,
                PregameRoutine: None,
                IncomingRoutine: None,
                PlayerEnteredRoutine: None,
                MonoEnabled: 0_i32,
                MonoPrintCalls: 0_i32,
                LastMonoText: [(0 as libc::c_char); 256],
                MessageBoxCalls: 0_i32,
                LastMessage: [(0 as libc::c_char); 256],
                ProgEndCalls: 0_i32,
                DprintfCalls: 0_i32,
                LastDprintf: [(0 as libc::c_char); 128],
            }
        }
    }
}
pub static mut record_1: std::cell::LazyCell<TenmgrStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <TenmgrStubRecord>::default() });
pub static mut messageBox_5: std::cell::LazyCell<WWMessageBoxClass> =
    std::cell::LazyCell::new(|| unsafe { <WWMessageBoxClass>::default() });
pub static mut nextQueueId_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Session_2: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: SessionClass = <SessionClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Ten_3: std::cell::LazyCell<*mut TenConnManClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GameActive_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn hash_cstr_6(mut s: *const libc::c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}
impl CommBufferClass {}
impl DestructibleUnsafe for CommBufferClass {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
            .CommBufferDeleteCalls
            .postfix_inc();
    }
}
impl CommBufferClass {
    pub unsafe fn Num_Receive(this: *mut Self) -> i32 {
        return if (((*this).QueueId) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalNumReceive
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateNumReceive
        };
    }
}
impl CommBufferClass {
    pub unsafe fn Init(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).InitQueueCalls
            [((*this).QueueId) as usize]
            .postfix_inc();
        if (((*this).QueueId) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalNumReceive = 0;
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateNumReceive = 0;
        }
    }
}
impl CommBufferClass {
    pub unsafe fn Queue_Receive(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut size: usize,
        mut addr: *mut i32,
        mut addrlen: i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
            .QueueReceiveCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastQueueId = (*this).QueueId;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastQueueAddr =
            if !(addr).is_null() { (*addr) } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastQueueSize = (size as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastQueueResult = 1;
        return 1;
    }
}
impl CommBufferClass {
    pub unsafe fn UnQueue_Receive(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut flags: i32,
        mut addr: *mut i32,
        mut addrlen: *mut i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
            .UnQueueCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastUnQueueId = (*this).QueueId;
        let mut src: *const u8 = ((*if (((*this).QueueId) == (0)) {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalContent
                as *mut [u8; 256])
        } else {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateContent
                as *mut [u8; 256])
        })
        .as_mut_ptr())
        .cast_const();
        let mut len: i32 = if (((*this).QueueId) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalContentLen
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateContentLen
        };
        let mut srca: i32 = if (((*this).QueueId) == (0)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalAddr
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateAddr
        };
        if (!(buf).is_null()) && ((len) > (0)) {
            {
                let mut __tmp_0 = { (src as *const ::libc::c_void) };
                let mut __tmp_1 = { (len as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buf, __tmp_1)
                }
                buf
            };
        }
        if !(buflen).is_null() {
            (*buflen) = len;
        }
        if !(addr).is_null() {
            (*addr) = srca;
        }
        if !(addrlen).is_null() {
            (*addrlen) = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).AddrLen;
        }
        return 1;
    }
}
impl MonoClass {
    pub unsafe fn Is_Enabled() -> bool {
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).MonoEnabled) != (0));
    }
}
pub unsafe fn Mono_Printf_7(mut fmt: *const libc::c_char, mut arg: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .MonoPrintCalls
        .postfix_inc();
    if (!(fmt).is_null()) && (!(arg).is_null()) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
                    .LastMonoText
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                fmt as *const libc::c_char,
                (arg),
            )
        });
    } else if !(arg).is_null() {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
                    .LastMonoText
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (arg),
            )
        });
    }
}
pub unsafe fn Prog_End_8() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .ProgEndCalls
        .postfix_inc();
}
pub unsafe fn dprintf_9(mut msg: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .DprintfCalls
        .postfix_inc();
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
                .LastDprintf
                .as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 128]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(msg).is_null() { msg } else { c"".as_ptr() }),
        )
    });
}
impl WWMessageBoxClass {
    pub unsafe fn Process(this: *mut Self, mut message: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
                    .LastMessage
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }),
            )
        });
    }
}
pub unsafe fn WWMessageBox_10() -> *mut WWMessageBoxClass {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut messageBox_5));
}
pub unsafe fn setExitRoutine_11(mut fn_: Option<unsafe fn()>) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).RoutineExitSet =
        ((!((fn_).is_none())) as i32);
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).ExitRoutine) = fn_;
}
pub unsafe fn setDebugMsgRoutine_12(mut fn_: Option<unsafe fn(i32, *mut libc::c_char)>) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).RoutineDebugSet =
        ((!((fn_).is_none())) as i32);
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).DebugRoutine) = fn_;
}
pub unsafe fn tenArSetAlertMessageRoutine_13(
    mut fn_: Option<unsafe fn(i32, i32, *mut libc::c_char)>,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).RoutineAlertSet =
        ((!((fn_).is_none())) as i32);
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).AlertRoutine) = fn_;
}
pub unsafe fn tenArSetPregameHookRoutine_14(
    mut fn_: Option<
        unsafe fn(
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
        ),
    >,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).RoutinePregameSet =
        ((!((fn_).is_none())) as i32);
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PregameRoutine) = fn_;
}
pub unsafe fn tenArSetIncomingPacketRoutine_15(
    mut fn_: Option<unsafe fn(i32, *mut ::libc::c_void, usize)>,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).RoutineIncomingSet =
        ((!((fn_).is_none())) as i32);
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).IncomingRoutine) = fn_;
}
pub unsafe fn tenArSetPlayerEnteredRoutine_16(
    mut fn_: Option<
        unsafe fn(
            i32,
            i32,
            *mut libc::c_char,
            *mut libc::c_char,
            *mut libc::c_char,
            i32,
            *mut libc::c_char,
        ),
    >,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).RoutinePlayerEnteredSet =
        ((!((fn_).is_none())) as i32);
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PlayerEnteredRoutine) = fn_;
}
pub unsafe fn tenArInitArena_17(mut name: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .InitArenaCalls
        .postfix_inc();
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
                .LastArenaName
                .as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }),
        )
    });
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).TenInitResult;
}
pub unsafe fn tenArExitArena_18() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .ExitArenaCalls
        .postfix_inc();
}
pub unsafe fn tenArIdleArena_19() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .IdleCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalNumReceive -=
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalDrainPerIdle;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalNumReceive) < (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalNumReceive = 0;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateNumReceive -=
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateDrainPerIdle;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateNumReceive) < (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateNumReceive = 0;
    }
}
pub unsafe fn tenArSendToOtherPlayers_20(mut buf: *mut ::libc::c_void, mut buflen: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .SendToOthersCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn tenArUnreliableSendToOtherPlayers_21(
    mut buf: *mut ::libc::c_void,
    mut buflen: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .UnreliableSendToOthersCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn tenArSendToPlayer_22(
    mut pid: i32,
    mut buf: *mut ::libc::c_void,
    mut buflen: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .SendToPlayerCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastSendPid = pid;
    return 0;
}
pub unsafe fn tenArUnreliableSendToPlayer_23(
    mut pid: i32,
    mut buf: *mut ::libc::c_void,
    mut buflen: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .UnreliableSendToPlayerCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastUnreliablePid = pid;
    return 0;
}
pub unsafe fn tenArSetOption_24(
    mut option: i32,
    mut value: *mut ::libc::c_void,
    mut size: usize,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .SetOptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastOption = option;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastOptionValue =
        if !(value).is_null() {
            (*(value as *mut i32))
        } else {
            0
        };
    return 0;
}
pub unsafe fn tenArReturnGameOptions_25(mut options: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .ReturnGameOptionsCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn tenArReturnPlayerOptions_26(mut options: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .ReturnPlayerOptionsCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn verify_27(mut cond: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .VerifyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastVerifyResult =
        if (cond != 0) { 1 } else { 0 };
    return if (cond != 0) { 1 } else { 0 };
}
pub unsafe fn verifyNoErr_28(mut rc: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        .VerifyNoErrCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).LastVerifyNoErrRc = rc;
    return if ((rc) == (0)) { 1 } else { 0 };
}
pub unsafe fn CNC_TENMGR_Record_Get_29() -> *mut TenmgrStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
        as *mut TenmgrStubRecord);
}
pub unsafe fn CNC_TENMGR_Record_Reset_30() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
            as *mut TenmgrStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<TenmgrStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1))
            as *mut TenmgrStubRecord) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).AddrLen = 4;
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_2))
            as *mut SessionClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_2)) as *mut SessionClass)
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Ten_3)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_4)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut nextQueueId_0)) = 0;
}
pub unsafe fn CNC_TENMGR_InitResult_Set_31(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).TenInitResult = result;
}
pub unsafe fn CNC_TENMGR_NumReceive_Set_32(mut global_count: i32, mut private_count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalNumReceive = global_count;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateNumReceive = private_count;
}
pub unsafe fn CNC_TENMGR_Drain_Set_33(mut global_drain: i32, mut private_drain: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalDrainPerIdle = global_drain;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateDrainPerIdle = private_drain;
}
pub unsafe fn CNC_TENMGR_QueueContent_Set_34(
    mut queue_id: i32,
    mut data: *const u8,
    mut len: i32,
    mut addr: i32,
) {
    let mut dst: *mut u8 = (*if ((queue_id) == (0)) {
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalContent
            as *mut [u8; 256])
    } else {
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateContent
            as *mut [u8; 256])
    })
    .as_mut_ptr();
    let mut cap: i32 = if ((queue_id) == (0)) {
        (::std::mem::size_of::<[u8; 256]>() as i32)
    } else {
        (::std::mem::size_of::<[u8; 256]>() as i32)
    };
    let mut n: i32 = if ((len) < (cap)) { len } else { cap };
    if (!(data).is_null()) && ((n) > (0)) {
        {
            let mut __tmp_2 = { (dst as *mut ::libc::c_void) };
            let mut __tmp_3 = { (data as *const ::libc::c_void) };
            let mut __tmp_4 = { (n as usize) };
            if __tmp_4 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
            }
            __tmp_2
        };
    }
    if ((queue_id) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalContentLen = n;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).GlobalAddr = addr;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateContentLen = n;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).PrivateAddr = addr;
    }
}
pub unsafe fn CNC_TENMGR_AddrLen_Set_35(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).AddrLen = value;
}
pub unsafe fn CNC_TENMGR_Mono_Set_36(mut enabled: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_1)).MonoEnabled = enabled;
}
pub unsafe fn CNC_TENMGR_GameActive_Set_37(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_4)) = value;
}
pub unsafe fn CNC_TENMGR_TenSize_Set_38(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_2)).TenSize = value;
}
pub unsafe fn CNC_TENMGR_NetResponse_Set_39(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_2)).NetResponseTime = value;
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
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct TenConnManClass {
    pub GlobalQueue: *mut CommBufferClass,
    pub PrivateQueue: *mut CommBufferClass,
    pub IsHost: i32,
    Connections: [i32; 8],
    ID: [i32; 8],
    Names: [[libc::c_char; 128]; 8],
    NumConnections: i32,
}
impl DefaultConstructibleUnsafe for TenConnManClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GlobalQueue).write(std::ptr::null_mut());
        (&raw mut (*this).PrivateQueue).write(std::ptr::null_mut());
        (&raw mut (*this).IsHost).write(0_i32);
        (&raw mut (*this).Connections).write([0_i32; 8]);
        (&raw mut (*this).ID).write([0_i32; 8]);
        (&raw mut (*this).Names).write([[(0 as libc::c_char); 128]; 8]);
        (&raw mut (*this).NumConnections).write(0_i32);
        let mut i: i32 = 0_i32;
        (*this).IsHost = 0;
        (*this).GlobalQueue = {
            let __p: *mut CommBufferClass = Box::leak(Box::new(<CommBufferClass>::zero_init()));
            CommBufferClass::construct(
                __p,
                1,
                50,
                (::std::mem::size_of::<GlobalPacketType>() as i32),
                4,
            );
            __p
        };
        (*this).PrivateQueue = {
            let __p: *mut CommBufferClass = Box::leak(Box::new(<CommBufferClass>::zero_init()));
            CommBufferClass::construct(
                __p,
                1,
                50,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_2)).TenSize,
                4,
            );
            __p
        };
        (*this).NumConnections = 0;
        i = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*this).Connections[(i) as usize] = 0;
                (*this).ID[(i) as usize] = 0;
                (*this).Names[(i) as usize][(0) as usize] = (0 as libc::c_char);
            }
            i.postfix_inc();
        }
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
pub static mut kGlobalChannelFlag_40: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 128_u8 });
pub static mut kMaxPlayers_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut IgnoreIncoming_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl DestructibleUnsafe for TenConnManClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { tenArExitArena_18() });
        {
            let __p = (*this).GlobalQueue;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        {
            let __p = (*this).PrivateQueue;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl TenConnManClass {
    pub unsafe fn Init(this: *mut Self) -> i32 {
        (unsafe { setExitRoutine_11(Some(terminateApp_43)) });
        (unsafe { setDebugMsgRoutine_12(Some(debugMessage_44)) });
        (unsafe { tenArSetAlertMessageRoutine_13(Some(doAlert_45)) });
        (unsafe { tenArSetPregameHookRoutine_14(Some(doPregameHook_46)) });
        (unsafe { tenArSetIncomingPacketRoutine_15(Some(doIncomingPacket_47)) });
        (unsafe { tenArSetPlayerEnteredRoutine_16(Some(doPlayerEntered_48)) });
        (unsafe { verifyNoErr_28((unsafe { tenArInitArena_17(c"redalt".as_ptr()) })) });
        return (1);
    }
}
impl TenConnManClass {
    pub unsafe fn Send_Global_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: i32,
        mut reliable: i32,
        mut address: i32,
    ) -> i32 {
        let mut doBroadcast: i32 = (((address) == (-1_i32)) as i32);
        let mut ucbuf: *mut u8 = (buf as *mut u8);
        &(unsafe {
            verify_27(
                (!((((*ucbuf.offset((0) as isize)) as i32)
                    & ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlobalChannelFlag_40))
                        as i32))
                    != 0) as i32),
            )
        });
        (*ucbuf.offset((0) as isize)) = (((*ucbuf.offset((0) as isize)) as i32)
            | ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlobalChannelFlag_40)) as i32))
            as u8;
        if (doBroadcast != 0) {
            if (reliable != 0) {
                (unsafe { verifyNoErr_28((unsafe { tenArSendToOtherPlayers_20(buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr_28((unsafe { tenArUnreliableSendToOtherPlayers_21(buf, buflen) }))
                });
            }
        } else {
            let mut pid: i32 = address;
            &(unsafe {
                verify_27(
                    ((((pid) >= (0))
                        && ((pid)
                            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxPlayers_41))))
                        as i32),
                )
            });
            if (reliable != 0) {
                (unsafe { verifyNoErr_28((unsafe { tenArSendToPlayer_22(pid, buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr_28((unsafe { tenArUnreliableSendToPlayer_23(pid, buf, buflen) }))
                });
            }
        }
        (*ucbuf.offset((0) as isize)) = (((*ucbuf.offset((0) as isize)) as i32)
            & !((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlobalChannelFlag_40)) as i32))
            as u8;
        return (1);
    }
}
impl TenConnManClass {
    pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut buf: *mut ::libc::c_void,
        mut buflen: *mut i32,
        mut address: *mut i32,
    ) -> i32 {
        let mut addrlen: i32 = 0_i32;
        if ((unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).GlobalQueue)) }) > (0)) {
            (unsafe {
                CommBufferClass::UnQueue_Receive(
                    &raw mut (*(*this).GlobalQueue),
                    buf,
                    buflen,
                    0,
                    address,
                    (&mut addrlen as *mut i32),
                )
            });
            &(unsafe { verify_27((((addrlen) == (4)) as i32)) });
            return (1);
        }
        return (0);
    }
}
impl TenConnManClass {
    pub unsafe fn Create_Connection(
        this: *mut Self,
        mut id: i32,
        mut name: *mut libc::c_char,
        mut address: i32,
    ) -> i32 {
        (*this).Connections[((*this).NumConnections) as usize] = address;
        (*this).ID[((*this).NumConnections) as usize] = id;
        (unsafe {
            strcpy_49(
                (*this).Names[((*this).NumConnections) as usize].as_mut_ptr(),
                (name).cast_const(),
            )
        });
        (*this).NumConnections.postfix_inc();
        return (1);
    }
}
impl TenConnManClass {
    pub unsafe fn Delete_Connection(this: *mut Self, mut id: i32) -> i32 {
        let mut i: i32 = 0_i32;
        let mut idx: i32 = (unsafe { (*this).Connection_Index(id) });
        if ((idx) == (-1_i32)) {
            return 0;
        }
        i = idx;
        'loop_: while ((i) < (((*this).NumConnections) - (1))) {
            'for_body: {
                (*this).Connections[(i) as usize] = (*this).Connections[((i) + (1)) as usize];
                (*this).ID[(i) as usize] = (*this).ID[((i) + (1)) as usize];
                (unsafe {
                    let ___dest: *mut libc::c_char = (*this).Names[(i) as usize].as_mut_ptr();
                    let ___src: *const libc::c_char =
                        ((*this).Names[((i) + (1)) as usize].as_mut_ptr()).cast_const();
                    strcpy_49(___dest, ___src)
                });
            }
            i.postfix_inc();
        }
        (*this).NumConnections.postfix_dec();
        return (1);
    }
}
impl TenConnManClass {
    pub unsafe fn Connection_Name(this: *mut Self, mut id: i32) -> *mut libc::c_char {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                if (((*this).ID[(i) as usize]) == (id)) {
                    return ((*this).Names[(i) as usize]).as_mut_ptr();
                }
            }
            i.postfix_inc();
        }
        return std::ptr::null_mut();
    }
}
impl TenConnManClass {
    pub unsafe fn Connection_Address(this: *mut Self, mut id: i32) -> i32 {
        let mut i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < ((*this).NumConnections)) {
            'for_body: {
                if (((*this).ID[(i) as usize]) == (id)) {
                    return ((*this).Connections[(i) as usize]);
                }
            }
            i.postfix_inc();
        }
        return ((Default::default()) as i32);
    }
}
impl TenConnManClass {
    pub unsafe fn Flush_All(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut maxqueuesize: i32 = 0_i32;
        let mut rc: i32 = 0_i32;
        maxqueuesize = 45;
        rc = (unsafe {
            let _value: *mut ::libc::c_void =
                ((&mut maxqueuesize as *mut i32) as *mut ::libc::c_void);
            let _size: usize = ::std::mem::size_of::<i32>();
            tenArSetOption_24(1, _value, _size)
        });
        (unsafe { verifyNoErr_28(rc) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreIncoming_42)) = 1;
        'loop_: while ((i.postfix_inc()) < (1000)) {
            (unsafe { tenArIdleArena_19() });
            if ((unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).GlobalQueue)) }) == (0))
                && ((unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).PrivateQueue)) })
                    == (0))
            {
                break;
            }
            (unsafe { CommBufferClass::Init(&raw mut (*(*this).GlobalQueue)) });
            (unsafe { CommBufferClass::Init(&raw mut (*(*this).PrivateQueue)) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreIncoming_42)) = 0;
    }
}
pub unsafe fn terminateApp_43() {
    (unsafe { Prog_End_8() });
    (unsafe { dprintf_9(c"Exiting due to a fatal error.\n".as_ptr()) });
    libcc2rs::cpp2rust_exit(0);
}
pub unsafe fn debugMessage_44(mut _a0: i32, mut msg: *mut libc::c_char) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut recurse_50)) != 0) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut recurse_50)) = 1;
    if (unsafe { MonoClass::Is_Enabled() }) {
        (unsafe { Mono_Printf_7(c"%s\n".as_ptr(), (msg).cast_const()) });
    } else {
        let mut fp: *mut ::libc::FILE = std::ptr::null_mut();
        fp = libc::fopen(c"tendebug.log".as_ptr(), c"at".as_ptr());
        if !(fp).is_null() {
            (unsafe {
                libc::fprintf(
                    fp as *mut ::libc::FILE,
                    c"%s\n".as_ptr() as *const libc::c_char,
                    (msg),
                )
            });
            libc::fclose(fp);
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_4)) != 0) {
        (unsafe {
            WWMessageBoxClass::Process(
                &raw mut (*(unsafe { WWMessageBox_10() })),
                (msg).cast_const(),
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut recurse_50)) = 0;
}
static mut recurse_50: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn doAlert_45(mut _a0: i32, mut _a1: i32, mut msg: *mut libc::c_char) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut recurse_51)) != 0) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut recurse_51)) = 1;
    if (unsafe { MonoClass::Is_Enabled() }) {
        (unsafe { Mono_Printf_7(c"%s\n".as_ptr(), (msg).cast_const()) });
    } else {
        let mut fp: *mut ::libc::FILE = std::ptr::null_mut();
        fp = libc::fopen(c"tenalert.log".as_ptr(), c"at".as_ptr());
        if !(fp).is_null() {
            (unsafe {
                libc::fprintf(
                    fp as *mut ::libc::FILE,
                    c"%s\n".as_ptr() as *const libc::c_char,
                    (msg),
                )
            });
            libc::fclose(fp);
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_4)) != 0) {
        (unsafe {
            WWMessageBoxClass::Process(
                &raw mut (*(unsafe { WWMessageBox_10() })),
                (msg).cast_const(),
            )
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut recurse_51)) = 0;
}
static mut recurse_51: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn doPregameHook_46(
    mut joinType: *mut libc::c_char,
    mut _a1: *mut libc::c_char,
    mut _a2: *mut libc::c_char,
    mut _a3: *mut libc::c_char,
    mut _a4: *mut libc::c_char,
    mut _a5: *mut libc::c_char,
) {
    let mut typeToken: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    (unsafe {
        sscanf_52(
            (joinType).cast_const(),
            c"%s".as_ptr(),
            Box::new([(typeToken.as_mut_ptr()).into()]),
        )
    });
    if !(libc::strcmp((typeToken.as_mut_ptr()).cast_const(), c"create".as_ptr()) != 0) {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Ten_3))).IsHost = 1;
    }
    if ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut Ten_3))).IsHost != 0) {
        (unsafe { verifyNoErr_28((unsafe { tenArReturnGameOptions_25(c"".as_ptr()) })) });
    }
    (unsafe { verifyNoErr_28((unsafe { tenArReturnPlayerOptions_26(c"".as_ptr()) })) });
}
pub unsafe fn doIncomingPacket_47(mut addr: i32, mut buf: *mut ::libc::c_void, mut size: usize) {
    let mut rc: i32 = 0_i32;
    let mut byte: *mut u8 = std::ptr::null_mut();
    byte = (buf as *mut u8);
    if ((((*byte.offset((0) as isize)) as i32)
        & ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlobalChannelFlag_40)) as i32))
        != 0)
    {
        (*byte.offset((0) as isize)) = (((*byte.offset((0) as isize)) as i32)
            & (!((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlobalChannelFlag_40)) as i32)))
            as u8;
        rc = (unsafe {
            CommBufferClass::Queue_Receive(
                &raw mut (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Ten_3))).GlobalQueue),
                buf,
                size,
                (&mut addr as *mut i32),
                4,
            )
        });
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreIncoming_42)) != 0) {
            &(unsafe { verify_27((((rc) == (1)) as i32)) });
        }
    } else {
        rc = (unsafe {
            CommBufferClass::Queue_Receive(
                &raw mut (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Ten_3))).PrivateQueue),
                buf,
                size,
                (&mut addr as *mut i32),
                4,
            )
        });
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut IgnoreIncoming_42)) != 0) {
            &(unsafe { verify_27((((rc) == (1)) as i32)) });
        }
    }
}
pub unsafe fn doPlayerEntered_48(
    mut pid: i32,
    mut isYou: i32,
    mut _a2: *mut libc::c_char,
    mut _a3: *mut libc::c_char,
    mut _a4: *mut libc::c_char,
    mut _a5: i32,
    mut _a6: *mut libc::c_char,
) {
    if (isYou != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_2)).TenPlayerID = pid;
    }
}
unsafe impl ConnManClass for TenConnManClass {
    unsafe fn Service(&mut self) -> i32 {
        (unsafe { tenArIdleArena_19() });
        return (1);
    }
    unsafe fn Send_Private_Message(
        &mut self,
        buf: *mut ::libc::c_void,
        buflen: i32,
        reliable: i32,
        conn_id: i32,
    ) -> i32 {
        let doBroadcast: i32 = (((conn_id) == (-1_i32)) as i32);
        let ucbuf: *mut u8 = (buf as *mut u8);
        &(unsafe {
            verify_27(
                (!((((*ucbuf.offset((0) as isize)) as i32)
                    & ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlobalChannelFlag_40))
                        as i32))
                    != 0) as i32),
            )
        });
        if (doBroadcast != 0) {
            if (reliable != 0) {
                (unsafe { verifyNoErr_28((unsafe { tenArSendToOtherPlayers_20(buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr_28((unsafe { tenArUnreliableSendToOtherPlayers_21(buf, buflen) }))
                });
            }
        } else {
            let pid: i32 = (unsafe {
                TenConnManClass::Connection_Address((self as *mut TenConnManClass), conn_id)
            });
            &(unsafe {
                verify_27(
                    ((((pid) >= (0))
                        && ((pid)
                            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxPlayers_41))))
                        as i32),
                )
            });
            if (reliable != 0) {
                (unsafe { verifyNoErr_28((unsafe { tenArSendToPlayer_22(pid, buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr_28((unsafe { tenArUnreliableSendToPlayer_23(pid, buf, buflen) }))
                });
            }
        }
        return (1);
    }
    unsafe fn Get_Private_Message(
        &mut self,
        buf: *mut ::libc::c_void,
        buflen: *mut i32,
        conn_id: *mut i32,
    ) -> i32 {
        let addr: i32 = 0_i32;
        let addrlen: i32 = 0_i32;
        let i: i32 = 0_i32;
        if ((unsafe { CommBufferClass::Num_Receive(&raw mut (*self.PrivateQueue)) }) > (0)) {
            (unsafe {
                CommBufferClass::UnQueue_Receive(
                    &raw mut (*self.PrivateQueue),
                    buf,
                    buflen,
                    0,
                    (&mut addr as *mut i32),
                    (&mut addrlen as *mut i32),
                )
            });
            &(unsafe { verify_27((((addrlen) == (4)) as i32)) });
            (*conn_id) = (-1_i32);
            i = 0;
            'loop_: while ((i) < (self.NumConnections)) {
                'for_body: {
                    if ((addr) == (self.Connections[(i) as usize])) {
                        (*conn_id) = self.ID[(i) as usize];
                        return (1);
                    }
                }
                i.postfix_inc();
            }
        }
        return (0);
    }
    unsafe fn Num_Connections(&mut self) -> i32 {
        return (self.NumConnections);
    }
    unsafe fn Connection_ID(&mut self, index: i32) -> i32 {
        if ((index) >= (0)) && ((index) < (self.NumConnections)) {
            return (self.ID[(index) as usize]);
        } else {
            return (-1_i32);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn Connection_Index(&mut self, id: i32) -> i32 {
        let i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (self.NumConnections)) {
            'for_body: {
                if ((self.ID[(i) as usize]) == (id)) {
                    return (i);
                }
            }
            i.postfix_inc();
        }
        return (-1_i32);
    }
    unsafe fn Global_Num_Send(&mut self) -> i32 {
        return (0);
    }
    unsafe fn Global_Num_Receive(&mut self) -> i32 {
        return (unsafe { CommBufferClass::Num_Receive(&raw mut (*self.GlobalQueue)) });
    }
    unsafe fn Private_Num_Send(&mut self, _a0: i32) -> i32 {
        return (0);
    }
    unsafe fn Private_Num_Receive(&mut self, _a0: i32) -> i32 {
        return (unsafe { CommBufferClass::Num_Receive(&raw mut (*self.PrivateQueue)) });
    }
    unsafe fn Reset_Response_Time(&mut self) {}
    unsafe fn Response_Time(&mut self) -> u32 {
        return (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_2)).NetResponseTime)
            * (60))
            / (1000)) as u32);
    }
    unsafe fn Set_Timing(&mut self, _a0: u32, _a1: u32, _a2: u32) {}
    unsafe fn Configure_Debug(
        &mut self,
        _a0: i32,
        _a1: i32,
        _a2: i32,
        _a3: *mut *mut libc::c_char,
        _a4: i32,
        _a5: i32,
    ) {
    }
    unsafe fn Mono_Debug_Print(&mut self, _a0: i32, _a1: i32) {}
    unsafe fn Service(&mut self) -> i32 {
        (unsafe { tenArIdleArena_19() });
        return (1);
    }
    unsafe fn Send_Private_Message(
        &mut self,
        buf: *mut ::libc::c_void,
        buflen: i32,
        reliable: i32,
        conn_id: i32,
    ) -> i32 {
        let doBroadcast: i32 = (((conn_id) == (-1_i32)) as i32);
        let ucbuf: *mut u8 = (buf as *mut u8);
        &(unsafe {
            verify_27(
                (!((((*ucbuf.offset((0) as isize)) as i32)
                    & ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlobalChannelFlag_40))
                        as i32))
                    != 0) as i32),
            )
        });
        if (doBroadcast != 0) {
            if (reliable != 0) {
                (unsafe { verifyNoErr_28((unsafe { tenArSendToOtherPlayers_20(buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr_28((unsafe { tenArUnreliableSendToOtherPlayers_21(buf, buflen) }))
                });
            }
        } else {
            let pid: i32 = (unsafe {
                TenConnManClass::Connection_Address((self as *mut TenConnManClass), conn_id)
            });
            &(unsafe {
                verify_27(
                    ((((pid) >= (0))
                        && ((pid)
                            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxPlayers_41))))
                        as i32),
                )
            });
            if (reliable != 0) {
                (unsafe { verifyNoErr_28((unsafe { tenArSendToPlayer_22(pid, buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr_28((unsafe { tenArUnreliableSendToPlayer_23(pid, buf, buflen) }))
                });
            }
        }
        return (1);
    }
    unsafe fn Get_Private_Message(
        &mut self,
        buf: *mut ::libc::c_void,
        buflen: *mut i32,
        conn_id: *mut i32,
    ) -> i32 {
        let addr: i32 = 0_i32;
        let addrlen: i32 = 0_i32;
        let i: i32 = 0_i32;
        if ((unsafe { CommBufferClass::Num_Receive(&raw mut (*self.PrivateQueue)) }) > (0)) {
            (unsafe {
                CommBufferClass::UnQueue_Receive(
                    &raw mut (*self.PrivateQueue),
                    buf,
                    buflen,
                    0,
                    (&mut addr as *mut i32),
                    (&mut addrlen as *mut i32),
                )
            });
            &(unsafe { verify_27((((addrlen) == (4)) as i32)) });
            (*conn_id) = (-1_i32);
            i = 0;
            'loop_: while ((i) < (self.NumConnections)) {
                'for_body: {
                    if ((addr) == (self.Connections[(i) as usize])) {
                        (*conn_id) = self.ID[(i) as usize];
                        return (1);
                    }
                }
                i.postfix_inc();
            }
        }
        return (0);
    }
    unsafe fn Num_Connections(&mut self) -> i32 {
        return (self.NumConnections);
    }
    unsafe fn Connection_ID(&mut self, index: i32) -> i32 {
        if ((index) >= (0)) && ((index) < (self.NumConnections)) {
            return (self.ID[(index) as usize]);
        } else {
            return (-1_i32);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn Connection_Index(&mut self, id: i32) -> i32 {
        let i: i32 = 0_i32;
        i = 0;
        'loop_: while ((i) < (self.NumConnections)) {
            'for_body: {
                if ((self.ID[(i) as usize]) == (id)) {
                    return (i);
                }
            }
            i.postfix_inc();
        }
        return (-1_i32);
    }
    unsafe fn Global_Num_Send(&mut self) -> i32 {
        return (0);
    }
    unsafe fn Global_Num_Receive(&mut self) -> i32 {
        return (unsafe { CommBufferClass::Num_Receive(&raw mut (*self.GlobalQueue)) });
    }
    unsafe fn Private_Num_Send(&mut self, _a0: i32) -> i32 {
        return (0);
    }
    unsafe fn Private_Num_Receive(&mut self, _a0: i32) -> i32 {
        return (unsafe { CommBufferClass::Num_Receive(&raw mut (*self.PrivateQueue)) });
    }
    unsafe fn Reset_Response_Time(&mut self) {}
    unsafe fn Response_Time(&mut self) -> u32 {
        return (((((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_2)).NetResponseTime)
            * (60))
            / (1000)) as u32);
    }
    unsafe fn Set_Timing(&mut self, _a0: u32, _a1: u32, _a2: u32) {}
    unsafe fn Configure_Debug(
        &mut self,
        _a0: i32,
        _a1: i32,
        _a2: i32,
        _a3: *mut *mut libc::c_char,
        _a4: i32,
        _a5: i32,
    ) {
    }
    unsafe fn Mono_Debug_Print(&mut self, _a0: i32, _a1: i32) {}
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_1);
    std::cell::LazyCell::force(&*&raw const messageBox_5);
    std::cell::LazyCell::force(&*&raw const nextQueueId_0);
    std::cell::LazyCell::force(&*&raw const Session_2);
    std::cell::LazyCell::force(&*&raw const Ten_3);
    std::cell::LazyCell::force(&*&raw const GameActive_4);
    std::cell::LazyCell::force(&*&raw const kGlobalChannelFlag_40);
    std::cell::LazyCell::force(&*&raw const kMaxPlayers_41);
    std::cell::LazyCell::force(&*&raw const IgnoreIncoming_42);
}
