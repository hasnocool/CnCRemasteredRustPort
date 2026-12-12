use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Clone)]
pub struct CommBufferClass {
    pub QueueId: i32,
    pub CtorA: i32,
    pub CtorB: i32,
    pub CtorC: i32,
    pub CtorD: i32,
}
impl CommBufferClass {
pub unsafe fn destruct(this: *mut Self) {
        (*record_1_get_mut()).CommBufferDeleteCalls.postfix_inc();
    }
pub unsafe fn construct(this: *mut Self, mut a: i32, mut b: i32, mut c: i32, mut d: i32) {
        (&raw mut (*this).QueueId)
            .write((*nextQueueId_0_get_mut()).postfix_inc());
        (&raw mut (*this).CtorA).write(a);
        (&raw mut (*this).CtorB).write(b);
        (&raw mut (*this).CtorC).write(c);
        (&raw mut (*this).CtorD).write(d);
        (*record_1_get_mut())
            .CommBufferCtorCalls
            .postfix_inc();
        (*record_1_get_mut()).LastCtorQueueId =
            (*this).QueueId;
        (*record_1_get_mut()).LastCtorA = a;
        (*record_1_get_mut()).LastCtorB = b;
        (*record_1_get_mut()).LastCtorC = c;
        (*record_1_get_mut()).LastCtorD = d;
    }
pub unsafe fn Num_Receive(this: *mut Self) -> i32 {
        return if (((*this).QueueId) == (0)) {
            (*record_1_get_mut()).GlobalNumReceive
        } else {
            (*record_1_get_mut()).PrivateNumReceive
        };
    }
pub unsafe fn Init(this: *mut Self) {
        (*record_1_get_mut()).InitQueueCalls
            [((*this).QueueId) as usize]
            .postfix_inc();
        if (((*this).QueueId) == (0)) {
            (*record_1_get_mut()).GlobalNumReceive = 0;
        } else {
            (*record_1_get_mut()).PrivateNumReceive = 0;
        }
    }
pub unsafe fn Queue_Receive(
        this: *mut Self,
        mut buf: *mut c_void,
        mut size: usize,
        mut addr: *mut i32,
        mut addrlen: i32,
    ) -> i32 {
        (*record_1_get_mut())
            .QueueReceiveCalls
            .postfix_inc();
        (*record_1_get_mut()).LastQueueId = (*this).QueueId;
        (*record_1_get_mut()).LastQueueAddr =
            if !(addr).is_null() { (*addr) } else { 0 };
        (*record_1_get_mut()).LastQueueSize = (size as i32);
        (*record_1_get_mut()).LastQueueResult = 1;
        return 1;
    }
pub unsafe fn UnQueue_Receive(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: *mut i32,
        mut flags: i32,
        mut addr: *mut i32,
        mut addrlen: *mut i32,
    ) -> i32 {
        (*record_1_get_mut())
            .UnQueueCalls
            .postfix_inc();
        (*record_1_get_mut()).LastUnQueueId = (*this).QueueId;
        let mut src: *const u8 = ((*if (((*this).QueueId) == (0)) {
            (&mut (*record_1_get_mut()).GlobalContent
                as *mut [u8; 256])
        } else {
            (&mut (*record_1_get_mut()).PrivateContent
                as *mut [u8; 256])
        })
        .as_mut_ptr())
        .cast_const();
        let mut len: i32 = if (((*this).QueueId) == (0)) {
            (*record_1_get_mut()).GlobalContentLen
        } else {
            (*record_1_get_mut()).PrivateContentLen
        };
        let mut srca: i32 = if (((*this).QueueId) == (0)) {
            (*record_1_get_mut()).GlobalAddr
        } else {
            (*record_1_get_mut()).PrivateAddr
        };
        if (!(buf).is_null()) && ((len) > (0)) {
            {
                let mut __tmp_0 = { (src as *const c_void) };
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
            (*addrlen) = (*record_1_get_mut()).AddrLen;
        }
        return 1;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct ConnManClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub TenSize: i32,
    pub NetResponseTime: i32,
    pub TenPlayerID: i32,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MonoClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMessageBoxClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TenmgrStubRecord {
    pub TenInitResult: i32,
    pub InitArenaCalls: i32,
    pub LastArenaName: [c_char; 64],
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
    pub DebugRoutine: Option<unsafe fn(i32, *mut c_char)>,
    pub AlertRoutine: Option<unsafe fn(i32, i32, *mut c_char)>,
    pub PregameRoutine: Option<
        unsafe fn(
            *mut c_char,
            *mut c_char,
            *mut c_char,
            *mut c_char,
            *mut c_char,
            *mut c_char,
        ),
    >,
    pub IncomingRoutine: Option<unsafe fn(i32, *mut c_void, usize)>,
    pub PlayerEnteredRoutine: Option<
        unsafe fn(
            i32,
            i32,
            *mut c_char,
            *mut c_char,
            *mut c_char,
            i32,
            *mut c_char,
        ),
    >,
    pub MonoEnabled: i32,
    pub MonoPrintCalls: i32,
    pub LastMonoText: [c_char; 256],
    pub MessageBoxCalls: i32,
    pub LastMessage: [c_char; 256],
    pub ProgEndCalls: i32,
    pub DprintfCalls: i32,
    pub LastDprintf: [c_char; 128],
}
impl Default for TenmgrStubRecord {
    fn default() -> Self {
        unsafe {
            TenmgrStubRecord {
                TenInitResult: 0_i32,
                InitArenaCalls: 0_i32,
                LastArenaName: [(0 as c_char); 64],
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
                LastMonoText: [(0 as c_char); 256],
                MessageBoxCalls: 0_i32,
                LastMessage: [(0 as c_char); 256],
                ProgEndCalls: 0_i32,
                DprintfCalls: 0_i32,
                LastDprintf: [(0 as c_char); 128],
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_1_SyncCell<T>(T);
impl<T> std::ops::Deref for record_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_1_SyncCell<T> {}
unsafe impl<T> Send for record_1_SyncCell<T> {}

unsafe fn __static_init_record_1() -> record_1_SyncCell<TenmgrStubRecord> {
    record_1_SyncCell(unsafe {  <TenmgrStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_1: std::sync::OnceLock<record_1_SyncCell<TenmgrStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_1_get() -> &'static TenmgrStubRecord {
    &record_1.get_or_init(|| unsafe { __static_init_record_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_1_get_mut() -> &'static mut TenmgrStubRecord {
    let cell = record_1.get_or_init(|| unsafe { __static_init_record_1() });
    &mut (*(cell as *const record_1_SyncCell<TenmgrStubRecord> as *mut record_1_SyncCell<TenmgrStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct messageBox_5_SyncCell<T>(T);
impl<T> std::ops::Deref for messageBox_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for messageBox_5_SyncCell<T> {}
unsafe impl<T> Send for messageBox_5_SyncCell<T> {}

unsafe fn __static_init_messageBox_5() -> messageBox_5_SyncCell<WWMessageBoxClass> {
    messageBox_5_SyncCell(unsafe {  <WWMessageBoxClass>::default()
    })
}

/// The static, initialised exactly once.
pub static messageBox_5: std::sync::OnceLock<messageBox_5_SyncCell<WWMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn messageBox_5_get() -> &'static WWMessageBoxClass {
    &messageBox_5.get_or_init(|| unsafe { __static_init_messageBox_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn messageBox_5_get_mut() -> &'static mut WWMessageBoxClass {
    let cell = messageBox_5.get_or_init(|| unsafe { __static_init_messageBox_5() });
    &mut (*(cell as *const messageBox_5_SyncCell<WWMessageBoxClass> as *mut messageBox_5_SyncCell<WWMessageBoxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct nextQueueId_0_SyncCell<T>(T);
impl<T> std::ops::Deref for nextQueueId_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for nextQueueId_0_SyncCell<T> {}
unsafe impl<T> Send for nextQueueId_0_SyncCell<T> {}

unsafe fn __static_init_nextQueueId_0() -> nextQueueId_0_SyncCell<i32> {
    nextQueueId_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static nextQueueId_0: std::sync::OnceLock<nextQueueId_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn nextQueueId_0_get() -> &'static i32 {
    &nextQueueId_0.get_or_init(|| unsafe { __static_init_nextQueueId_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn nextQueueId_0_get_mut() -> &'static mut i32 {
    let cell = nextQueueId_0.get_or_init(|| unsafe { __static_init_nextQueueId_0() });
    &mut (*(cell as *const nextQueueId_0_SyncCell<i32> as *mut nextQueueId_0_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_2_SyncCell<T> {}
unsafe impl<T> Send for Session_2_SyncCell<T> {}

unsafe fn __static_init_Session_2() -> Session_2_SyncCell<SessionClass> {
    Session_2_SyncCell(unsafe {
    {
        let mut __v: SessionClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Session_2: std::sync::OnceLock<Session_2_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_2_get() -> &'static SessionClass {
    &Session_2.get_or_init(|| unsafe { __static_init_Session_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_2_get_mut() -> &'static mut SessionClass {
    let cell = Session_2.get_or_init(|| unsafe { __static_init_Session_2() });
    &mut (*(cell as *const Session_2_SyncCell<SessionClass> as *mut Session_2_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ten_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Ten_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ten_3_SyncCell<T> {}
unsafe impl<T> Send for Ten_3_SyncCell<T> {}

unsafe fn __static_init_Ten_3() -> Ten_3_SyncCell<*mut TenConnManClass> {
    Ten_3_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Ten_3: std::sync::OnceLock<Ten_3_SyncCell<*mut TenConnManClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ten_3_get() -> &'static *mut TenConnManClass {
    &Ten_3.get_or_init(|| unsafe { __static_init_Ten_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ten_3_get_mut() -> &'static mut *mut TenConnManClass {
    let cell = Ten_3.get_or_init(|| unsafe { __static_init_Ten_3() });
    &mut (*(cell as *const Ten_3_SyncCell<*mut TenConnManClass> as *mut Ten_3_SyncCell<*mut TenConnManClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameActive_4_SyncCell<T>(T);
impl<T> std::ops::Deref for GameActive_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameActive_4_SyncCell<T> {}
unsafe impl<T> Send for GameActive_4_SyncCell<T> {}

unsafe fn __static_init_GameActive_4() -> GameActive_4_SyncCell<i32> {
    GameActive_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static GameActive_4: std::sync::OnceLock<GameActive_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameActive_4_get() -> &'static i32 {
    &GameActive_4.get_or_init(|| unsafe { __static_init_GameActive_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameActive_4_get_mut() -> &'static mut i32 {
    let cell = GameActive_4.get_or_init(|| unsafe { __static_init_GameActive_4() });
    &mut (*(cell as *const GameActive_4_SyncCell<i32> as *mut GameActive_4_SyncCell<i32>)).0
}
pub unsafe fn hash_cstr(mut s: *const c_char) -> i64 {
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

impl MonoClass {
    pub unsafe fn Is_Enabled() -> bool {
        return (((*record_1_get_mut()).MonoEnabled) != (0));
    }
}
pub unsafe fn Mono_Printf(mut fmt: *const c_char, mut arg: *const c_char) {
    (*record_1_get_mut())
        .MonoPrintCalls
        .postfix_inc();
    if (!(fmt).is_null()) && (!(arg).is_null()) {
        (unsafe {
            cnc_sprintf((*record_1_get_mut())
                    .LastMonoText
                    .as_mut_ptr() as *mut c_char, fmt, Box::new([CrtArg::Str((arg))]))
        });
    } else if !(arg).is_null() {
        (unsafe {
            cnc_sprintf((*record_1_get_mut())
                    .LastMonoText
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((arg))]))
        });
    }
}
pub unsafe fn Prog_End() {
    (*record_1_get_mut())
        .ProgEndCalls
        .postfix_inc();
}
pub unsafe fn dprintf(mut msg: *const c_char) {
    (*record_1_get_mut())
        .DprintfCalls
        .postfix_inc();
    (unsafe {
        cnc_sprintf((*record_1_get_mut())
                .LastDprintf
                .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(msg).is_null() { msg } else { c"".as_ptr() }))]))
    });
}
impl WWMessageBoxClass {
    pub unsafe fn Process(this: *mut Self, mut message: *const c_char) {
        (*record_1_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (unsafe {
            cnc_sprintf((*record_1_get_mut())
                    .LastMessage
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(message).is_null() {
                    message
                } else {
                    c"".as_ptr()
                }))]))
        });
    }
}
pub unsafe fn WWMessageBox() -> *mut WWMessageBoxClass {
    return &mut (*messageBox_5_get_mut());
}
pub unsafe fn setExitRoutine(mut fn_: Option<
unsafe fn()>) {
    (*record_1_get_mut()).RoutineExitSet =
        ((!((fn_).is_none())) as i32);
    ((*record_1_get_mut()).ExitRoutine) = fn_;
}
pub unsafe fn setDebugMsgRoutine(mut fn_: Option<
unsafe fn(i32, *mut c_char)>) {
    (*record_1_get_mut()).RoutineDebugSet =
        ((!((fn_).is_none())) as i32);
    ((*record_1_get_mut()).DebugRoutine) = fn_;
}
pub unsafe fn tenArSetAlertMessageRoutine(
    mut fn_: Option<
unsafe fn(i32, i32, *mut c_char)>,
) {
    (*record_1_get_mut()).RoutineAlertSet =
        ((!((fn_).is_none())) as i32);
    ((*record_1_get_mut()).AlertRoutine) = fn_;
}
pub unsafe fn tenArSetPregameHookRoutine(
    mut fn_: Option<
        unsafe fn(
            *mut c_char,
            *mut c_char,
            *mut c_char,
            *mut c_char,
            *mut c_char,
            *mut c_char,
        ),
    >,
) {
    (*record_1_get_mut()).RoutinePregameSet =
        ((!((fn_).is_none())) as i32);
    ((*record_1_get_mut()).PregameRoutine) = fn_;
}
pub unsafe fn tenArSetIncomingPacketRoutine(
    mut fn_: Option<
unsafe fn(i32, *mut c_void, usize)>,
) {
    (*record_1_get_mut()).RoutineIncomingSet =
        ((!((fn_).is_none())) as i32);
    ((*record_1_get_mut()).IncomingRoutine) = fn_;
}
pub unsafe fn tenArSetPlayerEnteredRoutine(
    mut fn_: Option<
        unsafe fn(
            i32,
            i32,
            *mut c_char,
            *mut c_char,
            *mut c_char,
            i32,
            *mut c_char,
        ),
    >,
) {
    (*record_1_get_mut()).RoutinePlayerEnteredSet =
        ((!((fn_).is_none())) as i32);
    ((*record_1_get_mut()).PlayerEnteredRoutine) = fn_;
}
pub unsafe fn tenArInitArena(mut name: *const c_char) -> i32 {
    (*record_1_get_mut())
        .InitArenaCalls
        .postfix_inc();
    (unsafe {
        cnc_sprintf((*record_1_get_mut())
                .LastArenaName
                .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }))]))
    });
    return (*record_1_get_mut()).TenInitResult;
}
pub unsafe fn tenArExitArena() {
    (*record_1_get_mut())
        .ExitArenaCalls
        .postfix_inc();
}
pub unsafe fn tenArIdleArena() {
    (*record_1_get_mut())
        .IdleCalls
        .postfix_inc();
    (*record_1_get_mut()).GlobalNumReceive -=
        (*record_1_get_mut()).GlobalDrainPerIdle;
    if (((*record_1_get_mut()).GlobalNumReceive) < (0)) {
        (*record_1_get_mut()).GlobalNumReceive = 0;
    }
    (*record_1_get_mut()).PrivateNumReceive -=
        (*record_1_get_mut()).PrivateDrainPerIdle;
    if (((*record_1_get_mut()).PrivateNumReceive) < (0)) {
        (*record_1_get_mut()).PrivateNumReceive = 0;
    }
}
pub unsafe fn tenArSendToOtherPlayers(mut buf: *mut c_void, mut buflen: i32) -> i32 {
    (*record_1_get_mut())
        .SendToOthersCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn tenArUnreliableSendToOtherPlayers(
    mut buf: *mut c_void,
    mut buflen: i32,
) -> i32 {
    (*record_1_get_mut())
        .UnreliableSendToOthersCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn tenArSendToPlayer(
    mut pid: i32,
    mut buf: *mut c_void,
    mut buflen: i32,
) -> i32 {
    (*record_1_get_mut())
        .SendToPlayerCalls
        .postfix_inc();
    (*record_1_get_mut()).LastSendPid = pid;
    return 0;
}
pub unsafe fn tenArUnreliableSendToPlayer(
    mut pid: i32,
    mut buf: *mut c_void,
    mut buflen: i32,
) -> i32 {
    (*record_1_get_mut())
        .UnreliableSendToPlayerCalls
        .postfix_inc();
    (*record_1_get_mut()).LastUnreliablePid = pid;
    return 0;
}
pub unsafe fn tenArSetOption(
    mut option: i32,
    mut value: *mut c_void,
    mut size: usize,
) -> i32 {
    (*record_1_get_mut())
        .SetOptionCalls
        .postfix_inc();
    (*record_1_get_mut()).LastOption = option;
    (*record_1_get_mut()).LastOptionValue =
        if !(value).is_null() {
            (*(value as *mut i32))
        } else {
            0
        };
    return 0;
}
pub unsafe fn tenArReturnGameOptions(mut options: *const c_char) -> i32 {
    (*record_1_get_mut())
        .ReturnGameOptionsCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn tenArReturnPlayerOptions(mut options: *const c_char) -> i32 {
    (*record_1_get_mut())
        .ReturnPlayerOptionsCalls
        .postfix_inc();
    return 0;
}
pub unsafe fn verify(mut cond: i32) -> i32 {
    (*record_1_get_mut())
        .VerifyCalls
        .postfix_inc();
    (*record_1_get_mut()).LastVerifyResult =
        if (cond != 0) { 1 } else { 0 };
    return if (cond != 0) { 1 } else { 0 };
}
pub unsafe fn verifyNoErr(mut rc: i32) -> i32 {
    (*record_1_get_mut())
        .VerifyNoErrCalls
        .postfix_inc();
    (*record_1_get_mut()).LastVerifyNoErrRc = rc;
    return if ((rc) == (0)) { 1 } else { 0 };
}
pub unsafe fn CNC_TENMGR_Record_Get() -> *mut TenmgrStubRecord {
    return (&raw mut (*record_1_get_mut())
        as *mut TenmgrStubRecord);
}
pub unsafe fn CNC_TENMGR_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_1_get_mut())
            as *mut TenmgrStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<TenmgrStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_1_get_mut())
            as *mut TenmgrStubRecord) as *mut c_void)
    };
    (*record_1_get_mut()).AddrLen = 4;
    {
        let mut byte_0 = ((&raw mut (*Session_2_get_mut())
            as *mut SessionClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SessionClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Session_2_get_mut()) as *mut SessionClass)
            as *mut c_void)
    };
    (*Ten_3_get_mut()) = std::ptr::null_mut();
    (*GameActive_4_get_mut()) = 0;
    (*nextQueueId_0_get_mut()) = 0;
}
pub unsafe fn CNC_TENMGR_InitResult_Set(mut result: i32) {
    (*record_1_get_mut()).TenInitResult = result;
}
pub unsafe fn CNC_TENMGR_NumReceive_Set(mut global_count: i32, mut private_count: i32) {
    (*record_1_get_mut()).GlobalNumReceive = global_count;
    (*record_1_get_mut()).PrivateNumReceive = private_count;
}
pub unsafe fn CNC_TENMGR_Drain_Set(mut global_drain: i32, mut private_drain: i32) {
    (*record_1_get_mut()).GlobalDrainPerIdle = global_drain;
    (*record_1_get_mut()).PrivateDrainPerIdle = private_drain;
}
pub unsafe fn CNC_TENMGR_QueueContent_Set(
    mut queue_id: i32,
    mut data: *const u8,
    mut len: i32,
    mut addr: i32,
) {
    let mut dst: *mut u8 = (*if ((queue_id) == (0)) {
        (&mut (*record_1_get_mut()).GlobalContent
            as *mut [u8; 256])
    } else {
        (&mut (*record_1_get_mut()).PrivateContent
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
            let mut __tmp_2 = { (dst as *mut c_void) };
            let mut __tmp_3 = { (data as *const c_void) };
            let mut __tmp_4 = { (n as usize) };
            if __tmp_4 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
            }
            __tmp_2
        };
    }
    if ((queue_id) == (0)) {
        (*record_1_get_mut()).GlobalContentLen = n;
        (*record_1_get_mut()).GlobalAddr = addr;
    } else {
        (*record_1_get_mut()).PrivateContentLen = n;
        (*record_1_get_mut()).PrivateAddr = addr;
    }
}
pub unsafe fn CNC_TENMGR_AddrLen_Set(mut value: i32) {
    (*record_1_get_mut()).AddrLen = value;
}
pub unsafe fn CNC_TENMGR_Mono_Set(mut enabled: i32) {
    (*record_1_get_mut()).MonoEnabled = enabled;
}
pub unsafe fn CNC_TENMGR_GameActive_Set(mut value: i32) {
    (*GameActive_4_get_mut()) = value;
}
pub unsafe fn CNC_TENMGR_TenSize_Set(mut value: i32) {
    (*Session_2_get_mut()).TenSize = value;
}
pub unsafe fn CNC_TENMGR_NetResponse_Set(mut value: i32) {
    (*Session_2_get_mut()).NetResponseTime = value;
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
#[derive(Clone)]
pub struct TenConnManClass {
    pub GlobalQueue: *mut CommBufferClass,
    pub PrivateQueue: *mut CommBufferClass,
    pub IsHost: i32,
    pub Connections: [i32; 8],
    pub ID: [i32; 8],
    pub Names: [[c_char; 128]; 8],
    pub NumConnections: i32,
}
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
struct kGlobalChannelFlag_40_SyncCell<T>(T);
impl<T> std::ops::Deref for kGlobalChannelFlag_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for kGlobalChannelFlag_40_SyncCell<T> {}
unsafe impl<T> Send for kGlobalChannelFlag_40_SyncCell<T> {}

unsafe fn __static_init_kGlobalChannelFlag_40() -> kGlobalChannelFlag_40_SyncCell<u8> {
    kGlobalChannelFlag_40_SyncCell(unsafe {  128_u8
    })
}

/// The static, initialised exactly once.
pub static kGlobalChannelFlag_40: std::sync::OnceLock<kGlobalChannelFlag_40_SyncCell<u8>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn kGlobalChannelFlag_40_get() -> &'static u8 {
    &kGlobalChannelFlag_40.get_or_init(|| unsafe { __static_init_kGlobalChannelFlag_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn kGlobalChannelFlag_40_get_mut() -> &'static mut u8 {
    let cell = kGlobalChannelFlag_40.get_or_init(|| unsafe { __static_init_kGlobalChannelFlag_40() });
    &mut (*(cell as *const kGlobalChannelFlag_40_SyncCell<u8> as *mut kGlobalChannelFlag_40_SyncCell<u8>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct kMaxPlayers_41_SyncCell<T>(T);
impl<T> std::ops::Deref for kMaxPlayers_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for kMaxPlayers_41_SyncCell<T> {}
unsafe impl<T> Send for kMaxPlayers_41_SyncCell<T> {}

unsafe fn __static_init_kMaxPlayers_41() -> kMaxPlayers_41_SyncCell<i32> {
    kMaxPlayers_41_SyncCell(unsafe {  8
    })
}

/// The static, initialised exactly once.
pub static kMaxPlayers_41: std::sync::OnceLock<kMaxPlayers_41_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn kMaxPlayers_41_get() -> &'static i32 {
    &kMaxPlayers_41.get_or_init(|| unsafe { __static_init_kMaxPlayers_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn kMaxPlayers_41_get_mut() -> &'static mut i32 {
    let cell = kMaxPlayers_41.get_or_init(|| unsafe { __static_init_kMaxPlayers_41() });
    &mut (*(cell as *const kMaxPlayers_41_SyncCell<i32> as *mut kMaxPlayers_41_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IgnoreIncoming_42_SyncCell<T>(T);
impl<T> std::ops::Deref for IgnoreIncoming_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IgnoreIncoming_42_SyncCell<T> {}
unsafe impl<T> Send for IgnoreIncoming_42_SyncCell<T> {}

unsafe fn __static_init_IgnoreIncoming_42() -> IgnoreIncoming_42_SyncCell<i32> {
    IgnoreIncoming_42_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static IgnoreIncoming_42: std::sync::OnceLock<IgnoreIncoming_42_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IgnoreIncoming_42_get() -> &'static i32 {
    &IgnoreIncoming_42.get_or_init(|| unsafe { __static_init_IgnoreIncoming_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IgnoreIncoming_42_get_mut() -> &'static mut i32 {
    let cell = IgnoreIncoming_42.get_or_init(|| unsafe { __static_init_IgnoreIncoming_42() });
    &mut (*(cell as *const IgnoreIncoming_42_SyncCell<i32> as *mut IgnoreIncoming_42_SyncCell<i32>)).0
}
impl TenConnManClass {
pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).IsHost).write(0_i32);
        let mut __gq: *mut CommBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        CommBufferClass::construct(__gq, 1, 50, ::std::mem::size_of::<GlobalPacketType>() as i32, 4);
        (&raw mut (*this).GlobalQueue).write(__gq);
        let mut __pq: *mut CommBufferClass = Box::leak(Box::new(std::mem::zeroed()));
        CommBufferClass::construct(__pq, 1, 50, (*Session_2_get()).TenSize, 4);
        (&raw mut (*this).PrivateQueue).write(__pq);
        (&raw mut (*this).NumConnections).write(0_i32);
        for i in 0..8 {
            (&raw mut (*this).Connections[i]).write(0_i32);
            (&raw mut (*this).ID[i]).write(0_i32);
            (&raw mut (*this).Names[i][0]).write(0 as c_char);
        }
    }
pub unsafe fn destruct(this: *mut Self) {
        (unsafe { tenArExitArena() });
        if !((*this).GlobalQueue).is_null() {
            CommBufferClass::destruct((*this).GlobalQueue);
            drop(Box::from_raw((*this).GlobalQueue));
        }
        if !((*this).PrivateQueue).is_null() {
            CommBufferClass::destruct((*this).PrivateQueue);
            drop(Box::from_raw((*this).PrivateQueue));
        }
    }
pub unsafe fn Init(this: *mut Self) -> i32 {
        (unsafe { setExitRoutine(Some(terminateApp)) });
        (unsafe { setDebugMsgRoutine(Some(debugMessage)) });
        (unsafe { tenArSetAlertMessageRoutine(Some(doAlert)) });
        (unsafe { tenArSetPregameHookRoutine(Some(doPregameHook)) });
        (unsafe { tenArSetIncomingPacketRoutine(Some(doIncomingPacket)) });
        (unsafe { tenArSetPlayerEnteredRoutine(Some(doPlayerEntered)) });
        (unsafe { verifyNoErr((unsafe { tenArInitArena(c"redalt".as_ptr()) })) });
        return (1);
    }
pub unsafe fn Send_Global_Message(
        this: *mut Self,
        mut buf: *mut c_void,
        mut buflen: i32,
        mut reliable: i32,
        mut address: i32,
    ) -> i32 {
        let mut doBroadcast: i32 = (((address) == (-1_i32)) as i32);
        let mut ucbuf: *mut u8 = (buf as *mut u8);
        &(unsafe {
            verify(
                (!((((*ucbuf.offset((0) as isize)) as i32)
                    & ((*kGlobalChannelFlag_40_get_mut())
                        as i32))
                    != 0) as i32),
            )
        });
        (*ucbuf.offset((0) as isize)) = (((*ucbuf.offset((0) as isize)) as i32)
            | ((*kGlobalChannelFlag_40_get_mut()) as i32))
            as u8;
        if (doBroadcast != 0) {
            if (reliable != 0) {
                (unsafe { verifyNoErr((unsafe { tenArSendToOtherPlayers(buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr((unsafe { tenArUnreliableSendToOtherPlayers(buf, buflen) }))
                });
            }
        } else {
            let mut pid: i32 = address;
            &(unsafe {
                verify(
                    ((((pid) >= (0))
                        && ((pid)
                            < (*kMaxPlayers_41_get_mut())))
                        as i32),
                )
            });
            if (reliable != 0) {
                (unsafe { verifyNoErr((unsafe { tenArSendToPlayer(pid, buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr((unsafe { tenArUnreliableSendToPlayer(pid, buf, buflen) }))
                });
            }
        }
        (*ucbuf.offset((0) as isize)) = (((*ucbuf.offset((0) as isize)) as i32)
            & !((*kGlobalChannelFlag_40_get_mut()) as i32))
            as u8;
        return (1);
    }
pub unsafe fn Get_Global_Message(
        this: *mut Self,
        mut buf: *mut c_void,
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
            &(unsafe { verify((((addrlen) == (4)) as i32)) });
            return (1);
        }
        return (0);
    }
pub unsafe fn Create_Connection(
        this: *mut Self,
        mut id: i32,
        mut name: *mut c_char,
        mut address: i32,
    ) -> i32 {
        (*this).Connections[((*this).NumConnections) as usize] = address;
        (*this).ID[((*this).NumConnections) as usize] = id;
        (unsafe {
            cnc_strcpy(
                (*this).Names[((*this).NumConnections) as usize].as_mut_ptr(),
                (name).cast_const(),
            )
        });
        (*this).NumConnections.postfix_inc();
        return (1);
    }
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
                    let ___dest: *mut c_char = (*this).Names[(i) as usize].as_mut_ptr();
                    let ___src: *const c_char =
                        ((*this).Names[((i) + (1)) as usize].as_mut_ptr()).cast_const();
                    cnc_strcpy(___dest, ___src)
                });
            }
            i.postfix_inc();
        }
        (*this).NumConnections.postfix_dec();
        return (1);
    }
pub unsafe fn Connection_Name(this: *mut Self, mut id: i32) -> *mut c_char {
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
        return (0_i32);
    }
pub unsafe fn Flush_All(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut maxqueuesize: i32 = 0_i32;
        let mut rc: i32 = 0_i32;
        maxqueuesize = 45;
        rc = (unsafe {
            let _value: *mut c_void =
                ((&mut maxqueuesize as *mut i32) as *mut c_void);
            let _size: usize = ::std::mem::size_of::<i32>();
            tenArSetOption(1, _value, _size)
        });
        (unsafe { verifyNoErr(rc) });
        (*IgnoreIncoming_42_get_mut()) = 1;
        'loop_: while ((i.postfix_inc()) < (1000)) {
            (unsafe { tenArIdleArena() });
            if ((unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).GlobalQueue)) }) == (0))
                && ((unsafe { CommBufferClass::Num_Receive(&raw mut (*(*this).PrivateQueue)) })
                    == (0))
            {
                break;
            }
            (unsafe { CommBufferClass::Init(&raw mut (*(*this).GlobalQueue)) });
            (unsafe { CommBufferClass::Init(&raw mut (*(*this).PrivateQueue)) });
        }
        (*IgnoreIncoming_42_get_mut()) = 0;
    }
pub unsafe fn Service(&mut self) -> i32 {
        (unsafe { tenArIdleArena() });
        return (1);
    }
pub unsafe fn Send_Private_Message(&mut self,
        buf: *mut c_void,
        buflen: i32,
        reliable: i32,
        conn_id: i32,
    ) -> i32 {
        let doBroadcast: i32 = (((conn_id) == (-1_i32)) as i32);
        let ucbuf: *mut u8 = (buf as *mut u8);
        &(unsafe {
            verify(
                (!((((*ucbuf.offset((0) as isize)) as i32)
                    & ((*kGlobalChannelFlag_40_get_mut())
                        as i32))
                    != 0) as i32),
            )
        });
        if (doBroadcast != 0) {
            if (reliable != 0) {
                (unsafe { verifyNoErr((unsafe { tenArSendToOtherPlayers(buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr((unsafe { tenArUnreliableSendToOtherPlayers(buf, buflen) }))
                });
            }
        } else {
            let pid: i32 = (unsafe {
                TenConnManClass::Connection_Address((self as *mut TenConnManClass), conn_id)
            });
            &(unsafe {
                verify(
                    ((((pid) >= (0))
                        && ((pid)
                            < (*kMaxPlayers_41_get_mut())))
                        as i32),
                )
            });
            if (reliable != 0) {
                (unsafe { verifyNoErr((unsafe { tenArSendToPlayer(pid, buf, buflen) })) });
            } else {
                (unsafe {
                    verifyNoErr((unsafe { tenArUnreliableSendToPlayer(pid, buf, buflen) }))
                });
            }
        }
        return (1);
    }
pub unsafe fn Get_Private_Message(&mut self,
        buf: *mut c_void,
        buflen: *mut i32,
        conn_id: *mut i32,
    ) -> i32 {
        let mut addr: i32 = 0_i32;
        let mut addrlen: i32 = 0_i32;
        let mut i: i32 = 0_i32;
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
            &(unsafe { verify((((addrlen) == (4)) as i32)) });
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
pub unsafe fn Num_Connections(&mut self) -> i32 {
        return (self.NumConnections);
    }
pub unsafe fn Connection_ID(&mut self, index: i32) -> i32 {
        if ((index) >= (0)) && ((index) < (self.NumConnections)) {
            return (self.ID[(index) as usize]);
        } else {
            return (-1_i32);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn Connection_Index(&mut self, id: i32) -> i32 {
        let mut i: i32 = 0_i32;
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
pub unsafe fn Global_Num_Send(&mut self) -> i32 {
        return (0);
    }
pub unsafe fn Global_Num_Receive(&mut self) -> i32 {
        return (unsafe { CommBufferClass::Num_Receive(&raw mut (*self.GlobalQueue)) });
    }
pub unsafe fn Private_Num_Send(&mut self, _a0: i32) -> i32 {
        return (0);
    }
pub unsafe fn Private_Num_Receive(&mut self, _a0: i32) -> i32 {
        return (unsafe { CommBufferClass::Num_Receive(&raw mut (*self.PrivateQueue)) });
    }
pub unsafe fn Reset_Response_Time(&mut self) {}
pub unsafe fn Response_Time(&mut self) -> u32 {
        return (((((*Session_2_get_mut()).NetResponseTime)
            * (60))
            / (1000)) as u32);
    }
pub unsafe fn Set_Timing(&mut self, _a0: u32, _a1: u32, _a2: u32) {}
pub unsafe fn Configure_Debug(&mut self,
        _a0: i32,
        _a1: i32,
        _a2: i32,
        _a3: *mut *mut c_char,
        _a4: i32,
        _a5: i32,
    ) {
    }
pub unsafe fn Mono_Debug_Print(&mut self, _a0: i32, _a1: i32) {}
}

pub unsafe fn terminateApp() {
    (unsafe { Prog_End() });
    (unsafe { dprintf(c"Exiting due to a fatal error.\n".as_ptr()) });
    std::process::exit(0);
}
pub unsafe fn debugMessage(mut _a0: i32, mut msg: *mut c_char) {
    if ((*recurse_50_get_mut()) != 0) {
        return;
    }
    (*recurse_50_get_mut()) = 1;
    if (unsafe { MonoClass::Is_Enabled() }) {
        (unsafe { Mono_Printf(c"%s\n".as_ptr(), (msg).cast_const()) });
    } else {
        let mut fp: *mut c_void = std::ptr::null_mut();
        fp = cnc_fopen(c"tendebug.log".as_ptr(), c"at".as_ptr());
        if !(fp).is_null() {
            (unsafe {
                cnc_fprintf(
                    fp as *mut c_void,
                    c"%s\n".as_ptr() as *const c_char,
                    (msg),
                )
            });
            cnc_fclose(fp);
        }
    }
    if ((*GameActive_4_get_mut()) != 0) {
        (unsafe {
            WWMessageBoxClass::Process(
                &raw mut (*(unsafe { WWMessageBox() })),
                (msg).cast_const(),
            )
        });
    }
    (*recurse_50_get_mut()) = 0;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct recurse_50_SyncCell<T>(T);
impl<T> std::ops::Deref for recurse_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for recurse_50_SyncCell<T> {}
unsafe impl<T> Send for recurse_50_SyncCell<T> {}

unsafe fn __static_init_recurse_50() -> recurse_50_SyncCell<i32> {
    recurse_50_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static recurse_50: std::sync::OnceLock<recurse_50_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn recurse_50_get() -> &'static i32 {
    &recurse_50.get_or_init(|| unsafe { __static_init_recurse_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn recurse_50_get_mut() -> &'static mut i32 {
    let cell = recurse_50.get_or_init(|| unsafe { __static_init_recurse_50() });
    &mut (*(cell as *const recurse_50_SyncCell<i32> as *mut recurse_50_SyncCell<i32>)).0
}
pub unsafe fn doAlert(mut _a0: i32, mut _a1: i32, mut msg: *mut c_char) {
    if ((*recurse_51_get_mut()) != 0) {
        return;
    }
    (*recurse_51_get_mut()) = 1;
    if (unsafe { MonoClass::Is_Enabled() }) {
        (unsafe { Mono_Printf(c"%s\n".as_ptr(), (msg).cast_const()) });
    } else {
        let mut fp: *mut c_void = std::ptr::null_mut();
        fp = cnc_fopen(c"tenalert.log".as_ptr(), c"at".as_ptr());
        if !(fp).is_null() {
            (unsafe {
                cnc_fprintf(
                    fp as *mut c_void,
                    c"%s\n".as_ptr() as *const c_char,
                    (msg),
                )
            });
            cnc_fclose(fp);
        }
    }
    if ((*GameActive_4_get_mut()) != 0) {
        (unsafe {
            WWMessageBoxClass::Process(
                &raw mut (*(unsafe { WWMessageBox() })),
                (msg).cast_const(),
            )
        });
    }
    (*recurse_51_get_mut()) = 0;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct recurse_51_SyncCell<T>(T);
impl<T> std::ops::Deref for recurse_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for recurse_51_SyncCell<T> {}
unsafe impl<T> Send for recurse_51_SyncCell<T> {}

unsafe fn __static_init_recurse_51() -> recurse_51_SyncCell<i32> {
    recurse_51_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static recurse_51: std::sync::OnceLock<recurse_51_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn recurse_51_get() -> &'static i32 {
    &recurse_51.get_or_init(|| unsafe { __static_init_recurse_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn recurse_51_get_mut() -> &'static mut i32 {
    let cell = recurse_51.get_or_init(|| unsafe { __static_init_recurse_51() });
    &mut (*(cell as *const recurse_51_SyncCell<i32> as *mut recurse_51_SyncCell<i32>)).0
}
pub unsafe fn doPregameHook(
    mut joinType: *mut c_char,
    mut _a1: *mut c_char,
    mut _a2: *mut c_char,
    mut _a3: *mut c_char,
    mut _a4: *mut c_char,
    mut _a5: *mut c_char,
) {
    let mut typeToken: [c_char; 16] = [(0 as c_char); 16];
    (unsafe {
        cnc_sscanf(
            (joinType).cast_const(),
            c"%s".as_ptr(),
            Box::new([CrtArg::Str(typeToken.as_mut_ptr())]),
        )
    });
    if !(cnc_strcmp((typeToken.as_mut_ptr()).cast_const(), c"create".as_ptr()) != 0) {
        (*(*Ten_3_get_mut())).IsHost = 1;
    }
    if ((*(*Ten_3_get_mut())).IsHost != 0) {
        (unsafe { verifyNoErr((unsafe { tenArReturnGameOptions(c"".as_ptr()) })) });
    }
    (unsafe { verifyNoErr((unsafe { tenArReturnPlayerOptions(c"".as_ptr()) })) });
}
pub unsafe fn doIncomingPacket(mut addr: i32, mut buf: *mut c_void, mut size: usize) {
    let mut rc: i32 = 0_i32;
    let mut byte: *mut u8 = std::ptr::null_mut();
    byte = (buf as *mut u8);
    if ((((*byte.offset((0) as isize)) as i32)
        & ((*kGlobalChannelFlag_40_get_mut()) as i32))
        != 0)
    {
        (*byte.offset((0) as isize)) = (((*byte.offset((0) as isize)) as i32)
            & (!((*kGlobalChannelFlag_40_get_mut()) as i32)))
            as u8;
        rc = (unsafe {
            CommBufferClass::Queue_Receive(
                &raw mut (*(*(*Ten_3_get_mut())).GlobalQueue),
                buf,
                size,
                (&mut addr as *mut i32),
                4,
            )
        });
        if !((*IgnoreIncoming_42_get_mut()) != 0) {
            &(unsafe { verify((((rc) == (1)) as i32)) });
        }
    } else {
        rc = (unsafe {
            CommBufferClass::Queue_Receive(
                &raw mut (*(*(*Ten_3_get_mut())).PrivateQueue),
                buf,
                size,
                (&mut addr as *mut i32),
                4,
            )
        });
        if !((*IgnoreIncoming_42_get_mut()) != 0) {
            &(unsafe { verify((((rc) == (1)) as i32)) });
        }
    }
}
pub unsafe fn doPlayerEntered(
    mut pid: i32,
    mut isYou: i32,
    mut _a2: *mut c_char,
    mut _a3: *mut c_char,
    mut _a4: *mut c_char,
    mut _a5: i32,
    mut _a6: *mut c_char,
) {
    if (isYou != 0) {
        (*Session_2_get_mut()).TenPlayerID = pid;
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *record_1_get();
    *messageBox_5_get();
    *nextQueueId_0_get();
    *Session_2_get();
    *Ten_3_get();
    *GameActive_4_get();
    *kGlobalChannelFlag_40_get();
    *kMaxPlayers_41_get();
    *IgnoreIncoming_42_get();
}
